pub const SCRIPTS_SETTINGS: &str = r##"
  /* ── Settings: two-pane categorized UI mirroring mobile ──────────── */
  let settingsPage = 'homepage';
  let settingsStack = [];
  let settingsSearch = '';
  let pendingTextZoom = 100;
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
  const APP_LINKS_MODES = [
    { id: 'prompt', icon: 'question', label: 'Ask before opening', desc: 'Confirm before leaving Dab Browser for an external app' },
    { id: 'always', icon: 'arrow-square-out', label: 'Open in app directly', desc: 'Launch matching external apps automatically' },
    { id: 'browser', icon: 'globe-simple', label: 'Always keep in browser', desc: 'Block external app handoffs and stay in Dab Browser' }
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
    'app-links': { group: 'Controls', title: 'App links', subtitle: 'Decide how links to external apps are handled' },
    media: { group: 'Controls', title: 'Media & playback', subtitle: 'Background playback and media controls' },
    dns: { group: 'Controls', title: 'Secure DNS', subtitle: 'DNS-over-HTTPS provider for this browser' },
    theme: { group: 'Appearance', title: 'Theme', subtitle: 'Follow Windows or pick a fixed light or dark theme' },
    'text-size': { group: 'Appearance', title: 'Text size', subtitle: 'Scale web page text for easier reading' },
    toolbar: { group: 'Appearance', title: 'Toolbar position', subtitle: 'Where the browser toolbar sits in the window' },
    passwords: { group: 'Extensions & Data', title: 'Passwords & Autofill', subtitle: 'Form autofill and password saving in WebView2' },
    extensions: { group: 'Extensions & Data', title: 'Extensions', subtitle: 'Manage add-ons and web extensions' },
    backup: { group: 'Extensions & Data', title: 'Backup & restore', subtitle: 'Export or import .dabbackup files' },
    'clear-data': { group: 'Extensions & Data', title: 'Clear browsing data', subtitle: 'Erase history, cookies and cached files' },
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
  function appLinksSummary(s) {
    const m = APP_LINKS_MODES.find((x) => x.id === s.app_links_mode) || APP_LINKS_MODES[0];
    return m.label;
  }
  function dnsSummary(s) {
    const p = DNS_PROVIDERS.find((x) => x.id === s.secure_dns) || DNS_PROVIDERS[0];
    return p.label;
  }
  function themeSummary(s) {
    return { system: 'Follow system', dark: 'Dark mode', light: 'Light mode' }[s.theme_mode] || 'Follow system';
  }
  function engineSummary(state) {
    return state.search_engine_label || 'DuckDuckGo';
  }
  function passwordsSummary(s) {
    if (s.autofill_enabled && s.save_passwords) return 'Autofill & password saving on';
    if (s.autofill_enabled) return 'Form autofill on';
    if (s.save_passwords) return 'Password saving on';
    return 'Autofill and password saving off';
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
        { id: 'app-links', icon: 'arrow-square-out', title: 'App links', keywords: 'external apps ask open direct browser intent', meta: (s) => appLinksSummary(s) },
        { id: 'media', icon: 'play-circle', title: 'Media & playback', keywords: 'background play controls audio video headphones', meta: (s) => (s.background_play ? 'Background play on' : 'Background play off') },
        { id: 'dns', icon: 'shield-check', title: 'Secure DNS', keywords: 'doh cloudflare google quad9 adguard custom resolver', meta: (s) => dnsSummary(s) }
      ]
    },
    {
      group: 'Appearance',
      items: [
        { id: 'theme', icon: 'circle-half', title: 'Theme', keywords: 'dark light system mode color', meta: (s) => themeSummary(s) },
        { id: 'text-size', icon: 'text-aa', title: 'Text size', keywords: 'font zoom scale text reading size', meta: (s) => `${s.text_zoom_percent || 100}%` },
        { id: 'toolbar', icon: 'align-top', title: 'Toolbar position', keywords: 'toolbar top bottom address bar placement', meta: (s) => (s.toolbar_position === 'bottom' ? 'Bottom' : 'Top') }
      ]
    },
    {
      group: 'Extensions & Data',
      items: [
        { id: 'passwords', icon: 'key', title: 'Passwords & Autofill', keywords: 'passwords autofill forms save webview2 profile', meta: (s) => passwordsSummary(s) },
        { id: 'extensions', icon: 'puzzle-piece', title: 'Extensions', keywords: 'add-ons addons extensions marketplace', meta: () => 'No extensions installed' },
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
    if (page === 'text-size') pendingTextZoom = Number(s.text_zoom_percent) || 100;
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

  /* ── Page renderers ──────────────────────────────────────────────── */
  function renderSettingsPage(page, s, state) {
    switch (page) {
      case 'startup': return renderStartupPage(s);
      case 'tabs': return renderTabsPage(s);
      case 'search': return renderSearchPage(s, state);
      case 'downloads': return renderDownloadsPage(s);
      case 'app-links': return renderAppLinksPage(s);
      case 'media': return renderMediaPage(s);
      case 'dns': return renderDnsPage(s);
      case 'theme': return renderThemePage(s);
      case 'text-size': return renderTextSizePage(s);
      case 'toolbar': return renderToolbarPage(s);
      case 'passwords': return renderPasswordsPage(s);
      case 'extensions': return renderExtensionsPage(s, state);
      case 'backup': return renderBackupPage(s, state);
      case 'clear-data': return renderClearDataPage(s, state);
      case 'about': return renderAboutPage(s, state);
      case 'credits': return renderCreditsPage();
      case 'repo': return renderRepoPage();
      default: return renderHomepagePage(s);
    }
  }

  function renderHomepagePage(s) {
    const startup = startupModeInfo(s.startup_mode);
    const startupRow = `<button type="button" class="settings-row selectable" data-open-settings="startup">
      ${rowIcon('house')}
      <span class="settings-row-text">
        <strong>On startup</strong>
        <span>${escapeHtml(startupSummary(s))}</span>
      </span>
      <span class="settings-row-value">${escapeHtml(startup.label)}</span>
      <span class="settings-row-caret">${ph('caret-right', 14)}</span>
    </button>`;
    const content = [
      switchRow({
        icon: 'squares-four', title: 'Top sites & shortcuts',
        subtitle: 'Show frequently visited sites and pinned shortcuts on the homepage',
        setting: 'show_top_sites', value: s.show_top_sites !== false, clickable: true
      }),
      switchRow({
        icon: 'list-dashes', title: 'Show bookmarks bar',
        subtitle: 'Show your saved bookmarks panel on the homepage',
        setting: 'show_bookmarks_bar', value: s.show_bookmarks_bar !== false, clickable: true
      })
    ].join('');
    return `<div class="settings-page">
      ${settingsGroup('On startup', startupRow)}
      ${settingsGroup('Homepage content', content)}
    </div>`;
  }

  function renderStartupPage(s) {
    const rows = STARTUP_MODES.map((mode) => radioRow({
      icon: mode.icon, title: mode.label,
      subtitle: mode.id === 'custom' && s.custom_homepage_url ? s.custom_homepage_url : mode.desc,
      setting: 'startup_mode', value: mode.id, current: s.startup_mode
    })).join('');
    const customForm = s.startup_mode === 'custom'
      ? settingsGroup('Custom startup page', textFieldRow({
          title: 'Web address',
          subtitle: 'Normalized to https:// when no scheme is given',
          id: 'setCustomHomeUrl', placeholder: 'https://example.com',
          value: s.custom_homepage_url || '', action: 'save-custom-home', actionLabel: 'Save URL'
        }))
      : '';
    return `<div class="settings-page">
      ${settingsGroup('When opening Dab Browser', rows)}
      ${customForm}
    </div>`;
  }

  function renderTabsPage(s) {
    const rows = Object.keys(TAB_CLOSE_LABELS).map((id) => radioRow({
      icon: id === 'never' ? 'tabs' : 'clock-counter-clockwise',
      title: TAB_CLOSE_LABELS[id],
      subtitle: id === 'never' ? 'Keep open tabs until you close them' : `Automatically close tabs inactive for ${id.replace('days', '')} days`,
      setting: 'auto_close_tabs', value: id, current: s.auto_close_tabs || 'never'
    })).join('');
    return `<div class="settings-page">
      ${settingsGroup('Auto-close inactive tabs', rows, 'Inactive tabs are checked every 30 seconds. Pinned sessions follow this limit when restoring on launch.')}
    </div>`;
  }

  function renderSearchPage(s, state) {
    const currentEngine = state.search_engine || 'duckduckgo';
    const engines = [
      { id: 'google', mark: 'G', title: 'Google', subtitle: 'google.com' },
      { id: 'duckduckgo', mark: 'D', title: 'DuckDuckGo', subtitle: 'duckduckgo.com' },
      { id: 'bing', mark: 'B', title: 'Bing', subtitle: 'bing.com' },
      { id: 'brave', mark: 'Br', title: 'Brave Search', subtitle: 'search.brave.com' },
      { id: 'startpage', mark: 'S', title: 'Startpage', subtitle: 'startpage.com' },
      {
        id: 'custom', mark: '+', title: s.custom_search_name || 'Custom engine',
        subtitle: s.custom_search_url || 'Add a custom engine URL below'
      }
    ];
    const engineRows = engines.map((e) => radioRow({
      mark: e.mark, title: e.title, subtitle: e.subtitle,
      setting: 'search_engine', value: e.id, current: currentEngine
    })).join('');
    const options = switchRow({
      icon: 'magnifying-glass', title: 'Search suggestions',
      subtitle: 'Show suggestions as you type in the omnibox',
      setting: 'search_suggestions', value: s.search_suggestions !== false, clickable: true
    }) + `<div class="settings-row">
      ${rowIcon('check-circle')}
      <div class="settings-row-text">
        <strong>Safe search</strong>
        <span>Filter explicit results in search queries</span>
      </div>
      <div class="seg sm">
        ${[['strict', 'Strict'], ['moderate', 'Moderate'], ['off', 'Off']].map(([v, l]) =>
          `<button type="button" class="seg-btn ${s.safe_search === v ? 'active' : ''}" data-set-select="safe_search" data-value="${v}">${l}</button>`).join('')}
      </div>
    </div>`;
    const manage = `<div class="settings-form">
      <div class="settings-form-grid">
        <div class="field">
          <label for="setCustomSearchName">Engine name</label>
          <input id="setCustomSearchName" class="text-input" type="text" placeholder="Custom" value="${escapeAttr(s.custom_search_name || '')}" autocomplete="off" />
        </div>
        <div class="field">
          <label for="setCustomSearchUrl">Search URL template</label>
          <input id="setCustomSearchUrl" class="text-input" type="text" placeholder="https://example.com/search?q={query}" value="${escapeAttr(s.custom_search_url || '')}" autocomplete="off" spellcheck="false" />
        </div>
      </div>
      <div class="settings-form-foot">
        <span class="settings-inline-note">Must start with <code>https://</code> and include <code>{query}</code>.</span>
        <button type="button" class="pill-btn primary" data-action="save-custom-search">Save engine</button>
      </div>
    </div>`;
    return `<div class="settings-page">
      ${settingsGroup('Search engine', engineRows)}
      ${settingsGroup('Options', options)}
      ${settingsGroup('Manage', manage)}
    </div>`;
  }

  function renderDownloadsPage(s) {
    const partsOptions = Array.from({ length: 16 }, (_, i) => [i + 1, `${i + 1} part${i === 0 ? '' : 's'}`]);
    const concurrentOptions = [1, 2, 3, 4, 5, 6, 8, 10, 12, 16].map((n) => [n, String(n)]);
    concurrentOptions.push([999, 'Unlimited']);
    const confirmation = switchRow({
      icon: 'download-simple', title: 'Direct download confirmation',
      subtitle: 'Ask before starting files, videos & direct links',
      setting: 'download_confirm_direct', value: !!s.download_confirm_direct, clickable: true
    }) + switchRow({
      icon: 'magnet', title: 'Torrent & magnet confirmation',
      subtitle: 'Ask before starting magnets & .torrent files',
      setting: 'download_confirm_torrent', value: !!s.download_confirm_torrent, clickable: true
    });
    const engine = selectRow({
      icon: 'arrows-down-up', title: 'Download parts',
      subtitle: 'Parallel HTTP connections per file',
      setting: 'download_parts', value: s.download_parts || 8, options: partsOptions
    }) + selectRow({
      icon: 'stack', title: 'Concurrent downloads',
      subtitle: 'Active downloads allowed at once',
      setting: 'download_max_concurrent', value: s.download_max_concurrent || 3, options: concurrentOptions
    }) + selectRow({
      icon: 'list-dashes', title: 'Sort downloads by',
      subtitle: 'Default order in the Download Manager',
      setting: 'download_sort', value: s.download_sort || 'date',
      options: [['date', 'Date added'], ['name', 'Name'], ['size', 'Size']]
    });
    return `<div class="settings-page">
      ${settingsGroup('Confirmation', confirmation)}
      ${settingsGroup('Transfer engine', engine, 'Applies to new downloads. YouTube extraction sends single-stream downloads to the same queue.')}
    </div>`;
  }

  function renderAppLinksPage(s) {
    const rows = APP_LINKS_MODES.map((mode) => radioRow({
      icon: mode.icon, title: mode.label, subtitle: mode.desc,
      setting: 'app_links_mode', value: mode.id, current: s.app_links_mode || 'prompt'
    })).join('');
    return `<div class="settings-page">
      ${settingsGroup('External app links', rows, 'When a page asks to open an external protocol or app, Dab Browser follows this rule. Applies to web pages only — not to links you open from Settings.')}
    </div>`;
  }

  function renderMediaPage(s) {
    const rows = switchRow({
      icon: 'headphones', title: 'Background playback',
      subtitle: 'Keep media playing when you switch tabs, open a new tab or return home',
      setting: 'background_play', value: s.background_play !== false, clickable: true
    }) + switchRow({
      icon: 'play-circle', title: 'Media controls',
      subtitle: 'Remember the media controls preference for pages that expose playback controls',
      setting: 'media_controls', value: s.media_controls !== false, clickable: true
    });
    return `<div class="settings-page">
      ${settingsGroup('Playback & controls', rows, 'When Background playback is off, Dab Browser pauses page video and audio as soon as you leave the tab. Desktop playback controls still come from the page and Windows media keys.')}
    </div>`;
  }

  function renderDnsPage(s) {
    const rows = DNS_PROVIDERS.map((p) => radioRow({
      icon: p.icon, mark: p.mark, title: p.label, subtitle: p.desc,
      setting: 'secure_dns', value: p.id, current: s.secure_dns || 'system'
    })).join('');
    const custom = s.secure_dns === 'custom'
      ? settingsGroup('Custom DoH endpoint', textFieldRow({
          title: 'DNS-over-HTTPS URL',
          subtitle: 'Must be an https:// endpoint',
          id: 'setCustomDohUrl', placeholder: 'https://dns.example.com/dns-query',
          value: s.custom_doh_url || '', action: 'save-custom-doh', actionLabel: 'Save endpoint', type: 'url'
        }))
      : '';
    return `<div class="settings-page">
      ${settingsGroup('DNS-over-HTTPS provider', rows)}
      ${custom}
      <p class="settings-note standalone">Saved for parity with Dab Browser on Android. The Windows WebView2 engine resolves hosts through Windows, so the selected DoH provider is not applied to page traffic yet.</p>
    </div>`;
  }

  function renderThemePage(s) {
    const rows = [
      { id: 'system', icon: 'gear-six', title: 'Follow system', subtitle: 'Matches your Windows display mode' },
      { id: 'dark', icon: 'moon', title: 'Dark mode', subtitle: 'Always use the deep dark theme' },
      { id: 'light', icon: 'sun', title: 'Light mode', subtitle: 'Always use the clean light theme' }
    ].map((m) => radioRow({
      icon: m.icon, title: m.title, subtitle: m.subtitle,
      setting: 'theme_mode', value: m.id, current: s.theme_mode || 'system'
    })).join('');
    return `<div class="settings-page">
      ${settingsGroup('Theme preference', rows, 'Changes apply immediately across the toolbar, home page, menus and dialogs.')}
    </div>`;
  }

  function renderTextSizePage(s) {
    const pct = Number(s.text_zoom_percent) || 100;
    const scale = pct / 100;
    return `<div class="settings-page">
      ${settingsGroup('Preview', `<div class="text-preview-card">
        <strong id="textPreviewHeading" style="font-size:${(18 * scale).toFixed(1)}px">Make text easier to read</strong>
        <p id="textPreviewBody" style="font-size:${(13.5 * scale).toFixed(1)}px">Drag the slider to adjust text size across web pages. The preview scales in real time; save to apply it to open tabs.</p>
      </div>`)}
      ${settingsGroup('Font size', `<div class="text-size-card">
        <div class="text-size-meta">
          <span class="ts-a" style="font-size:12px">A</span>
          <span class="ts-value" id="textSizeValue">${pct}%${pct === 100 ? ' (Default)' : ''}</span>
          <span class="ts-a" style="font-size:19px">A</span>
        </div>
        <input type="range" id="setTextZoomRange" class="range" min="50" max="200" step="5" value="${pct}" oninput="onTextZoomInput(this.value)" aria-label="Text size percentage" />
        <div class="ts-scale"><span>50%</span><span>100%</span><span>150%</span><span>200%</span></div>
      </div>
      <div class="settings-form-foot padded">
        <span class="settings-inline-note">Applies to open tabs when saved (50%–200%).</span>
        <div class="settings-form-actions">
          <button type="button" class="pill-btn ghost" data-action="reset-text-zoom">Reset to 100%</button>
          <button type="button" class="pill-btn primary" data-action="save-text-zoom">Save text size</button>
        </div>
      </div>`)}
    </div>`;
  }

  function onTextZoomInput(value) {
    pendingTextZoom = Math.max(50, Math.min(200, Number(value) || 100));
    const scale = pendingTextZoom / 100;
    const head = $('textPreviewHeading');
    const body = $('textPreviewBody');
    const label = $('textSizeValue');
    const range = $('setTextZoomRange');
    if (head) head.style.fontSize = (18 * scale).toFixed(1) + 'px';
    if (body) body.style.fontSize = (13.5 * scale).toFixed(1) + 'px';
    if (label) label.textContent = `${pendingTextZoom}%${pendingTextZoom === 100 ? ' (Default)' : ''}`;
    if (range && Number(range.value) !== pendingTextZoom) range.value = String(pendingTextZoom);
  }

  function renderToolbarPage(s) {
    const current = s.toolbar_position === 'bottom' ? 'bottom' : 'top';
    const rows = radioRow({
      icon: 'align-top', title: 'Top', subtitle: 'Classic placement at the top of the window',
      setting: 'toolbar_position', value: 'top', current
    }) + radioRow({
      icon: 'align-bottom', title: 'Bottom', subtitle: 'Android-only layout — the desktop toolbar stays at the top',
      setting: 'toolbar_position', value: 'bottom', current, disabled: true, badge: 'Mobile only'
    });
    return `<div class="settings-page">
      ${settingsGroup('Toolbar placement', rows, 'On Android the toolbar can sit at the bottom for one-handed reach. On Windows the tab strip and address bar stay pinned to the top of the window.')}
    </div>`;
  }

  function renderPasswordsPage(s) {
    const rows = switchRow({
      icon: 'lightning', title: 'Form autofill',
      subtitle: 'Save and fill basic form data such as names, addresses and emails',
      setting: 'autofill_enabled', value: s.autofill_enabled !== false, clickable: true
    }) + switchRow({
      icon: 'lock-key', title: 'Save passwords',
      subtitle: 'Offer to save passwords entered on pages',
      setting: 'save_passwords', value: s.save_passwords !== false, clickable: true
    });
    return `<div class="settings-page">
      ${settingsGroup('WebView2 profile', rows, 'Autofill and password saving use the Microsoft Edge WebView2 profile on this PC. Saved passwords are managed by WebView2 and stay on this device unless Windows syncs them.')}
    </div>`;
  }

  function renderExtensionsPage(s, state) {
    const adblockRow = `<div class="settings-row clickable" data-toggle-adblock-row>
      ${rowIcon('shield-check')}
      <div class="settings-row-text">
        <strong>Built-in ad blocker</strong>
        <span>${formatCount(state.blocked_count)} requests blocked on this page · ${formatCount(state.adblock_rules)} loaded filter rules</span>
      </div>
      <button type="button" class="switch" role="switch" aria-checked="${state.adblock_enabled ? 'true' : 'false'}" data-toggle-adblock title="Toggle ad blocker"></button>
    </div>`;
    return `<div class="settings-page">
      <div class="placeholder-card">
        <span class="glyph-box brand lg">${ph('puzzle-piece', 22)}</span>
        <div>
          <strong>No extensions installed</strong>
          <p>Extension support isn't available in Dab Browser Desktop yet. There is no marketplace here until installs actually work — the built-in ad blocker already protects every page.</p>
        </div>
      </div>
      ${settingsGroup('Built-in protection', adblockRow, 'Filter lists refresh automatically in the background (EasyList and EasyPrivacy). Toggle the shield from the toolbar at any time.')}
    </div>`;
  }

  function renderBackupPage(s, state) {
    const sectionRow = (id, icon, title, subtitle, checked) => `<label class="settings-check-row">
      <input type="checkbox" data-backup-section="${id}" ${checked ? 'checked' : ''} />
      ${rowIcon(icon)}
      <span class="settings-row-text">
        <strong>${escapeHtml(title)}</strong>
        <span>${escapeHtml(subtitle)}</span>
      </span>
    </label>`;
    const exportSections =
      sectionRow('bookmarks', 'bookmark-simple', 'Bookmarks', `${formatCount(state.bookmark_count)} saved`, true) +
      sectionRow('history', 'clock-counter-clockwise', 'History', `${formatCount(state.history_count)} entries`, true) +
      sectionRow('settings', 'sliders-horizontal', 'Settings', 'Browser preferences', true) +
      sectionRow('quick_links', 'squares-four', 'Quick links', `${(s.quick_links || []).length} shortcuts`, true) +
      sectionRow('tabs', 'browsers', 'Open tabs', `${(s.session_tabs || []).length} saved tabs`, true);
    const exportForm = `<div class="settings-form">
      <div class="backup-sections">${exportSections}</div>
      <div class="settings-form-grid">
        <div class="field">
          <label for="backupExportPassword">Encrypt with password (optional)</label>
          <input id="backupExportPassword" class="text-input" type="password" placeholder="Leave blank for plain JSON (min 4 characters)" autocomplete="new-password" />
        </div>
      </div>
      <div class="settings-form-foot">
        <span class="settings-inline-note">Password-protected backups use AES-256-GCM with PBKDF2-SHA256 key derivation.</span>
        <button type="button" class="pill-btn primary" data-action="export-backup">${ph('file-arrow-down', 15)} Export .dabbackup</button>
      </div>
    </div>`;
    const importForm = `<div class="settings-form">
      <div class="settings-form-grid">
        <div class="field">
          <label for="backupImportPassword">Backup password (if encrypted)</label>
          <input id="backupImportPassword" class="text-input" type="password" placeholder="Leave blank for unencrypted backups" autocomplete="off" />
        </div>
      </div>
      <div class="settings-form-foot">
        <span class="settings-inline-note">Restoring replaces the categories stored in the backup file.</span>
        <button type="button" class="pill-btn" data-action="import-backup">${ph('floppy-disk', 15)} Choose &amp; restore backup</button>
      </div>
    </div>`;
    return `<div class="settings-page">
      ${settingsGroup('Export', exportForm, 'Choose a location when prompted. The file is a .dabbackup JSON envelope.')}
      ${settingsGroup('Import', importForm, 'Pick a .dabbackup file exported from Dab Browser. Restored settings apply immediately.')}
    </div>`;
  }

  function renderClearDataPage(s, state) {
    const rangeRow = `<div class="settings-row">
      ${rowIcon('clock-counter-clockwise')}
      <div class="settings-row-text">
        <strong>Time range</strong>
        <span>How far back to clear browsing history</span>
      </div>
      <select id="clearRange" class="select-input sm" title="History time range">
        <option value="hour">Last hour</option>
        <option value="24h">Last 24 hours</option>
        <option value="7d">Last 7 days</option>
        <option value="4w">Last 4 weeks</option>
        <option value="all" selected>All time</option>
      </select>
    </div>`;
    const checkRow = (id, icon, title, subtitle, checked) => `<label class="settings-check-row">
      <input type="checkbox" id="${id}" ${checked ? 'checked' : ''} />
      ${rowIcon(icon)}
      <span class="settings-row-text">
        <strong>${escapeHtml(title)}</strong>
        <span>${escapeHtml(subtitle)}</span>
      </span>
    </label>`;
    const dataRows =
      checkRow('clearHistoryChk', 'clock-counter-clockwise', 'Browsing history', 'Clears history entries within the selected time range', true) +
      checkRow('clearCookiesChk', 'cookie', 'Cookies & site data', 'Signs you out of sites in the shared WebView2 profile', true) +
      checkRow('clearCacheChk', 'hard-drives', 'Cached images & files', 'Clears the disk cache and cached site storage', true);
    return `<div class="settings-page">
      ${settingsGroup('History time range', rangeRow, `${formatCount(state.history_count)} history entries are stored locally.`)}
      ${settingsGroup('Data to clear', dataRows)}
      <div class="settings-danger-zone">
        <div class="settings-row-text">
          <strong>Clear selected browsing data</strong>
          <span>Cookies and cache are cleared for the whole profile. History respects the selected range. Private tabs never record history.</span>
        </div>
        <button type="button" class="pill-btn danger-solid" data-action="clear-browsing-data">${ph('broom', 15)} Clear browsing data</button>
      </div>
    </div>`;
  }

  function renderAboutPage(s, state) {
    const safe = { strict: 'Strict', moderate: 'Moderate', off: 'Off' }[s.safe_search] || 'Moderate';
    const links = `<button type="button" class="settings-row selectable" data-open-settings="credits">
        ${rowIcon('user')}
        <span class="settings-row-text"><strong>Made By Ajay</strong><span>Rust + WebView2 desktop edition</span></span>
        <span class="settings-row-caret">${ph('caret-right', 14)}</span>
      </button>
      <button type="button" class="settings-row selectable" data-open-settings="repo">
        ${rowIcon('github-logo')}
        <span class="settings-row-text"><strong>GitHub Repo</strong><span>github.com/Ajayk2049/Dab-Browser</span></span>
        <span class="settings-row-caret">${ph('caret-right', 14)}</span>
      </button>`;
    return `<div class="settings-page">
      <div class="about-hero">
        <div class="about-brand-mark"><img src="${LOGO}" alt="Dab Browser"></div>
        <div class="about-hero-text">
          <span class="hero-kicker">About</span>
          <h2>Dab Browser <span>Desktop</span></h2>
          <p>A privacy-first browser with built-in ad blocking, multi-threaded downloads, BitTorrent and YouTube extraction — built in Rust on Microsoft WebView2.</p>
        </div>
      </div>
      <div class="about-facts">
        <div class="about-fact"><span>Version</span><strong>v${escapeHtml(state.app_version || '0.1.0')}</strong></div>
        <div class="about-fact"><span>Engine</span><strong>Rust + WebView2</strong></div>
        <div class="about-fact"><span>Platform</span><strong>Windows desktop</strong></div>
        <div class="about-fact"><span>Search</span><strong>${escapeHtml(engineSummary(state))} · ${safe}</strong></div>
      </div>
      ${settingsGroup('Project', links, 'Icons by Phosphor Icons (MIT). Dab Browser is an independent project by Ajay.')}
    </div>`;
  }

  function renderCreditsPage() {
    return `<div class="settings-page">
      <div class="about-hero compact">
        <div class="about-brand-mark">${ph('user', 28)}</div>
        <div class="about-hero-text">
          <span class="hero-kicker">Credits</span>
          <h2>Made By Ajay</h2>
          <p>Dab Browser is designed and built by Ajay as a fast, private, cross-platform browser for Android and Windows.</p>
        </div>
      </div>
      ${settingsGroup('Stack', `<div class="stack-list">
        <div class="stack-row"><strong>Desktop edition</strong><span>Rust, Wry / Microsoft WebView2, Tokio, librqbit, SQLite</span></div>
        <div class="stack-row"><strong>Android app</strong><span>Flutter, Mozilla GeckoView, Material 3 Expressive</span></div>
        <div class="stack-row"><strong>Icons</strong><span>Phosphor Icons (MIT) — shared with the mobile design system</span></div>
        <div class="stack-row"><strong>Filter lists</strong><span>EasyList and EasyPrivacy via the dab-adblock engine</span></div>
      </div>`)}
    </div>`;
  }

  function renderRepoPage() {
    return `<div class="settings-page">
      <div class="repo-card">
        <div class="repo-head">
          <span class="glyph-box lg brand">${ph('github-logo', 22)}</span>
          <div>
            <strong>Ajayk2049 / Dab-Browser</strong>
            <code>https://github.com/Ajayk2049/Dab-Browser</code>
          </div>
        </div>
        <p>Source code, releases and the issue tracker live on GitHub. The desktop edition is developed in the <code>desktop/</code> workspace of the same repository.</p>
        <div class="repo-actions">
          <button type="button" class="pill-btn primary" data-action="open-github">
            ${ph('arrow-square-out', 15)} Open on GitHub
          </button>
          <button type="button" class="pill-btn" data-action="copy-repo-url">${ph('copy', 15)} Copy URL</button>
        </div>
        <p class="settings-inline-note">Opens in your default Windows browser.</p>
      </div>
    </div>`;
  }

  /* ── Settings interactions ───────────────────────────────────────── */
  function settingsState() {
    return (lastState && lastState.settings) || {};
  }

  function handleSettingsAction(action, btn) {
    if (action === 'save-custom-home') {
      const input = $('setCustomHomeUrl');
      const raw = input ? input.value.trim() : '';
      if (!raw) { window.__dabToast('Enter a website address'); if (input) input.focus(); return; }
      send('update_setting', { key: 'custom_homepage_url', value: raw });
      return;
    }
    if (action === 'save-custom-search') {
      const name = ($('setCustomSearchName') && $('setCustomSearchName').value.trim()) || '';
      const url = ($('setCustomSearchUrl') && $('setCustomSearchUrl').value.trim()) || '';
      if (!/^https:\/\/.+/i.test(url) || !url.includes('{query}')) {
        window.__dabToast('Enter an https:// search URL containing {query}');
        if ($('setCustomSearchUrl')) $('setCustomSearchUrl').focus();
        return;
      }
      send('update_setting', { key: 'custom_search_engine', value: { name, url } });
      return;
    }
    if (action === 'save-custom-doh') {
      const input = $('setCustomDohUrl');
      const raw = input ? input.value.trim() : '';
      if (!/^https:\/\/.+/i.test(raw)) {
        window.__dabToast('Enter a valid https:// DoH endpoint');
        if (input) input.focus();
        return;
      }
      send('update_setting', { key: 'custom_doh_url', value: raw });
      return;
    }
    if (action === 'reset-text-zoom') {
      pendingTextZoom = 100;
      onTextZoomInput(100);
      send('update_setting', { key: 'text_zoom_percent', value: 100 });
      return;
    }
    if (action === 'save-text-zoom') {
      send('update_setting', { key: 'text_zoom_percent', value: Math.round(pendingTextZoom) });
      return;
    }
    if (action === 'export-backup') {
      const sections = Array.from(document.querySelectorAll('[data-backup-section]:checked')).map((c) => c.dataset.backupSection);
      const password = ($('backupExportPassword') && $('backupExportPassword').value) || '';
      if (!sections.length) { window.__dabToast('Select at least one category to export'); return; }
      if (password && password.length < 4) {
        window.__dabToast('Use at least 4 characters for the password, or leave it blank');
        if ($('backupExportPassword')) $('backupExportPassword').focus();
        return;
      }
      send('export_backup', { sections, password: password || null });
      return;
    }
    if (action === 'import-backup') {
      const password = ($('backupImportPassword') && $('backupImportPassword').value) || '';
      send('import_backup', { password: password || null });
      return;
    }
    if (action === 'clear-browsing-data') {
      const history = !!($('clearHistoryChk') && $('clearHistoryChk').checked);
      const cookies = !!($('clearCookiesChk') && $('clearCookiesChk').checked);
      const cache = !!($('clearCacheChk') && $('clearCacheChk').checked);
      if (!history && !cookies && !cache) { window.__dabToast('Select at least one item to clear'); return; }
      const range = ($('clearRange') && $('clearRange').value) || 'all';
      send('clear_browsing_data', { range, history, cookies, cache });
      return;
    }
    if (action === 'open-github') {
      send('open_external_link', { url: 'https://github.com/Ajayk2049/Dab-Browser' });
      return;
    }
    if (action === 'copy-repo-url') {
      fallbackCopy('https://github.com/Ajayk2049/Dab-Browser');
      return;
    }
  }

  function onSettingsPaneClick(e) {
    const toggle = e.target.closest('[data-toggle-setting]');
    if (toggle) {
      const key = toggle.dataset.toggleSetting;
      send('update_setting', { key, value: !settingsState()[key] });
      return;
    }
    const toggleRow = e.target.closest('[data-toggle-setting-row]');
    if (toggleRow) {
      const key = toggleRow.dataset.toggleSettingRow;
      send('update_setting', { key, value: !settingsState()[key] });
      return;
    }
    const adblock = e.target.closest('[data-toggle-adblock], [data-toggle-adblock-row]');
    if (adblock) {
      send('toggle_adblock');
      return;
    }
    const selectBtn = e.target.closest('[data-set-select]');
    if (selectBtn && !selectBtn.disabled) {
      send('update_setting', { key: selectBtn.dataset.setSelect, value: selectBtn.dataset.value });
      return;
    }
    const navBtn = e.target.closest('[data-open-settings]');
    if (navBtn) {
      pushSettingsSubpage(navBtn.dataset.openSettings);
      return;
    }
    const actionBtn = e.target.closest('[data-action]');
    if (actionBtn) {
      handleSettingsAction(actionBtn.dataset.action, actionBtn);
    }
  }

  function onSettingsPaneChange(e) {
    const sel = e.target.closest('select[data-set-select-value]');
    if (sel) {
      const key = sel.dataset.setSelectValue;
      const raw = sel.value;
      const value = (key === 'download_parts' || key === 'download_max_concurrent') ? Number(raw) : raw;
      send('update_setting', { key, value });
    }
  }

  function onSettingsPaneKeydown(e) {
    if (e.key !== 'Enter') return;
    const t = e.target;
    if (!t || t.tagName !== 'INPUT') return;
    if (t.id === 'setCustomHomeUrl') { e.preventDefault(); handleSettingsAction('save-custom-home'); }
    else if (t.id === 'setCustomSearchName' || t.id === 'setCustomSearchUrl') { e.preventDefault(); handleSettingsAction('save-custom-search'); }
    else if (t.id === 'setCustomDohUrl') { e.preventDefault(); handleSettingsAction('save-custom-doh'); }
  }

  (function initSettingsEvents() {
    const nav = $('settingsNav');
    if (nav) {
      nav.addEventListener('click', (e) => {
        const item = e.target.closest('[data-settings-page]');
        if (item) navigateSettings(item.dataset.settingsPage);
      });
    }
    const pane = $('settingsPane');
    if (pane) {
      pane.addEventListener('click', onSettingsPaneClick);
      pane.addEventListener('change', onSettingsPaneChange);
      pane.addEventListener('keydown', onSettingsPaneKeydown);
    }
  })();
"##;
