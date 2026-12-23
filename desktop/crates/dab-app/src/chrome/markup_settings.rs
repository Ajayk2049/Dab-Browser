pub const MARKUP_SETTINGS: &str = r##"
  <!-- Settings: two-pane, mirrors mobile categories -->
  <div class="modal-backdrop" id="settingsModal" onclick="closeOverlays()">
    <div class="modal settings-modal" onclick="event.stopPropagation()">
      <div class="settings-shell">
        <aside class="settings-side">
          <div class="settings-side-head">
            <div class="settings-side-title">
              <span class="modal-glyph brand"><span class="ph" data-ph="gear-six" data-ph-size="18"></span></span>
              <div>
                <h3>Settings</h3>
                <p id="settingsVersion">Dab Browser Desktop</p>
              </div>
            </div>
            <button class="icon-btn subtle" title="Close settings" onclick="closeOverlays()">
              <span class="ph" data-ph="x" data-ph-size="16"></span>
            </button>
          </div>
          <div class="settings-search">
            <span class="ph" data-ph="magnifying-glass" data-ph-size="14"></span>
            <input id="settingsSearch" type="text" placeholder="Search settings" autocomplete="off" spellcheck="false" oninput="onSettingsSearch(this.value)" />
            <button class="settings-search-clear" id="settingsSearchClear" hidden title="Clear search" onclick="clearSettingsSearch()">
              <span class="ph" data-ph="x" data-ph-size="12"></span>
            </button>
          </div>
          <nav class="settings-nav" id="settingsNav" aria-label="Settings categories"></nav>
        </aside>
        <section class="settings-main">
          <div class="settings-main-head">
            <button class="icon-btn subtle settings-back" id="settingsBack" hidden title="Back" onclick="settingsBack()">
              <span class="ph" data-ph="arrow-left" data-ph-size="17"></span>
            </button>
            <div class="settings-main-title">
              <span class="settings-eyebrow" id="settingsEyebrow">Browsing</span>
              <h3 id="settingsTitle">Homepage</h3>
              <p id="settingsSubtitle">Choose your startup page and homepage content</p>
            </div>
            <div class="settings-main-actions" id="settingsHeadActions"></div>
          </div>
          <div class="settings-pane" id="settingsPane"></div>
        </section>
      </div>
    </div>
  </div>
"##;
