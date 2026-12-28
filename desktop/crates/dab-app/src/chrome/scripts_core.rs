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
    document.querySelectorAll('.modal-backdrop.open, .menu-backdrop.open, .grabber-backdrop.open, .dossier-backdrop.open, .engine-backdrop.open, .suggest-backdrop.open, .find-backdrop.open, .tab-ctx-backdrop.open').forEach((el) => el.classList.remove('open'));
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

  /* ── Main state render ────────────────────────────────────────────── */
  window.__dabUpdateState = function(state) {
    lastState = state;
    const root = document.documentElement;
    const body = document.body;
    root.setAttribute('data-theme', state.theme || 'dark');
    body.classList.toggle('private', !!state.active_is_private);
    body.classList.toggle('maximized', !!state.maximized);
    body.classList.toggle('home-active', !!state.active_is_home);
    body.classList.toggle('incognito-home', !!state.active_is_home && !!state.active_is_private);

    const omnibox = $('omnibox');
    if (document.activeElement !== omnibox) omnibox.value = state.active_is_home ? '' : (state.active_url || '');
    omnibox.placeholder = state.active_is_home
      ? `Search ${state.search_engine_label} or enter website address…`
      : `Search ${state.search_engine_label} or enter address…`;

    const leading = $('siteInfoBtn');
    if (state.active_is_home) leading.innerHTML = ico('magnifying-glass', 15);
    else if ((state.active_url || '').startsWith('https://')) leading.innerHTML = ico('lock-simple', 15);
    else leading.innerHTML = ico('info', 16);
    leading.title = state.active_is_home ? 'Search' : 'Page info';

    const isLiveWeb = !state.active_is_home && !(state.active_url || '').startsWith('dab://') && /^https?:/i.test(state.active_url || '');
    const setDis = (id, d) => { const el = $(id); if (el) el.disabled = d; };
    const setHide = (id, h) => { const el = $(id); if (el) el.hidden = h; };
    setDis('navBackBtn', !isLiveWeb);
    setDis('navForwardBtn', !isLiveWeb);
    setDis('navReloadBtn', !isLiveWeb);
    setDis('navHomeBtn', !!state.active_is_home);
    setHide('menuPrintBtn', !isLiveWeb);
    setHide('menuPdfBtn', !isLiveWeb);
    setHide('menuFindBtn', !isLiveWeb);

    const canBookmark = isLiveWeb;
    const bookmarkBtn = $('bookmarkBtn');
    bookmarkBtn.classList.toggle('active', !!state.active_bookmarked);
    bookmarkBtn.disabled = !canBookmark;
    bookmarkBtn.title = state.active_bookmarked ? 'Remove bookmark (Ctrl+D)' : 'Bookmark this page (Ctrl+D)';
    const menuBookmark = $('menuBookmarkBtn');
    menuBookmark.classList.toggle('active', !!state.active_bookmarked);
    menuBookmark.disabled = !canBookmark;

    const shield = $('shieldBtn');
    if (shield) {
      shield.classList.toggle('active', !!state.adblock_enabled);
      shield.title = state.adblock_enabled
        ? `Ad blocker on · ${state.blocked_count} blocked · ${state.adblock_rules} rules`
        : 'Ad blocker paused — click to enable';
    }
    const shieldBadge = $('shieldBadge');
    if (shieldBadge) {
      if (state.adblock_enabled && state.blocked_count > 0) {
        shieldBadge.textContent = state.blocked_count > 99 ? '99+' : String(state.blocked_count);
        shieldBadge.classList.add('show');
      } else shieldBadge.classList.remove('show');
    }

    const dlBtn = $('downloadsBtn');
    if (dlBtn) {
      const ytDetected = !state.active_is_home && !(state.active_url || '').startsWith('dab://')
        && typeof isYouTubeVideoUrl === 'function' && isYouTubeVideoUrl(state.active_url);
      dlBtn.classList.toggle('active', !!ytDetected);
      dlBtn.title = ytDetected ? 'Download detected media' : 'No downloadable media detected';
    }
    if (typeof grabberOpen !== 'undefined' && grabberOpen && typeof grabberUrl !== 'undefined' && state.active_url !== grabberUrl) {
      if (typeof closeGrabber === 'function') closeGrabber();
    }
    if (typeof syncInternalPageView === 'function') syncInternalPageView(state);

    const dlBadge = $('dlBadge');
    const totalActive = (state.active_downloads || 0) + (state.active_torrents || 0);
    if (totalActive > 0) {
      dlBadge.textContent = totalActive > 99 ? '99+' : String(totalActive);
      dlBadge.classList.add('show');
    } else dlBadge.classList.remove('show');

    /* Home content visibility */
    const homeBm = $('homeBookmarkCount');
    if (homeBm) homeBm.textContent = formatCount(state.bookmark_count);
    const homeHist = $('homeHistoryCount');
    if (homeHist) homeHist.textContent = formatCount(state.history_count);
    const homeBlocked = $('homeBlockedCount');
    if (homeBlocked) homeBlocked.textContent = formatCount(state.blocked_count);
    const homeShield = $('homeShieldChip');
    if (homeShield) {
      homeShield.textContent = state.adblock_enabled ? 'Shield on' : 'Shield off';
      homeShield.classList.toggle('off', !state.adblock_enabled);
    }

    $('dlPath').textContent = state.download_dir || '';
    $('torrentPath').textContent = state.torrent_dir || '';
    updateDownloadsSummary();

    const version = state.app_version || '0.1.0';
    $('menuVersion').textContent = `Desktop · v${version}`;
    $('menuFootVersion').textContent = `v${version}`;
    const menuDl = $('menuDlChip');
    menuDl.textContent = `${totalActive} active`;
    menuDl.className = 'chip ' + (totalActive > 0 ? 'brand' : '');
    const menuShield = $('menuShieldChip');
    if (menuShield) {
      menuShield.textContent = state.adblock_enabled ? 'Shield on' : 'Shield off';
      menuShield.className = 'chip ' + (state.adblock_enabled ? 'success' : 'danger');
    }
    const menuAdQuick = $('menuAdblockQuick');
    if (menuAdQuick) {
      menuAdQuick.classList.toggle('enabled', !!state.adblock_enabled);
      menuAdQuick.title = state.adblock_enabled ? 'Ad blocker is on — click to disable' : 'Ad blocker is off — click to enable';
    }
    const menuAd = $('menuAdblockState');
    if (menuAd) {
      menuAd.textContent = state.adblock_enabled ? 'On' : 'Off';
      menuAd.className = 'chip ' + (state.adblock_enabled ? 'success' : 'danger');
    }
    const dark = state.theme === 'dark';
    $('menuThemeQuickLabel').textContent = dark ? 'Light' : 'Dark';
    $('menuThemeIcon').innerHTML = ico(dark ? 'sun' : 'moon', 18);
    document.querySelectorAll('.menu-quick-btn').forEach((b) => b.classList.toggle('active', false));

    renderTabs(state);
    renderHome(state);
    if (typeof syncEnginePickers === 'function') syncEnginePickers(state);
    if (typeof syncZoomBadge === 'function') syncZoomBadge(state);
    if (typeof renderBookmarksBar === 'function') renderBookmarksBar(state);

    if ($('libraryModal').classList.contains('open')) renderLibrary();
    if ($('pageInfoModal').classList.contains('open')) fillPageInfo();
    if ($('downloadsModal').classList.contains('open')) { updateDownloadsSummary(); renderDownloads(); }
    if ($('settingsModal').classList.contains('open')) syncSettingsUi(state);
  };

  function renderTabs(state) {
    const sig = JSON.stringify(state.tabs.map((t) => [t.id, t.title, t.url, t.is_private, t.is_home, t.is_loading, t.is_playing_audio, t.is_muted, t.is_pinned])) + '|' + state.active_tab_id;
    if (sig === lastTabsSig) return;
    lastTabsSig = sig;
    $('tabList').innerHTML = state.tabs.map((t) => {
      const active = t.id === state.active_tab_id;
      const host = hostOf(t.url);
      const label = t.title || (t.is_home ? (t.is_private ? 'Private Tab' : 'New Tab') : (host || t.url || 'Tab'));
      let fav;
      if (t.is_loading && !t.is_home) {
        fav = `<span class="tab-favicon-wrap"><span class="tab-spinner" aria-hidden="true"></span></span>`;
      } else if (t.is_private) {
        fav = `<span class="tab-favicon-wrap">${ph('detective', 14)}</span>`;
      } else if (t.is_home) {
        fav = `<span class="tab-favicon-wrap">${ph('file', 14)}</span>`;
      } else if (isWebUrl(t.url)) {
        const src = faviconUrl(t.url);
        const blank = `<span class="tab-blank-ico" style="display:${src ? 'none' : 'inline-flex'};">${ph('file', 14)}</span>`;
        fav = src
          ? `<span class="tab-favicon-wrap"><img class="tab-favicon fav-img" alt="" src="${escapeHtml(src)}" onerror="this.style.display='none';this.nextElementSibling.style.display='inline-flex';">${blank}</span>`
          : `<span class="tab-favicon-wrap">${ph('file', 14)}</span>`;
      } else {
        fav = `<span class="tab-favicon-wrap">${ph('file', 14)}</span>`;
      }
      const audioBtn = (t.is_playing_audio || t.is_muted)
        ? `<button class="tab-audio-btn ${t.is_muted ? 'muted' : ''}" title="${t.is_muted ? 'Unmute tab' : 'Mute tab'}" data-mute-tab="${escapeAttr(t.id)}">${ph(t.is_muted ? 'speaker-simple-slash' : 'speaker-high', 12)}</button>`
        : '';
      return `<div class="tab ${active ? 'active' : ''} ${t.is_private ? 'private-tab' : ''} ${t.is_pinned ? 'pinned' : ''}" draggable="true" data-tab-id="${escapeAttr(t.id)}" title="${escapeAttr(label)}">
        ${fav}
        <span class="tab-title">${escapeHtml(label)}</span>
        ${audioBtn}
        <button class="tab-close" title="Close tab" data-close-tab="${escapeAttr(t.id)}">${ph('x', 11)}</button>
      </div>`;
    }).join('');
  }

  /* ── Home: quick links, bookmarks, recent history ────────────────── */
  function renderHome(state) {
    const s = state.settings || {};
    const showShortcuts = s.show_top_sites !== false;
    const showBookmarks = s.show_bookmarks_bar !== false;
    $('homeShortcutsSection').hidden = !showShortcuts;
    $('homeBookmarksSection').hidden = !showBookmarks;
    $('homeHiddenNote').hidden = !(!showShortcuts && !showBookmarks);
    renderQuickLinks(state);
    renderHomeBookmarks(state);
    renderHomeRecent(state);
  }

  function renderQuickLinks(state) {
    const links = state.quick_links || [];
    const sig = JSON.stringify(links);
    if (sig === lastQuickSig) return;
    lastQuickSig = sig;
    $('quickLinks').innerHTML = links.map((l, i) => {
      const letter = (l.title || hostOf(l.url) || '?').trim().charAt(0).toUpperCase() || '?';
      return `<div class="ql-item">
        <button class="ql-tile" title="${escapeAttr(l.title)} — ${escapeAttr(l.url)}" data-ql-open="${i}">
          ${faviconMarkup(l.url, letter, 'ql-img fav-img', 'ql-letter')}
        </button>
        <button class="ql-remove" title="Remove shortcut" data-ql-remove="${escapeAttr(l.id)}">${ph('x', 10)}</button>
        <span class="ql-label">${escapeHtml(l.title)}</span>
      </div>`;
    }).join('') + `<div class="ql-item">
      <button class="ql-tile add" title="Add shortcut" onclick="openModal('quickLinkModal')">${ph('plus', 17)}</button>
      <span class="ql-label">Add</span>
    </div>`;
  }

  function renderHomeBookmarks(state) {
    const bms = state.bookmarks || [];
    const sig = JSON.stringify(bms.slice(0, 5));
    if (sig === lastBookmarksSig) return;
    lastBookmarksSig = sig;
    const list = $('homeBookmarks');
    if (!bms.length) {
      list.innerHTML = `<div class="home-empty">
        <span class="glyph-box brand">${ph('star', 16)}</span>
        <span>No bookmarks yet. Press <kbd>Ctrl</kbd> + <kbd>D</kbd> on any page, or import them from another browser.</span>
      </div>`;
    } else {
      list.innerHTML = bms.slice(0, 5).map((b) => {
        const host = hostOf(b.url) || b.url;
        return `<button class="home-row" data-open-url="${escapeAttr(b.url)}" title="${escapeAttr(b.title || host)}">
          <span class="row-fav">${iconForUrl(b.url)}</span>
          <span class="row-text">
            <span class="row-title">${escapeHtml(b.title || host)}</span>
            <span class="row-sub">${escapeHtml(host)}</span>
          </span>
          <span class="row-arrow">${ph('caret-right', 13)}</span>
        </button>`;
      }).join('');
    }
    $('seeAllBookmarks').textContent = `See all (${state.bookmark_count})`;
  }

  function renderHomeRecent(state) {
    const list = $('homeRecent');
    if (!list) return;
    const hist = state.history || [];
    const sig = JSON.stringify(hist.slice(0, 5).map((h) => [h.url, h.title, h.last_visited_at]));
    if (sig === lastRecentSig) return;
    lastRecentSig = sig;
    if (!hist.length) {
      list.innerHTML = `<div class="home-empty">
        <span class="glyph-box">${ph('clock-counter-clockwise', 16)}</span>
        <span>Pages you visit will show up here. Private tabs never write to history.</span>
      </div>`;
    } else {
      list.innerHTML = hist.slice(0, 5).map((h) => {
        const host = hostOf(h.url) || h.url;
        const when = h.last_visited_at
          ? new Date(h.last_visited_at * 1000).toLocaleDateString([], { month: 'short', day: 'numeric' })
          : '';
        return `<button class="home-row" data-open-url="${escapeAttr(h.url)}" title="${escapeAttr(h.title || host)}">
          <span class="row-fav">${iconForUrl(h.url)}</span>
          <span class="row-text">
            <span class="row-title">${escapeHtml(h.title || host)}</span>
            <span class="row-sub">${escapeHtml(host)}${when ? ' · ' + escapeHtml(when) : ''}</span>
          </span>
          <span class="row-arrow">${ph('caret-right', 13)}</span>
        </button>`;
      }).join('');
    }
    $('seeAllHistory').textContent = `See all (${state.history_count})`;
  }

  /* ── Library (Bookmarks & History) ───────────────────────────────── */
  function renderLibrary() {
    const state = lastState;
    if (!state) return;
    $('librarySummary').textContent = `${state.bookmark_count} bookmarks · ${state.history_count} history entries`;
    $('libTabBookmarks').textContent = `Bookmarks (${state.bookmark_count})`;
    $('libTabHistory').textContent = `History (${state.history_count})`;
    $('libTabBookmarks').classList.toggle('active', currentLibraryTab === 'bookmarks');
    $('libTabHistory').classList.toggle('active', currentLibraryTab === 'history');
    $('clearHistoryBtn').style.display = currentLibraryTab === 'history' ? '' : 'none';

    const query = ($('libSearch').value || '').trim().toLowerCase();
    const source = currentLibraryTab === 'bookmarks' ? (state.bookmarks || []) : (state.history || []);
    const items = source.filter((it) =>
      !query || (it.title || '').toLowerCase().includes(query) || (it.url || '').toLowerCase().includes(query));
    const list = $('libList');
    if (!items.length) {
      const title = query ? 'No matches'
        : currentLibraryTab === 'bookmarks' ? 'No bookmarks yet' : 'No history yet';
      const note = currentLibraryTab === 'bookmarks'
        ? 'Star pages with Ctrl+D or import them from another browser.'
        : 'Pages you visit will appear here unless you are in a private tab.';
      list.innerHTML = `<div class="empty-state">
        <span class="glyph-box brand lg">${ph(currentLibraryTab === 'bookmarks' ? 'star' : 'clock-counter-clockwise', 20)}</span>
        <strong>${title}</strong><span>${note}</span>
      </div>`;
      return;
    }
    list.innerHTML = items.map((it) => {
      const isBm = currentLibraryTab === 'bookmarks';
      const host = hostOf(it.url) || it.url;
      const date = isBm ? '' : (it.last_visited_at
        ? new Date(it.last_visited_at * 1000).toLocaleString([], { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' })
        : '');
      const sub = isBm ? host : `${host}${date ? ' · ' + date : ''}`;
      return `<div class="row-card">
        <span class="row-fav">${iconForUrl(it.url)}</span>
        <button class="row-main" data-lib-open="${escapeAttr(it.url)}">
          <span class="row-title">${escapeHtml(it.title || host)}</span>
          <span class="row-sub">${escapeHtml(sub)}</span>
        </button>
        <button class="icon-btn xs subtle" title="Remove" data-lib-remove="${escapeAttr(it.url)}" data-lib-type="${isBm ? 'bookmark' : 'history'}">${ph('trash', 14)}</button>
      </div>`;
    }).join('');
  }

  /* ── Page info ────────────────────────────────────────────────────── */
  function openPageInfo() {
    if (!lastState || lastState.active_is_home) {
      $('omnibox').focus();
      return;
    }
    openModal('pageInfoModal');
  }

  function fillPageInfo() {
    const s = lastState;
    if (!s) return;
    const url = s.active_url || '';
    const host = hostOf(url) || 'Dab Browser';
    $('pageInfoHost').textContent = s.active_is_private ? `${host} · Private tab` : host;
    $('pageInfoTitle').textContent = s.active_title || host;
    $('pageInfoUrl').textContent = url || 'dab://home';
    const letter = (host || 'D').trim().charAt(0).toUpperCase() || 'D';
    $('pageInfoFavicon').innerHTML = faviconMarkup(url, letter, 'fav-img', 'row-fav-letter');
    const secure = url.startsWith('https://');
    const plain = url.startsWith('http://');
    $('pageInfoSecurity').textContent = secure ? 'Connection is secure' : (plain ? 'Connection is not secure' : 'Dab Browser page');
    $('pageInfoSecurityNote').textContent = secure
      ? 'Traffic to this site uses HTTPS. Certificates are handled by the WebView2 engine.'
      : (plain ? 'This page uses plain HTTP. Avoid entering sensitive information.' : 'Rendered locally by the Dab Browser desktop shell.');
    const secIcon = $('pageInfoSecurityIcon');
    secIcon.innerHTML = ph(secure ? 'lock-simple' : 'info', 16);
    secIcon.className = 'glyph-box ' + (secure ? 'success' : plain ? 'warning' : 'brand');
    $('pageInfoShieldTitle').textContent = !s.adblock_enabled
      ? 'Ad blocker paused globally'
      : s.active_site_adblock_allowed ? 'Ad blocker paused on this site' : 'Ad blocker active';
    $('pageInfoShieldNote').textContent = `${formatCount(s.blocked_count)} blocked requests · ${formatCount(s.adblock_rules)} loaded filter rules`;
    $('pageInfoShieldIcon').className = 'glyph-box ' + (s.adblock_enabled && !s.active_site_adblock_allowed ? 'success' : 'warning');
    $('pageInfoShieldIcon').innerHTML = ph('shield-check', 16);
    const shieldBtn = $('pageInfoShieldBtn');
    if (shieldBtn) {
      shieldBtn.style.display = s.adblock_enabled && /^https?:\/\//i.test(url) ? '' : 'none';
      shieldBtn.textContent = s.active_site_adblock_allowed ? 'Enable on site' : 'Pause on site';
    }
  }

  function toggleSiteAdblock() {
    const url = (lastState && lastState.active_url) || '';
    const host = hostOf(url);
    if (!host) return;
    closeOverlays();
    send('toggle_site_adblock', { host });
  }

  window.__dabShowPermission = function(req) {
    if (!req || !req.id) return;
    const label = `${req.host} wants to access your ${req.kind}.`;
    const allow = window.confirm(`${label}\n\nClick OK to Allow (and remember for this site), or Cancel to Block.`);
    send('resolve_permission', {
      id: req.id,
      host: req.host || '',
      kind: req.kind || 'permission',
      allow: !!allow,
      remember: true,
    });
    setOverlay(false);
  };

  function copyCurrentUrl() {
    const url = (lastState && lastState.active_url) || '';
    if (!url) return;
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(url).then(() => window.__dabToast('Link copied')).catch(() => fallbackCopy(url));
    } else fallbackCopy(url);
  }

  function fallbackCopy(text) {
    const ta = document.createElement('textarea');
    ta.value = text;
    document.body.appendChild(ta);
    ta.select();
    try { document.execCommand('copy'); window.__dabToast('Link copied'); } catch (_) {}
    ta.remove();
  }
"##;
