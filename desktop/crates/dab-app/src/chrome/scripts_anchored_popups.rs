pub const SCRIPTS_ANCHORED_POPUPS: &str = r##"
  /* ── Anchored In-Page Dropdowns (Page Info, Permissions, Add Shortcut) ─ */
  function placeAnchoredCard(card, anchorEl, widthPx, estHeightPx) {
    if (!card) return;
    const w = widthPx || 316;
    const h = estHeightPx || 260;
    const rect = anchorEl && anchorEl.getBoundingClientRect ? anchorEl.getBoundingClientRect() : null;
    card.style.right = 'auto';
    if (rect && rect.width > 0 && rect.height > 0) {
      let left = rect.left;
      if (left + w > window.innerWidth - 10) left = window.innerWidth - w - 10;
      let top = rect.bottom + 8;
      if (top + h > window.innerHeight - 10) top = Math.max(10, rect.top - h - 8);
      card.style.left = `${Math.max(8, Math.round(left))}px`;
      card.style.top = `${Math.max(8, Math.round(top))}px`;
    } else {
      card.style.left = `${Math.max(8, Math.round((window.innerWidth - w) / 2))}px`;
      card.style.top = '94px';
    }
  }

  function hasAnyOverlayOpen() {
    return !!document.querySelector(
      '.modal-backdrop.open, .menu-backdrop.open, .dossier-backdrop.open, .tab-search-backdrop.open, .bm-pop-backdrop.open, .grabber-backdrop.open, .engine-backdrop.open, .tab-ctx-backdrop.open'
    );
  }

  /* ── Page Info anchored dropdown ─────────────────────────────────── */
  function ensurePageInfoPopDom() {
    if ($('pageInfoPop')) return;
    const bd = document.createElement('div');
    bd.id = 'pageInfoPop';
    bd.className = 'bm-pop-backdrop';
    bd.onclick = closePageInfoPop;
    bd.innerHTML = `<div class="bm-pop-card" id="pageInfoPopCard" role="dialog" aria-label="Page info" style="width:348px;" onclick="event.stopPropagation()">
      <div class="bm-pop-head">
        <div>
          <h3>Page info</h3>
          <span class="bm-pop-status" id="pageInfoHost">—</span>
        </div>
        <button type="button" class="icon-btn xs subtle" title="Close" onclick="closePageInfoPop()">${ph('x', 13)}</button>
      </div>
      <div class="info-stack">
        <div class="info-block">
          <span class="glyph-box" id="pageInfoFavicon"></span>
          <div class="info-text">
            <strong id="pageInfoTitle">—</strong>
            <span id="pageInfoUrl">—</span>
          </div>
        </div>
        <div class="info-block">
          <span class="glyph-box" id="pageInfoSecurityIcon"></span>
          <div class="info-text">
            <strong id="pageInfoSecurity">—</strong>
            <span id="pageInfoSecurityNote">—</span>
          </div>
        </div>
        <div class="info-block">
          <span class="glyph-box success" id="pageInfoShieldIcon">${ph('shield-check', 16)}</span>
          <div class="info-text">
            <strong id="pageInfoShieldTitle">Ad blocker</strong>
            <span id="pageInfoShieldNote">—</span>
            <span id="pageInfoShieldHosts" style="display:block;margin-top:4px;font-family:var(--mono);font-size:10px;color:var(--on-muted);word-break:break-all;"></span>
          </div>
          <button type="button" class="pill-btn tonal sm" id="pageInfoShieldBtn" onclick="toggleSiteAdblock()">Pause on site</button>
        </div>
      </div>
      <div class="bm-pop-actions" style="padding-top:4px;">
        <button type="button" class="pill-btn ghost sm" onclick="copyCurrentUrl()">${ph('copy', 13)} Copy link</button>
        <button type="button" class="pill-btn primary sm" onclick="closePageInfoPop()">Done</button>
      </div>
    </div>`;
    document.body.appendChild(bd);
  }

  function fillPageInfo() {
    const s = lastState;
    if (!s || !$('pageInfoHost')) return;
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
    const pageBlocked = Number(s.active_tab_blocked_count) || 0;
    const blockedHosts = Array.isArray(s.active_tab_blocked_hosts) ? s.active_tab_blocked_hosts : [];
    $('pageInfoShieldNote').textContent = `${formatCount(pageBlocked)} blocked on this page · ${formatCount(s.blocked_count)} total · ${formatCount(s.adblock_rules)} rules`;
    const hostsEl = $('pageInfoShieldHosts');
    if (hostsEl) {
      hostsEl.textContent = blockedHosts.length ? `Blocked: ${blockedHosts.join(', ')}` : '';
      hostsEl.style.display = blockedHosts.length ? 'block' : 'none';
    }
    $('pageInfoShieldIcon').className = 'glyph-box ' + (s.adblock_enabled && !s.active_site_adblock_allowed ? 'success' : 'warning');
    $('pageInfoShieldIcon').innerHTML = ph('shield-check', 16);
    const shieldBtn = $('pageInfoShieldBtn');
    if (shieldBtn) {
      shieldBtn.style.display = s.adblock_enabled && /^https?:\/\//i.test(url) ? '' : 'none';
      shieldBtn.textContent = s.active_site_adblock_allowed ? 'Enable on site' : 'Pause on site';
    }
  }

  function openPageInfo() {
    if (!lastState || lastState.active_is_home) {
      $('omnibox').focus();
      return;
    }
    ensurePageInfoPopDom();
    const bd = $('pageInfoPop');
    if (bd.classList.contains('open')) { closePageInfoPop(); return; }
    hideAllOverlays();
    fillPageInfo();
    bd.classList.add('open');
    placeAnchoredCard($('pageInfoPopCard'), $('siteInfoBtn'), 348, 300);
    setOverlay(true);
  }

  function closePageInfoPop() {
    const bd = $('pageInfoPop');
    if (bd) bd.classList.remove('open');
    if (!hasAnyOverlayOpen()) setOverlay(false);
  }

  /* ── Site Permission anchored dropdown (replaces window.confirm) ─── */
  let pendingPermission = null;

  function ensurePermPopDom() {
    if ($('permPop')) return;
    const bd = document.createElement('div');
    bd.id = 'permPop';
    bd.className = 'bm-pop-backdrop';
    bd.onclick = () => resolvePermPop(false);
    bd.innerHTML = `<div class="bm-pop-card" id="permPopCard" role="dialog" aria-label="Site permission" style="width:320px;" onclick="event.stopPropagation()">
      <div class="bm-pop-head">
        <div>
          <strong id="permPopHost">Site permission</strong>
          <span class="bm-pop-status" id="permPopText">Requests access</span>
        </div>
        <button type="button" class="icon-btn xs subtle" title="Block" onclick="resolvePermPop(false)">${ph('x', 13)}</button>
      </div>
      <label class="settings-check-row" style="padding:2px 0;gap:8px;cursor:pointer;">
        <input type="checkbox" id="permPopRemember" checked />
        <span style="font-size:11.5px;color:var(--on-muted);">Remember this decision for this site</span>
      </label>
      <div class="bm-pop-actions">
        <button type="button" class="pill-btn ghost sm" onclick="resolvePermPop(false)">Block</button>
        <button type="button" class="pill-btn primary sm" onclick="resolvePermPop(true)">Allow</button>
      </div>
    </div>`;
    document.body.appendChild(bd);
  }

  window.__dabShowPermission = function(req) {
    if (!req || !req.id) return;
    ensurePermPopDom();
    pendingPermission = req;
    $('permPopHost').textContent = req.host || 'This site';
    $('permPopText').textContent = `Wants to access your ${req.kind || 'permission'}`;
    $('permPopRemember').checked = true;
    const bd = $('permPop');
    bd.classList.add('open');
    placeAnchoredCard($('permPopCard'), $('siteInfoBtn'), 320, 165);
    setOverlay(true);
  };

  function resolvePermPop(allow) {
    const req = pendingPermission;
    pendingPermission = null;
    const remember = !($('permPopRemember') && !$('permPopRemember').checked);
    const bd = $('permPop');
    if (bd) bd.classList.remove('open');
    if (req) {
      send('resolve_permission', {
        id: req.id,
        host: req.host || '',
        kind: req.kind || 'permission',
        allow: !!allow,
        remember
      });
    }
    if (!hasAnyOverlayOpen()) setOverlay(false);
  }

  /* ── Add Shortcut anchored dropdown ──────────────────────────────── */
  function ensureAddShortcutPopDom() {
    if ($('addShortcutPop')) return;
    const bd = document.createElement('div');
    bd.id = 'addShortcutPop';
    bd.className = 'bm-pop-backdrop';
    bd.onclick = closeAddShortcutPop;
    bd.innerHTML = `<div class="bm-pop-card" id="addShortcutPopCard" role="dialog" aria-label="Add shortcut" onclick="event.stopPropagation()">
      <div class="bm-pop-head">
        <div>
          <strong>Add shortcut</strong>
          <span class="bm-pop-status">Leave name empty for icon only</span>
        </div>
        <button type="button" class="icon-btn xs subtle" title="Close" onclick="closeAddShortcutPop()">${ph('x', 13)}</button>
      </div>
      <form class="bm-pop-field" onsubmit="return submitAddShortcutPop(event)" style="gap:11px;">
        <div class="bm-pop-field">
          <label for="asPopTitle">Name (optional)</label>
          <input id="asPopTitle" class="bm-pop-input" type="text" placeholder="Leave empty for icon only" autocomplete="off" spellcheck="false" />
        </div>
        <div class="bm-pop-field">
          <label for="asPopUrl">Website address</label>
          <input id="asPopUrl" class="bm-pop-input" type="text" placeholder="github.com" required autocomplete="off" spellcheck="false" />
        </div>
        <div class="bm-pop-actions">
          <button type="button" class="pill-btn ghost sm" onclick="closeAddShortcutPop()">Cancel</button>
          <button type="submit" class="pill-btn primary sm">Add</button>
        </div>
      </form>
    </div>`;
    document.body.appendChild(bd);
  }

  function openAddShortcutPop(e) {
    if (e) { e.preventDefault(); e.stopPropagation(); }
    ensureAddShortcutPopDom();
    const bd = $('addShortcutPop');
    if (bd.classList.contains('open')) { closeAddShortcutPop(); return; }
    hideAllOverlays();
    $('asPopTitle').value = '';
    $('asPopUrl').value = '';
    const anchor = e && e.currentTarget ? e.currentTarget : document.querySelector('.ql-tile.add');
    bd.classList.add('open');
    placeAnchoredCard($('addShortcutPopCard'), anchor, 316, 230);
    setOverlay(true);
    setTimeout(() => { const inp = $('asPopUrl'); if (inp) inp.focus(); }, 20);
  }

  function closeAddShortcutPop() {
    const bd = $('addShortcutPop');
    if (bd) bd.classList.remove('open');
    if (!hasAnyOverlayOpen()) setOverlay(false);
  }

  function submitAddShortcutPop(e) {
    if (e) e.preventDefault();
    const title = ($('asPopTitle') && $('asPopTitle').value) || '';
    const url = (($('asPopUrl') && $('asPopUrl').value) || '').trim();
    if (!url) return false;
    send('add_quick_link', { title, url });
    closeAddShortcutPop();
    return false;
  }
"##;
