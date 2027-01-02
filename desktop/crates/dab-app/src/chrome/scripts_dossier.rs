pub const SCRIPTS_DOSSIER: &str = r##"
  /* ── Bottom-right Download Dossier confirmation sheet ────────────── */
  let dossierState = null;
  let dossierProbeTimer = null;
  let dossierPathCopiedTimer = null;
  let dossierLinkCopiedTimer = null;

  function dossierInferName(url, isTorrent) {
    const raw = String(url || '').trim();
    if (isTorrent && raw.toLowerCase().startsWith('magnet:')) {
      const m = /[?&]dn=([^&]+)/i.exec(raw);
      if (m && m[1]) {
        try { return decodeURIComponent(m[1].replace(/\+/g, ' ')); } catch (_) {}
      }
      return 'Magnet torrent';
    }
    try {
      const u = new URL(raw);
      const last = decodeURIComponent((u.pathname.split('/').pop() || '').trim());
      if (last && last !== '/') return last;
    } catch (_) {}
    const clean = raw.split('?')[0].split('#')[0];
    const seg = clean.split('/').pop();
    return seg || (isTorrent ? 'Torrent download' : 'Untitled download');
  }

  function dossierSplitExt(name, isTorrent) {
    if (isTorrent) return { base: name.replace(/\.torrent$/i, '') || name, ext: 'torrent' };
    const t = String(name || '').trim();
    const dot = t.lastIndexOf('.');
    if (dot > 0 && dot < t.length - 1) {
      const ext = t.slice(dot + 1).toLowerCase();
      if (/^[a-z0-9]{1,6}$/.test(ext)) return { base: t.slice(0, dot), ext };
    }
    return { base: t || 'Untitled download', ext: 'bin' };
  }

  function dossierIconFor(ext, isTorrent, url, videoId) {
    if (isTorrent) return 'magnet';
    const yt = !!videoId || /(youtube\.com|youtu\.be|googlevideo\.com)/i.test(url || '');
    if (['mp4', 'mkv', 'webm', 'avi', 'mov', 'm4v', 'ts', 'm3u8', 'mpd'].includes(ext)) {
      return yt ? 'youtube-logo' : 'play-circle';
    }
    if (['mp3', 'm4a', 'aac', 'flac', 'wav', 'ogg', 'opus'].includes(ext)) return 'headphones';
    if (['zip', 'rar', '7z', 'tar', 'gz', 'xz'].includes(ext)) return 'archive';
    if (ext === 'pdf') return 'file-pdf';
    if (['doc', 'docx', 'txt', 'md', 'csv', 'epub'].includes(ext)) return 'file';
    return 'file-arrow-down';
  }

  function dossierCopyFallback(text, btnId, timerKey) {
    if (!text) return;
    if (typeof copyText === 'function') {
      copyText(text, 'Copied');
    } else if (typeof fallbackCopy === 'function') {
      fallbackCopy(text);
    }
    const btn = $(btnId);
    if (btn) btn.innerHTML = ph('check-circle', 15);
    if (timerKey === 'path') {
      clearTimeout(dossierPathCopiedTimer);
      dossierPathCopiedTimer = setTimeout(() => {
        const el = $(btnId);
        if (el) el.innerHTML = ph('copy', 15);
      }, 1500);
    } else {
      clearTimeout(dossierLinkCopiedTimer);
      dossierLinkCopiedTimer = setTimeout(() => {
        const el = $(btnId);
        if (el) el.innerHTML = ph('copy', 15);
      }, 1500);
    }
  }

  function dossierSyncHeader() {
    if (!dossierState) return;
    const isTorrent = dossierState.kind === 'torrent';
    const rawName = isTorrent
      ? dossierState.fileName
      : (($('dossierNameInput') && $('dossierNameInput').value.trim()) || dossierState.fileName);
    const { base, ext } = dossierSplitExt(rawName, isTorrent);
    dossierState.ext = ext;
    const titleEl = $('dossierTitle');
    if (titleEl) {
      titleEl.innerHTML = `${escapeHtml(base)}${!isTorrent && ext && ext !== 'bin' ? `<span class="dossier-ext">.${escapeHtml(ext)}</span>` : ''}`;
    }
    const icoEl = $('dossierFileIco');
    if (icoEl) icoEl.innerHTML = ph(dossierIconFor(ext, isTorrent, dossierState.url, dossierState.videoId), 23);
    const pill = $('dossierExtPill');
    if (pill) pill.textContent = ext;
    const typeVal = $('dossierTypeVal');
    const typeSub = $('dossierTypeSub');
    if (typeVal) typeVal.textContent = isTorrent ? 'TORRENT' : ext.toUpperCase();
    if (typeSub) {
      if (isTorrent) typeSub.textContent = /^magnet:/i.test(dossierState.url) ? 'MAGNET' : 'TORRENT';
      else if (dossierState.videoId) typeSub.textContent = 'YOUTUBE';
      else typeSub.textContent = 'DIRECT';
    }
  }

  function dossierRenderDisk(avail, total) {
    const fill = $('dossierDiskFill');
    const freeEl = $('dossierDiskFree');
    const usedEl = $('dossierDiskUsed');
    if (total && total > 0 && typeof avail === 'number') {
      const usedFrac = Math.max(0, Math.min(1, 1 - avail / total));
      if (fill) fill.style.width = `${(usedFrac * 100).toFixed(1)}%`;
      if (freeEl) freeEl.textContent = `${formatBytes(avail)} free`;
      if (usedEl) usedEl.textContent = `${Math.round(usedFrac * 100)}% used`;
    } else {
      if (fill) fill.style.width = '0%';
      if (freeEl) freeEl.textContent = 'Storage ready';
      if (usedEl) usedEl.textContent = '';
    }
  }

  function dossierApplyManifest() {
    if (!dossierState) return;
    const isTorrent = dossierState.kind === 'torrent';
    const sizeVal = $('dossierSizeVal');
    const sizeSub = $('dossierSizeSub');
    const resVal = $('dossierResumeVal');
    const resSub = $('dossierResumeSub');
    if (dossierState.totalBytes > 0) {
      if (sizeVal) sizeVal.textContent = formatBytes(dossierState.totalBytes);
      if (sizeSub) sizeSub.textContent = `${Number(dossierState.totalBytes).toLocaleString()} bytes`;
    } else if (dossierState.probing) {
      if (sizeVal) sizeVal.textContent = 'Checking…';
      if (sizeSub) sizeSub.textContent = isTorrent ? 'Reading trackers' : 'Reading server headers';
    } else {
      if (sizeVal) sizeVal.textContent = isTorrent ? 'Metadata' : 'Unknown';
      if (sizeSub) sizeSub.textContent = isTorrent ? 'Fetched from swarm' : 'Size not provided';
    }
    if (isTorrent) {
      if (resVal) resVal.textContent = 'Yes';
      if (resSub) resSub.textContent = 'Swarm pieces';
    } else if (dossierState.probing) {
      if (resVal) resVal.textContent = 'Checking…';
      if (resSub) resSub.textContent = 'Testing ranges';
    } else {
      const conns = Number(dossierState.connections) || 8;
      if (resVal) resVal.textContent = dossierState.supportsResume ? 'Yes' : 'No';
      if (resSub) {
        resSub.textContent = dossierState.supportsResume
          ? (conns > 1 ? `${conns} parallel parts` : 'HTTP ranges')
          : 'Single stream';
      }
    }
  }

  window.__dabConfirmDownload = function(payload) {
    if (!payload) return;
    const isTorrent = payload.kind === 'torrent';
    const url = String(isTorrent ? (payload.source || '') : (payload.url || ''));
    const suggested = payload.file_name ? String(payload.file_name) : '';
    const initialName = suggested || dossierInferName(url, isTorrent);
    const saveDir = (lastState && (isTorrent ? lastState.torrent_dir : lastState.download_dir)) || '';
    const conns = Number(payload.connections) || (lastState && lastState.settings && lastState.settings.download_parts) || 8;

    dossierState = {
      kind: isTorrent ? 'torrent' : 'direct',
      url,
      fileName: initialName,
      userEditedName: !!suggested,
      ext: 'bin',
      connections: Math.max(1, Math.min(16, conns)),
      videoId: payload.video_id ? String(payload.video_id) : null,
      totalBytes: Number(payload.total_bytes) || 0,
      supportsResume: true,
      probing: !isTorrent,
      inspecting: isTorrent,
      torrentFiles: [],
      selectedIndices: new Set(),
      draftIndices: new Set(),
      saveDir,
      advancedOpen: false,
    };

    const mainScroll = document.querySelector('#downloadDossierModal .dossier-scroll');
    const mainActions = $('dossierMainActions');
    const pickerView = $('dossierPickerView');
    if (mainScroll) mainScroll.hidden = false;
    if (mainActions) mainActions.hidden = false;
    if (pickerView) pickerView.hidden = true;

    const tfField = $('dossierTorrentFilesField');
    if (tfField) tfField.hidden = !isTorrent;

    const nameField = $('dossierNameField');
    if (nameField) nameField.hidden = isTorrent;
    const nameInput = $('dossierNameInput');
    if (nameInput) nameInput.value = isTorrent ? '' : initialName;
    const urlInput = $('dossierUrlInput');
    if (urlInput) urlInput.value = url;
    const linkIco = $('dossierLinkIco');
    if (linkIco) linkIco.innerHTML = ph(isTorrent && /^magnet:/i.test(url) ? 'magnet' : 'link-simple', 13);
    const pathEl = $('dossierSavePath');
    if (pathEl) pathEl.textContent = saveDir || (isTorrent ? 'Torrents folder' : 'Downloads folder');
    const connRow = $('dossierConnRow');
    if (connRow) connRow.hidden = isTorrent;
    const connSel = $('dossierConnSelect');
    if (connSel) connSel.value = String(dossierState.connections);
    const advPanel = $('dossierAdvPanel');
    if (advPanel) advPanel.hidden = true;
    const advCaret = $('dossierAdvCaret');
    if (advCaret) advCaret.innerHTML = ph('caret-down', 12);
    const startBtn = $('dossierStartBtn');
    if (startBtn) startBtn.innerHTML = `${ph(isTorrent ? 'magnet' : 'download-simple', 15)}<span>${isTorrent ? 'Add torrent' : 'Start'}</span>`;

    dossierRenderDisk(payload.disk_free, payload.disk_total);
    if (isTorrent) dossierRenderTorrentFilesSummary();
    dossierSyncHeader();
    dossierApplyManifest();

    $('downloadDossierModal').classList.add('open');
    setOverlay(true);
  };

  window.__dabUpdateDownloadProbe = function(info) {
    if (!dossierState || !info) return;
    if (typeof info.disk_total === 'number' && info.disk_total > 0) {
      dossierRenderDisk(info.disk_free, info.disk_total);
    }
    if (dossierState.kind === 'torrent') return;
    if (info.url && info.url !== dossierState.url) return;
    dossierState.probing = false;
    if (info.total_bytes && Number(info.total_bytes) > 0) {
      dossierState.totalBytes = Number(info.total_bytes);
    }
    if (typeof info.supports_resume === 'boolean') {
      dossierState.supportsResume = info.supports_resume;
    }
    if (!dossierState.userEditedName && info.file_name) {
      dossierState.fileName = String(info.file_name);
      const nameInput = $('dossierNameInput');
      if (nameInput) nameInput.value = dossierState.fileName;
    }
    if (info.final_url && /^https?:/i.test(info.final_url) && info.final_url !== dossierState.url) {
      dossierState.url = String(info.final_url);
      const urlInput = $('dossierUrlInput');
      if (urlInput && document.activeElement !== urlInput) urlInput.value = dossierState.url;
    }
    dossierSyncHeader();
    dossierApplyManifest();
  };

  function closeDossier() {
    clearTimeout(dossierProbeTimer);
    dossierState = null;
    const m = $('downloadDossierModal');
    if (m) m.classList.remove('open');
    if (!document.querySelector('.modal-backdrop.open, .menu-backdrop.open, .dossier-backdrop.open')) setOverlay(false);
  }

  function submitDossier() {
    if (!dossierState) return;
    const urlInput = $('dossierUrlInput');
    const url = ((urlInput && urlInput.value) || dossierState.url || '').trim();
    if (!url) { if (urlInput) urlInput.focus(); return; }
    if (dossierState.kind === 'torrent') {
      const files = dossierState.torrentFiles || [];
      const indices = (files.length && dossierState.selectedIndices.size && dossierState.selectedIndices.size < files.length)
        ? Array.from(dossierState.selectedIndices).sort((a, b) => a - b)
        : null;
      closeDossier();
      send('add_torrent', { source: url, file_indices: indices, force: true });
      return;
    }
    const nameInput = $('dossierNameInput');
    const fileName = ((nameInput && nameInput.value) || '').trim() || null;
    const conns = Number(dossierState.connections) || 8;
    const videoId = dossierState.videoId || null;
    closeDossier();
    send('start_download', { url, connections: conns, file_name: fileName, video_id: videoId, force: true });
  }

  function onDossierUrlInput(val) {
    if (!dossierState) return;
    const url = String(val || '').trim();
    dossierState.url = url;
    if (dossierState.kind === 'torrent' && (/^magnet:\?/i.test(url) || /\.torrent(\?|$)/i.test(url))) {
      dossierState.inspecting = true;
      dossierState.torrentFiles = [];
      dossierState.selectedIndices = new Set();
      dossierRenderTorrentFilesSummary();
      dossierApplyManifest();
      clearTimeout(dossierProbeTimer);
      dossierProbeTimer = setTimeout(() => send('inspect_torrent', { source: url }), 500);
      return;
    }
    if (dossierState.kind === 'direct' && /^https?:\/\/.+/i.test(url)) {
      if (!dossierState.userEditedName) {
        dossierState.fileName = dossierInferName(url, false);
        const nameInput = $('dossierNameInput');
        if (nameInput) nameInput.value = dossierState.fileName;
      }
      dossierState.probing = true;
      dossierSyncHeader();
      dossierApplyManifest();
      clearTimeout(dossierProbeTimer);
      dossierProbeTimer = setTimeout(() => send('probe_download', { url }), 450);
    }
  }

  function onDossierNameInput(val) {
    if (!dossierState) return;
    dossierState.userEditedName = true;
    dossierState.fileName = String(val || '');
    dossierSyncHeader();
  }

  function onDossierConnChange(val) {
    if (!dossierState) return;
    dossierState.connections = Math.max(1, Math.min(16, Number(val) || 8));
    dossierApplyManifest();
  }

  function toggleDossierAdvanced() {
    if (!dossierState) return;
    dossierState.advancedOpen = !dossierState.advancedOpen;
    const p = $('dossierAdvPanel');
    if (p) p.hidden = !dossierState.advancedOpen;
    const c = $('dossierAdvCaret');
    if (c) c.innerHTML = ph(dossierState.advancedOpen ? 'caret-up' : 'caret-down', 12);
  }

  function copyDossierUrl() {
    const val = ($('dossierUrlInput') && $('dossierUrlInput').value) || (dossierState && dossierState.url) || '';
    dossierCopyFallback(val, 'dossierCopyUrlBtn', 'link');
  }

  function copyDossierPath() {
    const val = (dossierState && dossierState.saveDir) || ($('dossierSavePath') && $('dossierSavePath').textContent) || '';
    dossierCopyFallback(val, 'dossierCopyPathBtn', 'path');
  }
"##;
