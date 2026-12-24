pub const SCRIPTS_PAGES: &str = r##"
  /* ── Chrome-Style Internal Browser Tabs (`dab://*`) ────────────────── */
  let currentInternalUrl = '';
  const openTorrentFiles = {};

  function openInternalTab(url) {
    closeOverlays();
    if (typeof closeGrabber === 'function') closeGrabber();
    send('open_internal_tab', { url });
  }

  function syncInternalPageView(state) {
    const url = (state && state.active_url) || '';
    const isInternal = url.startsWith('dab://') && url !== 'dab://home';
    document.body.classList.toggle('internal-active', isInternal);

    const mountMap = {
      'dab://downloads': 'downloadsModal',
      'dab://settings': 'settingsModal',
      'dab://bookmarks': 'libraryModal',
      'dab://history': 'libraryModal',
    };
    const allIds = ['downloadsModal', 'settingsModal', 'libraryModal'];
    const targetId = isInternal ? mountMap[url] : null;
    const host = $('internalPageHost');

    allIds.forEach((id) => {
      const el = $(id);
      if (!el) return;
      if (id === targetId && host) {
        if (el.parentElement !== host) host.appendChild(el);
        el.classList.add('internal-tab-mounted', 'open');
      } else {
        el.classList.remove('internal-tab-mounted');
        if (el.parentElement === host) {
          document.body.appendChild(el);
          el.classList.remove('open');
        }
      }
    });

    if (isInternal && url !== currentInternalUrl) {
      if (url === 'dab://downloads') {
        if (typeof syncDlSourceUi === 'function') syncDlSourceUi();
        if (typeof updateDownloadsSummary === 'function') updateDownloadsSummary();
        if (typeof renderDownloads === 'function') renderDownloads();
        send('list_downloads');
        send('list_torrents');
      } else if (url === 'dab://settings') {
        if (typeof renderSettingsAll === 'function') renderSettingsAll();
      } else if (url === 'dab://bookmarks') {
        currentLibraryTab = 'bookmarks';
        if ($('libSearch')) $('libSearch').value = '';
        if (typeof renderLibrary === 'function') renderLibrary();
      } else if (url === 'dab://history') {
        currentLibraryTab = 'history';
        if ($('libSearch')) $('libSearch').value = '';
        if (typeof renderLibrary === 'function') renderLibrary();
      }
    }
    currentInternalUrl = isInternal ? url : '';
  }

  /* ── Torrent file list + delete-files hooks (dab-torrent backend) ───── */
  window.__dabShowTorrentFiles = function(payload) {
    if (!payload || !payload.id) return;
    openTorrentFiles[payload.id] = Array.isArray(payload.files) ? payload.files : [];
    if (typeof renderInspector === 'function' && typeof selectedDlKey !== 'undefined' && selectedDlKey === 't:' + payload.id) {
      renderInspector();
      return;
    }
    renderTorrentFilesInline(payload.id);
  };

  function toggleTorrentFiles(id) {
    if (openTorrentFiles[id]) {
      delete openTorrentFiles[id];
      const box = document.querySelector(`[data-tfiles-for="${CSS.escape(id)}"]`);
      if (box) box.remove();
      return;
    }
    send('list_torrent_files', { id });
  }

  function renderTorrentFilesInline(id) {
    const files = openTorrentFiles[id];
    const row = document.querySelector(`[data-dl-action="torrent-toggle"][data-id="${CSS.escape(id)}"]`)?.closest('.dl-row');
    if (!row || !files) return;
    let panel = row.querySelector(`[data-tfiles-for="${CSS.escape(id)}"]`);
    if (!panel) {
      panel = document.createElement('div');
      panel.className = 'torrent-files-panel';
      panel.dataset.tfilesFor = id;
      row.querySelector('.dl-main')?.appendChild(panel);
    }
    if (!files.length) {
      panel.innerHTML = '<div class="dl-sub">Metadata still loading…</div>';
      return;
    }
    panel.innerHTML = files.map((f) => {
      const total = Number(f.size_bytes) || 0;
      const got = Number(f.downloaded_bytes) || 0;
      const pct = total > 0 ? Math.min(100, (got / total) * 100) : 0;
      const done = total > 0 && got >= total;
      return `<div class="torrent-file-row">
        <input type="checkbox" ${f.selected ? 'checked' : ''} data-tfile-check="${escapeAttr(id)}" data-tfile-idx="${f.index}">
        <div class="torrent-file-main">
          <span class="torrent-file-name" title="${escapeAttr(f.name)}">${escapeHtml(f.name)}</span>
          <div class="torrent-file-prog">
            <div class="tfile-bar"><span style="width:${pct.toFixed(1)}%"></span></div>
            <span class="torrent-file-size">${formatBytes(got)} / ${formatBytes(total)} · ${Math.round(pct)}%</span>
          </div>
        </div>
        ${done ? `<button class="pill-btn tonal sm" type="button" data-tfile-open="${escapeAttr(id)}" data-tfile-idx="${f.index}">Open</button>` : ''}
      </div>`;
    }).join('');
  }

  document.addEventListener('change', (e) => {
    const cb = e.target.closest('[data-tfile-check]');
    if (!cb) return;
    const id = cb.dataset.tfileCheck;
    const checks = Array.from(document.querySelectorAll(`[data-tfile-check="${CSS.escape(id)}"]`));
    const indices = checks.filter((c) => c.checked).map((c) => Number(c.dataset.tfileIdx));
    if (openTorrentFiles[id]) {
      const set = new Set(indices);
      openTorrentFiles[id].forEach((f) => { f.selected = set.has(f.index); });
    }
    send('set_torrent_files', { id, file_indices: indices });
  });

  document.addEventListener('click', (e) => {
    const openBtn = e.target.closest('[data-tfile-open]');
    if (openBtn) {
      send('open_torrent_file', { id: openBtn.dataset.tfileOpen, file_index: Number(openBtn.dataset.tfileIdx) });
    }
  });
"##;
