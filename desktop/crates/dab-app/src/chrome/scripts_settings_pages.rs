pub const SCRIPTS_SETTINGS_PAGES: &str = r##"
  /* ── Page renderers ──────────────────────────────────────────────── */
  function renderSettingsPage(page, s, state) {
    switch (page) {
      case 'startup': return renderStartupPage(s);
      case 'tabs': return renderTabsPage(s);
      case 'search': return renderSearchPage(s, state);
      case 'downloads': return renderDownloadsPage(s);
      case 'shields': return renderShieldsPage(s, state);
      case 'dns': return renderDnsPage(s);
      case 'import': return renderImportSettingsPage();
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
"##;
