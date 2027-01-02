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
"##;
