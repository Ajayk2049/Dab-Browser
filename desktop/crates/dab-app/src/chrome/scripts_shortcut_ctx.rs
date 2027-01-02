pub const SCRIPTS_SHORTCUT_CTX: &str = r##"
  /* ── Shortcut right-click menu & anchored Edit dropdown ─────────── */
  let shortcutCtxId = null;
  let shortcutAnchorRect = null;

  function ensureShortcutCtxDom() {
    if (!$('shortcutCtxBackdrop')) {
      const bd = document.createElement('div');
      bd.id = 'shortcutCtxBackdrop';
      bd.className = 'tab-ctx-backdrop';
      bd.onclick = closeShortcutCtx;
      bd.innerHTML = `<div class="tab-ctx-menu" id="shortcutCtxMenu" role="menu" onclick="event.stopPropagation()">
        <button type="button" class="tab-ctx-item" onclick="editShortcutFromCtx()">
          ${ph('pencil-simple', 14)}
          <span>Edit</span>
        </button>
        <div class="tab-ctx-sep"></div>
        <button type="button" class="tab-ctx-item danger" onclick="deleteShortcutFromCtx()">
          ${ph('trash', 14)}
          <span>Delete</span>
        </button>
      </div>`;
      document.body.appendChild(bd);
    }
    if (!$('shortcutEditBackdrop')) {
      const eb = document.createElement('div');
      eb.id = 'shortcutEditBackdrop';
      eb.className = 'bm-pop-backdrop';
      eb.onclick = closeShortcutEdit;
      eb.innerHTML = `<div class="bm-pop-card" id="shortcutEditCard" role="dialog" aria-label="Edit shortcut" onclick="event.stopPropagation()">
        <div class="bm-pop-head">
          <div>
            <strong>Edit shortcut</strong>
            <span class="bm-pop-status">Leave name empty for icon only</span>
          </div>
          <button type="button" class="icon-btn xs subtle" title="Close" onclick="closeShortcutEdit()">${ph('x', 13)}</button>
        </div>
        <form class="bm-pop-field" onsubmit="return submitShortcutEdit(event)" style="gap:11px;">
          <div class="bm-pop-field">
            <label for="scEditTitle">Name (optional)</label>
            <input id="scEditTitle" class="bm-pop-input" type="text" placeholder="Leave empty for icon only" autocomplete="off" spellcheck="false" />
          </div>
          <div class="bm-pop-field">
            <label for="scEditUrl">Website address</label>
            <input id="scEditUrl" class="bm-pop-input" type="text" required autocomplete="off" spellcheck="false" />
          </div>
          <div class="bm-pop-actions">
            <button type="button" class="pill-btn ghost sm bm-pop-remove" onclick="deleteShortcutFromCtx()">Delete</button>
            <button type="button" class="pill-btn ghost sm" onclick="closeShortcutEdit()">Cancel</button>
            <button type="submit" class="pill-btn primary sm">Save</button>
          </div>
        </form>
      </div>`;
      document.body.appendChild(eb);
    }
  }

  function openShortcutCtx(e, id) {
    if (e) { e.preventDefault(); e.stopPropagation(); }
    if (!id) return;
    ensureShortcutCtxDom();
    hideAllOverlays();
    shortcutCtxId = id;
    const target = e && e.currentTarget && e.currentTarget.getBoundingClientRect
      ? e.currentTarget
      : (e && e.target && e.target.closest ? e.target.closest('[data-sc-id], [data-ql-open]') : null);
    shortcutAnchorRect = target ? target.getBoundingClientRect() : null;
    const menu = $('shortcutCtxMenu');
    const bd = $('shortcutCtxBackdrop');
    bd.classList.add('open');
    setOverlay(true);
    const x = Math.min((e && e.clientX) || 16, window.innerWidth - 190);
    const y = Math.min((e && e.clientY) || 96, window.innerHeight - 110);
    menu.style.left = `${Math.max(8, Math.round(x))}px`;
    menu.style.top = `${Math.max(8, Math.round(y))}px`;
  }

  function closeShortcutCtx() {
    const bd = $('shortcutCtxBackdrop');
    if (bd) bd.classList.remove('open');
    if (!document.querySelector('.modal-backdrop.open, .menu-backdrop.open, .dossier-backdrop.open, .tab-search-backdrop.open, .bm-pop-backdrop.open')) {
      setOverlay(false);
    }
  }

  function editShortcutFromCtx() {
    const id = shortcutCtxId;
    const rect = shortcutAnchorRect;
    closeShortcutCtx();
    if (!id || !lastState) return;
    const link = (lastState.quick_links || []).find((l) => l.id === id);
    if (!link) return;
    ensureShortcutCtxDom();
    shortcutCtxId = id;
    $('scEditTitle').value = link.title || '';
    $('scEditUrl').value = link.url || '';
    const card = $('shortcutEditCard');
    if (card) {
      card.style.right = 'auto';
      const left = rect ? Math.min(rect.left, window.innerWidth - 328) : 16;
      const top = rect ? Math.min(rect.bottom + 8, window.innerHeight - 260) : 120;
      card.style.left = `${Math.max(8, Math.round(left))}px`;
      card.style.top = `${Math.max(8, Math.round(top))}px`;
    }
    $('shortcutEditBackdrop').classList.add('open');
    setOverlay(true);
    setTimeout(() => { const inp = $('scEditTitle'); if (inp) { inp.focus(); inp.select(); } }, 20);
  }

  function closeShortcutEdit() {
    const eb = $('shortcutEditBackdrop');
    if (eb) eb.classList.remove('open');
    if (!document.querySelector('.modal-backdrop.open, .menu-backdrop.open, .dossier-backdrop.open, .tab-search-backdrop.open, .bm-pop-backdrop.open')) {
      setOverlay(false);
    }
  }

  function submitShortcutEdit(e) {
    if (e) e.preventDefault();
    const id = shortcutCtxId;
    const title = ($('scEditTitle') && $('scEditTitle').value) || '';
    const url = (($('scEditUrl') && $('scEditUrl').value) || '').trim();
    if (!id || !url) return false;
    send('update_quick_link', { id, title, url });
    closeShortcutEdit();
    return false;
  }

  function deleteShortcutFromCtx() {
    const id = shortcutCtxId;
    closeShortcutCtx();
    closeShortcutEdit();
    if (!id) return;
    send('remove_quick_link', { id });
  }

  (function initQuickLinksCtx() {
    const ql = $('quickLinks');
    if (!ql) return;
    ql.addEventListener('contextmenu', (e) => {
      const tile = e.target.closest('[data-ql-open]');
      if (!tile || !lastState) return;
      const link = (lastState.quick_links || [])[Number(tile.dataset.qlOpen)];
      if (link && link.id) openShortcutCtx(e, link.id);
    });
  })();
"##;
