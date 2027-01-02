pub const SCRIPTS_BOOKMARK_POP: &str = r##"
  /* ── Add / Edit Bookmark anchored popover ────────────────────────── */
  function ensureBookmarkPopDom() {
    if ($('bmPopBackdrop')) return;
    const bd = document.createElement('div');
    bd.id = 'bmPopBackdrop';
    bd.className = 'bm-pop-backdrop';
    bd.onclick = closeBookmarkPop;
    bd.innerHTML = `<div class="bm-pop-card" id="bmPopCard" role="dialog" aria-label="Add bookmark" onclick="event.stopPropagation()">
      <div class="bm-pop-head">
        <div>
          <strong id="bmPopTitle">Add bookmark</strong>
          <span class="bm-pop-status" id="bmPopStatus" hidden></span>
        </div>
        <button type="button" class="icon-btn xs subtle" title="Close" onclick="closeBookmarkPop()">${ph('x', 13)}</button>
      </div>
      <form class="bm-pop-field" onsubmit="return submitBookmarkPop(event)" style="gap:11px;">
        <div class="bm-pop-field">
          <label for="bmPopLocation">Location</label>
          <select id="bmPopLocation" class="bm-pop-select" onchange="syncBookmarkPopFields()">
            <option value="both" selected>Shortcut bar &amp; Bookmarks</option>
            <option value="bookmark">Bookmarks only</option>
            <option value="shortcut">Shortcut bar only</option>
          </select>
        </div>
        <div class="bm-pop-field" id="bmPopBookmarkField">
          <label for="bmPopName">Bookmark name</label>
          <input id="bmPopName" class="bm-pop-input" type="text" autocomplete="off" spellcheck="false" />
        </div>
        <div class="bm-pop-field" id="bmPopShortcutField">
          <label for="bmPopShortcutName">Shortcut name (optional)</label>
          <input id="bmPopShortcutName" class="bm-pop-input" type="text" placeholder="Leave empty for icon only" autocomplete="off" spellcheck="false" />
        </div>
        <div class="bm-pop-actions">
          <button type="button" class="pill-btn ghost sm bm-pop-remove" id="bmPopRemoveBtn" onclick="removeCurrentSavedPage()" hidden>Remove</button>
          <button type="button" class="pill-btn ghost sm" onclick="closeBookmarkPop()">Cancel</button>
          <button type="submit" class="pill-btn primary sm">Save</button>
        </div>
      </form>
    </div>`;
    document.body.appendChild(bd);
  }

  function syncBookmarkPopFields() {
    const loc = $('bmPopLocation');
    const bm = $('bmPopBookmarkField');
    const sc = $('bmPopShortcutField');
    if (!loc) return;
    if (bm) bm.hidden = loc.value === 'shortcut';
    if (sc) sc.hidden = loc.value === 'bookmark';
  }

  function openBookmarkPop(e) {
    if (e) { e.preventDefault(); e.stopPropagation(); }
    const s = lastState;
    if (!s || s.active_is_home || !(s.active_url || '').startsWith('http')) return;
    ensureBookmarkPopDom();
    const bd = $('bmPopBackdrop');
    if (bd.classList.contains('open')) { closeBookmarkPop(); return; }
    hideAllOverlays();

    const btn = $('bookmarkBtn');
    const card = $('bmPopCard');
    if (btn && card) {
      const r = btn.getBoundingClientRect();
      const rightGap = Math.max(8, Math.round(window.innerWidth - r.right - 12));
      card.style.right = `${rightGap}px`;
      card.style.top = `${Math.round(r.bottom + 8)}px`;
    }
    const normUrl = (u) => String(u || '').trim().toLowerCase().replace(/\/+$/, '');
    const curUrl = normUrl(s.active_url);
    const existingBm = (s.bookmarks || []).find((b) => normUrl(b.url) === curUrl);
    const existingSc = (s.quick_links || []).find((l) => normUrl(l.url) === curUrl);
    const inBm = !!(s.active_bookmarked || existingBm);
    const inSc = !!(s.active_in_shortcut_bar || existingSc);
    const isSaved = inBm || inSc;

    let title = 'Add bookmark';
    let statusText = '';
    let initialLoc = 'both';
    if (inBm && inSc) {
      title = 'Edit bookmark & shortcut';
      statusText = 'Saved in Bookmarks & Shortcut bar';
      initialLoc = 'both';
    } else if (inBm) {
      title = 'Edit bookmark';
      statusText = 'Saved in Bookmarks only';
      initialLoc = 'bookmark';
    } else if (inSc) {
      title = 'Edit shortcut';
      statusText = 'Saved on Shortcut bar only';
      initialLoc = 'shortcut';
    }

    $('bmPopTitle').textContent = title;
    const statusEl = $('bmPopStatus');
    if (statusEl) {
      statusEl.textContent = statusText;
      statusEl.hidden = !statusText;
    }
    $('bmPopName').value = (existingBm && existingBm.title) || s.active_title || hostOf(s.active_url) || s.active_url;
    $('bmPopShortcutName').value = existingSc ? (existingSc.title || '') : '';
    $('bmPopLocation').value = initialLoc;
    syncBookmarkPopFields();
    $('bmPopRemoveBtn').hidden = !isSaved;

    bd.classList.add('open');
    setOverlay(true);
    setTimeout(() => {
      const target = initialLoc === 'shortcut' ? $('bmPopShortcutName') : $('bmPopName');
      if (target) { target.focus(); target.select(); }
    }, 20);
  }

  function closeBookmarkPop() {
    const bd = $('bmPopBackdrop');
    if (bd) bd.classList.remove('open');
    if (!document.querySelector('.modal-backdrop.open, .menu-backdrop.open, .dossier-backdrop.open, .tab-search-backdrop.open')) {
      setOverlay(false);
    }
  }

  function submitBookmarkPop(e) {
    if (e) e.preventDefault();
    const s = lastState;
    if (!s || !s.active_url) return false;
    const loc = ($('bmPopLocation') && $('bmPopLocation').value) || 'both';
    const saveToBookmarks = loc === 'both' || loc === 'bookmark';
    const addToShortcut = loc === 'both' || loc === 'shortcut';
    const title = (($('bmPopName') && $('bmPopName').value) || '').trim() || s.active_title || hostOf(s.active_url) || 'Bookmark';
    const shortcutTitle = (($('bmPopShortcutName') && $('bmPopShortcutName').value) || '').trim();
    send('save_bookmark', {
      title,
      url: s.active_url,
      save_to_bookmarks: saveToBookmarks,
      add_to_shortcut_bar: addToShortcut,
      shortcut_title: addToShortcut ? shortcutTitle : null
    });
    closeBookmarkPop();
    return false;
  }

  function removeCurrentSavedPage() {
    const s = lastState;
    if (!s || !s.active_url) return;
    send('remove_saved_page', { url: s.active_url });
    closeBookmarkPop();
  }
"##;
