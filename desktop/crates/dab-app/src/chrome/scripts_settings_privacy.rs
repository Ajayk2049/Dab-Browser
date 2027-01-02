pub const SCRIPTS_SETTINGS_PRIVACY: &str = r##"
  function renderShieldsPage(s, state) {
    const allow = Array.isArray(s.adblock_allowlist) ? s.adblock_allowlist : [];
    const allowRows = allow.length
      ? allow.map((host) => `<div class="settings-row">
          ${rowIcon('shield-check')}
          <div class="settings-row-text"><strong>${escapeHtml(host)}</strong><span>Ad blocker paused on this site</span></div>
          <button type="button" class="pill-btn sm" data-allow-remove="${escapeAttr(host)}">Remove</button>
        </div>`).join('')
      : `<div class="settings-row"><div class="settings-row-text"><span>No allowlisted sites</span></div></div>`;

    const permMap = s.site_permissions || {};
    const permEntries = [];
    Object.keys(permMap).sort().forEach((host) => {
      const kinds = permMap[host] || {};
      Object.keys(kinds).sort().forEach((kind) => {
        permEntries.push({ host, kind, allow: !!kinds[kind] });
      });
    });
    const permRows = permEntries.length
      ? permEntries.map((p) => `<div class="settings-row">
          ${rowIcon(p.allow ? 'check-circle' : 'info')}
          <div class="settings-row-text"><strong>${escapeHtml(p.host)}</strong><span>${escapeHtml(p.kind)} · ${p.allow ? 'Allowed' : 'Blocked'}</span></div>
          <button type="button" class="pill-btn sm" data-perm-host="${escapeAttr(p.host)}" data-perm-kind="${escapeAttr(p.kind)}">Reset</button>
        </div>`).join('')
      : `<div class="settings-row"><div class="settings-row-text"><span>No saved site permissions</span></div></div>`;

    const filterRow = `<div class="settings-row">
      ${rowIcon('shield-check')}
      <div class="settings-row-text">
        <strong>Filter lists</strong>
        <span>${formatCount(state.adblock_rules)} rules loaded (EasyList, EasyPrivacy, uBlock filters &amp; badware)</span>
      </div>
      <button type="button" class="pill-btn tonal sm" data-action="refresh-filters">Update now</button>
    </div>`;

    return `<div class="settings-page">
      ${settingsGroup('Ad-block filter lists', filterRow, 'Tracking query parameters (utm_*, fbclid, gclid, etc.) are also stripped when Shields are enabled.')}
      ${settingsGroup('Allowlisted sites', allowRows)}
      ${settingsGroup('Saved site permissions', permRows)}
    </div>`;
  }

  let detectedBrowsersCache = null;

  function renderImportSettingsPage() {
    const controls = `<div class="settings-form">
      <div class="check-row" style="padding:0;">
        <label class="check-pill"><input type="checkbox" id="impBookmarks" checked> Bookmarks</label>
        <label class="check-pill"><input type="checkbox" id="impHistory" checked> History (latest 500)</label>
      </div>
      <div id="browserList" style="display:flex;flex-direction:column;gap:8px;">
        ${detectedBrowsersCache ? renderBrowserRows(detectedBrowsersCache) : `<div class="settings-row"><div class="settings-row-text"><span>Scanning installed browsers…</span></div></div>`}
      </div>
      <div class="status-msg" id="importStatus"></div>
      <div class="settings-form-foot">
        <span class="settings-inline-note">Reads local Chrome, Edge, Brave, Vivaldi, Opera, and Firefox profiles.</span>
        <button type="button" class="pill-btn sm" data-action="rescan-browsers">${ph('arrow-clockwise', 13)} Rescan</button>
      </div>
    </div>`;
    if (detectedBrowsersCache === null) {
      setTimeout(() => send('detect_browsers'), 0);
    }
    return `<div class="settings-page">
      ${settingsGroup('Browser importer', controls)}
    </div>`;
  }

  function renderBrowserRows(browsers) {
    if (!browsers || !browsers.length) {
      return `<div class="settings-row"><div class="settings-row-text"><strong>No browser profiles found</strong><span>Open Chrome, Edge, Brave, Vivaldi, Opera, or Firefox once so a profile is created.</span></div></div>`;
    }
    return browsers.map((b) => {
      const caps = [b.has_bookmarks ? 'Bookmarks' : '', b.has_history ? 'History' : ''].filter(Boolean).join(' · ') || 'Profile';
      return `<div class="row-card">
        <span class="glyph-box brand">${ph('globe', 17)}</span>
        <div class="row-main">
          <span class="row-title">${escapeHtml(b.name)}</span>
          <span class="row-sub">Profile: ${escapeHtml(b.profile_name || 'Default')} · ${caps}</span>
        </div>
        <button type="button" class="pill-btn tonal sm" data-import-browser="${escapeAttr(b.id)}">Import</button>
      </div>`;
    }).join('');
  }
"##;
