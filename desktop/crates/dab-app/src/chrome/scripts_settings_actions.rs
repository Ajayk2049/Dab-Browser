pub const SCRIPTS_SETTINGS_ACTIONS: &str = r##"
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
    if (action === 'refresh-filters') {
      send('refresh_filters');
      return;
    }
    if (action === 'rescan-browsers') {
      detectedBrowsersCache = null;
      send('detect_browsers');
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
    const allowBtn = e.target.closest('[data-allow-remove]');
    if (allowBtn) {
      send('toggle_site_adblock', { host: allowBtn.dataset.allowRemove });
      return;
    }
    const permBtn = e.target.closest('[data-perm-host]');
    if (permBtn) {
      send('remove_site_permission', { host: permBtn.dataset.permHost, kind: permBtn.dataset.permKind });
      return;
    }
    const importBtn = e.target.closest('[data-import-browser]');
    if (importBtn) {
      importBtn.disabled = true;
      importBtn.textContent = 'Importing…';
      send('import_browser', {
        browser_id: importBtn.dataset.importBrowser,
        bookmarks: !($('impBookmarks') && !$('impBookmarks').checked),
        history: !($('impHistory') && !$('impHistory').checked)
      });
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
