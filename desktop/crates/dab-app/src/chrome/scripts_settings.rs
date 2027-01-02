pub const SCRIPTS_SETTINGS: &str = r##"
  /* ── Settings: two-pane categorized UI mirroring mobile ──────────── */
  let settingsPage = 'homepage';
  let settingsStack = [];
  let settingsSearch = '';
  let renderedSettingsPage = '';

  const TAB_CLOSE_LABELS = {
    never: 'Never', days3: 'After 3 days', days7: 'After 7 days',
    days15: 'After 15 days', days30: 'After 30 days'
  };
  const STARTUP_MODES = [
    { id: 'homepage', icon: 'house', label: 'Homepage', desc: 'Open Explore & Discover on launch' },
    { id: 'continue_last', icon: 'clock-counter-clockwise', label: 'Continue where you left off', desc: 'Restore your last open tabs' },
    { id: 'google', icon: 'magnifying-glass', label: 'Google', desc: 'https://www.google.com' },
    { id: 'youtube', icon: 'play-circle', label: 'YouTube', desc: 'https://www.youtube.com' },
    { id: 'custom', icon: 'globe-simple', label: 'Custom URL', desc: 'Open a custom web address on launch' }
  ];
  const DNS_PROVIDERS = [
    { id: 'system', icon: 'desktop', label: 'System Default (Off)', desc: 'Use Windows and network DNS' },
    { id: 'cloudflare', icon: 'cloud-check', label: 'Cloudflare (1.1.1.1)', desc: 'Fast, privacy-first DNS-over-HTTPS' },
    { id: 'google', icon: 'google-logo', label: 'Google (8.8.8.8)', desc: 'Google Public DNS-over-HTTPS' },
    { id: 'quad9', mark: '9', label: 'Quad9 (9.9.9.9)', desc: 'Security-focused DNS with threat blocking' },
    { id: 'ad_guard', icon: 'shield-check', label: 'AdGuard DNS', desc: 'Blocks ads and trackers at the DNS level' },
    { id: 'custom', icon: 'sliders-horizontal', label: 'Custom DoH', desc: 'Use a custom https:// DNS-over-HTTPS endpoint' }
  ];

  const PAGE_META = {
    homepage: { group: 'Browsing', title: 'Homepage', subtitle: 'Choose your startup page and homepage content' },
    startup: { group: 'Browsing · Homepage', title: 'On startup', subtitle: 'What opens when Dab Browser launches' },
    tabs: { group: 'Browsing', title: 'Tabs', subtitle: 'Automatically close inactive tabs to keep things tidy' },
    search: { group: 'Browsing', title: 'Default search engine', subtitle: 'Pick the engine that powers the omnibox' },
    downloads: { group: 'Controls', title: 'Downloads', subtitle: 'Confirmation prompts and transfer engine tuning' },
    shields: { group: 'Controls', title: 'Shields & site controls', subtitle: 'Filter lists, allowlist, and saved site permissions' },
    dns: { group: 'Controls', title: 'Secure DNS', subtitle: 'DNS-over-HTTPS provider for this browser' },
    import: { group: 'Data', title: 'Import from browser', subtitle: 'Import bookmarks and history from Chrome, Edge, Brave, Vivaldi, Opera, or Firefox' },
    backup: { group: 'Data', title: 'Backup & restore', subtitle: 'Export or import .dabbackup files' },
    'clear-data': { group: 'Data', title: 'Clear browsing data', subtitle: 'Erase history, cookies and cached files' },
    about: { group: 'About', title: 'Dab Browser', subtitle: 'Desktop edition · Rust + WebView2' },
    credits: { group: 'About', title: 'Made By Ajay', subtitle: 'Behind the build' },
    repo: { group: 'About', title: 'GitHub Repo', subtitle: 'Source code and releases' }
  };

  function startupModeInfo(id) {
    return STARTUP_MODES.find((m) => m.id === id) || STARTUP_MODES[0];
  }
  function startupSummary(s) {
    if (s.startup_mode === 'custom' && s.custom_homepage_url) return s.custom_homepage_url;
    return startupModeInfo(s.startup_mode).desc;
  }
  function downloadsSummary(s) {
    if (s.download_confirm_direct && s.download_confirm_torrent) return 'Confirm all downloads';
    if (s.download_confirm_torrent) return 'Confirm torrents & magnets only';
    if (s.download_confirm_direct) return 'Confirm direct downloads only';
    return 'Auto-start all downloads';
  }
  function dnsSummary(s) {
    const p = DNS_PROVIDERS.find((x) => x.id === s.secure_dns) || DNS_PROVIDERS[0];
    return p.label;
  }
  function engineSummary(state) {
    return state.search_engine_label || 'DuckDuckGo';
  }

  const SETTINGS_NAV = [
    {
      group: 'Browsing',
      items: [
        { id: 'homepage', icon: 'house', title: 'Homepage', keywords: 'startup continue google youtube custom url top sites shortcuts bookmarks bar', meta: (s) => startupModeInfo(s.startup_mode).label },
        { id: 'tabs', icon: 'tabs', title: 'Tabs', keywords: 'auto-close inactive expire cleanup', meta: (s) => `Auto-close inactive tabs (${TAB_CLOSE_LABELS[s.auto_close_tabs] || 'Never'})` },
        { id: 'search', icon: 'magnifying-glass', title: 'Default search engine', keywords: 'google duckduckgo bing brave startpage custom safe search suggestions', meta: (s, st) => engineSummary(st) }
      ]
    },
    {
      group: 'Controls',
      items: [
        { id: 'downloads', icon: 'download-simple', title: 'Downloads', keywords: 'confirm torrent magnet parts connections concurrent sort youtube', meta: (s) => downloadsSummary(s) },
        { id: 'shields', icon: 'shield-check', title: 'Shields & site controls', keywords: 'adblock filters easylist ublock allowlist permissions camera mic location tracking', meta: (s, st) => `${formatCount(st.adblock_rules)} rules` },
        { id: 'dns', icon: 'shield-check', title: 'Secure DNS', keywords: 'doh cloudflare google quad9 adguard custom resolver', meta: (s) => dnsSummary(s) }
      ]
    },
    {
      group: 'Data',
      items: [
        { id: 'import', icon: 'download', title: 'Import from browser', keywords: 'import chrome edge brave vivaldi opera firefox bookmarks history', meta: () => 'Bookmarks & history' },
        { id: 'backup', icon: 'floppy-disk', title: 'Backup & restore', keywords: 'export import dabbackup encrypt password restore bookmarks history settings', meta: () => 'Export or import .dabbackup files' },
        { id: 'clear-data', icon: 'broom', title: 'Clear browsing data', keywords: 'history cookies cache erase clear storage data', meta: (s, st) => `${formatCount(st.history_count)} history entries` }
      ]
    },
    {
      group: 'About',
      items: [
        { id: 'about', logo: true, title: 'Dab Browser', keywords: 'about version update build release desktop rust webview2', meta: (s, st) => `Version ${st.app_version || '0.1.0'}` },
        { id: 'credits', icon: 'user', title: 'Made By Ajay', keywords: 'author credits made by ajay flutter geckoview phosphor', meta: () => 'Rust + WebView2 desktop edition' },
        { id: 'repo', icon: 'github-logo', title: 'GitHub Repo', keywords: 'github repo source code releases issues', meta: () => 'github.com/Ajayk2049/Dab-Browser' }
      ]
    }
  ];

  function openSettingsFromMenu() {
    if (typeof openInternalTab === 'function') {
      openInternalTab('dab://settings');
      return;
    }
    openSettingsPage('homepage');
  }

  function openSettingsPage(page) {
    settingsPage = PAGE_META[page] ? page : 'homepage';
    settingsStack = [];
    settingsSearch = '';
    const search = $('settingsSearch');
    if (search) search.value = '';
    const clear = $('settingsSearchClear');
    if (clear) clear.hidden = true;
    openModal('settingsModal');
  }

  function navigateSettings(page) {
    if (!PAGE_META[page]) return;
    const pane = $('settingsPane');
    settingsPage = page;
    settingsStack = [];
    settingsSearch = '';
    const search = $('settingsSearch');
    if (search) search.value = '';
    const clear = $('settingsSearchClear');
    if (clear) clear.hidden = true;
    settingsDirtyReset(pane);
    renderSettingsAll();
  }

  function settingsDirtyReset(pane) {
    if (pane) pane.scrollTop = 0;
    renderedSettingsPage = '';
  }

  function pushSettingsSubpage(page) {
    if (!PAGE_META[page] || settingsPage === page) return;
    settingsStack.push(settingsPage);
    settingsPage = page;
    const pane = $('settingsPane');
    if (pane) pane.scrollTop = 0;
    renderSettingsAll();
  }

  function settingsBack() {
    if (!settingsStack.length) return;
    settingsPage = settingsStack.pop();
    const pane = $('settingsPane');
    if (pane) pane.scrollTop = 0;
    renderSettingsAll();
  }

  function onSettingsSearch(value) {
    settingsSearch = value || '';
    const clear = $('settingsSearchClear');
    if (clear) clear.hidden = !settingsSearch.trim();
    if (lastState) {
      renderSettingsNav(lastState);
      renderSettingsHead(lastState);
    }
  }

  function clearSettingsSearch() {
    const search = $('settingsSearch');
    if (search) { search.value = ''; search.focus(); }
    onSettingsSearch('');
  }

  function settingsItemMatches(item, s, state, query) {
    const hay = [item.title, item.keywords || '', item.meta ? item.meta(s, state) : ''].join(' ').toLowerCase();
    return query.split(/\s+/).filter(Boolean).every((word) => hay.includes(word));
  }

  function renderSettingsNav(state) {
    const nav = $('settingsNav');
    if (!nav) return;
    const s = state.settings || {};
    const q = settingsSearch.trim().toLowerCase();
    let html = '';
    let matches = 0;
    SETTINGS_NAV.forEach((section) => {
      const items = section.items.filter((it) => !q || settingsItemMatches(it, s, state, q));
      if (!items.length) return;
      matches += items.length;
      html += `<div class="settings-nav-group"><div class="settings-nav-label">${escapeHtml(section.group)}</div>`;
      items.forEach((it) => {
        const active = settingsPage === it.id || (it.id === 'homepage' && settingsPage === 'startup');
        const meta = it.meta ? it.meta(s, state) : '';
        const lead = it.logo
          ? `<img class="nav-logo" src="${LOGO}" alt="">`
          : ph(it.icon, 18);
        html += `<button class="settings-nav-item ${active ? 'active' : ''}" data-settings-page="${it.id}" title="${escapeAttr(it.title)}">
          <span class="settings-nav-ico">${lead}</span>
          <span class="settings-nav-text">
            <strong>${escapeHtml(it.title)}</strong>
            ${meta ? `<span>${escapeHtml(meta)}</span>` : ''}
          </span>
          <span class="settings-nav-caret">${ph('caret-right', 12)}</span>
        </button>`;
      });
      html += `</div>`;
    });
    if (!matches) {
      html = `<div class="settings-nav-empty">${ph('magnifying-glass', 20)}<span>No settings match “${escapeHtml(settingsSearch.trim())}”</span></div>`;
    }
    nav.innerHTML = html;
  }

  function renderSettingsHead(state) {
    const meta = PAGE_META[settingsPage] || PAGE_META.homepage;
    $('settingsEyebrow').textContent = meta.group;
    $('settingsTitle').textContent = meta.title;
    $('settingsSubtitle').textContent = meta.subtitle;
    $('settingsBack').hidden = settingsStack.length === 0;
    $('settingsVersion').textContent = `v${state.app_version || '0.1.0'} · Rust + WebView2`;
  }

  function renderSettingsAll() {
    const state = lastState;
    if (!state) return;
    renderSettingsNav(state);
    renderSettingsHead(state);
    renderSettingsPane(state);
  }

  /* Called from __dabUpdateState when state changes while settings is open. */
  function syncSettingsUi(state) {
    renderSettingsNav(state);
    renderSettingsHead(state);
    const pane = $('settingsPane');
    const ae = document.activeElement;
    const typing = pane && ae && pane.contains(ae) && ae.tagName === 'INPUT'
      && !['checkbox', 'radio'].includes(String(ae.type || '').toLowerCase());
    if (typing) return;
    renderSettingsPane(state);
  }

  function renderSettingsPane(state) {
    const pane = $('settingsPane');
    if (!pane) return;
    const s = state.settings || {};
    const page = PAGE_META[settingsPage] ? settingsPage : 'homepage';
    const pageChanged = renderedSettingsPage !== page;
    const previousScroll = pane.scrollTop;
    pane.innerHTML = renderSettingsPage(page, s, state);
    renderedSettingsPage = page;
    pane.scrollTop = pageChanged ? 0 : previousScroll;
  }

  /* ── Small building blocks ───────────────────────────────────────── */
  function settingsGroup(label, body, note) {
    return `<div class="settings-group">
      ${label ? `<div class="settings-group-label">${escapeHtml(label)}</div>` : ''}
      <div class="settings-card">${body}</div>
      ${note ? `<p class="settings-note">${note}</p>` : ''}
    </div>`;
  }

  function rowIcon(icon) {
    return `<span class="settings-row-ico">${ph(icon, 18)}</span>`;
  }

  function switchRow(opts) {
    return `<div class="settings-row ${opts.clickable ? 'clickable' : ''}" ${opts.clickable ? `data-toggle-setting-row="${escapeAttr(opts.setting)}"` : ''}>
      ${opts.icon ? rowIcon(opts.icon) : ''}
      <div class="settings-row-text">
        <strong>${escapeHtml(opts.title)}</strong>
        ${opts.subtitle ? `<span>${escapeHtml(opts.subtitle)}</span>` : ''}
      </div>
      <button type="button" class="switch" role="switch" aria-checked="${opts.value ? 'true' : 'false'}" data-toggle-setting="${escapeAttr(opts.setting)}" title="Toggle ${escapeAttr(opts.title)}"></button>
    </div>`;
  }

  function radioRow(opts) {
    const active = opts.current === opts.value;
    const lead = opts.logo
      ? `<span class="settings-row-ico logo"><img src="${LOGO}" alt=""></span>`
      : opts.mark
        ? `<span class="settings-row-ico engine-mark">${escapeHtml(opts.mark)}</span>`
        : opts.icon ? rowIcon(opts.icon) : '';
    return `<button type="button" class="settings-row selectable ${active ? 'selected' : ''} ${opts.disabled ? 'disabled' : ''}"
        data-set-select="${escapeAttr(opts.setting)}" data-value="${escapeAttr(opts.value)}" ${opts.disabled ? 'disabled' : ''}>
      ${lead}
      <span class="settings-row-text">
        <strong>${escapeHtml(opts.title)}${opts.badge ? ` <span class="mini-tag">${escapeHtml(opts.badge)}</span>` : ''}</strong>
        ${opts.subtitle ? `<span>${escapeHtml(opts.subtitle)}</span>` : ''}
      </span>
      <span class="radio ${active ? 'on' : ''}" aria-hidden="true"></span>
    </button>`;
  }

  function selectRow(opts) {
    const options = opts.options.map(([val, label]) =>
      `<option value="${escapeAttr(val)}" ${String(opts.value) === String(val) ? 'selected' : ''}>${escapeHtml(label)}</option>`).join('');
    return `<div class="settings-row">
      ${opts.icon ? rowIcon(opts.icon) : ''}
      <div class="settings-row-text">
        <strong>${escapeHtml(opts.title)}</strong>
        ${opts.subtitle ? `<span>${escapeHtml(opts.subtitle)}</span>` : ''}
      </div>
      <select class="select-input sm" data-set-select-value="${escapeAttr(opts.setting)}" title="${escapeAttr(opts.title)}">${options}</select>
    </div>`;
  }

  function textFieldRow(opts) {
    return `<div class="settings-field-row">
      <div class="settings-row-text">
        <strong>${escapeHtml(opts.title)}</strong>
        ${opts.subtitle ? `<span>${escapeHtml(opts.subtitle)}</span>` : ''}
      </div>
      <div class="settings-form-row">
        <input id="${escapeAttr(opts.id)}" class="text-input" type="${opts.type || 'text'}" placeholder="${escapeAttr(opts.placeholder || '')}" value="${escapeAttr(opts.value || '')}" autocomplete="${escapeAttr(opts.autocomplete || 'off')}" spellcheck="false" />
        <button type="button" class="pill-btn primary" data-action="${escapeAttr(opts.action)}">${escapeHtml(opts.actionLabel || 'Save')}</button>
      </div>
    </div>`;
  }
"##;
