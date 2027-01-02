pub const MARKUP_DIALOGS: &str = r##"
  <!-- Library: Bookmarks & History (mounted as full-viewport dab:// tab) -->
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
"##;
