pub const MARKUP_DIALOGS: &str = r##"
  <!-- Import from browser -->
  <div class="modal-backdrop" id="importModal" onclick="closeOverlays()">
    <div class="modal md" onclick="event.stopPropagation()">
      <div class="modal-head">
        <div class="modal-title-wrap">
          <span class="modal-glyph success"><span class="ph" data-ph="download" data-ph-size="20"></span></span>
          <div>
            <h3>Import from browser</h3>
            <p>Reads local Chrome, Edge, Brave, Vivaldi, Opera and Firefox profiles</p>
          </div>
        </div>
        <div class="modal-actions">
          <button class="icon-btn subtle" title="Close" onclick="closeOverlays()">
            <span class="ph" data-ph="x" data-ph-size="16"></span>
          </button>
        </div>
      </div>
      <div class="check-row">
        <label class="check-pill"><input type="checkbox" id="impBookmarks" checked> Bookmarks</label>
        <label class="check-pill"><input type="checkbox" id="impHistory" checked> History (latest 500)</label>
      </div>
      <div class="modal-scroll" id="browserList">
        <div class="empty-state">
          <span class="spinner"></span>
          <span>Scanning installed browsers…</span>
        </div>
      </div>
      <div class="status-msg" id="importStatus"></div>
    </div>
  </div>

  <!-- Library: Bookmarks & History -->
  <div class="modal-backdrop" id="libraryModal" onclick="closeOverlays()">
    <div class="modal" onclick="event.stopPropagation()">
      <div class="modal-head">
        <div class="modal-title-wrap">
          <span class="modal-glyph brand"><span class="ph" data-ph="bookmarks" data-ph-size="20"></span></span>
          <div>
            <h3>Library</h3>
            <p id="librarySummary">Bookmarks &amp; browsing history</p>
          </div>
        </div>
        <div class="modal-actions">
          <button class="icon-btn subtle" title="Close" onclick="closeOverlays()">
            <span class="ph" data-ph="x" data-ph-size="16"></span>
          </button>
        </div>
      </div>
      <div class="lib-toolbar">
        <div class="seg">
          <button class="seg-btn active" id="libTabBookmarks" onclick="setLibraryTab('bookmarks')">Bookmarks</button>
          <button class="seg-btn" id="libTabHistory" onclick="setLibraryTab('history')">History</button>
        </div>
        <div class="search-field">
          <span class="ph" data-ph="magnifying-glass" data-ph-size="14"></span>
          <input id="libSearch" type="text" placeholder="Search saved pages…" oninput="renderLibrary()" />
        </div>
        <button class="pill-btn sm danger" id="clearHistoryBtn" style="display:none;" onclick="send('clear_history')">Clear history</button>
      </div>
      <div class="modal-scroll" id="libList"></div>
    </div>
  </div>

  <!-- Add quick link -->
  <div class="modal-backdrop" id="quickLinkModal" onclick="closeOverlays()">
    <div class="modal sm" onclick="event.stopPropagation()">
      <div class="modal-head">
        <div class="modal-title-wrap">
          <span class="modal-glyph brand"><span class="ph" data-ph="plus" data-ph-size="19"></span></span>
          <div>
            <h3>Add shortcut</h3>
            <p>Pin a website to Explore &amp; Discover</p>
          </div>
        </div>
        <div class="modal-actions">
          <button class="icon-btn subtle" title="Close" onclick="closeOverlays()">
            <span class="ph" data-ph="x" data-ph-size="16"></span>
          </button>
        </div>
      </div>
      <form onsubmit="return addQuickLink(event)" class="form-stack">
        <div class="field">
          <label for="qlTitle">Name (optional)</label>
          <input id="qlTitle" class="text-input" type="text" placeholder="GitHub" autocomplete="off" />
        </div>
        <div class="field">
          <label for="qlUrl">Website address</label>
          <input id="qlUrl" class="text-input" type="text" placeholder="github.com" required autocomplete="off" />
        </div>
        <div class="modal-foot">
          <button type="button" class="pill-btn ghost" onclick="closeOverlays()">Cancel</button>
          <button type="submit" class="pill-btn primary">Add shortcut</button>
        </div>
      </form>
    </div>
  </div>

  <!-- Page info -->
  <div class="modal-backdrop" id="pageInfoModal" onclick="closeOverlays()">
    <div class="modal sm" onclick="event.stopPropagation()">
      <div class="modal-head">
        <div class="modal-title-wrap">
          <span class="modal-glyph brand" id="pageInfoIcon">
            <span class="ph" data-ph="shield-check" data-ph-size="19"></span>
          </span>
          <div>
            <h3>Page info</h3>
            <p id="pageInfoHost">—</p>
          </div>
        </div>
        <div class="modal-actions">
          <button class="icon-btn subtle" title="Close" onclick="closeOverlays()">
            <span class="ph" data-ph="x" data-ph-size="16"></span>
          </button>
        </div>
      </div>
      <div class="info-stack">
        <div class="info-block">
          <span class="glyph-box" id="pageInfoFavicon"></span>
          <div class="info-text">
            <strong id="pageInfoTitle">—</strong>
            <span id="pageInfoUrl">—</span>
          </div>
        </div>
        <div class="info-block">
          <span class="glyph-box" id="pageInfoSecurityIcon"></span>
          <div class="info-text">
            <strong id="pageInfoSecurity">—</strong>
            <span id="pageInfoSecurityNote">—</span>
          </div>
        </div>
        <div class="info-block">
          <span class="glyph-box success" id="pageInfoShieldIcon">
            <span class="ph" data-ph="shield-check" data-ph-size="16"></span>
          </span>
          <div class="info-text">
            <strong id="pageInfoShieldTitle">Ad blocker</strong>
            <span id="pageInfoShieldNote">—</span>
            <span id="pageInfoShieldHosts" style="display:block;margin-top:4px;font-family:var(--mono);font-size:10px;color:var(--on-muted);word-break:break-all;"></span>
          </div>
          <button type="button" class="pill-btn tonal sm" id="pageInfoShieldBtn" onclick="toggleSiteAdblock()">Pause on site</button>
        </div>
      </div>
      <div class="modal-foot">
        <button class="pill-btn ghost" onclick="copyCurrentUrl()">
          <span class="ph" data-ph="copy" data-ph-size="14"></span>
          Copy link
        </button>
        <button class="pill-btn primary" onclick="closeOverlays()">Done</button>
      </div>
    </div>
  </div>
"##;
