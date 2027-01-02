pub const SCRIPTS_OVERLAYS: &str = r##"
  /* ── Import from other browsers ──────────────────────────────────── */
  window.__dabShowBrowsers = function(browsers) {
    const list = $('browserList');
    if (!list) return;
    if (!browsers || !browsers.length) {
      list.innerHTML = `<div class="empty-state">
        <span class="glyph-box info lg">${ph('browsers', 20)}</span>
        <strong>No browser profiles found</strong>
        <span>Install Chrome, Edge, Brave, Vivaldi, Opera or Firefox and open it once so a local profile is created.</span>
      </div>`;
      return;
    }
    list.innerHTML = browsers.map((b) => {
      const caps = [b.has_bookmarks ? 'Bookmarks' : '', b.has_history ? 'History' : ''].filter(Boolean).join(' · ') || 'Profile';
      return `<div class="row-card">
        <span class="glyph-box brand">${ph('globe', 17)}</span>
        <div class="row-main">
          <span class="row-title">${escapeHtml(b.name)}</span>
          <span class="row-sub">Profile: ${escapeHtml(b.profile_name || 'Default')} · ${caps}</span>
        </div>
        <button class="pill-btn tonal sm" data-import-browser="${escapeAttr(b.id)}">Import</button>
      </div>`;
    }).join('');
  };

  window.__dabImportDone = function(summary) {
    const el = $('importStatus');
    if (!el) return;
    let text = `Imported ${summary.bookmarks_imported} bookmarks and ${summary.history_imported} history entries from ${summary.source_name}.`;
    if (summary.warnings && summary.warnings.length) text += ' ' + summary.warnings.join(' ');
    el.innerHTML = `${ph('check-circle', 15)}<span>${escapeHtml(text)}</span>`;
    el.classList.add('show');
    document.querySelectorAll('[data-import-browser]').forEach((btn) => {
      btn.disabled = false;
      btn.textContent = 'Import';
    });
  };

  function addQuickLink(e) {
    e.preventDefault();
    const title = $('qlTitle').value.trim();
    const url = $('qlUrl').value.trim();
    if (!url) return false;
    send('add_quick_link', { title, url });
    closeOverlays();
    return false;
  }

  /* ── Delegated events ─────────────────────────────────────────────── */
  $('tabList').addEventListener('click', (e) => {
    const muteBtn = e.target.closest('[data-mute-tab]');
    if (muteBtn) {
      e.stopPropagation();
      send('toggle_tab_mute', { id: muteBtn.dataset.muteTab });
      return;
    }
    const closeBtn = e.target.closest('[data-close-tab]');
    if (closeBtn) {
      e.stopPropagation();
      send('close_tab', { id: closeBtn.dataset.closeTab });
      return;
    }
    const tab = e.target.closest('[data-tab-id]');
    if (tab && lastState && tab.dataset.tabId !== lastState.active_tab_id) {
      send('switch_tab', { id: tab.dataset.tabId });
    }
  });
  $('tabList').addEventListener('mousedown', (e) => {
    if (e.button !== 1) return;
    const tab = e.target.closest('[data-tab-id]');
    if (tab) { e.preventDefault(); send('close_tab', { id: tab.dataset.tabId }); }
  });
  $('tabList').addEventListener('wheel', (e) => {
    if (Math.abs(e.deltaY) > Math.abs(e.deltaX)) {
      e.currentTarget.scrollLeft += e.deltaY;
      e.preventDefault();
    }
  }, { passive: false });

  $('homeView').addEventListener('click', (e) => {
    const row = e.target.closest('[data-open-url]');
    if (row) nav(row.dataset.openUrl);
  });

  $('quickLinks').addEventListener('click', (e) => {
    const rm = e.target.closest('[data-ql-remove]');
    if (rm) {
      e.stopPropagation();
      send('remove_quick_link', { id: rm.dataset.qlRemove });
      return;
    }
    const tile = e.target.closest('[data-ql-open]');
    if (tile && lastState) {
      const link = (lastState.quick_links || [])[Number(tile.dataset.qlOpen)];
      if (link) nav(link.url);
    }
  });

  $('libList').addEventListener('click', (e) => {
    const rm = e.target.closest('[data-lib-remove]');
    if (rm) {
      e.stopPropagation();
      if (rm.dataset.libType === 'bookmark') send('remove_bookmark', { url: rm.dataset.libRemove });
      else send('remove_history', { url: rm.dataset.libRemove });
      return;
    }
    const open = e.target.closest('[data-lib-open]');
    if (open) nav(open.dataset.libOpen);
  });

  $('browserList').addEventListener('click', (e) => {
    const btn = e.target.closest('[data-import-browser]');
    if (!btn) return;
    btn.disabled = true;
    btn.textContent = 'Importing…';
    send('import_browser', {
      browser_id: btn.dataset.importBrowser,
      bookmarks: $('impBookmarks').checked,
      history: $('impHistory').checked
    });
  });

  $('dlList').addEventListener('click', (e) => {
    const btn = e.target.closest('[data-dl-action]');
    if (!btn) {
      const row = e.target.closest('[data-dl-row-key]');
      if (row && typeof openInspector === 'function') openInspector(row.dataset.dlRowKey);
      return;
    }
    const action = btn.dataset.dlAction;
    const id = btn.dataset.id;
    if (action === 'details') {
      if (typeof openInspector === 'function') openInspector(btn.dataset.key);
      return;
    }
    if (action === 'cancel') send('cancel_download', { id });
    else if (action === 'remove') send('remove_download', { id });
    else if (action === 'open') send('open_downloaded_file', { id });
    else if (action === 'torrent-files') {
      if (typeof toggleTorrentFiles === 'function') toggleTorrentFiles(id);
    }
    else if (action === 'torrent-toggle') send('toggle_torrent', { id });
    else if (action === 'torrent-remove') {
      if (typeof showConfirm === 'function') {
        showConfirm({
          title: 'Remove torrent?',
          subtitle: 'Choose whether to keep downloaded files',
          icon: 'trash',
          tone: 'danger',
          danger: true,
          cancelLabel: 'Keep in list',
          confirmLabel: 'Remove & delete files',
          bodyHtml: `<p class="confirm-note">To remove only from the list without deleting files, use the button below.</p>
            <div style="margin-top:8px;"><button class="pill-btn tonal sm" type="button" onclick="send('remove_torrent',{id:'${escapeAttr(id)}',delete_files:false}); closeConfirm();">Remove from list only</button></div>`,
          onConfirm: () => send('remove_torrent', { id, delete_files: true })
        });
      } else {
        send('remove_torrent', { id, delete_files: false });
      }
    }
  });

  $('ytResult').addEventListener('click', (e) => {
    const btn = e.target.closest('[data-yt-index]');
    if (!btn || !ytData) return;
    const format = ytData.formats[Number(btn.dataset.ytIndex)];
    if (!format) return;
    if (format.kind === 'video_only' && typeof pickMatchingAudio === 'function') {
      const audio = pickMatchingAudio(format);
      if (audio) {
        send('start_muxed_download', {
          video_url: format.url,
          audio_url: audio.url,
          file_name: cleanMuxedName(format.file_name),
          video_id: ytData.video_id || null
        });
        btn.disabled = true;
        btn.innerHTML = `${ph('check', 14)} Queued`;
        return;
      }
    }
    send('start_download', {
      url: format.url,
      connections: 1,
      file_name: format.file_name,
      video_id: ytData.video_id || null
    });
    btn.disabled = true;
    btn.innerHTML = `${ph('check', 14)} Queued`;
  });

  /* ── Title bar drag + window controls ─────────────────────────────── */
  let dragCandidate = null;
  $('titlebar').addEventListener('mousedown', (e) => {
    if (e.button !== 0) return;
    if (e.target.closest('button, .tab, .window-controls')) return;
    dragCandidate = { x: e.screenX, y: e.screenY, dragging: false };
  });
  window.addEventListener('mousemove', (e) => {
    if (!dragCandidate || dragCandidate.dragging) return;
    if (Math.abs(e.screenX - dragCandidate.x) > 4 || Math.abs(e.screenY - dragCandidate.y) > 4) {
      dragCandidate.dragging = true;
      send('window_drag');
    }
  });
  window.addEventListener('mouseup', () => { dragCandidate = null; });
  $('titlebar').addEventListener('dblclick', (e) => {
    if (e.target.closest('button, .tab, .window-controls')) return;
    send('window_toggle_maximize');
  });
  window.addEventListener('resize', () => {
    if ($('downloadsModal').classList.contains('open')) syncDlSourceUi();
  });

  /* ── Keyboard shortcuts ───────────────────────────────────────────── */
  function focusOmnibox() {
    const omni = $('omnibox');
    omni.focus();
    omni.select();
  }

  function switchRelativeTab(delta) {
    const tabs = (lastState && lastState.tabs) || [];
    if (tabs.length < 2) return;
    let idx = tabs.findIndex((t) => t.id === lastState.active_tab_id);
    if (idx < 0) idx = 0;
    idx = (idx + delta + tabs.length) % tabs.length;
    send('switch_tab', { id: tabs[idx].id });
  }

  document.addEventListener('keydown', (e) => {
    const key = (e.key || '').toLowerCase();
    const target = e.target;
    const tag = (target && target.tagName) || '';
    const inField = tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || (target && target.isContentEditable);

    if (e.key === 'Escape') {
      if ($('downloadDossierModal')?.classList.contains('open')) {
        if ($('dossierPickerView') && !$('dossierPickerView').hidden) { closeDossierFilePicker(); return; }
        closeDossier();
        return;
      }
      if ($('confirmModal').classList.contains('open')) { closeConfirm(); return; }
      if ($('grabberBackdrop')?.classList.contains('open')) { closeGrabber(); return; }
      if ($('tabCtxBackdrop')?.classList.contains('open')) { closeTabCtxMenu(); return; }
      if ($('tabSearchBackdrop')?.classList.contains('open')) { closeTabSearch(); return; }
      if ($('engineBackdrop')?.classList.contains('open')) { closeEnginePicker(); return; }
      if ($('findBackdrop')?.classList.contains('open')) { closeFindBar(); return; }
      if ($('suggestBackdrop')?.classList.contains('open')) { closeOmniSuggest(); return; }
      if ($('dlInspector')?.classList.contains('open')) { closeInspector(); return; }
      if (document.querySelector('.modal-backdrop.open, .menu-backdrop.open')) { closeOverlays(); return; }
      if (document.activeElement === $('omnibox')) $('omnibox').blur();
      return;
    }
    if (inField) return;
    if (e.key === 'F11') { e.preventDefault(); send('window_toggle_fullscreen'); return; }
    if (e.key === 'F5') { e.preventDefault(); send('reload'); return; }
    if (e.ctrlKey && e.shiftKey && key === 'n') { e.preventDefault(); send('new_tab', { is_private: true }); return; }
    if (e.ctrlKey && e.shiftKey && key === 't') { e.preventDefault(); reopenClosedTab(); return; }
    if (e.ctrlKey && e.shiftKey && key === 'a') { e.preventDefault(); openTabSearch(); return; }
    if (e.ctrlKey && e.shiftKey && key === 'b') { e.preventDefault(); toggleBookmarksBar(); return; }
    if (e.ctrlKey && e.shiftKey && key === 'o') { e.preventDefault(); openLibrary('bookmarks'); return; }
    if (e.ctrlKey && e.shiftKey && e.key === 'Tab') { e.preventDefault(); switchRelativeTab(-1); return; }
    if (e.ctrlKey && e.key === 'Tab') { e.preventDefault(); switchRelativeTab(1); return; }
    if (e.ctrlKey && !e.shiftKey && !e.altKey && key >= '1' && key <= '9') {
      const tabs = (lastState && lastState.tabs) || [];
      const idx = key === '9' ? tabs.length - 1 : Number(key) - 1;
      if (tabs[idx]) { e.preventDefault(); send('switch_tab', { id: tabs[idx].id }); }
      return;
    }
    if (e.ctrlKey && !e.shiftKey && !e.altKey) {
      switch (key) {
        case 't': e.preventDefault(); send('new_tab', { is_private: false }); break;
        case 'w': e.preventDefault(); send('close_active_tab'); break;
        case 'l': case 'k': case 'e': e.preventDefault(); focusOmnibox(); break;
        case 'f': e.preventDefault(); openFindBar(); break;
        case '=': case '+': e.preventDefault(); adjustZoom(10); break;
        case '-': e.preventDefault(); adjustZoom(-10); break;
        case '0': e.preventDefault(); resetZoom(); break;
        case 'r': e.preventDefault(); send('reload'); break;
        case 'j': e.preventDefault(); openDownloads(); break;
        case 'd': e.preventDefault(); send('toggle_bookmark'); break;
        case 'h': e.preventDefault(); openLibrary('history'); break;
        case ',': e.preventDefault(); openSettingsFromMenu(); break;
        case 'p': e.preventDefault(); send('print_page'); break;
        default: break;
      }
      return;
    }
    if (e.altKey && e.key === 'ArrowLeft') { e.preventDefault(); send('back'); return; }
    if (e.altKey && e.key === 'ArrowRight') { e.preventDefault(); send('forward'); return; }
  });

  /* ── Live progress polling while the Download Manager is open ────── */
  let dlPollTick = 0;
  setInterval(() => {
    const m = $('downloadsModal');
    if (m && (m.classList.contains('open') || document.body.classList.contains('internal-active') && currentInternalUrl === 'dab://downloads')) {
      send('list_downloads');
      send('list_torrents');
      dlPollTick += 1;
      if (dlPollTick % 2 === 0 && typeof selectedDlKey === 'string' && selectedDlKey.startsWith('t:')) {
        send('list_torrent_files', { id: selectedDlKey.slice(2), silent: true });
      }
    }
  }, 500);

  document.addEventListener('wheel', (e) => {
    if (!e.ctrlKey) return;
    e.preventDefault();
    adjustZoom(e.deltaY < 0 ? 10 : -10);
  }, { passive: false });

  hydrateIcons();
  syncDlSourceUi();
  send('ready');
"##;
