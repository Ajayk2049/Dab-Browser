pub const SCRIPTS_DOWNLOADS_YT: &str = r##"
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
    if (!document.querySelector('.modal-backdrop.open, .menu-backdrop.open, .dossier-backdrop.open')) setOverlay(false);
    if (cb) { try { cb(); } catch (_) {} }
  }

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
