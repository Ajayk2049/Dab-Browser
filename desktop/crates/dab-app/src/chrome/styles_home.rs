pub const CSS_HOME: &str = r#"
  .home {
    height: calc(100% - var(--toolbar-h)); overflow-y: auto; overflow-x: hidden;
    background: var(--bg); display: none; position: relative;
  }
  body.home-active .home { display: block; }
  body.private .home { background: var(--private-bg); }

  .home-inner {
    width: 100%; max-width: 1060px; margin: 0 auto;
    padding: 52px 32px 56px; display: flex; flex-direction: column; gap: 26px;
  }

  /* ── Central search box ──────────────────────────────────────────── */
  .home-search-wrap {
    width: 100%; display: flex; justify-content: center;
    padding: 12px 0 20px;
  }
  .home-search {
    width: 100%; max-width: 680px; height: 56px;
    display: flex; align-items: center; gap: 10px;
    padding: 0 10px 0 11px;
    background: var(--surface); border: 1px solid var(--outline);
    border-radius: 999px;
    box-shadow: 0 2px 8px rgba(0,0,0,0.08);
    transition: border-color var(--dur-fast) ease, background var(--dur-fast) ease, box-shadow var(--dur-fast) ease;
  }
  .home-search:hover { border-color: var(--outline-strong); }
  .home-search:focus-within {
    border-color: var(--brand);
    box-shadow: 0 0 0 3px var(--brand-softer);
  }
  .home-search-ico {
    display: inline-flex; align-items: center; justify-content: center;
    color: var(--on-muted); flex-shrink: 0;
  }
  .home-search:focus-within .home-search-ico { color: var(--brand); }
  .home-search input {
    flex: 1; min-width: 0; height: 100%;
    border: none; outline: none; background: transparent;
    color: var(--on-surface); font-size: 16px; font-weight: 400;
    letter-spacing: -0.01em;
  }
  .home-search input::placeholder { color: var(--on-muted); }
  .home-search-go {
    width: 38px; height: 38px; border-radius: 999px;
    border: 1px solid transparent; background: var(--surface-container);
    color: var(--on-muted); display: inline-flex; align-items: center; justify-content: center;
    flex-shrink: 0;
    transition: background var(--dur-fast) ease, color var(--dur-fast) ease, border-color var(--dur-fast) ease;
  }
  .home-search-go:hover {
    background: var(--brand); color: var(--on-brand); border-color: var(--brand);
  }
  .home-shortcuts { margin-top: 8px; }
  .hero-kicker {
    display: flex; align-items: center; gap: 6px; margin-bottom: 10px;
    font-family: var(--mono); font-size: 10px; font-weight: 500;
    letter-spacing: 0.08em; text-transform: uppercase; color: var(--on-muted);
  }
  .hero-kicker img { width: 16px; height: 16px; object-fit: contain; filter: none; background: #FFFFFF; border-radius: 3px; padding: 1px; }
  .hero-kicker-sep { opacity: 0.5; }
  .hero-kicker.centered { justify-content: center; }

  /* ── Sections ────────────────────────────────────────────────────── */
  .home-block { display: flex; flex-direction: column; }
  .section-head { display: flex; align-items: center; justify-content: space-between; gap: 12px; margin-bottom: 10px; }
  .section-title { display: flex; align-items: baseline; gap: 9px; min-width: 0; }
  .section-title h2 {
    font-family: var(--display-font); font-size: 14px; font-weight: 700; letter-spacing: -0.01em;
  }
  .section-title span {
    font-family: var(--mono); font-size: 9.5px; letter-spacing: 0.06em;
    text-transform: uppercase; color: var(--on-muted);
  }
  .section-link {
    height: 26px; padding: 0 8px; border: 1px solid transparent; border-radius: var(--r-sm);
    background: transparent; color: var(--brand); font-size: 11.5px; font-weight: 600;
    display: inline-flex; align-items: center; gap: 5px; white-space: nowrap;
    transition: background var(--dur-fast) ease, border-color var(--dur-fast) ease;
  }
  .section-link:hover { background: var(--brand-softer); border-color: var(--outline-soft); }

  /* ── Quick links: compact square tiles with larger icons ─────────── */
  .quick-grid {
    display: flex; flex-wrap: wrap; justify-content: center;
    gap: 16px 20px; max-width: 780px; margin: 0 auto;
  }
  .ql-item { position: relative; width: 70px; min-width: 0; display: flex; flex-direction: column; align-items: center; gap: 7px; }
  .ql-tile {
    width: 58px; height: 58px; padding: 6px; border-radius: 14px;
    border: 1px solid var(--outline-soft); background: var(--surface);
    display: flex; align-items: center; justify-content: center; position: relative;
    transition: border-color var(--dur-fast) ease, background var(--dur-fast) ease, transform 90ms ease;
  }
  .ql-item:hover .ql-tile { border-color: var(--brand); background: var(--surface-container); }
  .ql-item:active .ql-tile { transform: translateY(1px); }
  .ql-tile img.ql-img { width: 40px; height: 40px; object-fit: contain; border-radius: 8px; }
  .ql-tile .ql-letter {
    width: 100%; height: 100%; display: flex; align-items: center; justify-content: center;
    font-family: var(--display-font); font-size: 24px; font-weight: 700; color: var(--on-surface);
  }
  .ql-tile.add {
    border: 1px dashed var(--outline-strong); background: transparent; color: var(--brand);
  }
  .ql-tile.add:hover { border-style: solid; border-color: var(--brand); background: var(--brand-softer); }
  .ql-label {
    font-size: 11px; color: var(--on-muted); font-weight: 500; text-align: center;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .ql-remove {
    position: absolute; top: 4px; right: 4px; width: 18px; height: 18px;
    border-radius: var(--r-sm); border: 1px solid var(--outline);
    background: var(--surface); color: var(--on-muted);
    display: inline-flex; align-items: center; justify-content: center;
    opacity: 0; z-index: 2;
    transition: opacity var(--dur-fast) ease, color var(--dur-fast) ease, border-color var(--dur-fast) ease;
  }
  .ql-item:hover .ql-remove { opacity: 1; }
  .ql-remove:hover { color: var(--danger); border-color: var(--danger); }

  /* ── Bookmarks + Recent split ────────────────────────────────────── */
  .home-split {
    display: grid; grid-template-columns: repeat(auto-fit, minmax(310px, 1fr));
    gap: 22px 26px; align-items: start;
  }
  .home-split.single { grid-template-columns: 1fr; }
  .home-panel { min-width: 0; }
  .home-list {
    background: var(--surface); border: 1px solid var(--outline-soft);
    border-radius: var(--r-lg); overflow: hidden;
  }
  .home-row {
    width: 100%; border: none; background: transparent; color: inherit;
    display: flex; align-items: center; gap: 10px; padding: 9px 10px; text-align: left;
    transition: background var(--dur-fast) ease;
  }
  .home-row + .home-row { border-top: 1px solid var(--outline-soft); }
  .home-row:hover { background: var(--surface-container); }

  .row-fav {
    width: 26px; height: 26px; border-radius: 5px; background: var(--surface-container);
    display: inline-flex; align-items: center; justify-content: center;
    flex-shrink: 0; overflow: hidden; color: var(--on-muted);
  }
  .home-row:hover .row-fav { background: var(--surface-high); }
  .row-fav img { width: 16px; height: 16px; object-fit: contain; }
  .row-fav .row-fav-letter {
    font-family: var(--display-font); font-size: 12px; font-weight: 700; color: var(--on-surface);
    display: inline-flex; align-items: center; justify-content: center;
  }
  .row-text { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 1px; }
  .row-title { font-size: 12.5px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .row-sub { font-size: 11px; color: var(--on-muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .row-arrow { color: var(--on-muted); opacity: 0.5; flex-shrink: 0; }
  .home-row:hover .row-arrow { opacity: 1; color: var(--brand); }
  .home-empty {
    display: flex; align-items: center; gap: 10px; padding: 13px 12px;
    color: var(--on-muted); font-size: 11.5px; line-height: 1.5;
  }
  .home-empty .glyph-box { width: 28px; height: 28px; }
  .home-empty kbd { margin: 0 1px; }

  .home-hidden-note {
    display: flex; align-items: center; gap: 12px; padding: 13px 14px;
    background: var(--surface); border: 1px dashed var(--outline-strong);
    border-radius: var(--r-lg); color: var(--on-muted);
  }
  .home-hidden-note > .ph { color: var(--on-muted); flex-shrink: 0; }
  .home-hidden-note > div { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 1px; }
  .home-hidden-note strong { color: var(--on-surface); font-size: 12.5px; font-weight: 600; }
  .home-hidden-note span { font-size: 11.5px; }

  /* ── Private home ────────────────────────────────────────────────── */
  .private-home {
    min-height: 100%; display: none; align-items: center; justify-content: center;
    padding: 34px 24px 56px;
  }
  body.incognito-home .private-home { display: flex; }
  body.incognito-home .explore-home { display: none; }
  .private-inner {
    width: 100%; max-width: 520px; display: flex; flex-direction: column;
    align-items: center; gap: 9px;
  }
  .private-badge {
    width: 62px; height: 62px; border-radius: 14px; margin-bottom: 4px;
    border: 1px solid var(--outline); background: var(--surface); color: var(--brand);
    display: flex; align-items: center; justify-content: center;
  }
  .private-inner h1 {
    font-family: var(--display-font); font-size: 24px; font-weight: 700;
    letter-spacing: -0.025em; text-align: center;
  }
  .private-inner > p { font-size: 12.5px; color: var(--on-muted); text-align: center; max-width: 400px; line-height: 1.55; }
  .privacy-card {
    width: 100%; margin-top: 10px; padding: 16px 16px 12px;
    background: var(--surface); border: 1px solid var(--outline-soft);
    border-radius: var(--r-lg); display: flex; flex-direction: column; gap: 7px;
  }
  .privacy-card h3 {
    font-family: var(--mono); font-size: 9.5px; font-weight: 600;
    letter-spacing: 0.07em; text-transform: uppercase; color: var(--on-muted);
    margin-bottom: 2px;
  }
  .privacy-row { display: flex; align-items: center; gap: 9px; font-size: 12.5px; padding: 3px 0; }
  .privacy-row.danger .privacy-ico { color: var(--danger); }
  .privacy-ico { width: 18px; display: inline-flex; justify-content: center; color: var(--on-muted); flex-shrink: 0; }
  .privacy-card .divider { margin: 6px 0; }

  @media (max-width: 760px) {
    .home-inner { padding: 32px 18px 44px; gap: 22px; }
    .home-search-wrap { padding: 18px 0 24px; }
    .home-search { height: 52px; }
    .quick-grid { grid-template-columns: repeat(auto-fill, minmax(76px, 1fr)); }
  }
"#;
