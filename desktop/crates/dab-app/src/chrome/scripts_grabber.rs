pub const SCRIPTS_GRABBER: &str = r##"
  /* ── Toolbar File / Media Grabber (Teardrop Dropdown) ──────────────── */
  let grabberOpen = false;
  let grabberUrl = '';
  let grabberLoading = false;
  let grabberError = '';
  let grabberData = null;

  function hasDetectableMedia(state) {
    if (!state || state.active_is_home) return false;
    const url = state.active_url || '';
    if (url.startsWith('dab://')) return false;
    return typeof isYouTubeVideoUrl === 'function' && isYouTubeVideoUrl(url);
  }

  function toggleGrabber(e) {
    if (e) e.stopPropagation();
    const state = lastState;
    if (grabberOpen) {
      closeGrabber();
      return;
    }
    hideAllOverlays();
    const el = $('grabberBackdrop');
    if (!el) return;
    el.classList.add('open');
    grabberOpen = true;
    const btn = $('downloadsBtn');
    if (btn) btn.classList.add('open');
    setOverlay(true);

    if (!hasDetectableMedia(state)) {
      grabberUrl = '';
      grabberData = null;
      grabberError = '';
      grabberLoading = false;
      $('grabberTitle').textContent = 'No media detected';
      $('grabberSub').textContent = (state && !state.active_is_home ? (hostOf(state.active_url) || '') : 'Open a page with video or audio');
      $('grabberBody').innerHTML = `<div class="grabber-state"><span>No downloadable files were detected on this page.</span></div>`;
      return;
    }

    const activeUrl = (state && state.active_url) || '';
    if (grabberUrl !== activeUrl || (!grabberData && !grabberLoading)) {
      grabberUrl = activeUrl;
      grabberData = null;
      grabberError = '';
      grabberLoading = true;
      renderGrabber();
      send('yt_fetch', { url: activeUrl });
    } else {
      renderGrabber();
    }
  }

  function closeGrabber() {
    const el = $('grabberBackdrop');
    if (el) el.classList.remove('open');
    const btn = $('downloadsBtn');
    if (btn) btn.classList.remove('open');
    if (!grabberOpen) return;
    grabberOpen = false;
    if (!document.querySelector('.modal-backdrop.open, .menu-backdrop.open')) {
      setOverlay(false);
    }
  }

  function renderGrabber() {
    const body = $('grabberBody');
    const title = $('grabberTitle');
    const sub = $('grabberSub');
    if (!body) return;

    if (grabberLoading) {
      title.textContent = 'Scanning page media…';
      sub.textContent = hostOf(grabberUrl) || 'YouTube';
      body.innerHTML = `<div class="grabber-state"><span class="grabber-spinner" aria-label="Loading"></span><span>Fetching downloadable files…</span></div>`;
      return;
    }
    if (grabberError) {
      title.textContent = 'Could not load files';
      sub.textContent = hostOf(grabberUrl) || '';
      body.innerHTML = `<div class="grabber-state"><span>${escapeHtml(grabberError)}</span></div>`;
      return;
    }
    if (!grabberData || !Array.isArray(grabberData.formats) || !grabberData.formats.length) {
      title.textContent = 'No files found';
      sub.textContent = '';
      body.innerHTML = `<div class="grabber-state"><span>No downloadable streams were returned.</span></div>`;
      return;
    }

    title.textContent = grabberData.title || 'Detected media';
    sub.textContent = [grabberData.author || '', formatDuration(grabberData.duration_secs)].filter(Boolean).join(' · ');

    const idxMap = new Map(grabberData.formats.map((f, i) => [f, i]));
    const rowHtml = (f, kind) => {
      const idx = idxMap.get(f);
      const paired = kind === 'video_only' && typeof pickMatchingAudio === 'function' ? pickMatchingAudio(f) : null;
      const totalSize = (f.size_bytes || 0) + (paired && paired.size_bytes ? paired.size_bytes : 0);
      const meta = [
        String(f.container || '').toUpperCase(),
        totalSize > 0 ? formatBytes(totalSize) : '',
        paired ? 'Auto-muxed' : ''
      ].filter(Boolean).join(' · ');
      const icon = kind === 'audio' ? 'headphones' : 'play-circle';
      const tone = kind === 'audio' ? 'info' : 'brand';
      return `<div class="grabber-row">
        <span class="glyph-box ${tone}">${ph(icon, 14)}</span>
        <div class="grabber-row-main">
          <div class="grabber-row-label">${escapeHtml(f.label)}</div>
          <div class="grabber-row-sub">${escapeHtml(meta)}</div>
        </div>
        <button class="pill-btn tonal sm" data-grabber-idx="${idx}">${ph('download-simple', 13)} Get</button>
      </div>`;
    };

    const vids = grabberData.formats.filter((f) => f.kind === 'video' || f.kind === 'video_only');
    const auds = grabberData.formats.filter((f) => f.kind === 'audio');
    const thumb = grabberData.thumbnail
      ? `<img class="grabber-thumb" src="${escapeAttr(grabberData.thumbnail)}" alt="" onerror="this.style.display='none'">`
      : '';
    body.innerHTML = `${thumb}`
      + (vids.length ? `<div class="grabber-group">Video</div>${vids.map((f) => rowHtml(f, f.kind)).join('')}` : '')
      + (auds.length ? `<div class="grabber-group">Audio only</div>${auds.map((f) => rowHtml(f, 'audio')).join('')}` : '');
  }

  function handleGrabberClick(e) {
    const btn = e.target.closest('[data-grabber-idx]');
    if (!btn || !grabberData) return;
    const format = grabberData.formats[Number(btn.dataset.grabberIdx)];
    if (!format) return;
    if (format.kind === 'video_only') {
      const audio = typeof pickMatchingAudio === 'function' ? pickMatchingAudio(format) : null;
      if (audio) {
        send('start_muxed_download', {
          video_url: format.url,
          audio_url: audio.url,
          file_name: typeof cleanMuxedName === 'function' ? cleanMuxedName(format.file_name) : format.file_name,
          video_id: grabberData.video_id || null
        });
        btn.disabled = true;
        btn.innerHTML = `${ph('check', 13)} Added`;
        closeGrabber();
        return;
      }
    }
    send('start_download', {
      url: format.url,
      connections: 1,
      file_name: format.file_name,
      video_id: grabberData.video_id || null
    });
    btn.disabled = true;
    btn.innerHTML = `${ph('check', 13)} Added`;
    closeGrabber();
  }
"##;
