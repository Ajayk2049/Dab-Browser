pub const SCRIPTS_DOWNLOADS: &str = r##"
  /* ── Unified Download Manager (links + torrents + YouTube) ───────── */
  let downloads = [];
  let torrents = [];
  let ytData = null;
  let ytLoading = false;
  let dlFilter = 'all';
  let dlSource = 'link';
  let lastDlJson = '';
  let lastTorrentJson = '';

  const DL_SOURCE_HINTS = {
    link: 'Paste a direct HTTP(S) file link. Downloads use parallel connections and save to your Downloads folder.',
    torrent: 'Add a magnet link, a .torrent URL, or a local .torrent path. Torrents download and seed in your torrents folder.',
    youtube: 'Fetch available video and audio streams from a YouTube link, then send any format to the Download Manager.'
  };

  const TORRENT_STATUS = {
    initializing: 'Initializing…', downloading: 'Downloading', seeding: 'Seeding',
    paused: 'Paused', error: 'Error'
  };

  let lastYtUrl = '';

  function isYouTubeVideoUrl(url) {
    const raw = String(url || '').trim();
    if (!raw) return false;
    try {
      const u = new URL(raw);
      const host = u.hostname.toLowerCase();
      if (host === 'youtu.be' || host.endsWith('.youtu.be')) {
        return u.pathname.length > 1;
      }
      if (host.includes('youtube.com') || host.includes('youtube-nocookie.com')) {
        if (u.pathname === '/watch' && u.searchParams.get('v')) return true;
        return /^\/(shorts|live|embed|v)\/[A-Za-z0-9_-]{6,}/.test(u.pathname);
      }
    } catch (_) {}
    return false;
  }

  function onDownloadsClick() {
    const stateUrl = lastState && !lastState.active_is_home ? (lastState.active_url || '') : '';
    const omniboxUrl = ($('omnibox') && $('omnibox').value) ? $('omnibox').value.trim() : '';
    const activeUrl = isYouTubeVideoUrl(stateUrl) ? stateUrl : (isYouTubeVideoUrl(omniboxUrl) ? omniboxUrl : '');
    if (activeUrl) {
      dlSource = 'youtube';
      openModal('downloadsModal');
      syncDlSourceUi();
      const input = $('ytUrl');
      if (input) input.value = activeUrl;
      if (lastYtUrl !== activeUrl || !ytData) {
        lastYtUrl = activeUrl;
        setYtLoading(true);
        send('yt_fetch', { url: activeUrl });
      } else {
        renderYt();
      }
      return;
    }
    openDownloads();
  }

  function openDownloads(source) {
    if (source) dlSource = source;
    if (typeof openInternalTab === 'function') {
      openInternalTab('dab://downloads');
      return;
    }
    openModal('downloadsModal');
  }

  function setDlSource(source) {
    if (!DL_SOURCE_HINTS[source]) return;
    dlSource = source;
    syncDlSourceUi();
    if (source === 'youtube' && ytData && !$('ytResult').classList.contains('show')) renderYt();
  }

  function syncDlSourceUi() {
    document.querySelectorAll('.dl-source-tab').forEach((btn) =>
      btn.classList.toggle('active', btn.dataset.dlSource === dlSource));
    const linkForm = $('dlLinkForm');
    const torrentForm = $('dlTorrentForm');
    const ytPanel = $('dlYtPanel');
    if (!linkForm) return;
    linkForm.hidden = dlSource !== 'link';
    torrentForm.hidden = dlSource !== 'torrent';
    ytPanel.hidden = dlSource !== 'youtube';
    $('dlSourceHint').textContent = DL_SOURCE_HINTS[dlSource] || '';
    const active = document.querySelector('.dl-source-tab.active');
    const rail = $('dlSourceRail');
    if (active && rail && active.offsetWidth > 0) {
      rail.style.width = active.offsetWidth + 'px';
      rail.style.transform = `translateX(${active.offsetLeft}px)`;
    }
  }

  function fileTypeInfo(name, kind, url) {
    if (kind === 'torrent') return { label: 'TOR', tone: 'info', kindLabel: 'Torrent' };
    if (/(youtube\.com|youtu\.be|googlevideo\.com)/i.test(url || '')) {
      return { label: 'YT', tone: 'danger', kindLabel: 'YouTube' };
    }
    const ext = (String(name || '').split('.').pop() || '').toLowerCase();
    const groups = {
      video: ['mp4', 'mkv', 'webm', 'mov', 'avi', 'm4v', 'ts'],
      audio: ['mp3', 'm4a', 'wav', 'flac', 'ogg', 'opus', 'aac'],
      archive: ['zip', 'rar', '7z', 'tar', 'gz', 'xz'],
      installer: ['apk', 'exe', 'msi', 'dmg', 'deb'],
      image: ['jpg', 'jpeg', 'png', 'gif', 'webp', 'svg', 'bmp'],
      doc: ['pdf', 'doc', 'docx', 'txt', 'xls', 'xlsx', 'ppt', 'pptx']
    };
    let tone = 'brand';
    if (groups.video.includes(ext)) tone = 'danger';
    else if (groups.audio.includes(ext)) tone = 'info';
    else if (groups.archive.includes(ext)) tone = 'warning';
    else if (groups.installer.includes(ext)) tone = 'success';
    else if (groups.image.includes(ext)) tone = 'success';
    else if (groups.doc.includes(ext)) tone = 'info';
    const label = ext && ext.length <= 4 ? ext.toUpperCase() : 'FILE';
    return { label, tone, kindLabel: 'Direct' };
  }

  function unifiedItems() {
    const list = [];
    downloads.forEach((d, i) => list.push({
      kind: 'download', key: 'd:' + d.id, id: d.id, name: d.file_name || 'Download',
      source: d.url || '', savePath: d.save_path || '', status: d.status || 'queued',
      downloaded: d.downloaded_bytes || 0, total: d.total_bytes || 0,
      speed: d.speed_bps || 0, connections: d.connections || 1,
      error: d.error || '', order: i
    }));
    torrents.forEach((t, i) => list.push({
      kind: 'torrent', key: 't:' + t.id, id: t.id, name: t.name || 'Torrent',
      source: t.source || '', savePath: t.save_dir || '', status: t.status || 'initializing',
      downloaded: t.downloaded_bytes || 0, total: t.total_bytes || 0,
      speed: t.download_bps || 0, upload: t.upload_bps || 0,
      peers: t.peers || 0, error: t.error || '', order: i
    }));
    const sort = (lastState && lastState.settings && lastState.settings.download_sort) || 'date';
    if (sort === 'name') list.sort((a, b) => a.name.localeCompare(b.name));
    else if (sort === 'size') list.sort((a, b) => (b.total || 0) - (a.total || 0));
    return list;
  }

  function isActiveItem(it) {
    if (it.kind === 'torrent') return it.status === 'initializing' || it.status === 'downloading';
    return it.status === 'queued' || it.status === 'downloading' || it.status === 'muxing';
  }
  function isDoneItem(it) {
    if (it.kind === 'torrent') return it.status === 'seeding';
    return it.status === 'completed';
  }
  function filterDownloads() {
    let all = unifiedItems();
    if (dlFilter === 'active') all = all.filter(isActiveItem);
    else if (dlFilter === 'done') all = all.filter(isDoneItem);
    const q = ($('dlSearch') && $('dlSearch').value || '').trim().toLowerCase();
    if (q) {
      all = all.filter((it) =>
        (it.name || '').toLowerCase().includes(q) ||
        (it.source || '').toLowerCase().includes(q));
    }
    return all;
  }

  function updateDownloadsSummary() {
    const sum = $('dlSummary');
    if (!sum) return;
    const all = unifiedItems();
    const activeCount = all.filter(isActiveItem).length;
    const doneCount = all.filter(isDoneItem).length;
    const total = all.length;
    sum.textContent = total === 0
      ? 'HTTP · BitTorrent · YouTube'
      : (activeCount > 0 ? `${activeCount} active · ${total} total` : `${total} item${total === 1 ? '' : 's'} · idle`);
    const setText = (id, v) => { const el = $(id); if (el) el.textContent = String(v); };
    setText('dlNavAllCount', total);
    setText('dlNavActiveCount', activeCount);
    setText('dlNavDoneCount', doneCount);
    const titles = { all: 'All downloads', active: 'Active downloads', done: 'Completed downloads' };
    setText('dlPaneTitle', titles[dlFilter] || 'All downloads');
    const chip = $('dlCountChip');
    if (chip) chip.textContent = `${filterDownloads().length} of ${total}`;
    if (lastState && $('dlPath')) $('dlPath').textContent = lastState.download_dir || '';
  }

  window.__dabShowDownloads = function(items) {
    const arr = Array.isArray(items) ? items : [];
    const json = JSON.stringify(arr);
    if (json === lastDlJson) return;
    downloads = arr;
    lastDlJson = json;
    afterDownloadDataChanged();
  };

  window.__dabShowTorrents = function(items) {
    const arr = Array.isArray(items) ? items : [];
    const json = JSON.stringify(arr);
    if (json === lastTorrentJson) return;
    torrents = arr;
    lastTorrentJson = json;
    afterDownloadDataChanged();
  };

  function afterDownloadDataChanged() {
    updateDownloadsSummary();
    renderDownloads();
  }

  function renderDownloads() {
    const list = $('dlList');
    if (!list) return;
    const all = unifiedItems();
    const filtered = filterDownloads();
    const chip = $('dlCountChip');
    if (chip) chip.textContent = `${filtered.length} of ${all.length}`;
    if (!filtered.length) {
      const title = all.length ? `No ${dlFilter} items` : 'Nothing in the queue yet';
      const note = all.length
        ? 'Switch the filter above to see the rest of your downloads.'
        : 'Paste a link, add a magnet or .torrent, or fetch a YouTube format above. Everything lands in this one queue.';
      list.innerHTML = `<div class="empty-state dl-empty">
        <span class="glyph-box brand lg">${ph('download-simple', 20)}</span>
        <strong>${title}</strong><span>${note}</span>
      </div>`;
      return;
    }
    list.innerHTML = `<div class="dl-list">${filtered.map(renderDlRow).join('')}</div>`;
  }

  function renderDlRow(it) {
    const total = it.total || 0;
    const pct = total > 0 ? Math.min(100, Math.round((it.downloaded / total) * 100))
      : (isDoneItem(it) ? 100 : 0);
    const ft = fileTypeInfo(it.name, it.kind, it.source);
    const isTorrent = it.kind === 'torrent';
    const active = isActiveItem(it);
    const completed = isDoneItem(it);
    const failed = it.status === 'failed' || it.status === 'cancelled' || it.status === 'error';
    const paused = it.status === 'paused';
    const cls = completed ? 'done' : failed ? 'fail' : paused ? 'paused' : '';
    let left = `${formatBytes(it.downloaded)}${total ? ' / ' + formatBytes(total) + ' · ' + pct + '%' : ''}`;
    let right;
    if (isTorrent) {
      if (it.status === 'downloading') {
        right = `↓ ${formatBytes(it.speed)}/s · ↑ ${formatBytes(it.upload)}/s · ${it.peers} peer${it.peers === 1 ? '' : 's'}`;
      } else if (it.status === 'seeding') {
        right = `Seeding · ↑ ${formatBytes(it.upload)}/s · ${it.peers} peer${it.peers === 1 ? '' : 's'}`;
      } else if (it.status === 'error') {
        right = it.error ? `Failed: ${it.error}` : 'Failed';
      } else {
        right = TORRENT_STATUS[it.status] || it.status;
      }
    } else if (it.status === 'downloading') {
      right = `${formatBytes(it.speed)}/s${it.connections > 1 ? ' · ' + it.connections + ' parts' : ''}`;
    } else if (it.status === 'muxing') {
      right = 'Muxing audio & video…';
    } else if (it.status === 'queued') {
      right = 'Queued';
    } else if (it.status === 'completed') {
      right = 'Completed';
    } else if (it.status === 'cancelled') {
      right = 'Cancelled';
    } else if (it.status === 'failed') {
      right = it.error ? `Failed: ${it.error}` : 'Failed';
    } else {
      right = it.status;
    }

    let actions = '';
    if (isTorrent) {
      const canToggle = ['initializing', 'downloading', 'seeding', 'paused'].includes(it.status);
      if (canToggle) {
        actions += `<button class="pill-btn sm" data-dl-action="torrent-files" data-id="${escapeAttr(it.id)}">Files</button>`;
        actions += `<button class="pill-btn sm" data-dl-action="torrent-toggle" data-id="${escapeAttr(it.id)}">${paused ? 'Resume' : 'Pause'}</button>`;
      }
      actions += `<button class="icon-btn xs subtle" title="Remove torrent" data-dl-action="torrent-remove" data-id="${escapeAttr(it.id)}">${ph('trash', 14)}</button>`;
    } else if (it.status === 'queued' || it.status === 'downloading') {
      actions += `<button class="pill-btn sm" data-dl-action="cancel" data-id="${escapeAttr(it.id)}">Cancel</button>`;
    } else {
      if (it.status === 'completed') {
        actions += `<button class="pill-btn tonal sm" data-dl-action="open" data-id="${escapeAttr(it.id)}">${ph('arrow-square-out', 13)} Open</button>`;
      }
      actions += `<button class="icon-btn xs subtle" title="Remove from list" data-dl-action="remove" data-id="${escapeAttr(it.id)}">${ph('trash', 14)}</button>`;
    }

    const sourceText = isTorrent
      ? (String(it.source || '').startsWith('magnet:') ? 'Magnet link' : (hostOf(it.source) || 'Torrent file'))
      : (hostOf(it.source) || it.source || '');
    return `<div class="dl-row ${failed ? 'failed' : ''}">
      <span class="glyph-box ext ${ft.tone}">${escapeHtml(ft.label)}</span>
      <div class="dl-main">
        <div class="dl-title-line">
          <span class="dl-title" title="${escapeAttr(it.name)}">${escapeHtml(it.name)}</span>
          <span class="dl-kind ${isTorrent ? 'info' : ft.kindLabel === 'YouTube' ? 'danger' : ''}">${ft.kindLabel}</span>
        </div>
        <div class="dl-sub" title="${escapeAttr(it.source)}">${escapeHtml(sourceText)}</div>
        <div class="progress"><div class="progress-bar ${cls}" style="width:${pct}%"></div></div>
        <div class="dl-meta"><span>${escapeHtml(left)}</span><span>${escapeHtml(right)}</span></div>
      </div>
      <div class="dl-actions">${actions}</div>
    </div>`;
  }

  function setDlFilter(filter) {
    dlFilter = filter;
    document.querySelectorAll('[data-dl-filter]').forEach((btn) =>
      btn.classList.toggle('active', btn.dataset.dlFilter === filter));
    updateDownloadsSummary();
    renderDownloads();
  }

  function startDownload(e) {
    e.preventDefault();
    const url = $('dlUrl').value.trim();
    const connections = parseInt($('dlConns').value, 10) || 8;
    if (!url) return false;
    send('start_download', { url, connections });
    $('dlUrl').value = '';
    return false;
  }

  function startTorrent(e) {
    e.preventDefault();
    const source = $('torrentInput').value.trim();
    if (!source) return false;
    send('add_torrent', { source });
    $('torrentInput').value = '';
    return false;
  }

  /* ── YouTube extraction panel ────────────────────────────────────── */
  function setYtLoading(on) {
    ytLoading = !!on;
    $('ytLoading').classList.toggle('show', ytLoading);
    $('ytFetchBtn').disabled = ytLoading;
    $('ytFetchLabel').textContent = ytLoading ? 'Fetching…' : 'Fetch formats';
    if (ytLoading) {
      $('ytError').classList.remove('show');
      $('ytResult').classList.remove('show');
      $('ytNote').style.display = '';
    }
  }

  function showYtError(message) {
    $('ytError').innerHTML = `${ph('warning-circle', 16)}<span>${escapeHtml(message)}</span>`;
    $('ytError').classList.add('show');
    $('ytResult').classList.remove('show');
    $('ytNote').style.display = '';
  }

  function fetchYt(e) {
    e.preventDefault();
    const url = $('ytUrl').value.trim();
    if (!url) return false;
    setYtLoading(true);
    send('yt_fetch', { url });
    return false;
  }

  window.__dabYtResult = function(payload) {
    const grabberActive = typeof grabberOpen !== 'undefined' && grabberOpen;
    const open = $('downloadsModal').classList.contains('open');
    setYtLoading(false);
    if (!payload || !payload.ok) {
      ytData = null;
      const message = (payload && payload.error) || 'Could not fetch video information. Check the link and try again.';
      if (grabberActive && typeof renderGrabber === 'function') {
        grabberLoading = false;
        grabberData = null;
        grabberError = message;
        renderGrabber();
        return;
      }
      if (open) showYtError(message);
      else window.__dabToast(message);
      return;
    }
    ytData = payload.video;
    if (grabberActive && typeof renderGrabber === 'function') {
      grabberLoading = false;
      grabberError = '';
      grabberData = payload.video;
      renderGrabber();
      return;
    }
    if (!open) openDownloads('youtube');
    else if (dlSource !== 'youtube') {
      dlSource = 'youtube';
      syncDlSourceUi();
    }
    renderYt();
  };

  function pickMatchingAudio(videoFmt) {
    if (!ytData || !Array.isArray(ytData.formats)) return null;
    const auds = ytData.formats.filter((f) => f.kind === 'audio');
    if (!auds.length) return null;
    const wantExt = String(videoFmt.container || '').toLowerCase() === 'webm' ? 'webm' : 'm4a';
    const matching = auds.filter((f) => String(f.container || '').toLowerCase() === wantExt);
    const pool = matching.length ? matching : auds;
    pool.sort((a, b) => (b.size_bytes || 0) - (a.size_bytes || 0));
    return pool[0];
  }

  function cleanMuxedName(name) {
    return String(name || 'video.mp4').replace(/\s*\(\d+p\s+video\s+only\)/i, '');
  }

  function renderYt() {
    if (!ytData) return;
    const formatIndex = new Map(ytData.formats.map((f, i) => [f, i]));
    const formatRow = (f, kind) => {
      const idx = formatIndex.get(f);
      const paired = kind === 'video_only' ? pickMatchingAudio(f) : null;
      const totalSize = (f.size_bytes || 0) + (paired && paired.size_bytes ? paired.size_bytes : 0);
      const label = f.label;
      const sub = [
        String(f.container || '').toUpperCase(),
        totalSize > 0 ? formatBytes(totalSize) : '',
        paired ? 'Auto-muxed' : ''
      ].filter(Boolean).join(' · ');
      const icon = kind === 'audio' ? 'headphones' : 'play-circle';
      const tone = kind === 'audio' ? 'info' : 'brand';
      return `<div class="yt-format-row">
        <span class="glyph-box ${tone}">${ph(icon, 15)}</span>
        <div class="yt-format-main">
          <div class="yt-format-label">${escapeHtml(label)}</div>
          <div class="yt-format-sub">${escapeHtml(sub)}</div>
        </div>
        <button class="pill-btn tonal sm" data-yt-index="${idx}">${ph('download-simple', 13)} Download</button>
      </div>`;
    };
    const vids = ytData.formats.filter((f) => f.kind === 'video');
    const videoOnly = ytData.formats.filter((f) => f.kind === 'video_only');
    const auds = ytData.formats.filter((f) => f.kind === 'audio');
    const allVideos = [...vids, ...videoOnly];
    const videoRows = allVideos.length
      ? `<div class="yt-format-list">${allVideos.map((f) => formatRow(f, f.kind)).join('')}</div>`
      : `<div class="yt-note">No video streams returned for this video.</div>`;
    const audioRows = auds.length
      ? `<div class="yt-group-title">Audio only</div><div class="yt-format-list">${auds.map((f) => formatRow(f, 'audio')).join('')}</div>`
      : '';
    const chipParts = [];
    if (allVideos.length) chipParts.push(`<span class="mini-tag brand">${allVideos.length} video</span>`);
    if (auds.length) chipParts.push(`<span class="mini-tag info">${auds.length} audio</span>`);
    $('ytResult').innerHTML = `
      <div class="yt-video-card">
        <div class="yt-thumb"><img src="${escapeAttr(ytData.thumbnail)}" alt="" onerror="this.parentElement.style.display='none'"></div>
        <div class="yt-meta">
          <h4>${escapeHtml(ytData.title)}</h4>
          <div class="yt-author">${escapeHtml(ytData.author)}</div>
          <div class="yt-tags">
            <span class="mini-tag">${ph('clock-counter-clockwise', 11)} ${formatDuration(ytData.duration_secs)}</span>
            ${chipParts.join('')}
          </div>
        </div>
      </div>
      <div class="yt-group-title">Video</div>
      ${videoRows}
      ${audioRows}
      <div class="yt-note">High-resolution video tracks are automatically paired with the best matching audio and muxed locally into a single playable file.</div>`;
    $('ytResult').classList.add('show');
    $('ytNote').style.display = 'none';
  }

  /* ── Confirmation dialog ─────────────────────────────────────────── */
  let pendingConfirm = null;

  function showConfirm(opts) {
    pendingConfirm = opts.onConfirm || null;
    $('confirmTitle').textContent = opts.title || 'Confirm';
    $('confirmSubtitle').textContent = opts.subtitle || '';
    $('confirmGlyph').className = 'modal-glyph ' + (opts.tone || 'warning');
    $('confirmGlyph').innerHTML = ph(opts.icon || 'warning-circle', 20);
    $('confirmBody').innerHTML = opts.bodyHtml || '';
    const ok = $('confirmOk');
    ok.textContent = opts.confirmLabel || 'Continue';
    ok.className = 'pill-btn ' + (opts.danger ? 'danger-solid' : 'primary');
    $('confirmCancel').textContent = opts.cancelLabel || 'Cancel';
    $('confirmModal').classList.add('open');
    setOverlay(true);
  }

  function dismissConfirm() {
    pendingConfirm = null;
    const modal = $('confirmModal');
    if (modal) modal.classList.remove('open');
  }

  function closeConfirm() {
    dismissConfirm();
    if (!document.querySelector('.modal-backdrop.open, .menu-backdrop.open')) setOverlay(false);
  }

  function confirmAccept() {
    const cb = pendingConfirm;
    dismissConfirm();
    if (!document.querySelector('.modal-backdrop.open, .menu-backdrop.open')) setOverlay(false);
    if (cb) { try { cb(); } catch (_) {} }
  }

  window.__dabConfirmDownload = function(payload) {
    if (!payload) return;
    if (payload.kind === 'torrent') {
      const source = String(payload.source || '');
      showConfirm({
        title: 'Add this torrent?',
        subtitle: 'Torrent & magnet confirmation is on',
        icon: 'magnet',
        tone: 'warning',
        cancelLabel: 'Cancel',
        confirmLabel: 'Add torrent',
        bodyHtml: `<div class="confirm-detail"><span>Source</span><code>${escapeHtml(source)}</code></div>
          <p class="confirm-note">Dab Browser will download and seed into your torrents folder. You can turn this prompt off in Settings → Controls → Downloads.</p>`,
        onConfirm: () => send('add_torrent', { source, force: true })
      });
      return;
    }
    const url = String(payload.url || '');
    const connections = Number(payload.connections) || 8;
    const fileName = payload.file_name ? String(payload.file_name) : '';
    const detail = [
      `<div class="confirm-detail"><span>Link</span><code>${escapeHtml(url)}</code></div>`,
      fileName ? `<div class="confirm-detail"><span>File name</span><code>${escapeHtml(fileName)}</code></div>` : '',
      `<div class="confirm-detail"><span>Connections</span><span class="confirm-value">${connections} parallel part${connections === 1 ? '' : 's'}</span></div>`
    ].join('');
    const videoId = payload.video_id ? String(payload.video_id) : null;
    showConfirm({
      title: 'Start this download?',
      subtitle: 'Direct download confirmation is on',
      icon: 'download-simple',
      tone: 'brand',
      confirmLabel: 'Start download',
      bodyHtml: `${detail}<p class="confirm-note">Files are saved to your Downloads folder. Turn this prompt off in Settings → Controls → Downloads.</p>`,
      onConfirm: () => send('start_download', { url, connections, file_name: fileName || null, video_id: videoId, force: true })
    });
  };

  window.__dabExternalLinkPrompt = function(url) {
    const target = String(url || '');
    showConfirm({
      title: 'Open in another app?',
      subtitle: 'External app link',
      icon: 'arrow-square-out',
      tone: 'warning',
      cancelLabel: 'Stay in browser',
      confirmLabel: 'Open app',
      bodyHtml: `<div class="confirm-detail"><span>Link</span><code>${escapeHtml(target)}</code></div>
        <p class="confirm-note">This link wants to leave Dab Browser and hand off to an app on Windows. You can change this in Settings → Controls → App links.</p>`,
      onConfirm: () => send('open_external_link', { url: target })
    });
  };
"##;
