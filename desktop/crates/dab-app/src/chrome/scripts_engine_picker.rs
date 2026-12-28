pub const SCRIPTS_ENGINE_PICKER: &str = r##"
  /* ── Shared search engine selector (topbar + home search box) ────── */
  const SEARCH_ENGINES = [
    { id: 'google', mark: 'G', title: 'Google', host: 'google.com' },
    { id: 'duckduckgo', mark: 'D', title: 'DuckDuckGo', host: 'duckduckgo.com' },
    { id: 'bing', mark: 'B', title: 'Bing', host: 'bing.com' },
    { id: 'brave', mark: 'Br', title: 'Brave Search', host: 'search.brave.com' },
    { id: 'startpage', mark: 'S', title: 'Startpage', host: 'startpage.com' },
  ];

  let enginePickerSource = null;

  function engineCatalog(state) {
    const list = SEARCH_ENGINES.slice();
    const s = (state && state.settings) || {};
    if (s.custom_search_url) {
      let host = s.custom_search_url;
      try { host = new URL(s.custom_search_url).hostname.replace(/^www\./, ''); } catch (_) {}
      list.push({
        id: 'custom',
        mark: '+',
        title: s.custom_search_name || 'Custom engine',
        host: host || 'Custom',
      });
    }
    return list;
  }

  function engineIconMarkup(engine) {
    const src = engine.host && engine.id !== 'custom'
      ? `https://icons.duckduckgo.com/ip3/${encodeURIComponent(engine.host)}.ico`
      : '';
    const fb = `<span class="engine-mark" style="${src ? 'display:none;' : ''}">${escapeHtml(engine.mark || '?')}</span>`;
    if (!src) return `<span class="engine-icon">${fb}</span>`;
    return `<span class="engine-icon"><img alt="" src="${escapeHtml(src)}" onerror="this.style.display='none';this.nextElementSibling.style.display='inline-flex';">${fb}</span>`;
  }

  function syncEnginePickers(state) {
    const currentId = (state && state.search_engine) || 'duckduckgo';
    const list = engineCatalog(state);
    const active = list.find((e) => e.id === currentId) || list[1] || list[0];
    const iconHtml = engineIconMarkup(active);
    const tip = `Search engine: ${active.title}`;
    ['omniEngineBtn', 'homeEngineBtn'].forEach((id) => {
      const btn = $(id);
      if (!btn) return;
      if (btn.dataset.engineId !== active.id) {
        btn.innerHTML = iconHtml;
        btn.dataset.engineId = active.id;
      }
      btn.title = tip;
      btn.setAttribute('aria-label', tip);
    });
  }

  function renderEngineMenu(state) {
    const menu = $('engineMenu');
    if (!menu) return;
    const currentId = (state && state.search_engine) || 'duckduckgo';
    const list = engineCatalog(state);
    menu.innerHTML = `<div class="engine-menu-head">Search engine</div>` + list.map((e) => {
      const isActive = e.id === currentId;
      return `<button type="button" class="engine-option ${isActive ? 'active' : ''}" role="menuitemradio" aria-checked="${isActive}" onclick="selectSearchEngine('${escapeAttr(e.id)}')">
        ${engineIconMarkup(e)}
        <span class="engine-option-text">
          <span class="engine-option-name">${escapeHtml(e.title)}</span>
          <span class="engine-option-sub">${escapeHtml(e.host)}</span>
        </span>
        <span class="engine-option-check">${ph('check', 15)}</span>
      </button>`;
    }).join('');
  }

  function positionEngineMenu(anchorEl) {
    const menu = $('engineMenu');
    if (!menu || !anchorEl) return;
    const rect = anchorEl.getBoundingClientRect();
    const menuW = Math.max(220, Math.min(280, menu.offsetWidth || 236));
    const maxLeft = Math.max(8, window.innerWidth - menuW - 8);
    const left = Math.max(8, Math.min(rect.left, maxLeft));
    menu.style.left = `${Math.round(left)}px`;
    menu.style.top = `${Math.round(rect.bottom + 6)}px`;
  }

  function toggleEnginePicker(source, e) {
    if (e) { e.preventDefault(); e.stopPropagation(); }
    const backdrop = $('engineBackdrop');
    if (!backdrop) return;
    const anchor = $(source === 'home' ? 'homeEngineBtn' : 'omniEngineBtn');
    const willOpen = !(backdrop.classList.contains('open') && enginePickerSource === source);
    hideAllOverlays();
    if (typeof dismissConfirm === 'function') dismissConfirm();
    if (!willOpen) {
      enginePickerSource = null;
      setOverlay(false);
      return;
    }
    enginePickerSource = source;
    renderEngineMenu(lastState);
    backdrop.classList.add('open');
    if (anchor) anchor.classList.add('open');
    setOverlay(true);
    positionEngineMenu(anchor);
  }

  function closeEnginePicker() {
    const backdrop = $('engineBackdrop');
    if (backdrop) backdrop.classList.remove('open');
    ['omniEngineBtn', 'homeEngineBtn'].forEach((id) => {
      const btn = $(id);
      if (btn) btn.classList.remove('open');
    });
    enginePickerSource = null;
    setOverlay(false);
  }

  function selectSearchEngine(id) {
    const target = enginePickerSource;
    closeEnginePicker();
    if (id === 'custom') {
      send('update_setting', { key: 'search_engine', value: 'custom' });
    } else {
      send('set_search_engine', { engine: id });
    }
    if (target === 'home') {
      const input = $('homeSearchInput');
      if (input) input.focus();
    } else {
      const omni = $('omnibox');
      if (omni) omni.focus();
    }
  }
"##;
