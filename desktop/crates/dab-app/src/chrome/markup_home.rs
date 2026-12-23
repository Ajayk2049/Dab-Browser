pub const MARKUP_HOME: &str = r##"
  <main class="home" id="homeView">
    <div class="home-inner explore-home" id="exploreHome">
      <div class="home-hero">
        <div class="home-hero-copy">
          <div class="hero-kicker">
            <img src="__DAB_LOGO__" alt="" draggable="false">
            <span>Dab Browser</span>
            <span class="hero-kicker-sep">/</span>
            <span>Desktop</span>
          </div>
          <h1>Explore &amp; Discover</h1>
          <p>Search the web, jump to a shortcut, or pick up where you left off.</p>
        </div>
        <div class="home-ledger">
          <button class="ledger-cell" title="Open bookmarks" onclick="openLibrary('bookmarks')">
            <span class="ledger-num" id="homeBookmarkCount">0</span>
            <span class="ledger-label">Bookmarks</span>
          </button>
          <button class="ledger-cell" title="Open history" onclick="openLibrary('history')">
            <span class="ledger-num" id="homeHistoryCount">0</span>
            <span class="ledger-label">History</span>
          </button>
          <div class="ledger-cell static">
            <span class="ledger-num" id="homeBlockedCount">0</span>
            <span class="ledger-label" id="homeShieldChip">Shield on</span>
          </div>
        </div>
      </div>

      <section class="home-block" id="homeShortcutsSection">
        <div class="section-head">
          <div class="section-title">
            <h2>Shortcuts</h2>
            <span>Top sites</span>
          </div>
          <button class="section-link" onclick="openModal('quickLinkModal')">
            <span class="ph" data-ph="plus" data-ph-size="13"></span>
            Add shortcut
          </button>
        </div>
        <div class="quick-grid" id="quickLinks"></div>
      </section>

      <div class="home-split" id="homeSplit">
        <section class="home-panel" id="homeBookmarksSection">
          <div class="section-head">
            <div class="section-title">
              <h2>Bookmarks</h2>
              <span>Saved pages</span>
            </div>
            <button class="section-link" id="seeAllBookmarks" onclick="openLibrary('bookmarks')">See all</button>
          </div>
          <div class="home-list" id="homeBookmarks"></div>
        </section>

        <section class="home-panel" id="homeRecentSection">
          <div class="section-head">
            <div class="section-title">
              <h2>Recent</h2>
              <span>From your history</span>
            </div>
            <button class="section-link" id="seeAllHistory" onclick="openLibrary('history')">See all</button>
          </div>
          <div class="home-list" id="homeRecent"></div>
        </section>
      </div>

      <div class="home-hidden-note" id="homeHiddenNote" hidden>
        <span class="ph" data-ph="sliders-horizontal" data-ph-size="18"></span>
        <div>
          <strong>Homepage content is hidden</strong>
          <span>Shortcuts and bookmarks are turned off. Turn them back on in Homepage settings.</span>
        </div>
        <button class="pill-btn tonal" onclick="openSettingsPage('homepage')">Homepage settings</button>
      </div>
    </div>

    <div class="private-home" id="privateHome">
      <div class="private-inner">
        <div class="private-badge">
          <span class="ph" data-ph="detective" data-ph-size="34"></span>
        </div>
        <span class="hero-kicker centered">Private tab</span>
        <h1>You've gone Incognito</h1>
        <p>Browse privately. Other people who use this device won't see your activity in this tab.</p>
        <div class="privacy-card">
          <h3>Dab Browser won't save</h3>
          <div class="privacy-row danger">
            <span class="privacy-ico"><span class="ph" data-ph="x" data-ph-size="14"></span></span>
            Your browsing history
          </div>
          <div class="privacy-row danger">
            <span class="privacy-ico"><span class="ph" data-ph="x" data-ph-size="14"></span></span>
            Cookies and site data
          </div>
          <div class="privacy-row danger">
            <span class="privacy-ico"><span class="ph" data-ph="x" data-ph-size="14"></span></span>
            Information entered in forms
          </div>
          <div class="divider"></div>
          <h3>Your activity might still be visible to</h3>
          <div class="privacy-row">
            <span class="privacy-ico"><span class="ph" data-ph="eye" data-ph-size="15"></span></span>
            Websites you visit
          </div>
          <div class="privacy-row">
            <span class="privacy-ico"><span class="ph" data-ph="app-window" data-ph-size="15"></span></span>
            Your employer or school
          </div>
          <div class="privacy-row">
            <span class="privacy-ico"><span class="ph" data-ph="globe" data-ph-size="15"></span></span>
            Your internet service provider
          </div>
        </div>
      </div>
    </div>
  </main>
"##;
