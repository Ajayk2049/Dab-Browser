pub const SCRIPTS_BROWSING: &str = r##"
  /* ── Find in Page (Ctrl+F) ───────────────────────────────────────── */
  function openFindBar() {
    if (!lastState || lastState.active_is_home || (lastState.active_url || '').startsWith('dab://')) return;
    hideAllOverlays();
    const bd = $('findBackdrop');
    if (!bd) return;
    bd.classList.add('open');
    setOverlay(true);
    const inp = $('findInput');
    if (inp) {
      inp.focus();
      inp.select();
      if (inp.value) runFind(true);
    }
  }

  function closeFindBar() {
    const bd = $('findBackdrop');
    if (bd) bd.classList.remove('open');
    const c = $('findCount');
    if (c) c.textContent = '';
    send('clear_find_in_page');
    setOverlay(false);
  }

  window.__dabFindCount = function(active, total) {
    const c = $('findCount');
    if (!c) return;
    const inp = $('findInput');
    if (!inp || !inp.value) { c.textContent = ''; return; }
    c.textContent = total > 0 ? `${active || 1} / ${total}` : '0 / 0';
  };

  function runFind(forward = true) {
    const inp = $('findInput');
    const q = inp ? inp.value : '';
    send('find_in_page', { query: q, forward: !!forward });
  }

  function handleFindKey(e) {
    if (e.key === 'Enter') {
      e.preventDefault();
      runFind(!e.shiftKey);
    } else if (e.key === 'Escape') {
      e.preventDefault();
      closeFindBar();
    }
  }

  /* ── Zoom controls (Ctrl+= / Ctrl+- / Ctrl+0) ────────────────────── */
  function adjustZoom(delta) {
    send('set_zoom', { delta, reset: false });
  }

  function resetZoom() {
    send('set_zoom', { delta: 0, reset: true });
  }

  function syncZoomBadge(state) {
    const btn = $('zoomBtn');
    if (!btn) return;
    const pct = Number(state && state.zoom_percent) || 100;
    btn.textContent = `${pct}%`;
    btn.classList.toggle('show', pct !== 100);
    btn.title = `Zoom: ${pct}% — click to reset (Ctrl+0)`;
  }

  /* ── Reopen closed tab (Ctrl+Shift+T) ────────────────────────────── */
  function reopenClosedTab() {
    closeOverlays();
    send('reopen_closed_tab');
  }

  /* ── Omnibox Autocomplete ────────────────────────────────────────── */
  let omniSuggestions = [];
  let omniActiveIdx = -1;

  function buildOmniSuggestions(raw) {
    const q = (raw || '').trim().toLowerCase();
    const state = lastState || {};
    const out = [];
    const seen = new Set();
    const add = (kind, title, url, icon) => {
      const key = `${kind}:${url}`;
      if (!url || seen.has(key)) return;
      seen.add(key);
      out.push({ kind, title, url, icon });
    };

    if (!q) {
      (state.history || []).slice(0, 4).forEach((h) => add('History', h.title || hostOf(h.url), h.url, 'clock-counter-clockwise'));
      (state.bookmarks || []).slice(0, 3).forEach((b) => add('Bookmark', b.title || hostOf(b.url), b.url, 'star'));
      return out.slice(0, 7);
    }

    const label = state.search_engine_label || 'Web';
    const looksLikeUrl = /^[a-z0-9-]+(\.[a-z0-9-]+)+([/?#].*)?$/i.test(raw.trim()) || /^https?:\/\//i.test(raw.trim());
    if (looksLikeUrl) {
      add('Open', raw.trim(), raw.trim(), 'globe');
    } else {
      add('Search', `Search ${label} for "${raw.trim()}"`, raw.trim(), 'magnifying-glass');
    }

    (state.tabs || []).forEach((t) => {
      if (t.is_home || t.id === state.active_tab_id) return;
      if ((t.title || '').toLowerCase().includes(q) || (t.url || '').toLowerCase().includes(q)) {
        add('Tab', t.title || hostOf(t.url), t.url, 'app-window');
      }
    });
    (state.bookmarks || []).forEach((b) => {
      if ((b.title || '').toLowerCase().includes(q) || (b.url || '').toLowerCase().includes(q)) {
        add('Bookmark', b.title || hostOf(b.url), b.url, 'star');
      }
    });
    (state.history || []).forEach((h) => {
      if ((h.title || '').toLowerCase().includes(q) || (h.url || '').toLowerCase().includes(q)) {
        add('History', h.title || hostOf(h.url), h.url, 'clock-counter-clockwise');
      }
    });
    return out.slice(0, 8);
  }

  function renderOmniSuggest() {
    const bd = $('suggestBackdrop');
    const box = $('omniSuggest');
    const wrap = document.querySelector('.omnibox-wrap');
    if (!bd || !box || !wrap) return;
    if (!omniSuggestions.length) {
      closeOmniSuggest();
      return;
    }
    const r = wrap.getBoundingClientRect();
    box.style.left = `${Math.round(r.left)}px`;
    box.style.top = `${Math.round(r.bottom + 5)}px`;
    box.style.width = `${Math.round(Math.max(260, r.width))}px`;
    box.innerHTML = omniSuggestions.map((it, i) => `
      <button type="button" class="suggest-row ${i === omniActiveIdx ? 'active' : ''}" onmousedown="pickOmniSuggest(${i}, event)">
        <span class="suggest-ico">${ph(it.icon, 15)}</span>
        <span class="suggest-text">
          <span class="suggest-title">${escapeHtml(it.title)}</span>
          ${it.kind === 'Search' || it.kind === 'Open' ? '' : `<span class="suggest-url">${escapeHtml(it.url)}</span>`}
        </span>
        <span class="suggest-kind">${escapeHtml(it.kind)}</span>
      </button>
    `).join('');
    bd.classList.add('open');
    setOverlay(true);
  }

  function openOmniSuggest() {
    if (!lastState || (lastState.settings && lastState.settings.search_suggestions === false)) return;
    const omni = $('omnibox');
    if (!omni) return;
    omniSuggestions = buildOmniSuggestions(omni.value);
    omniActiveIdx = -1;
    renderOmniSuggest();
  }

  function closeOmniSuggest() {
    const bd = $('suggestBackdrop');
    if (bd) bd.classList.remove('open');
    omniSuggestions = [];
    omniActiveIdx = -1;
    if (!document.querySelector('.modal-backdrop.open, .menu-backdrop.open, .grabber-backdrop.open, .dossier-backdrop.open, .engine-backdrop.open, .find-backdrop.open, .tab-ctx-backdrop.open')) {
      setOverlay(false);
    }
  }

  function pickOmniSuggest(idx, e) {
    if (e) { e.preventDefault(); e.stopPropagation(); }
    const item = omniSuggestions[idx];
    if (!item) return;
    closeOmniSuggest();
    if (item.kind === 'Tab' && lastState) {
      const tab = (lastState.tabs || []).find((t) => t.url === item.url && !t.is_home);
      if (tab) { send('switch_tab', { id: tab.id }); return; }
    }
    nav(item.url);
  }

  function handleOmniKey(e) {
    if (!$('suggestBackdrop')?.classList.contains('open')) return;
    if (e.key === 'ArrowDown') {
      e.preventDefault();
      omniActiveIdx = (omniActiveIdx + 1) % omniSuggestions.length;
      renderOmniSuggest();
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      omniActiveIdx = omniActiveIdx <= 0 ? omniSuggestions.length - 1 : omniActiveIdx - 1;
      renderOmniSuggest();
    } else if (e.key === 'Enter' && omniActiveIdx >= 0 && omniSuggestions[omniActiveIdx]) {
      e.preventDefault();
      pickOmniSuggest(omniActiveIdx);
    } else if (e.key === 'Escape') {
      e.preventDefault();
      closeOmniSuggest();
    }
  }
"##;
