pub const MARKUP: &str = r##"
  <header class="titlebar" id="titlebar">
    <div class="brand-mark" title="Dab Browser">
      <img src="__DAB_LOGO__" alt="Dab Browser" draggable="false">
    </div>
    <div class="tab-list" id="tabList"></div>
    <button class="new-tab-btn" title="New tab (Ctrl+T)" onclick="send('new_tab', { is_private: false })">
      <span class="ph" data-ph="plus" data-ph-size="15"></span>
    </button>
    <div class="titlebar-drag" id="titleDrag"></div>
    <div class="window-controls">
      <button class="win-btn" title="Minimize" onclick="send('window_minimize')">
        <span class="ph" data-ph="minus" data-ph-size="12"></span>
      </button>
      <button class="win-btn" title="Maximize" onclick="send('window_toggle_maximize')">
        <span class="ph max-icon" data-ph="square" data-ph-size="11"></span>
        <span class="ph restore-icon" data-ph="copy" data-ph-size="11"></span>
      </button>
      <button class="win-btn close" title="Close" onclick="send('window_close')">
        <span class="ph" data-ph="x" data-ph-size="12"></span>
      </button>
    </div>
  </header>

  <header class="nav-bar">
    <div class="nav-group">
      <button class="icon-btn" id="navBackBtn" title="Back (Alt+Left)" onclick="send('back')">
        <span class="ph" data-ph="arrow-left" data-ph-size="17"></span>
      </button>
      <button class="icon-btn" id="navForwardBtn" title="Forward (Alt+Right)" onclick="send('forward')">
        <span class="ph" data-ph="arrow-right" data-ph-size="17"></span>
      </button>
      <button class="icon-btn" id="navReloadBtn" title="Reload (Ctrl+R)" onclick="send('reload')">
        <span class="ph" data-ph="arrow-clockwise" data-ph-size="16"></span>
      </button>
      <button class="icon-btn" id="navHomeBtn" title="Home" onclick="send('home')">
        <span class="ph" data-ph="house" data-ph-size="17"></span>
      </button>
    </div>

    <form class="omnibox-wrap" onsubmit="return submitUrl(event)">
      <button type="button" class="omnibox-leading" id="siteInfoBtn" title="Search" onclick="openPageInfo()">
        <span class="ph" data-ph="magnifying-glass" data-ph-size="15"></span>
      </button>
      <button type="button" class="engine-trigger omni" id="omniEngineBtn" title="Search engine" aria-haspopup="menu" onclick="toggleEnginePicker('omni', event)">
        <span class="engine-icon"><span class="engine-mark">D</span></span>
      </button>
      <span class="engine-sep" aria-hidden="true"></span>
      <span class="badge-private">
        <span class="ph" data-ph="detective" data-ph-size="13"></span>
        Private
      </span>
      <input id="omnibox" class="omnibox-input" type="text" placeholder="Search or enter website address…" autocomplete="off" spellcheck="false" onfocus="openOmniSuggest()" oninput="openOmniSuggest()" onkeydown="handleOmniKey(event)" onblur="setTimeout(closeOmniSuggest, 120)" />
      <button type="button" class="omnibox-zoom" id="zoomBtn" title="Reset zoom (Ctrl+0)" onclick="resetZoom()">100%</button>
      <button type="button" class="omnibox-star" id="bookmarkBtn" title="Bookmark this page (Ctrl+D)" onclick="send('toggle_bookmark')">
        <span class="ph" data-ph="star" data-ph-size="16"></span>
      </button>
    </form>

    <div class="nav-actions">
      <button class="icon-btn" id="downloadsBtn" title="Detected media" onclick="toggleGrabber(event)">
        <span class="ph" data-ph="download-simple" data-ph-size="17"></span>
        <span class="count-badge" id="dlBadge"></span>
      </button>
      <button class="icon-btn" id="menuBtn" title="Menu" onclick="toggleMenu(event)">
        <span class="ph" data-ph="dots-three-vertical" data-ph-size="17"></span>
      </button>
    </div>
  </header>

  <nav class="bookmarks-bar" id="bookmarksBar" aria-label="Bookmarks bar"></nav>

  <div class="grabber-backdrop" id="grabberBackdrop" onclick="closeGrabber()">
    <div class="grabber-popover" id="grabberPopover" onclick="event.stopPropagation()">
      <div class="grabber-head">
        <span class="grabber-head-icon"><span class="ph" data-ph="download-simple" data-ph-size="16"></span></span>
        <div class="grabber-head-meta">
          <div class="grabber-title" id="grabberTitle">Detected media</div>
          <div class="grabber-sub" id="grabberSub"></div>
        </div>
        <button class="icon-btn xs subtle" title="Close" onclick="closeGrabber()">
          <span class="ph" data-ph="x" data-ph-size="14"></span>
        </button>
      </div>
      <div class="grabber-body" id="grabberBody" onclick="handleGrabberClick(event)"></div>
    </div>
  </div>

  <div class="suggest-backdrop" id="suggestBackdrop" onclick="closeOmniSuggest()">
    <div class="omni-suggest" id="omniSuggest" role="listbox" onclick="event.stopPropagation()"></div>
  </div>

  <div class="find-backdrop" id="findBackdrop">
    <div class="find-bar" role="dialog" aria-label="Find in page" onclick="event.stopPropagation()">
      <span class="ph" data-ph="magnifying-glass" data-ph-size="14" style="color:var(--on-muted);flex-shrink:0;"></span>
      <input id="findInput" class="find-input" type="text" placeholder="Find in page…" autocomplete="off" spellcheck="false" oninput="runFind(true)" onkeydown="handleFindKey(event)" />
      <span id="findCount" style="font-family:var(--mono);font-size:10.5px;color:var(--on-muted);white-space:nowrap;padding:0 4px;"></span>
      <span class="find-sep" aria-hidden="true"></span>
      <button type="button" class="find-btn" title="Previous match (Shift+Enter)" onclick="runFind(false)">
        <span class="ph" data-ph="caret-up" data-ph-size="13"></span>
      </button>
      <button type="button" class="find-btn" title="Next match (Enter)" onclick="runFind(true)">
        <span class="ph" data-ph="caret-down" data-ph-size="13"></span>
      </button>
      <button type="button" class="find-btn" title="Close (Esc)" onclick="closeFindBar()">
        <span class="ph" data-ph="x" data-ph-size="13"></span>
      </button>
    </div>
  </div>

  <div class="tab-ctx-backdrop" id="tabCtxBackdrop" onclick="closeTabCtxMenu()">
    <div class="tab-ctx-menu" id="tabCtxMenu" role="menu" onclick="event.stopPropagation()"></div>
  </div>

  <div class="engine-backdrop" id="engineBackdrop" onclick="closeEnginePicker()">
    <div class="engine-menu" id="engineMenu" role="menu" onclick="event.stopPropagation()"></div>
  </div>

  <div class="menu-backdrop" id="menuBackdrop" onclick="closeOverlays()">
    <div class="menu" onclick="event.stopPropagation()">
      <div class="menu-head">
        <div class="menu-brand">
          <span class="brand-mark lg"><img src="__DAB_LOGO__" alt="" draggable="false"></span>
          <div>
            <strong>Dab Browser</strong>
            <span id="menuVersion">Desktop · v0.1.0</span>
          </div>
        </div>
      </div>

      <div class="menu-quick">
        <button class="menu-quick-btn" title="New tab (Ctrl+T)" onclick="closeOverlays(); send('new_tab', { is_private: false })">
          <span class="ph" data-ph="plus" data-ph-size="18"></span>
          <span>New tab</span>
        </button>
        <button class="menu-quick-btn" title="New private tab (Ctrl+Shift+N)" onclick="closeOverlays(); send('new_tab', { is_private: true })">
          <span class="ph" data-ph="detective" data-ph-size="18"></span>
          <span>Private</span>
        </button>
        <button class="menu-quick-btn" id="menuBookmarkBtn" title="Bookmark this page (Ctrl+D)" onclick="closeOverlays(); send('toggle_bookmark')">
          <span class="ph" data-ph="bookmark-simple" data-ph-size="18"></span>
          <span>Bookmark</span>
        </button>
        <button class="menu-quick-btn" title="Downloads (Ctrl+J)" onclick="openInternalTab('dab://downloads')">
          <span class="ph" data-ph="download-simple" data-ph-size="18"></span>
          <span>Downloads</span>
        </button>
        <button class="menu-quick-btn adblock-quick" id="menuAdblockQuick" title="Toggle ad blocker" onclick="send('toggle_adblock')">
          <span class="adblock-ring"><span class="ph" data-ph="shield-check" data-ph-size="17"></span></span>
          <span>Ad block</span>
        </button>
        <button class="menu-quick-btn" title="Switch light / dark theme" onclick="closeOverlays(); send('toggle_theme')">
          <span class="ph" id="menuThemeIcon" data-ph="moon" data-ph-size="18"></span>
          <span id="menuThemeQuickLabel">Light</span>
        </button>
      </div>

      <div class="menu-sep"></div>

      <button class="menu-item" onclick="openInternalTab('dab://downloads')">
        <span class="menu-ico"><span class="ph" data-ph="download-simple" data-ph-size="16"></span></span>
        <span class="menu-item-label">Downloads</span>
        <span class="meta"><span class="chip brand" id="menuDlChip">0 active</span><span class="shortcut">Ctrl+J</span></span>
      </button>
      <button class="menu-item" onclick="closeOverlays(); toggleBookmarksBar()">
        <span class="menu-ico"><span class="ph" data-ph="bookmark-simple" data-ph-size="16"></span></span>
        <span class="menu-item-label">Bookmarks bar</span>
        <span class="shortcut">Ctrl+Shift+B</span>
      </button>
      <button class="menu-item" onclick="openInternalTab('dab://bookmarks')">
        <span class="menu-ico"><span class="ph" data-ph="bookmarks" data-ph-size="16"></span></span>
        <span class="menu-item-label">Bookmarks &amp; History</span>
        <span class="shortcut">Ctrl+H</span>
      </button>
      <button class="menu-item" onclick="openModal('importModal')">
        <span class="menu-ico"><span class="ph" data-ph="download" data-ph-size="16"></span></span>
        <span class="menu-item-label">Import from browser…</span>
      </button>
      <button class="menu-item" id="menuFindBtn" onclick="openFindBar()">
        <span class="menu-ico"><span class="ph" data-ph="magnifying-glass" data-ph-size="16"></span></span>
        <span class="menu-item-label">Find in page…</span>
        <span class="shortcut">Ctrl+F</span>
      </button>
      <button class="menu-item" onclick="reopenClosedTab()">
        <span class="menu-ico"><span class="ph" data-ph="arrow-counter-clockwise" data-ph-size="16"></span></span>
        <span class="menu-item-label">Reopen closed tab</span>
        <span class="shortcut">Ctrl+Shift+T</span>
      </button>
      <button class="menu-item" id="menuPrintBtn" onclick="closeOverlays(); send('print_page')">
        <span class="menu-ico"><span class="ph" data-ph="printer" data-ph-size="16"></span></span>
        <span class="menu-item-label">Print…</span>
        <span class="shortcut">Ctrl+P</span>
      </button>
      <button class="menu-item" id="menuPdfBtn" onclick="closeOverlays(); send('save_page_as_pdf')">
        <span class="menu-ico"><span class="ph" data-ph="file-pdf" data-ph-size="16"></span></span>
        <span class="menu-item-label">Save as PDF</span>
      </button>
      <button class="menu-item" onclick="closeOverlays(); send('window_toggle_fullscreen')">
        <span class="menu-ico"><span class="ph" data-ph="arrows-out" data-ph-size="16"></span></span>
        <span class="menu-item-label">Full screen</span>
        <span class="shortcut">F11</span>
      </button>
      <button class="menu-item" onclick="closeOverlays(); send('open_downloads_dir')">
        <span class="menu-ico"><span class="ph" data-ph="folder-open" data-ph-size="16"></span></span>
        <span class="menu-item-label">Open downloads folder</span>
      </button>

      <div class="menu-sep"></div>

      <button class="menu-item" id="menuSettingsBtn" onclick="openInternalTab('dab://settings')">
        <span class="menu-ico"><span class="ph" data-ph="gear-six" data-ph-size="16"></span></span>
        <span class="menu-item-label">Settings</span>
        <span class="shortcut">Ctrl+,</span>
      </button>
      <div class="menu-foot">
        <span>Dab Browser Desktop · <strong>Made by Ajay</strong></span>
        <span id="menuFootVersion">v0.1.0</span>
      </div>
    </div>
  </div>
"##;
