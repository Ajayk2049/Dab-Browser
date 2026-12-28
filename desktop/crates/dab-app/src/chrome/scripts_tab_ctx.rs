pub const SCRIPTS_TAB_CTX: &str = r##"
  /* ── Tab Context Menu + Drag-to-Reorder ──────────────────────────── */
  let tabCtxId = null;
  let dragTabId = null;

  function openTabCtxMenu(tabId, x, y) {
    const state = lastState;
    if (!state) return;
    const tab = (state.tabs || []).find((t) => t.id === tabId);
    if (!tab) return;
    hideAllOverlays();
    tabCtxId = tabId;
    const bd = $('tabCtxBackdrop');
    const menu = $('tabCtxMenu');
    if (!bd || !menu) return;
    const idx = state.tabs.indexOf(tab);
    const hasOthers = state.tabs.some((t) => t.id !== tabId && !t.is_pinned);
    const hasRight = state.tabs.slice(idx + 1).some((t) => !t.is_pinned);
    const canMute = !tab.is_home && !(tab.url || '').startsWith('dab://');

    menu.innerHTML = `
      <button type="button" class="tab-ctx-item" onclick="tabCtxAction('duplicate')">
        <span class="ctx-ico">${ph('copy', 14)}</span>
        <span class="ctx-label">Duplicate tab</span>
      </button>
      <button type="button" class="tab-ctx-item" onclick="tabCtxAction('pin')">
        <span class="ctx-ico">${ph('push-pin', 14)}</span>
        <span class="ctx-label">${tab.is_pinned ? 'Unpin tab' : 'Pin tab'}</span>
      </button>
      <button type="button" class="tab-ctx-item" ${canMute ? '' : 'disabled'} onclick="tabCtxAction('mute')">
        <span class="ctx-ico">${ph(tab.is_muted ? 'speaker-high' : 'speaker-simple-slash', 14)}</span>
        <span class="ctx-label">${tab.is_muted ? 'Unmute tab' : 'Mute tab'}</span>
      </button>
      <div class="tab-ctx-sep"></div>
      <button type="button" class="tab-ctx-item" onclick="tabCtxAction('close')">
        <span class="ctx-ico">${ph('x', 14)}</span>
        <span class="ctx-label">Close tab</span>
        <span class="ctx-key">Ctrl+W</span>
      </button>
      <button type="button" class="tab-ctx-item" ${hasOthers ? '' : 'disabled'} onclick="tabCtxAction('close_others')">
        <span class="ctx-ico">${ph('tabs', 14)}</span>
        <span class="ctx-label">Close other tabs</span>
      </button>
      <button type="button" class="tab-ctx-item" ${hasRight ? '' : 'disabled'} onclick="tabCtxAction('close_right')">
        <span class="ctx-ico">${ph('arrow-right', 14)}</span>
        <span class="ctx-label">Close tabs to the right</span>
      </button>
      <div class="tab-ctx-sep"></div>
      <button type="button" class="tab-ctx-item" onclick="tabCtxAction('reopen')">
        <span class="ctx-ico">${ph('arrow-counter-clockwise', 14)}</span>
        <span class="ctx-label">Reopen closed tab</span>
        <span class="ctx-key">Ctrl+Shift+T</span>
      </button>`;

    bd.classList.add('open');
    setOverlay(true);
    const mw = Math.max(210, menu.offsetWidth || 220);
    const mh = menu.offsetHeight || 240;
    menu.style.left = `${Math.max(6, Math.min(x, window.innerWidth - mw - 6))}px`;
    menu.style.top = `${Math.max(6, Math.min(y, window.innerHeight - mh - 6))}px`;
  }

  function closeTabCtxMenu() {
    const bd = $('tabCtxBackdrop');
    if (bd) bd.classList.remove('open');
    tabCtxId = null;
    setOverlay(false);
  }

  function tabCtxAction(action) {
    const id = tabCtxId;
    closeTabCtxMenu();
    if (!id && action !== 'reopen') return;
    switch (action) {
      case 'duplicate': send('duplicate_tab', { id }); break;
      case 'pin': send('toggle_pin_tab', { id }); break;
      case 'mute': send('toggle_tab_mute', { id }); break;
      case 'close': send('close_tab', { id }); break;
      case 'close_others': send('close_other_tabs', { id }); break;
      case 'close_right': send('close_tabs_to_right', { id }); break;
      case 'reopen': send('reopen_closed_tab'); break;
      default: break;
    }
  }

  function clearDragIndicators() {
    document.querySelectorAll('.tab.dragging, .tab.drop-left, .tab.drop-right').forEach((el) => {
      el.classList.remove('dragging', 'drop-left', 'drop-right');
    });
  }

  (function bindTabCtxAndDrag() {
    const list = $('tabList');
    if (!list) return;

    list.addEventListener('contextmenu', (e) => {
      const tab = e.target.closest('[data-tab-id]');
      if (!tab) return;
      e.preventDefault();
      e.stopPropagation();
      openTabCtxMenu(tab.dataset.tabId, e.clientX, e.clientY);
    });

    list.addEventListener('dragstart', (e) => {
      const tab = e.target.closest('[data-tab-id]');
      if (!tab) return;
      dragTabId = tab.dataset.tabId;
      tab.classList.add('dragging');
      try {
        e.dataTransfer.effectAllowed = 'move';
        e.dataTransfer.setData('text/plain', dragTabId);
      } catch (_) {}
    });

    list.addEventListener('dragover', (e) => {
      if (!dragTabId) return;
      const tab = e.target.closest('[data-tab-id]');
      if (!tab || tab.dataset.tabId === dragTabId) return;
      e.preventDefault();
      document.querySelectorAll('.tab.drop-left, .tab.drop-right').forEach((el) => {
        el.classList.remove('drop-left', 'drop-right');
      });
      const rect = tab.getBoundingClientRect();
      tab.classList.add(e.clientX < rect.left + rect.width / 2 ? 'drop-left' : 'drop-right');
    });

    list.addEventListener('drop', (e) => {
      if (!dragTabId || !lastState) return;
      const tab = e.target.closest('[data-tab-id]');
      if (!tab) { clearDragIndicators(); dragTabId = null; return; }
      e.preventDefault();
      const targetId = tab.dataset.tabId;
      const tabs = lastState.tabs || [];
      const fromIdx = tabs.findIndex((t) => t.id === dragTabId);
      const targetIdx = tabs.findIndex((t) => t.id === targetId);
      if (fromIdx >= 0 && targetIdx >= 0 && fromIdx !== targetIdx) {
        const rect = tab.getBoundingClientRect();
        const insertAfter = e.clientX >= rect.left + rect.width / 2;
        let toIdx = targetIdx + (insertAfter ? 1 : 0);
        if (fromIdx < toIdx) toIdx -= 1;
        send('move_tab', { id: dragTabId, to_index: toIdx });
      }
      clearDragIndicators();
      dragTabId = null;
    });

    list.addEventListener('dragend', () => {
      clearDragIndicators();
      dragTabId = null;
    });
  })();
"##;
