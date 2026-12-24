pub const CSS_SETTINGS: &str = r#"
  /* ── Settings modal shell: two-pane ──────────────────────────────── */
  .modal.settings-modal {
    width: min(980px, calc(100vw - 40px)); max-width: 980px;
    height: min(740px, calc(100vh - 40px)); max-height: calc(100vh - 40px);
    padding: 0; gap: 0; overflow: hidden;
  }
  .settings-shell {
    display: grid; grid-template-columns: 264px minmax(0, 1fr);
    height: 100%; min-height: 0;
  }

  .settings-side {
    display: flex; flex-direction: column; min-height: 0;
    background: var(--surface-container);
    border-right: 1px solid var(--outline-soft);
  }
  .settings-side-head {
    display: flex; align-items: center; justify-content: space-between; gap: 8px;
    padding: 14px 10px 10px 12px;
  }
  .settings-side-title { display: flex; align-items: center; gap: 9px; min-width: 0; }
  .settings-side-title h3 {
    font-family: var(--display-font); font-size: 16px; font-weight: 700; letter-spacing: -0.02em; line-height: 1.2;
  }
  .settings-side-title p {
    font-family: var(--mono); font-size: 9.5px; color: var(--on-muted);
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis; margin-top: 1px;
  }

  .settings-search {
    display: flex; align-items: center; gap: 6px; height: 32px;
    margin: 0 12px 10px; padding: 0 6px 0 9px;
    background: var(--input-bg); border: 1px solid var(--outline);
    border-radius: var(--r-md); color: var(--on-muted);
    transition: border-color var(--dur-fast) ease, box-shadow var(--dur-fast) ease;
  }
  .settings-search:focus-within { border-color: var(--brand); box-shadow: 0 0 0 2px var(--brand-soft); }
  .settings-search input {
    flex: 1; min-width: 0; height: 100%; border: none; outline: none;
    background: transparent; color: var(--on-surface); font-size: 12px;
  }
  .settings-search input::placeholder { color: var(--on-muted); }
  .settings-search-clear {
    width: 20px; height: 20px; border: none; border-radius: var(--r-sm);
    background: transparent; color: var(--on-muted);
    display: inline-flex; align-items: center; justify-content: center;
  }
  .settings-search-clear:hover { background: var(--hover); color: var(--on-surface); }

  .settings-nav {
    flex: 1; min-height: 0; overflow-y: auto; padding: 2px 8px 14px;
    display: flex; flex-direction: column; gap: 12px;
  }
  .settings-nav-label {
    padding: 4px 8px 5px; font-family: var(--mono); font-size: 9px; font-weight: 600;
    letter-spacing: 0.09em; text-transform: uppercase; color: var(--on-muted);
  }
  .settings-nav-item {
    width: 100%; display: flex; align-items: center; gap: 9px;
    padding: 6px 8px; border: none; border-radius: var(--r-md);
    background: transparent; color: var(--on-surface); text-align: left;
    position: relative; transition: background var(--dur-fast) ease;
  }
  .settings-nav-item:hover { background: var(--hover); }
  .settings-nav-item.active { background: var(--surface); box-shadow: inset 2px 0 0 var(--brand); }
  .settings-nav-ico { width: 22px; height: 22px; display: inline-flex; align-items: center; justify-content: center; color: var(--on-muted); flex-shrink: 0; }
  .settings-nav-item.active .settings-nav-ico { color: var(--brand); }
  .nav-logo { width: 18px; height: 18px; object-fit: contain; filter: none; background: #FFFFFF; border-radius: 4px; padding: 1px; }
  .settings-nav-text { flex: 1; min-width: 0; }
  .settings-nav-text strong { display: block; font-size: 12px; font-weight: 600; letter-spacing: -0.005em; }
  .settings-nav-text span {
    display: block; font-size: 10px; color: var(--on-muted); margin-top: 1px;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .settings-nav-caret { color: var(--on-muted); opacity: 0; flex-shrink: 0; transition: opacity var(--dur-fast) ease; }
  .settings-nav-item:hover .settings-nav-caret { opacity: 0.45; }
  .settings-nav-item.active .settings-nav-caret { opacity: 0.75; }
  .settings-nav-empty {
    display: flex; flex-direction: column; align-items: center; gap: 8px;
    padding: 26px 12px; color: var(--on-muted); font-size: 11.5px; text-align: center; line-height: 1.5;
  }

  .settings-main {
    display: flex; flex-direction: column; min-width: 0; min-height: 0;
    background: var(--surface);
  }
  .settings-main-head {
    display: flex; align-items: flex-start; gap: 8px;
    padding: 16px 22px 13px; border-bottom: 1px solid var(--outline-soft); flex-shrink: 0;
  }
  .settings-back { margin-top: 2px; }
  .settings-main-title { flex: 1; min-width: 0; }
  .settings-eyebrow {
    display: block; font-family: var(--mono); font-size: 9px; font-weight: 600;
    letter-spacing: 0.09em; text-transform: uppercase; color: var(--on-muted); margin-bottom: 4px;
  }
  .settings-main-title h3 {
    font-family: var(--display-font); font-size: 19px; font-weight: 700;
    letter-spacing: -0.02em; line-height: 1.2;
  }
  .settings-main-title p { font-size: 11.5px; color: var(--on-muted); margin-top: 3px; line-height: 1.45; }
  .settings-pane {
    flex: 1; min-height: 0; overflow-y: auto; padding: 16px 22px 26px;
    scroll-behavior: smooth;
  }
  .settings-page { display: flex; flex-direction: column; gap: 16px; }

  .settings-group-label {
    padding: 0 2px 6px; font-family: var(--mono); font-size: 9px; font-weight: 600;
    letter-spacing: 0.09em; text-transform: uppercase; color: var(--on-muted);
  }
  .settings-card {
    border: 1px solid var(--outline-soft); border-radius: var(--r-lg);
    background: var(--surface-container); overflow: hidden;
  }
  .settings-note { font-size: 11px; color: var(--on-muted); line-height: 1.55; padding: 6px 2px 0; }

  /* ── Rows ─────────────────────────────────────────────────────────── */
  .settings-row {
    display: flex; align-items: center; gap: 10px; width: 100%;
    min-height: 52px; padding: 9px 12px; border: none; background: transparent;
    color: var(--on-surface); text-align: left; font-size: inherit;
  }
  .settings-row + .settings-row,
  .settings-row + .settings-check-row,
  .settings-check-row + .settings-row,
  .settings-check-row + .settings-check-row { border-top: 1px solid var(--outline-soft); }
  .settings-row.clickable, .settings-row.selectable, .settings-check-row {
    cursor: pointer; transition: background var(--dur-fast) ease;
  }
  .settings-row.clickable:hover, .settings-row.selectable:hover, .settings-check-row:hover { background: var(--hover); }
  .settings-row.selectable.selected { background: var(--brand-softer); }
  .settings-row.selectable.selected:hover { background: var(--brand-soft); }
  .settings-row.selectable.disabled { opacity: 0.55; cursor: default; }
  .settings-row.selectable.disabled:hover { background: transparent; }

  .settings-row-ico {
    width: 22px; height: 22px; display: inline-flex; align-items: center; justify-content: center;
    color: var(--on-muted); flex-shrink: 0;
  }
  .settings-row-ico.logo img { width: 19px; height: 19px; object-fit: contain; filter: none; background: #FFFFFF; border-radius: 4px; padding: 1px; }
  .settings-row-ico.engine-mark {
    width: 26px; height: 26px; border: 1px solid var(--outline-soft); border-radius: 4px;
    background: var(--surface); color: var(--on-surface);
    font-family: var(--mono); font-size: 10.5px; font-weight: 700; letter-spacing: -0.02em;
  }
  .settings-row-text { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
  .settings-row-text strong { font-size: 12.5px; font-weight: 600; line-height: 1.35; }
  .settings-row-text > span, .settings-row-text > span:not(.mini-tag) {
    font-size: 11px; color: var(--on-muted); line-height: 1.45;
  }
  .settings-row-text strong .mini-tag { margin-left: 4px; }
  .settings-row-value {
    font-family: var(--mono); font-size: 10.5px; color: var(--on-muted); white-space: nowrap; flex-shrink: 0;
  }
  .settings-row-caret { color: var(--on-muted); opacity: 0.55; display: inline-flex; flex-shrink: 0; }
  .settings-row.selectable:hover .settings-row-caret { opacity: 1; color: var(--brand); }

  .settings-check-row {
    display: flex; align-items: center; gap: 10px; padding: 10px 12px; width: 100%;
  }
  .settings-check-row input[type="checkbox"] { margin: 0; }

  .settings-field-row { display: flex; flex-direction: column; gap: 10px; padding: 12px; }
  .settings-form-row { display: flex; gap: 8px; align-items: center; flex-wrap: wrap; }
  .settings-form-row .text-input { flex: 1; min-width: 180px; }

  .settings-form { display: flex; flex-direction: column; gap: 12px; padding: 12px; }
  .settings-form-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(190px, 1fr)); gap: 10px; }
  .field label {
    display: block; margin-bottom: 5px; font-family: var(--mono); font-size: 9px; font-weight: 600;
    letter-spacing: 0.07em; text-transform: uppercase; color: var(--on-muted);
  }
  .field .text-input { width: 100%; }
  .settings-form-foot { display: flex; align-items: center; justify-content: space-between; gap: 10px; flex-wrap: wrap; }
  .settings-form-foot.padded { padding: 0 2px; }
  .settings-form-actions { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
  .settings-inline-note { font-size: 11px; color: var(--on-muted); line-height: 1.5; }
  .settings-inline-note code { font-size: 10.5px; color: var(--on-surface); background: var(--surface-high); padding: 1px 4px; border-radius: 3px; }

  /* ── Text size ───────────────────────────────────────────────────── */
  .text-preview-card { padding: 16px; display: flex; flex-direction: column; gap: 8px; }
  .text-preview-card strong {
    display: block; font-family: var(--display-font); font-weight: 700;
    letter-spacing: -0.02em; line-height: 1.2; transition: font-size 80ms linear;
  }
  .text-preview-card p { color: var(--on-muted); line-height: 1.55; transition: font-size 80ms linear; max-width: 560px; }
  .text-size-card { padding: 14px 14px 10px; display: flex; flex-direction: column; gap: 6px; }
  .text-size-meta { display: flex; align-items: baseline; justify-content: space-between; padding: 0 2px; }
  .ts-a { font-family: var(--display-font); font-weight: 700; color: var(--on-muted); line-height: 1; }
  .ts-value { font-family: var(--mono); font-size: 11.5px; font-weight: 600; color: var(--on-surface); }
  .range { width: 100%; height: 22px; cursor: pointer; }
  .ts-scale {
    display: flex; justify-content: space-between; padding: 0 2px;
    font-family: var(--mono); font-size: 9px; color: var(--on-muted); letter-spacing: 0.03em;
  }

  /* ── Backup ──────────────────────────────────────────────────────── */
  .backup-sections {
    border: 1px solid var(--outline-soft); border-radius: var(--r-md);
    background: var(--surface); overflow: hidden;
  }
  .backup-sections .settings-check-row + .settings-check-row { border-top: 1px solid var(--outline-soft); }

  /* ── Danger zone ─────────────────────────────────────────────────── */
  .settings-danger-zone {
    display: flex; align-items: center; justify-content: space-between; gap: 14px; flex-wrap: wrap;
    padding: 12px 14px; border: 1px solid var(--outline); border-left: 3px solid var(--danger-solid);
    border-radius: var(--r-lg); background: var(--surface-container);
  }
  .settings-danger-zone .settings-row-text { flex: 1; min-width: 220px; }

  /* ── Extensions placeholder ──────────────────────────────────────── */
  .placeholder-card {
    display: flex; align-items: flex-start; gap: 12px; padding: 15px;
    border: 1px dashed var(--outline-strong); border-radius: var(--r-lg); background: var(--surface);
  }
  .placeholder-card strong { display: block; font-size: 13px; font-weight: 600; }
  .placeholder-card p { font-size: 11.5px; color: var(--on-muted); line-height: 1.55; margin-top: 3px; max-width: 540px; }

  /* ── About / Credits / Repo ──────────────────────────────────────── */
  .about-hero {
    display: flex; align-items: center; gap: 15px; padding: 16px;
    border: 1px solid var(--outline-soft); border-radius: var(--r-lg); background: var(--surface-container);
  }
  .about-brand-mark {
    width: 64px; height: 64px; border-radius: var(--r-lg); border: 1px solid var(--outline);
    background: #FFFFFF; display: flex; align-items: center; justify-content: center; flex-shrink: 0;
    color: var(--brand);
  }
  .about-brand-mark img { width: 42px; height: 42px; object-fit: contain; filter: none; }
  .about-hero-text { min-width: 0; }
  .about-hero-text .hero-kicker { margin-bottom: 5px; }
  .about-hero h2 {
    font-family: var(--display-font); font-size: 21px; font-weight: 700;
    letter-spacing: -0.025em; line-height: 1.15;
  }
  .about-hero h2 span {
    font-family: var(--mono); font-size: 9.5px; font-weight: 500; letter-spacing: 0.08em;
    text-transform: uppercase; color: var(--on-muted); vertical-align: middle; margin-left: 5px;
  }
  .about-hero p { font-size: 11.5px; color: var(--on-muted); line-height: 1.55; margin-top: 5px; max-width: 560px; }

  .about-facts { display: grid; grid-template-columns: repeat(auto-fit, minmax(140px, 1fr)); gap: 8px; }
  .about-fact {
    display: flex; flex-direction: column; gap: 2px; padding: 9px 10px;
    border: 1px solid var(--outline-soft); border-radius: var(--r-md); background: var(--surface);
  }
  .about-fact span { font-family: var(--mono); font-size: 8.5px; font-weight: 600; letter-spacing: 0.08em; text-transform: uppercase; color: var(--on-muted); }
  .about-fact strong { font-size: 12px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }

  .stack-list { display: flex; flex-direction: column; }
  .stack-row { display: flex; flex-direction: column; gap: 2px; padding: 10px 12px; }
  .stack-row + .stack-row { border-top: 1px solid var(--outline-soft); }
  .stack-row strong { font-size: 12.5px; font-weight: 600; }
  .stack-row span { font-size: 11px; color: var(--on-muted); line-height: 1.45; }

  .repo-card {
    display: flex; flex-direction: column; gap: 12px; padding: 16px;
    border: 1px solid var(--outline-soft); border-radius: var(--r-lg); background: var(--surface-container);
  }
  .repo-head { display: flex; align-items: center; gap: 12px; }
  .repo-head strong { display: block; font-family: var(--display-font); font-size: 15px; font-weight: 700; letter-spacing: -0.01em; }
  .repo-head code { display: block; font-size: 10.5px; color: var(--on-muted); margin-top: 2px; word-break: break-all; }
  .repo-card p { font-size: 11.5px; color: var(--on-muted); line-height: 1.55; }
  .repo-actions { display: flex; gap: 8px; flex-wrap: wrap; }

  @media (max-width: 860px) {
    .settings-shell { grid-template-columns: 218px minmax(0, 1fr); }
    .settings-main-head { padding: 14px 16px 11px; }
    .settings-pane { padding: 14px 16px 22px; }
    .settings-nav-text span { display: none; }
  }
"#;
