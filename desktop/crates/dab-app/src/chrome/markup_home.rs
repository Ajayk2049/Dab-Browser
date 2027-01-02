pub const MARKUP_HOME: &str = r##"
  <main class="home" id="homeView">
    <div class="home-inner explore-home" id="exploreHome">
      <div class="home-brand-corner" aria-label="Dab Browser">
        <img src="__DAB_LOGO__" alt="Dab Browser" draggable="false">
        <span>Dab Browser</span>
      </div>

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
        <div class="quick-grid" id="quickLinks"></div>
      </section>

      <section class="home-widgets-row" id="homeWidgetsRow" aria-label="Start page widgets">
        <div class="home-widget-card" id="weatherWidget">
          <div class="hw-head">
            <span class="hw-title">Weather</span>
            <button type="button" class="hw-refresh" title="Refresh weather" onclick="detectLocationAndWeather(true)">
              <span class="ph" data-ph="arrow-clockwise" data-ph-size="13"></span>
            </button>
          </div>
          <div class="hw-weather-body">
            <div class="hw-weather-main">
              <strong class="hw-city" id="hwCity">Detecting…</strong>
              <span class="hw-day" id="hwDay"></span>
              <div class="hw-temp-row">
                <span class="hw-w-ico" id="hwWeatherIcon"><span class="ph" data-ph="sun" data-ph-size="30"></span></span>
                <span class="hw-temp" id="hwTemp">--°C</span>
              </div>
            </div>
            <div class="hw-weather-stats">
              <div class="hw-stat-line"><span class="hw-stat-lbl">Feels like</span><span class="hw-stat-val" id="hwFeels">--</span></div>
              <div class="hw-stat-line"><span class="hw-stat-lbl">Rain</span><span class="hw-stat-val" id="hwRain">-- mm</span></div>
              <div class="hw-stat-line"><span class="hw-stat-lbl">Wind</span><span class="hw-stat-val" id="hwWind">-- m/s</span></div>
            </div>
          </div>
          <div class="hw-foot">
            <span>Open-Meteo · IP location</span>
            <span id="hwUpdated">Waiting…</span>
          </div>
        </div>

        <div class="home-widget-card" id="privacyWidget">
          <div class="hw-head">
            <span class="hw-title">Privacy Report</span>
            <span class="hw-title" id="hwShieldStatus">Shields active</span>
          </div>
          <div class="hw-priv-hero">
            <span class="hw-priv-sub">Requests blocked</span>
            <div class="hw-priv-count-row">
              <span class="ph" data-ph="shield-check" data-ph-size="24"></span>
              <strong class="hw-priv-count" id="hwPrivBlocked">0</strong>
            </div>
          </div>
          <div class="hw-priv-grid">
            <div class="hw-priv-cell"><span>Filter rules</span><strong id="hwPrivRules">0</strong></div>
            <div class="hw-priv-cell"><span>Est. data saved</span><strong id="hwPrivBandwidth">0 KB</strong></div>
            <div class="hw-priv-cell"><span>Est. time saved</span><strong id="hwPrivTime">0 s</strong></div>
          </div>
        </div>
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
