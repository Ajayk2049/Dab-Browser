pub const MARKUP_HOME: &str = r##"
  <main class="home" id="homeView">
    <div class="home-inner explore-home" id="exploreHome">
      <div class="home-search-wrap">
        <form class="home-search" onsubmit="return submitHomeSearch(event)">
          <button type="button" class="engine-trigger home" id="homeEngineBtn" title="Search engine" aria-haspopup="menu" onclick="toggleEnginePicker('home', event)">
            <span class="engine-icon"><span class="engine-mark">D</span></span>
          </button>
          <span class="engine-sep" aria-hidden="true"></span>
          <input
            id="homeSearchInput"
            type="text"
            placeholder="Search the internet"
            autocomplete="off"
            spellcheck="false"
            aria-label="Search the internet"
          >
          <button class="home-search-go" type="submit" title="Search" aria-label="Search">
            <span class="ph" data-ph="arrow-right" data-ph-size="18"></span>
          </button>
        </form>
      </div>

      <section class="home-block home-shortcuts" id="homeShortcutsSection">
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

      <div class="home-split single" id="homeSplit">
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
