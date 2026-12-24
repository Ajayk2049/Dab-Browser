pub const SCRIPTS_DOWNLOADS_TABLE: &str = r##"
  /* ── Tabular Date-Grouped Download List + Slide-Over Details Inspector ─ */
  const dlTimings = {};
  let selectedDlKey = '';
  let dlAddPanelOpen = false;
  let inspectorUrlExpanded = false;

  function isYtDownload(it) {
    return /(youtube\.com|youtu\.be|googlevideo\.com)/i.test(it.source || '');
  }

  function monoIconForItem(it) {
    if (it.kind === 'torrent') return 'magnet';
    if (isYtDownload(it)) return 'youtube-logo';
    const ext = (String(it.name || '').split('.').pop() || '').toLowerCase();
    if (['mp4', 'mkv', 'webm', 'mov', 'avi', 'm4v', 'ts'].includes(ext)) return 'file-video';
    if (['mp3', 'm4a', 'wav', 'flac', 'ogg', 'opus', 'aac'].includes(ext)) return 'file-audio';
    if (['zip', 'rar', '7z', 'tar', 'gz', 'xz'].includes(ext)) return 'file-archive';
    if (['pdf', 'doc', 'docx', 'txt', 'xls', 'xlsx', 'ppt', 'pptx'].includes(ext)) return 'file-text';
    if (['jpg', 'jpeg', 'png', 'gif', 'webp', 'svg', 'bmp'].includes(ext)) return 'file-image';
    if (['exe', 'msi', 'apk', 'dmg', 'deb'].includes(ext)) return 'package';
    return 'file';
  }

  function fileTypeLabel(it) {
    if (it.kind === 'torrent') return 'BitTorrent';
    const ext = (String(it.name || '').split('.').pop() || '').toLowerCase();
    const prefix = isYtDownload(it) ? 'YouTube · ' : '';
    const map = {
      mp4: 'MP4 Video', webm: 'WebM Video', mkv: 'MKV Video', mov: 'MOV Video',
      m4a: 'M4A Audio', mp3: 'MP3 Audio', opus: 'Opus Audio', flac: 'FLAC Audio',
      zip: 'ZIP Archive', rar: 'RAR Archive', '7z': '7Z Archive',
      pdf: 'PDF Document', exe: 'Windows Installer', msi: 'MSI Installer', apk: 'Android APK',
    };
    return prefix + (map[ext] || (ext ? `${ext.toUpperCase()} File` : 'File'));
  }

  function trackItemTiming(it) {
    const now = Date.now();
    let t = dlTimings[it.key];
    if (!t) { t = { startedAt: now, finishedAt: null }; dlTimings[it.key] = t; }
    const done = it.status === 'completed' || it.status === 'seeding';
    if (done && !t.finishedAt) t.finishedAt = now;
    if (!done && t.finishedAt) t.finishedAt = null;
    return t;
  }

  function dateGroupLabel(ts) {
    const d = new Date(ts), today = new Date();
    const startOf = (x) => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime();
    const diff = Math.round((startOf(today) - startOf(d)) / 86400000);
    if (diff <= 0) return 'Today';
    if (diff === 1) return 'Yesterday';
    return d.toLocaleDateString('en-GB', { day: '2-digit', month: 'short', year: 'numeric' });
  }

  function formatTimestamp(ts) {
    if (!ts) return '—';
    return `${dateGroupLabel(ts)} · ${new Date(ts).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', second: '2-digit' })}`;
  }

  function formatEtaOrTaken(it, timing) {
    if (it.status === 'downloading' || it.status === 'initializing') {
      return (it.total > 0 && it.speed > 0 && it.downloaded < it.total)
        ? formatDuration((it.total - it.downloaded) / it.speed) : '—';
    }
    return timing && timing.finishedAt ? formatDuration(Math.max(1, (timing.finishedAt - timing.startedAt) / 1000)) : '—';
  }

  function statusLabelFor(it) {
    const map = { queued: 'Queued', initializing: 'Starting', downloading: 'Downloading', muxing: 'Muxing', seeding: 'Seeding', completed: 'Completed', paused: 'Paused', cancelled: 'Cancelled', failed: 'Failed', error: 'Error' };
    return map[it.status] || it.status || '—';
  }

  function toggleDlAddPanel(source) {
    const panel = $('dlSourcePanel');
    if (!panel) return;
    if (dlAddPanelOpen && dlSource === source) {
      dlAddPanelOpen = false;
      panel.hidden = true;
      document.querySelectorAll('.dl-source-pill').forEach((b) => b.classList.remove('active'));
      return;
    }
    dlAddPanelOpen = true;
    panel.hidden = false;
    setDlSource(source);
    document.querySelectorAll('.dl-source-pill').forEach((b) => b.classList.toggle('active', b.dataset.dlSource === source));
  }

  window.renderDownloads = function() {
    const list = $('dlList');
    if (!list) return;
    const all = unifiedItems();
    all.forEach(trackItemTiming);
    const items = filterDownloads();
    if (!items.length) {
      list.innerHTML = `<div class="empty-state"><span class="dl-top-ico">${ph('download-simple', 18)}</span><strong>${all.length ? 'No matching downloads' : 'No downloads yet'}</strong><span>${all.length ? 'Try a different filter or search query.' : 'Use Link, Torrent, or YouTube above — or tap the toolbar grabber on a media page.'}</span></div>`;
      if (selectedDlKey) renderInspector();
      return;
    }
    const head = `<div class="dl-tbl-head"><span>Name</span><span>Status</span><span>Progress</span><span>Size</span><span>Down</span><span class="dl-hide-md">Up</span><span class="dl-hide-md">ETA / Time</span><span style="text-align:right">Actions</span></div>`;
    const groups = new Map();
    items.forEach((it) => {
      const lbl = dateGroupLabel(trackItemTiming(it).startedAt);
      if (!groups.has(lbl)) groups.set(lbl, []);
      groups.get(lbl).push(it);
    });
    let html = head;
    for (const [label, rows] of groups.entries()) {
      html += `<div class="dl-date-hdr">${escapeHtml(label)}</div>` + rows.map(renderTableRow).join('');
    }
    list.innerHTML = html;
    if (selectedDlKey) renderInspector();
  };

  function renderTableRow(it) {
    const timing = trackItemTiming(it);
    const pct = it.total > 0 ? Math.min(100, Math.round((it.downloaded / it.total) * 100)) : (it.status === 'completed' || it.status === 'seeding' ? 100 : 0);
    const sizeText = it.total > 0 ? `${formatBytes(it.downloaded)} / ${formatBytes(it.total)}` : formatBytes(it.downloaded);
    const downText = (it.status === 'downloading' || it.status === 'initializing') && it.speed > 0 ? `${formatBytes(it.speed)}/s` : '—';
    const upText = it.kind === 'torrent' && it.upload > 0 ? `${formatBytes(it.upload)}/s` : '—';
    const sel = selectedDlKey === it.key ? 'selected' : '';
    let acts = `<button class="icon-btn xs subtle" title="Toggle details" data-dl-action="details" data-key="${escapeAttr(it.key)}">${ph('info', 14)}</button>`;
    if (it.kind === 'torrent') {
      acts += `<button class="icon-btn xs subtle" title="${it.status === 'paused' ? 'Resume' : 'Pause'}" data-dl-action="torrent-toggle" data-id="${escapeAttr(it.id)}">${ph(it.status === 'paused' ? 'play' : 'pause', 14)}</button><button class="icon-btn xs subtle" title="Remove" data-dl-action="torrent-remove" data-id="${escapeAttr(it.id)}">${ph('trash', 14)}</button>`;
    } else if (it.status === 'queued' || it.status === 'downloading') {
      acts += `<button class="icon-btn xs subtle" title="Cancel" data-dl-action="cancel" data-id="${escapeAttr(it.id)}">${ph('x', 14)}</button>`;
    } else {
      if (it.status === 'completed') acts += `<button class="icon-btn xs subtle" title="Open" data-dl-action="open" data-id="${escapeAttr(it.id)}">${ph('arrow-square-out', 14)}</button>`;
      acts += `<button class="icon-btn xs subtle" title="Remove" data-dl-action="remove" data-id="${escapeAttr(it.id)}">${ph('trash', 14)}</button>`;
    }
    return `<div class="dl-tbl-row ${sel}" data-dl-row-key="${escapeAttr(it.key)}">
      <div class="dl-col-name"><span class="dl-mono-ico">${ph(monoIconForItem(it), 15)}</span><div class="dl-name-stack"><div class="dl-name-title" title="${escapeAttr(it.name)}">${escapeHtml(it.name)}</div><div class="dl-name-sub">${escapeHtml(hostOf(it.source) || (it.kind === 'torrent' ? 'BitTorrent' : 'Direct'))}</div></div></div>
      <span class="dl-status-label">${escapeHtml(statusLabelFor(it))}</span>
      <div class="dl-prog-col"><div class="dl-mini-bar"><span style="width:${pct}%"></span></div><span class="dl-prog-pct">${it.total > 0 || pct === 100 ? pct + '%' : '—'}</span></div>
      <span class="dl-cell-mono">${escapeHtml(sizeText)}</span>
      <span class="dl-cell-mono ${downText === '—' ? 'dl-cell-muted' : ''}">${escapeHtml(downText)}</span>
      <span class="dl-cell-mono dl-hide-md ${upText === '—' ? 'dl-cell-muted' : ''}">${escapeHtml(upText)}</span>
      <span class="dl-cell-mono dl-hide-md">${escapeHtml(formatEtaOrTaken(it, timing))}</span>
      <div class="dl-tbl-actions">${acts}</div>
    </div>`;
  }

  function openInspector(key) {
    if (selectedDlKey === key && $('dlInspector')?.classList.contains('open')) {
      closeInspector();
      return;
    }
    inspectorUrlExpanded = false;
    selectedDlKey = key;
    $('dlInspector')?.classList.add('open');
    renderInspector();
    const item = unifiedItems().find((x) => x.key === key);
    if (item && item.kind === 'torrent') send('list_torrent_files', { id: item.id });
    renderDownloads();
  }

  function closeInspector() {
    selectedDlKey = '';
    inspectorUrlExpanded = false;
    $('dlInspector')?.classList.remove('open');
    document.querySelectorAll('.dl-tbl-row.selected').forEach((r) => r.classList.remove('selected'));
  }

  function copyText(text, label) {
    if (!text) return;
    const legacy = () => {
      try {
        const ta = document.createElement('textarea');
        ta.value = String(text);
        ta.style.cssText = 'position:fixed;left:-9999px;top:0;opacity:0';
        document.body.appendChild(ta);
        ta.focus();
        ta.select();
        const ok = document.execCommand('copy');
        ta.remove();
        window.__dabToast?.(ok ? `${label} copied` : 'Could not copy');
      } catch (_) {
        window.__dabToast?.('Could not copy');
      }
    };
    if (window.isSecureContext && navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(String(text))
        .then(() => window.__dabToast?.(`${label} copied`))
        .catch(legacy);
    } else {
      legacy();
    }
  }

  function copyInspectorLink() {
    const it = unifiedItems().find((x) => x.key === selectedDlKey);
    if (it && it.source) copyText(it.source, 'Link');
  }

  function copyInspectorError() {
    const it = unifiedItems().find((x) => x.key === selectedDlKey);
    if (it && it.error) copyText(it.error, 'Error');
  }

  function toggleInspectorUrl() {
    inspectorUrlExpanded = !inspectorUrlExpanded;
    renderInspector();
  }

  function renderInspector() {
    const body = $('dlInspBody');
    if (!body) return;
    const it = unifiedItems().find((x) => x.key === selectedDlKey);
    if (!it) { closeInspector(); return; }
    const timing = trackItemTiming(it);
    $('dlInspTitle').textContent = it.name;
    $('dlInspSub').textContent = fileTypeLabel(it);
    const savedTo = it.savePath || (lastState ? (it.kind === 'torrent' ? lastState.torrent_dir : lastState.download_dir) : '') || '—';
    const urlHtml = `<div class="dl-insp-url-wrap"><div class="dl-insp-url ${inspectorUrlExpanded ? '' : 'clamped'}">${escapeHtml(it.source || '—')}</div><div class="dl-insp-url-btns"><button class="dl-inline-btn" type="button" onclick="toggleInspectorUrl()">${inspectorUrlExpanded ? 'Less' : '...'}</button><button class="dl-inline-btn" type="button" onclick="copyInspectorLink()">${ph('copy', 11)} Copy</button></div></div>`;
    const meta = [
      ['Saved to', escapeHtml(savedTo)],
      ['Link', urlHtml],
      ['File type', escapeHtml(fileTypeLabel(it))],
      [it.kind === 'torrent' ? 'Peers' : 'Threads', escapeHtml(String(it.kind === 'torrent' ? (it.peers || 0) : (it.connections || 1)))],
      ['Added', escapeHtml(formatTimestamp(timing.startedAt))],
      ['Completed', escapeHtml(formatTimestamp(timing.finishedAt))],
    ];
    if (it.error) {
      meta.push([
        'Error',
        `<div class="dl-insp-url-wrap"><div class="dl-insp-url">${escapeHtml(it.error)}</div><div class="dl-insp-url-btns"><button class="dl-inline-btn" type="button" onclick="copyInspectorError()">${ph('copy', 11)} Copy</button></div></div>`
      ]);
    }

    let acts = '';
    if (it.kind === 'torrent') {
      acts += `<button class="pill-btn sm" data-dl-action="torrent-toggle" data-id="${escapeAttr(it.id)}">${it.status === 'paused' ? 'Resume' : 'Pause'}</button><button class="pill-btn sm" onclick="send('open_torrents_dir')">Open folder</button><button class="pill-btn sm" data-dl-action="torrent-remove" data-id="${escapeAttr(it.id)}">Remove</button>`;
    } else {
      if (it.status === 'completed') acts += `<button class="pill-btn primary sm" data-dl-action="open" data-id="${escapeAttr(it.id)}">Open file</button>`;
      if (it.status === 'downloading' || it.status === 'queued') acts += `<button class="pill-btn sm" data-dl-action="cancel" data-id="${escapeAttr(it.id)}">Cancel</button>`;
      acts += `<button class="pill-btn sm" onclick="send('open_downloads_dir')">Open folder</button><button class="pill-btn sm" data-dl-action="remove" data-id="${escapeAttr(it.id)}">Remove</button>`;
    }

    const tfiles = it.kind === 'torrent' && typeof openTorrentFiles !== 'undefined' && openTorrentFiles[it.id]
      ? `<div class="dl-date-hdr">Files (${openTorrentFiles[it.id].length})</div><div class="torrent-files-panel">${openTorrentFiles[it.id].map((f) => {
          const total = Number(f.size_bytes) || 0;
          const got = Number(f.downloaded_bytes) || 0;
          const pct = total > 0 ? Math.min(100, (got / total) * 100) : 0;
          const done = total > 0 && got >= total;
          return `<div class="torrent-file-row">
            <input type="checkbox" ${f.selected ? 'checked' : ''} data-tfile-check="${escapeAttr(it.id)}" data-tfile-idx="${f.index}">
            <div class="torrent-file-main">
              <span class="torrent-file-name" title="${escapeAttr(f.name)}">${escapeHtml(f.name)}</span>
              <div class="torrent-file-prog">
                <div class="tfile-bar"><span style="width:${pct.toFixed(1)}%"></span></div>
                <span class="torrent-file-size">${formatBytes(got)} / ${formatBytes(total)} · ${Math.round(pct)}%</span>
              </div>
            </div>
            ${done ? `<button class="pill-btn tonal sm" type="button" data-tfile-open="${escapeAttr(it.id)}" data-tfile-idx="${f.index}">Open</button>` : ''}
          </div>`;
        }).join('')}</div>`
      : '';
    body.innerHTML = `<div class="dl-insp-grid">${meta.map(([k, v]) => `<div class="dl-insp-k">${escapeHtml(k)}</div><div class="dl-insp-v">${v}</div>`).join('')}</div><div class="dl-insp-actions">${acts}</div>${tfiles}`;
  }
"##;
