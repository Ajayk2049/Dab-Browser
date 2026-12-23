pub const MARKUP_MODALS: &str = r##"
  <!-- Unified Download Manager: direct links, torrents, YouTube -->
  <div class="modal-backdrop" id="downloadsModal" onclick="closeOverlays()">
    <div class="modal dl-modal" onclick="event.stopPropagation()">
      <div class="modal-head">
        <div class="modal-title-wrap">
          <span class="modal-glyph brand"><span class="ph" data-ph="download-simple" data-ph-size="20"></span></span>
          <div>
            <h3>Download Manager</h3>
            <p id="dlSummary">HTTP · BitTorrent · YouTube</p>
          </div>
        </div>
        <div class="modal-actions">
          <button class="pill-btn sm" title="Open downloads folder on disk" onclick="send('open_downloads_dir')">
            <span class="ph" data-ph="folder-open" data-ph-size="15"></span>
            Downloads folder
          </button>
          <button class="pill-btn sm" title="Open torrents folder on disk" onclick="send('open_torrents_dir')">
            <span class="ph" data-ph="folder-simple" data-ph-size="15"></span>
            Torrents folder
          </button>
          <button class="icon-btn subtle" title="Close" onclick="closeOverlays()">
            <span class="ph" data-ph="x" data-ph-size="16"></span>
          </button>
        </div>
      </div>

      <div class="dl-source-tabs" role="tablist" aria-label="Download source">
        <button class="dl-source-tab active" data-dl-source="link" role="tab" onclick="setDlSource('link')">
          <span class="ph" data-ph="link-simple" data-ph-size="15"></span>
          Link
        </button>
        <button class="dl-source-tab" data-dl-source="torrent" role="tab" onclick="setDlSource('torrent')">
          <span class="ph" data-ph="magnet" data-ph-size="15"></span>
          Torrent
        </button>
        <button class="dl-source-tab" data-dl-source="youtube" role="tab" onclick="setDlSource('youtube')">
          <span class="ph" data-ph="youtube-logo" data-ph-size="15"></span>
          YouTube
        </button>
        <span class="dl-source-rail" id="dlSourceRail"></span>
      </div>

      <div class="dl-source-panel">
        <form class="form-row" id="dlLinkForm" onsubmit="return startDownload(event)">
          <input id="dlUrl" class="text-input" type="url" placeholder="Paste a direct file link — https://example.com/archive.zip" required />
          <select id="dlConns" class="select-input" title="Parallel HTTP connections">
            <option value="1">1 connection</option>
            <option value="4">4 connections</option>
            <option value="8" selected>8 connections</option>
            <option value="12">12 connections</option>
            <option value="16">16 connections</option>
          </select>
          <button class="pill-btn primary" type="submit">
            <span class="ph" data-ph="download-simple" data-ph-size="15"></span>
            Start download
          </button>
        </form>

        <form class="form-row" id="dlTorrentForm" hidden onsubmit="return startTorrent(event)">
          <input id="torrentInput" class="text-input" type="text" placeholder="magnet:?xt=urn:btih:… · https://…/file.torrent · C:\path\file.torrent" required />
          <button class="pill-btn primary" type="submit">
            <span class="ph" data-ph="magnet" data-ph-size="15"></span>
            Add torrent
          </button>
        </form>

        <div id="dlYtPanel" hidden>
          <form class="form-row" onsubmit="return fetchYt(event)">
            <input id="ytUrl" class="text-input" type="text" placeholder="Paste a YouTube link — https://www.youtube.com/watch?v=…" required />
            <button id="ytFetchBtn" class="pill-btn primary" type="submit">
              <span class="ph" data-ph="youtube-logo" data-ph-size="15"></span>
              <span id="ytFetchLabel">Fetch formats</span>
            </button>
          </form>
          <div class="yt-loading" id="ytLoading"><span class="spinner"></span><span>Fetching video details and stream URLs…</span></div>
          <div class="yt-error" id="ytError"></div>
          <div class="yt-result" id="ytResult"></div>
          <div class="yt-note" id="ytNote">
            Works with <strong>youtube.com/watch</strong>, <strong>youtu.be</strong> and <strong>Shorts</strong> links. Muxed streams include picture and sound; high-resolution video-only tracks are listed separately and can be paired with an audio track. Streams are saved to your Downloads folder.
          </div>
        </div>

        <div class="dl-source-hint" id="dlSourceHint"></div>
      </div>

      <div class="dl-list-head">
        <div class="seg" id="dlFilterSeg">
          <button class="seg-btn active" data-dl-filter="all" onclick="setDlFilter('all')">All</button>
          <button class="seg-btn" data-dl-filter="active" onclick="setDlFilter('active')">Active</button>
          <button class="seg-btn" data-dl-filter="done" onclick="setDlFilter('done')">Completed</button>
        </div>
        <span class="dl-count" id="dlCountChip">0 items</span>
      </div>

      <div class="dl-list-wrap" id="dlList"></div>

      <div class="path-bar dl-pathbar">
        <span class="path-item">
          <span class="ph" data-ph="download-simple" data-ph-size="13"></span>
          <code id="dlPath"></code>
        </span>
        <span class="path-sep"></span>
        <span class="path-item">
          <span class="ph" data-ph="magnet" data-ph-size="13"></span>
          <code id="torrentPath"></code>
        </span>
      </div>
    </div>
  </div>

  <!-- Generic confirmation dialog (direct downloads, torrents, external apps) -->
  <div class="modal-backdrop" id="confirmModal" onclick="closeConfirm()">
    <div class="modal sm confirm-modal" onclick="event.stopPropagation()">
      <div class="modal-head">
        <div class="modal-title-wrap">
          <span class="modal-glyph warning" id="confirmGlyph">
            <span class="ph" data-ph="warning-circle" data-ph-size="20"></span>
          </span>
          <div>
            <h3 id="confirmTitle">Confirm</h3>
            <p id="confirmSubtitle">—</p>
          </div>
        </div>
        <div class="modal-actions">
          <button class="icon-btn subtle" title="Close" onclick="closeConfirm()">
            <span class="ph" data-ph="x" data-ph-size="16"></span>
          </button>
        </div>
      </div>
      <div class="confirm-body" id="confirmBody"></div>
      <div class="modal-foot">
        <button class="pill-btn ghost" id="confirmCancel" onclick="closeConfirm()">Cancel</button>
        <button class="pill-btn primary" id="confirmOk" onclick="confirmAccept()">Continue</button>
      </div>
    </div>
  </div>
"##;
