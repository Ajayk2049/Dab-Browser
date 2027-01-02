pub const SCRIPTS_CORE: &str = r##"
  'use strict';

  const LOGO = "__DAB_LOGO__";
  let lastState = null;
  let overlayOpen = false;
  let currentLibraryTab = 'bookmarks';
  let lastTabsSig = '';
  let lastQuickSig = '';
  let lastBookmarksSig = '';
  let lastRecentSig = '';

  function send(cmd, payload = {}) {
    try { window.ipc.postMessage(JSON.stringify({ cmd, ...payload })); } catch (_) {}
  }

  const $ = (id) => document.getElementById(id);

  function escapeHtml(s) {
    return String(s == null ? '' : s).replace(/[&<>"']/g, (c) => ({
      '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;'
    }[c]));
  }
  const escapeAttr = escapeHtml;

  function hostOf(url) {
    try { return new URL(url).hostname.replace(/^www\./, ''); } catch (_) { return ''; }
  }
  function isWebUrl(url) { return /^https?:\/\//i.test(url || ''); }
  function faviconUrl(url) {
    const host = hostOf(url);
    return host ? `https://icons.duckduckgo.com/ip3/${encodeURIComponent(host)}.ico` : '';
  }
  function formatBytes(b) {
    b = Number(b) || 0;
    if (b <= 0) return '0 B';
    const units = ['B', 'KB', 'MB', 'GB', 'TB'];
    const i = Math.min(units.length - 1, Math.floor(Math.log(b) / Math.log(1024)));
    return (b / Math.pow(1024, i)).toFixed(i === 0 ? 0 : 1) + ' ' + units[i];
  }
  function formatDuration(secs) {
    secs = Math.max(0, Math.floor(Number(secs) || 0));
    const h = Math.floor(secs / 3600), m = Math.floor((secs % 3600) / 60), s = secs % 60;
    return h > 0 ? `${h}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`
                 : `${m}:${String(s).padStart(2, '0')}`;
  }
  function formatCount(n) {
    n = Number(n) || 0;
    return n >= 1000 ? n.toLocaleString('en-US') : String(n);
  }

  /* Small inline icon helpers powered by the Phosphor regular path set. */
  function ico(name, size = 16, cls = '') {
    return ph(name, size, cls);
  }
  function glyph(name, size = 16, tone = '') {
    return `<span class="glyph-box ${tone}">${ph(name, size)}</span>`;
  }
  function faviconMarkup(url, fallback, imgClass, fallbackClass) {
    const src = isWebUrl(url) ? faviconUrl(url) : '';
    const fb = `<span class="${fallbackClass}" style="${src ? 'display:none;' : ''}">${escapeHtml(fallback)}</span>`;
    if (!src) return fb;
    return `<img class="${imgClass}" alt="" src="${escapeHtml(src)}" onerror="this.style.display='none';this.nextElementSibling.style.display='inline-flex';">${fb}`;
  }
  function iconForUrl(url) {
    const host = hostOf(url);
    const letter = (host || url || '?').trim().charAt(0).toUpperCase() || '?';
    return faviconMarkup(url, letter, 'row-fav-img fav-img', 'row-fav-letter');
  }

  /* ── Overlay / modal coordination ─────────────────────────────────── */
  function setOverlay(open) {
    open = !!open;
    document.documentElement.classList.toggle('overlay-open', open);
    document.body.classList.toggle('overlay-open', open);
    if (overlayOpen === open) return;
    overlayOpen = open;
    send('set_overlay', { open });
  }

  function hideAllOverlays() {
    document.querySelectorAll('.modal-backdrop.open, .menu-backdrop.open, .grabber-backdrop.open, .dossier-backdrop.open, .engine-backdrop.open, .suggest-backdrop.open, .find-backdrop.open, .tab-ctx-backdrop.open, .tab-search-backdrop.open').forEach((el) => el.classList.remove('open'));
    const menuBtn = $('menuBtn');
    if (menuBtn) menuBtn.classList.remove('active');
    const dlBtn = $('downloadsBtn');
    if (dlBtn) dlBtn.classList.remove('open');
    ['omniEngineBtn', 'homeEngineBtn'].forEach((id) => {
      const btn = $(id);
      if (btn) btn.classList.remove('open');
    });
    if (typeof enginePickerSource !== 'undefined') enginePickerSource = null;
    if (typeof grabberOpen !== 'undefined') grabberOpen = false;
  }

  function closeOverlays() {
    hideAllOverlays();
    if (typeof dismissConfirm === 'function') dismissConfirm();
    setOverlay(false);
  }

  function toggleMenu(e) {
    if (e) e.stopPropagation();
    const el = $('menuBackdrop');
    const willOpen = !el.classList.contains('open');
    hideAllOverlays();
    if (typeof dismissConfirm === 'function') dismissConfirm();
    if (willOpen) {
      el.classList.add('open');
      $('menuBtn').classList.add('active');
    }
    setOverlay(willOpen);
  }

  function openModal(id) {
    const el = $(id);
    if (!el) return;
    hideAllOverlays();
    el.classList.add('open');
    setOverlay(true);
    if (id === 'downloadsModal') {
      syncDlSourceUi();
      updateDownloadsSummary();
      renderDownloads();
      send('list_downloads');
      send('list_torrents');
    } else if (id === 'importModal') {
      $('importStatus').classList.remove('show');
      send('detect_browsers');
    } else if (id === 'libraryModal') {
      renderLibrary();
    } else if (id === 'settingsModal') {
      renderSettingsAll();
    } else if (id === 'quickLinkModal') {
      $('qlTitle').value = '';
      $('qlUrl').value = '';
      setTimeout(() => $('qlUrl').focus(), 30);
    } else if (id === 'pageInfoModal') {
      fillPageInfo();
    }
  }

  function openLibrary(tab) {
    openInternalTab(tab === 'history' ? 'dab://history' : 'dab://bookmarks');
  }

  function setLibraryTab(tab) {
    currentLibraryTab = tab;
    $('libSearch').value = '';
    renderLibrary();
  }

  function nav(url) {
    closeOverlays();
    const omni = $('omnibox');
    if (omni) omni.blur();
    send('navigate', { url });
  }

  function submitUrl(e) {
    e.preventDefault();
    const val = $('omnibox').value.trim();
    if (!val) return false;
    nav(val);
    return false;
  }

  function submitHomeSearch(e) {
    e.preventDefault();
    const input = $('homeSearchInput');
    if (!input) return false;
    const val = input.value.trim();
    if (!val) return false;
    input.value = '';
    nav(val);
    return false;
  }

  /* ── Anchored & Default Toast ────────────────────────────────────── */
  function resolveToastAnchor(message, anchorEl) {
    if (anchorEl && anchorEl.getBoundingClientRect) return anchorEl;
    const m = String(message || '').toLowerCase();
    if (m.includes('media') || m.includes('youtube stream') || m.includes('download')) return $('downloadsBtn');
    if (m.includes('bookmark')) return $('bookmarkBtn');
    if (m.includes('ad block')) return $('menuBtn');
    return null;
  }

  window.__dabToast = function(message, anchorEl) {
    if (!message) return;
    const anchor = resolveToastAnchor(message, anchorEl);
    if (anchor) {
      document.querySelectorAll('.toast-anchored').forEach((n) => n.remove());
      const rect = anchor.getBoundingClientRect();
      if (rect.width > 0 && rect.height > 0) {
        const el = document.createElement('div');
        el.className = 'toast toast-anchored';
        el.innerHTML = `<span>${escapeHtml(message)}</span>`;
        el.style.position = 'fixed';
        el.style.zIndex = '99';
        // When chrome is collapsed to toolbar height (live webpage without overlay),
        // place the toast beside the button inside the visible 86px strip so it is never clipped.
        const isCollapsed = !(lastState && (lastState.active_is_home || (lastState.active_url || '').startsWith('dab://'))) && !overlayOpen;
        if (isCollapsed) {
          el.style.top = `${Math.max(4, Math.round(rect.top))}px`;
          el.style.right = `${Math.max(10, Math.round(window.innerWidth - rect.left + 8))}px`;
        } else {
          el.style.top = `${Math.round(rect.bottom + 8)}px`;
          const rightGap = Math.max(10, Math.round(window.innerWidth - rect.right));
          if (rect.left > window.innerWidth * 0.5) {
            el.style.right = `${rightGap}px`;
          } else {
            el.style.left = `${Math.max(10, Math.round(rect.left))}px`;
          }
        }
        document.body.appendChild(el);
        setTimeout(() => {
          el.classList.add('leaving');
          setTimeout(() => el.remove(), 200);
        }, 2200);
        return;
      }
    }
    const host = $('toastHost');
    if (!host) return;
    const compact = !((lastState && lastState.active_is_home) || overlayOpen);
    host.classList.toggle('toolbar-mode', compact);
    const el = document.createElement('div');
    el.className = 'toast';
    el.innerHTML = `<span class="toast-ico">${ico('check-circle', 15)}</span><span>${escapeHtml(message)}</span>`;
    host.appendChild(el);
    while (host.children.length > 3) host.removeChild(host.firstElementChild);
    setTimeout(() => {
      el.classList.add('leaving');
      setTimeout(() => el.remove(), 200);
    }, 2600);
  };

  /* ── Lightweight shield counter update (avoids full state re-render) ─ */
  window.__dabUpdateBlocked = function(count) {
    count = Number(count) || 0;
    if (lastState) lastState.blocked_count = count;
    const shieldBadge = $('shieldBadge');
    if (shieldBadge && lastState && lastState.adblock_enabled && count > 0) {
      shieldBadge.textContent = count > 99 ? '99+' : String(count);
      shieldBadge.classList.add('show');
    }
    const homeBlocked = $('homeBlockedCount');
    if (homeBlocked) homeBlocked.textContent = formatCount(count);
  };
"##;
