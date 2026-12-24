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

  <!-- Bottom-right Download Dossier sheet (mirrors mobile AddDownloadDialog) -->
  <div class="dossier-backdrop" id="downloadDossierModal" onclick="closeDossier()">
    <div class="dossier-sheet" role="dialog" aria-modal="true" aria-labelledby="dossierTitle" onclick="event.stopPropagation()">
      <div class="dossier-scroll">
        <div class="dossier-head">
          <span class="dossier-file-ico" id="dossierFileIco">
            <span class="ph" data-ph="file-arrow-down" data-ph-size="23"></span>
          </span>
          <div class="dossier-head-text">
            <div class="dossier-eyebrow">Download Manager</div>
            <div class="dossier-filename" id="dossierTitle">Untitled download</div>
          </div>
          <button type="button" class="dossier-close" title="Cancel" onclick="closeDossier()">
            <span class="ph" data-ph="x" data-ph-size="16"></span>
          </button>
        </div>

        <div class="dossier-dashed"></div>

        <div class="dossier-manifest">
          <div class="dossier-cell">
            <span class="dossier-cell-k">Size</span>
            <span class="dossier-cell-v" id="dossierSizeVal">Checking…</span>
            <span class="dossier-cell-sub" id="dossierSizeSub">Reading server headers</span>
          </div>
          <div class="dossier-cell">
            <span class="dossier-cell-k">Resume</span>
            <span class="dossier-cell-v" id="dossierResumeVal">Checking…</span>
            <span class="dossier-cell-sub" id="dossierResumeSub">Testing ranges</span>
          </div>
          <div class="dossier-cell">
            <span class="dossier-cell-k">Type</span>
            <span class="dossier-cell-v" id="dossierTypeVal">BIN</span>
            <span class="dossier-cell-sub" id="dossierTypeSub">DIRECT</span>
          </div>
        </div>

        <div class="dossier-field">
          <div class="dossier-label-row">
            <span class="dossier-label">Source link</span>
            <span class="dossier-label-ico" id="dossierLinkIco">
              <span class="ph" data-ph="link-simple" data-ph-size="13"></span>
            </span>
          </div>
          <div class="dossier-input-wrap">
            <input id="dossierUrlInput" class="dossier-input" type="text" placeholder="https://… or magnet:?xt=…" autocomplete="off" spellcheck="false" oninput="onDossierUrlInput(this.value)" onkeydown="if(event.key==='Enter'){event.preventDefault();submitDossier();}" />
            <button type="button" class="dossier-input-btn" id="dossierCopyUrlBtn" title="Copy link" onclick="copyDossierUrl()">
              <span class="ph" data-ph="copy" data-ph-size="15"></span>
            </button>
          </div>
        </div>

        <div class="dossier-field" id="dossierNameField">
          <div class="dossier-label-row">
            <span class="dossier-label">Save as</span>
            <span class="dossier-ext-pill" id="dossierExtPill">bin</span>
          </div>
          <div class="dossier-input-wrap">
            <input id="dossierNameInput" class="dossier-input" type="text" placeholder="File name" autocomplete="off" spellcheck="false" oninput="onDossierNameInput(this.value)" onkeydown="if(event.key==='Enter'){event.preventDefault();submitDossier();}" />
          </div>
        </div>

        <div class="dossier-storage">
          <div class="dossier-storage-head">
            <span class="dossier-storage-ico">
              <span class="ph" data-ph="hard-drive" data-ph-size="16"></span>
            </span>
            <div class="dossier-storage-text">
              <div class="dossier-cell-k">Save to</div>
              <div class="dossier-storage-path" id="dossierSavePath">Downloads folder</div>
            </div>
            <button type="button" class="dossier-input-btn" id="dossierCopyPathBtn" title="Copy download folder" onclick="copyDossierPath()">
              <span class="ph" data-ph="copy" data-ph-size="15"></span>
            </button>
          </div>
          <div class="dossier-meter"><span id="dossierDiskFill"></span></div>
          <div class="dossier-storage-foot">
            <strong id="dossierDiskFree">Storage ready</strong>
            <span id="dossierDiskUsed"></span>
          </div>
        </div>

        <div class="dossier-field" id="dossierTorrentFilesField" hidden>
          <div class="dossier-label-row">
            <span class="dossier-label">Files to download</span>
          </div>
          <button type="button" class="dossier-tfiles-card" id="dossierTfilesCard" onclick="openDossierFilePicker()">
            <span class="dossier-storage-ico" id="dossierTfilesIco">
              <span class="grabber-spinner" style="width:14px;height:14px;"></span>
            </span>
            <span class="dossier-tfiles-text">
              <strong id="dossierTfilesTitle">Fetching torrent file list…</strong>
              <span id="dossierTfilesSub">Connecting to peers &amp; trackers</span>
            </span>
            <span class="dossier-tfiles-caret" id="dossierTfilesCaret" hidden>
              <span class="ph" data-ph="caret-right" data-ph-size="15"></span>
            </span>
          </button>
        </div>

        <div>
          <button type="button" class="dossier-adv-toggle" onclick="toggleDossierAdvanced()">
            <span class="ph" data-ph="sliders-horizontal" data-ph-size="14"></span>
            <span>Transfer details</span>
            <span id="dossierAdvCaret"><span class="ph" data-ph="caret-down" data-ph-size="12"></span></span>
          </button>
          <div class="dossier-adv-panel" id="dossierAdvPanel" hidden>
            <div class="dossier-adv-row" id="dossierConnRow">
              <span>Parallel parts</span>
              <select id="dossierConnSelect" class="dossier-select" onchange="onDossierConnChange(this.value)">
                <option value="1">1 part</option>
                <option value="2">2 parts</option>
                <option value="4">4 parts</option>
                <option value="6">6 parts</option>
                <option value="8">8 parts</option>
                <option value="12">12 parts</option>
                <option value="16">16 parts</option>
              </select>
            </div>
            <div class="dossier-adv-note">Turn this confirmation prompt off anytime in Settings → Controls → Downloads.</div>
          </div>
        </div>
      </div>

      <div class="dossier-actions" id="dossierMainActions">
        <button type="button" class="dossier-cancel" onclick="closeDossier()">Cancel</button>
        <button type="button" class="dossier-start" id="dossierStartBtn" onclick="submitDossier()">
          <span class="ph" data-ph="download-simple" data-ph-size="15"></span>
          <span>Start</span>
        </button>
      </div>

      <!-- In-place Torrent File Picker view (same bottom-right sheet, mirrors mobile TorrentFilePickerModal) -->
      <div class="dossier-picker" id="dossierPickerView" hidden>
        <div class="dossier-picker-head">
          <button type="button" class="dossier-close" title="Back" onclick="closeDossierFilePicker()">
            <span class="ph" data-ph="arrow-left" data-ph-size="16"></span>
          </button>
          <div class="dossier-head-text">
            <div class="dossier-picker-title">Select files</div>
            <div class="dossier-picker-sub" id="dossierPickerSub">0 selected</div>
          </div>
          <button type="button" class="dossier-close" title="Close" onclick="closeDossier()">
            <span class="ph" data-ph="x" data-ph-size="16"></span>
          </button>
        </div>
        <label class="dossier-picker-all">
          <input type="checkbox" id="dossierPickAllChk" onchange="toggleDossierAllFiles(this.checked)" />
          <span>Select all files</span>
        </label>
        <div class="dossier-picker-list" id="dossierPickerList"></div>
        <div class="dossier-picker-foot">
          <button type="button" class="dossier-start full" id="dossierPickerApplyBtn" onclick="applyDossierFilePicker()">
            Apply
          </button>
        </div>
      </div>
    </div>
  </div>
"##;
