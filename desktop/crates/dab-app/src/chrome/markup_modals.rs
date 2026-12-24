pub const MARKUP_MODALS: &str = r##"
  <!-- Single-Screen Tabular Download Manager (mounted on dab://downloads) -->
  <div class="modal-backdrop" id="downloadsModal" onclick="closeOverlays()">
    <div class="modal dl-modal dl-tablet-modal" onclick="event.stopPropagation()">
      <div class="dl-single">
        <header class="dl-top">
          <div class="dl-top-left">
            <span class="dl-top-ico"><span class="ph" data-ph="download-simple" data-ph-size="16"></span></span>
            <div>
              <h3>Downloads</h3>
              <p id="dlSummary">HTTP · BitTorrent · YouTube</p>
            </div>
          </div>
          <div class="dl-top-right">
            <div class="settings-search dl-top-search">
              <span class="ph" data-ph="magnifying-glass" data-ph-size="14"></span>
              <input id="dlSearch" type="text" placeholder="Filter downloads…" oninput="renderDownloads()" autocomplete="off" spellcheck="false" />
            </div>
            <button class="pill-btn sm" title="Open downloads folder" onclick="send('open_downloads_dir')">
              <span class="ph" data-ph="folder-open" data-ph-size="14"></span>
              Downloads
            </button>
            <button class="pill-btn sm" title="Open torrents folder" onclick="send('open_torrents_dir')">
              <span class="ph" data-ph="folder-simple" data-ph-size="14"></span>
              Torrents
            </button>
            <button class="icon-btn xs subtle modal-close" title="Close" onclick="closeOverlays()">
              <span class="ph" data-ph="x" data-ph-size="15"></span>
            </button>
          </div>
        </header>

        <div class="dl-pillbar">
          <div class="dl-pill-group" id="dlFilterSeg" role="tablist" aria-label="Filter downloads">
            <button class="dl-pill active" data-dl-filter="all" onclick="setDlFilter('all')">
              <span>All</span><span class="dl-pill-count" id="dlNavAllCount">0</span>
            </button>
            <button class="dl-pill" data-dl-filter="active" onclick="setDlFilter('active')">
              <span>Active</span><span class="dl-pill-count" id="dlNavActiveCount">0</span>
            </button>
            <button class="dl-pill" data-dl-filter="done" onclick="setDlFilter('done')">
              <span>Completed</span><span class="dl-pill-count" id="dlNavDoneCount">0</span>
            </button>
          </div>
          <div class="dl-pill-group" aria-label="Add download">
            <button class="dl-pill dl-source-pill" data-dl-source="link" onclick="toggleDlAddPanel('link')">
              <span class="ph" data-ph="link-simple" data-ph-size="13"></span>
              <span>Link</span>
            </button>
            <button class="dl-pill dl-source-pill" data-dl-source="torrent" onclick="toggleDlAddPanel('torrent')">
              <span class="ph" data-ph="magnet" data-ph-size="13"></span>
              <span>Torrent</span>
            </button>
            <button class="dl-pill dl-source-pill" data-dl-source="youtube" onclick="toggleDlAddPanel('youtube')">
              <span class="ph" data-ph="play-circle" data-ph-size="13"></span>
              <span>YouTube</span>
            </button>
          </div>
        </div>

        <div class="dl-source-panel" id="dlSourcePanel" hidden>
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
              <span class="ph" data-ph="download-simple" data-ph-size="14"></span>
              Start
            </button>
          </form>

          <form class="form-row" id="dlTorrentForm" hidden onsubmit="return startTorrent(event)">
            <input id="torrentInput" class="text-input" type="text" placeholder="magnet:?xt=urn:btih:… or https://…/file.torrent" required />
            <button class="pill-btn tonal dl-pick-btn" type="button" onclick="send('pick_torrent_file')">
              <span class="ph" data-ph="file-plus" data-ph-size="14"></span>
              Pick .torrent
            </button>
            <button class="pill-btn primary" type="submit">
              <span class="ph" data-ph="magnet" data-ph-size="14"></span>
              Add
            </button>
          </form>

          <div id="dlYtPanel" hidden>
            <form class="form-row" onsubmit="return fetchYt(event)">
              <input id="ytUrl" class="text-input" type="text" placeholder="Paste a YouTube link — https://www.youtube.com/watch?v=…" required />
              <button id="ytFetchBtn" class="pill-btn primary" type="submit">
                <span class="ph" data-ph="play-circle" data-ph-size="14"></span>
                <span id="ytFetchLabel">Fetch formats</span>
              </button>
            </form>
            <div class="yt-loading" id="ytLoading"><span class="spinner"></span><span>Fetching video details and stream URLs…</span></div>
            <div class="yt-error" id="ytError"></div>
            <div class="yt-result" id="ytResult"></div>
            <div class="yt-note" id="ytNote">
              Works with <strong>youtube.com/watch</strong>, <strong>youtu.be</strong> and <strong>Shorts</strong> links. Video tracks are automatically paired with matching audio and muxed locally.
            </div>
          </div>

          <div class="dl-source-hint" id="dlSourceHint"></div>
        </div>

        <div class="dl-workspace">
          <div class="dl-table-area" id="dlList"></div>
          <aside class="dl-inspector" id="dlInspector" aria-label="Download details">
            <div class="dl-insp-head">
              <div class="dl-insp-title">
                <h4 id="dlInspTitle">Details</h4>
                <p id="dlInspSub">—</p>
              </div>
              <button class="icon-btn xs subtle" title="Close details" onclick="closeInspector()">
                <span class="ph" data-ph="x" data-ph-size="14"></span>
              </button>
            </div>
            <div class="dl-insp-body" id="dlInspBody"></div>
          </aside>
        </div>

        <div class="path-bar dl-pathbar">
          <span class="path-item">
            <span class="ph" data-ph="folder-open" data-ph-size="13"></span>
            <code id="dlPath"></code>
          </span>
          <span class="path-sep"></span>
          <span class="path-item">
            <span class="ph" data-ph="magnet" data-ph-size="13"></span>
            <code id="torrentPath"></code>
          </span>
          <span class="dl-count" id="dlCountChip" style="margin-left:auto">0 items</span>
        </div>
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
      <div class="confirm-actions">
        <button class="pill-btn" id="confirmCancel" onclick="closeConfirm()">Cancel</button>
        <button class="pill-btn primary" id="confirmOk" onclick="confirmAccept()">Continue</button>
      </div>
    </div>
  </div>
"##;
