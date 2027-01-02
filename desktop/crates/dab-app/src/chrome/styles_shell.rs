pub const CSS_SHELL: &str = r#"
  /* ── Frameless Title Bar + Tab Strip ─────────────────────────────── */
  .titlebar {
    height: var(--strip-h); display: flex; align-items: flex-end;
    background: var(--strip); position: relative; z-index: 20;
    padding-left: 8px; gap: 2px;
    border-bottom: 1px solid var(--outline-soft);
  }
  body.private .titlebar { background: var(--private-strip); border-bottom-color: transparent; }

  .brand-mark {
    width: 24px; height: 24px; margin-bottom: 8px; margin-right: 6px;
    display: inline-flex; align-items: center; justify-content: center;
    flex-shrink: 0; cursor: default;
    background: transparent; border-radius: 6px;
  }
  .brand-mark img { width: 22px; height: 22px; object-fit: contain; filter: none; }
  .brand-mark.lg {
    width: 34px; height: 34px; margin: 0; padding: 2px;
    border-radius: 8px; border: 1px solid var(--outline-soft); background: transparent;
    display: inline-flex; align-items: center; justify-content: center;
  }
  .brand-mark.lg img { width: 100%; height: 100%; object-fit: contain; display: block; filter: none; }

  .tab-list {
    display: flex; align-items: flex-end; gap: 2px; height: 100%;
    padding-top: 8px; flex: 0 1 auto; max-width: calc(100% - 250px);
    overflow-x: auto; overflow-y: hidden; scrollbar-width: none;
  }
  .tab-list::-webkit-scrollbar { display: none; }

  .tab {
    height: 32px; min-width: 112px; max-width: 208px; flex: 0 1 190px;
    display: flex; align-items: center; gap: 7px;
    padding: 0 6px 0 10px; border-radius: 6px 6px 0 0;
    background: transparent; color: var(--on-muted);
    font-size: 12px; font-weight: 500; cursor: pointer;
    position: relative; flex-shrink: 1;
    border: 1px solid transparent; border-bottom: none;
    transition: background var(--dur-fast) ease, color var(--dur-fast) ease;
  }
  .tab:hover { background: var(--hover); color: var(--on-surface); }
  .tab.active {
    background: var(--chrome); color: var(--on-surface); font-weight: 600;
    border-color: var(--outline-soft);
  }
  .tab.active::before {
    content: ""; position: absolute; top: -1px; left: -1px; right: -1px;
    height: 2px; background: var(--brand); border-radius: 2px 2px 0 0;
  }
  body.private .tab.active { background: var(--private-chrome); }
  body.private .tab.active::before { background: var(--brand); }
  .tab.private-tab .tab-favicon-wrap { color: var(--brand); }

  .tab-favicon-wrap {
    width: 16px; height: 16px; display: inline-flex; align-items: center; justify-content: center;
    flex-shrink: 0; color: var(--on-muted); border-radius: 3px; overflow: hidden;
  }
  .tab-favicon { width: 15px; height: 15px; object-fit: contain; }
  .tab-favicon.logo-tab { filter: none; background: #FFFFFF; border-radius: 3px; padding: 1px; }
  .tab-favicon-wrap .fav-img { width: 15px; height: 15px; object-fit: contain; }
  .tab-fallback {
    width: 15px; height: 15px; border-radius: 3px; background: var(--brand-soft);
    color: var(--brand); font-size: 9px; font-weight: 700;
    display: inline-flex; align-items: center; justify-content: center;
  }
  .tab-title { flex: 1; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .tab-close {
    width: 19px; height: 19px; border: none; border-radius: var(--r-sm);
    background: transparent; color: var(--on-muted);
    display: inline-flex; align-items: center; justify-content: center;
    opacity: 0; flex-shrink: 0;
    transition: opacity var(--dur-fast) ease, background var(--dur-fast) ease, color var(--dur-fast) ease;
  }
  .tab:hover .tab-close, .tab.active .tab-close { opacity: 1; }
  .tab-close:hover { background: var(--danger-soft); color: var(--danger); }

  .new-tab-btn {
    width: 28px; height: 28px; margin: 0 2px 4px 2px; border: none;
    border-radius: var(--r-md); background: transparent; color: var(--on-muted);
    display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0;
    transition: background var(--dur-fast) ease, color var(--dur-fast) ease;
  }
  .new-tab-btn:hover { background: var(--hover); color: var(--on-surface); }
  .new-tab-btn:active { background: var(--press); }

  .titlebar-drag { flex: 1; height: 100%; min-width: 24px; }

  .window-controls { display: flex; align-self: flex-start; height: var(--strip-h); flex-shrink: 0; }
  .win-btn {
    width: 44px; height: var(--strip-h); border: none; background: transparent;
    color: var(--on-surface); display: inline-flex; align-items: center; justify-content: center;
    transition: background var(--dur-fast) ease, color var(--dur-fast) ease;
  }
  .win-btn:hover { background: var(--hover); }
  .win-btn:active { background: var(--press); }
  .win-btn.close:hover { background: #C42B1C; color: #FFFFFF; }
  .win-btn .restore-icon { display: none; }
  body.maximized .win-btn .max-icon { display: none; }
  body.maximized .win-btn .restore-icon { display: inline-flex; }

  /* ── Navigation + Omnibox Bar ─────────────────────────────────────── */
  .nav-bar {
    height: var(--nav-h); display: flex; align-items: center; gap: 4px;
    padding: 0 8px; background: var(--chrome);
    border-bottom: 1px solid var(--outline); position: relative; z-index: 19;
  }
  body.private .nav-bar { background: var(--private-chrome); border-bottom-color: transparent; }
  .nav-group { display: flex; align-items: center; gap: 1px; flex-shrink: 0; }

  .omnibox-wrap {
    flex: 1; min-width: 200px; height: 34px; display: flex; align-items: center; gap: 4px;
    margin: 0 6px; padding: 0 4px 0 3px;
    background: var(--surface-container); border: 1px solid var(--outline-soft);
    border-radius: var(--r-md); position: relative;
    transition: background var(--dur-fast) ease, border-color var(--dur-fast) ease, box-shadow var(--dur-fast) ease;
  }
  body.private .omnibox-wrap { background: var(--brand-softer); }
  .omnibox-wrap:hover { border-color: var(--outline); }
  .omnibox-wrap:focus-within {
    background: var(--surface); border-color: var(--brand);
    box-shadow: 0 0 0 2px var(--brand-soft);
  }
  .omnibox-leading {
    width: 26px; height: 26px; border: none; border-radius: var(--r-sm);
    background: transparent; color: var(--on-muted);
    display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0;
  }
  .omnibox-leading:hover { background: var(--hover); color: var(--on-surface); }
  .badge-private {
    height: 20px; padding: 0 7px; border-radius: var(--r-sm);
    background: var(--brand-container); color: var(--on-brand-container);
    font-size: 10px; font-weight: 700; letter-spacing: 0.04em; text-transform: uppercase;
    align-items: center; gap: 4px; display: none; flex-shrink: 0;
  }
  body.private .badge-private { display: inline-flex; }
  .omnibox-input {
    flex: 1; min-width: 0; height: 100%; border: none; outline: none;
    background: transparent; color: var(--on-surface);
    font-size: 13px; font-weight: 400;
  }
  .omnibox-input::placeholder { color: var(--on-muted); }
  .omnibox-star {
    width: 26px; height: 26px; border: none; border-radius: var(--r-sm);
    background: transparent; color: var(--on-muted);
    display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0;
    transition: background var(--dur-fast) ease, color var(--dur-fast) ease;
  }
  .omnibox-star:hover { background: var(--hover); color: var(--on-surface); }
  .omnibox-star.active { color: var(--brand); }
  .omnibox-star:disabled { opacity: 0.3; pointer-events: none; }

  .nav-actions { display: flex; align-items: center; gap: 1px; flex-shrink: 0; }
  .count-badge {
    position: absolute; top: 1px; right: 0; min-width: 14px; height: 14px;
    padding: 0 3px; border-radius: 3px;
    background: var(--brand); color: var(--on-brand);
    font-family: var(--mono); font-size: 8.5px; font-weight: 700; line-height: 14px; text-align: center;
    display: none; border: 1.5px solid var(--chrome); box-sizing: content-box;
  }
  .count-badge.show { display: inline-block; }

  /* ── Overflow Menu ────────────────────────────────────────────────── */
  .menu-backdrop { position: fixed; inset: 0; z-index: 60; display: none; }
  .menu-backdrop.open { display: block; }
  .menu {
    position: fixed; top: calc(var(--toolbar-h) + 6px); right: 8px;
    width: 332px; max-height: calc(100vh - var(--toolbar-h) - 20px);
    overflow-y: auto; padding: 8px;
    background: var(--surface); border: 1px solid var(--outline);
    border-radius: var(--r-lg); box-shadow: var(--shadow-lg);
    display: flex; flex-direction: column; gap: 2px;
    animation: menu-in 140ms var(--ease-out);
  }
  .menu-head {
    display: flex; align-items: center; justify-content: space-between; gap: 10px;
    padding: 4px 4px 10px;
  }
  .menu-brand { display: flex; align-items: center; gap: 9px; min-width: 0; }
  .menu-brand strong { display: block; font-family: var(--display-font); font-size: 13.5px; font-weight: 700; letter-spacing: -0.01em; }
  .menu-brand span { display: block; font-family: var(--mono); font-size: 10px; color: var(--on-muted); letter-spacing: 0.01em; }

  .menu-quick {
    display: grid; grid-template-columns: repeat(3, 1fr); gap: 1px; padding: 1px;
    background: var(--outline-soft); border: 1px solid var(--outline-soft);
    border-radius: var(--r-md); overflow: hidden;
  }
  .menu-quick-btn {
    border: none; border-radius: 0; background: var(--surface);
    padding: 9px 4px 7px; display: flex; flex-direction: column; align-items: center; gap: 5px;
    font-size: 10.5px; font-weight: 600; color: var(--on-muted);
    transition: background var(--dur-fast) ease, color var(--dur-fast) ease;
  }
  .menu-quick-btn:hover { background: var(--surface-container); color: var(--on-surface); }
  .menu-quick-btn:active { background: var(--surface-high); }
  .menu-quick-btn.active { color: var(--brand); }
  .menu-quick-btn:disabled { opacity: 0.38; pointer-events: none; }

  .menu-sep { height: 1px; background: var(--outline-soft); margin: 6px 6px; }
  .menu-item {
    width: 100%; min-height: 34px; padding: 0 8px; border: none;
    border-radius: 5px; background: transparent; color: var(--on-surface);
    font-size: 12.5px; font-weight: 500; text-align: left;
    display: flex; align-items: center; gap: 9px; flex-shrink: 0;
    transition: background var(--dur-fast) ease;
  }
  .menu-item:hover { background: var(--hover); }
  .menu-item .menu-ico { color: var(--on-muted); width: 18px; display: inline-flex; justify-content: center; }
  .menu-item-label { flex: 1; min-width: 0; }
  .menu-item .shortcut {
    margin-left: auto; color: var(--on-muted); font-family: var(--mono);
    font-size: 9.5px; font-weight: 400; letter-spacing: 0.02em;
    display: inline-flex; align-items: center; gap: 6px;
  }
  .menu-item .meta { margin-left: auto; display: inline-flex; align-items: center; gap: 6px; }
  .menu-item .meta .chip { height: 18px; font-size: 9.5px; padding: 0 5px; }
  .menu-foot {
    margin-top: 4px; padding: 8px 6px 2px; border-top: 1px solid var(--outline-soft);
    color: var(--on-muted); font-size: 10.5px;
    display: flex; justify-content: space-between; gap: 8px;
  }
  .menu-foot strong { color: var(--on-surface); font-weight: 600; }
  .menu-foot span:last-child { font-family: var(--mono); font-size: 10px; }
  .menu-item .shortcut, .menu-foot { user-select: none; }
"#;
