pub const CSS_OVERLAYS: &str = r#"
  /* ── Focus stage behind overlays ──────────────────────────────────── */
  .overlay-stage {
    position: fixed; inset: 0; z-index: 1; display: none;
    align-items: center; justify-content: center; background: transparent;
    pointer-events: none;
  }
  .menu-quick-btn.adblock-quick .adblock-ring {
    width: 28px; height: 28px; border-radius: 999px;
    display: inline-flex; align-items: center; justify-content: center;
    border: 1.5px solid transparent; background: transparent; color: var(--on-muted);
    transition: background 150ms ease, border-color 150ms ease, color 150ms ease;
  }
  .menu-quick-btn.adblock-quick.enabled .adblock-ring {
    background: rgba(163, 217, 119, 0.22);
    border-color: #93C572;
    color: #93C572;
  }
  html[data-theme="light"] .menu-quick-btn.adblock-quick.enabled .adblock-ring {
    background: rgba(147, 197, 114, 0.24);
    border-color: #6B9E4E;
    color: #55843A;
  }
  .menu-quick-btn.adblock-quick.enabled > span:last-child {
    color: #93C572;
  }
  html[data-theme="light"] .menu-quick-btn.adblock-quick.enabled > span:last-child {
    color: #55843A;
  }
  .overlay-stage-mark { width: 170px; height: 170px; object-fit: contain; opacity: 0.06; filter: none; }

  /* ── Modal Foundation ─────────────────────────────────────────────── */
  .modal-backdrop {
    position: fixed; inset: 0; z-index: 70; display: none;
    align-items: center; justify-content: center; padding: 20px;
    background: var(--scrim);
  }
  .modal-backdrop.open { display: flex; }
  /* Compact non-dimmed dropdown placement for in-page confirmation prompts */
  #confirmModal {
    align-items: flex-start;
    padding-top: calc(var(--toolbar-h) + 10px);
    background: transparent;
  }
  #confirmModal .modal {
    max-width: 420px;
    border-radius: 14px;
    padding: 14px 16px;
  }
  .modal {
    width: 100%; max-width: 720px; max-height: calc(100vh - 40px);
    background: var(--surface); border: 1px solid var(--outline);
    border-radius: var(--r-xl); box-shadow: var(--shadow-lg);
    padding: 18px 20px; display: flex; flex-direction: column; gap: 12px;
    animation: pop-in 150ms var(--ease-out); overflow: hidden;
  }
  .modal.sm { max-width: 420px; }
  .modal.md { max-width: 540px; }
  .modal.xl { max-width: 800px; }
  .modal-head { display: flex; align-items: center; gap: 12px; flex: 0 0 auto; }
  .modal-title-wrap { display: flex; align-items: center; gap: 11px; flex: 1; min-width: 0; }
  .modal-glyph {
    width: 36px; height: 36px; border-radius: var(--r-lg); flex-shrink: 0;
    display: inline-flex; align-items: center; justify-content: center;
    background: var(--surface-container); color: var(--on-muted);
    border: 1px solid var(--outline-soft);
  }
  .modal-glyph.brand { background: var(--brand-soft); color: var(--brand); border-color: transparent; }
  .modal-glyph.success { background: var(--success-soft); color: var(--success); border-color: transparent; }
  .modal-glyph.warning { background: var(--warning-soft); color: var(--warning); border-color: transparent; }
  .modal-glyph.danger { background: var(--danger-soft); color: var(--danger); border-color: transparent; }
  .modal-glyph.info { background: var(--info-soft); color: var(--info); border-color: transparent; }
  .modal-title-wrap h3 {
    font-family: var(--display-font); font-size: 16px; font-weight: 700;
    letter-spacing: -0.015em; line-height: 1.25;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .modal-title-wrap p {
    font-size: 11.5px; color: var(--on-muted); margin-top: 1px;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .modal-actions { display: flex; align-items: center; gap: 6px; flex-shrink: 0; }
  .modal-scroll {
    display: flex; flex-direction: column; gap: 6px;
    overflow-y: auto; min-height: 60px; flex: 1 1 auto; padding-right: 2px;
  }

  .form-row { display: flex; gap: 8px; flex-wrap: wrap; align-items: center; flex: 0 0 auto; }
  .form-row .text-input { flex: 1; min-width: 180px; }
  .form-row .select-input { flex: 0 0 auto; }

  .path-item { display: flex; align-items: center; gap: 6px; min-width: 0; flex: 1; color: var(--on-muted); }
  .path-item code {
    flex: 1; min-width: 0; font-family: var(--mono); font-size: 10px;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
    color: var(--on-muted); user-select: text;
  }
  .path-sep { width: 1px; height: 14px; background: var(--outline); flex-shrink: 0; }

  /* ── Unified Download Manager ────────────────────────────────────── */
  .modal.dl-modal { max-width: 840px; height: min(700px, calc(100vh - 40px)); }
  .modal.dl-modal .modal-actions .pill-btn { font-weight: 500; }

  .dl-source-tabs {
    display: flex; align-items: center; gap: 0; position: relative;
    border-bottom: 1px solid var(--outline-soft); flex: 0 0 auto;
    margin: 0 -2px; padding: 0 2px;
  }
  .dl-source-tab {
    height: 34px; padding: 0 12px; border: none; background: transparent;
    color: var(--on-muted); font-size: 12.5px; font-weight: 600;
    display: inline-flex; align-items: center; gap: 6px; position: relative; z-index: 1;
    transition: color var(--dur-fast) ease;
  }
  .dl-source-tab:hover { color: var(--on-surface); }
  .dl-source-tab.active { color: var(--on-surface); }
  .dl-source-tab.active .ph { color: var(--brand); }
  .dl-source-rail {
    position: absolute; left: 0; bottom: -1px; height: 2px; width: 0;
    background: var(--brand); border-radius: 2px;
    transition: transform 180ms var(--ease-out), width 180ms var(--ease-out);
  }

  .dl-source-panel { display: flex; flex-direction: column; gap: 8px; flex: 0 0 auto; padding-top: 2px; }
  .dl-source-hint { font-size: 11px; color: var(--on-muted); line-height: 1.45; padding: 0 1px; }

  .dl-list-head { display: flex; align-items: center; justify-content: space-between; gap: 10px; flex: 0 0 auto; }
  .dl-count { font-family: var(--mono); font-size: 10px; color: var(--on-muted); }
  .dl-list-wrap {
    flex: 1 1 auto; min-height: 110px; overflow-y: auto;
    border: 1px solid var(--outline-soft); border-radius: var(--r-lg); background: var(--surface);
  }
  .dl-list { display: flex; flex-direction: column; }
  .dl-row { display: flex; align-items: flex-start; gap: 10px; padding: 10px 11px; }
  .dl-row + .dl-row { border-top: 1px solid var(--outline-soft); }
  .dl-row .glyph-box.ext { width: 34px; height: 34px; border-radius: var(--r-md); margin-top: 1px; }
  .dl-main { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 3px; }
  .dl-title-line { display: flex; align-items: center; gap: 6px; min-width: 0; }
  .dl-title { font-size: 12.5px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .dl-kind {
    font-family: var(--mono); font-size: 8.5px; font-weight: 600; letter-spacing: 0.05em;
    text-transform: uppercase; padding: 1px 4px; border-radius: 3px;
    background: var(--surface-high); color: var(--on-muted); flex-shrink: 0;
  }
  .dl-kind.info { background: var(--info-soft); color: var(--info); }
  .dl-kind.danger { background: var(--danger-soft); color: var(--danger); }
  .dl-sub { font-size: 11px; color: var(--on-muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .progress { height: 4px; border-radius: 2px; background: var(--surface-high); overflow: hidden; margin-top: 3px; }
  .progress-bar {
    height: 100%; background: var(--brand); border-radius: 2px;
    transition: width var(--dur-base) var(--ease-out); min-width: 0;
  }
  .progress-bar.done { background: var(--success); }
  .progress-bar.fail { background: var(--danger); }
  .progress-bar.paused { background: var(--warning); }
  .dl-meta {
    display: flex; justify-content: space-between; align-items: center; gap: 10px;
    font-family: var(--mono); font-size: 9.5px; color: var(--on-muted); margin-top: 2px;
  }
  .dl-meta span:first-child { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .dl-meta span:last-child {
    flex-shrink: 0; max-width: 62%; text-align: right;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .dl-actions { display: flex; align-items: center; gap: 3px; flex-shrink: 0; padding-top: 2px; }
  .dl-actions .pill-btn { height: 26px; padding: 0 9px; font-size: 11px; }
  .dl-empty { padding: 30px 20px; }

  .dl-pathbar {
    display: flex; align-items: center; gap: 10px; flex: 0 0 auto;
    padding: 7px 10px; background: var(--surface-container);
    border: 1px solid var(--outline-soft); border-radius: var(--r-md); min-width: 0;
  }

  /* ── YouTube extraction panel ────────────────────────────────────── */
  .yt-loading, .yt-error {
    display: none; align-items: center; gap: 9px; padding: 9px 11px;
    border-radius: var(--r-md); font-size: 11.5px; line-height: 1.45;
  }
  .yt-loading { background: var(--surface-container); color: var(--on-muted); }
  .yt-error { background: var(--danger-soft); color: var(--danger); }
  .yt-loading.show, .yt-error.show { display: flex; }
  .yt-result {
    display: none; flex-direction: column; gap: 8px;
    overflow-y: auto; max-height: 268px; padding: 2px 2px 4px;
  }
  .yt-result.show { display: flex; }
  .yt-result > * { flex-shrink: 0; }
  .yt-format-row { flex-shrink: 0; }
  .yt-video-card {
    display: flex; gap: 12px; padding: 10px; flex-shrink: 0;
    background: var(--surface-container); border: 1px solid var(--outline-soft);
    border-radius: var(--r-md);
  }
  .yt-thumb {
    width: 158px; aspect-ratio: 16 / 9; border-radius: 4px; overflow: hidden;
    background: var(--surface-high); border: 1px solid var(--outline-soft); flex-shrink: 0;
  }
  .yt-thumb img { width: 100%; height: 100%; object-fit: cover; display: block; }
  .yt-meta { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 3px; justify-content: center; }
  .yt-meta h4 {
    font-family: var(--display-font); font-size: 13px; font-weight: 700; line-height: 1.3;
    letter-spacing: -0.01em; display: -webkit-box; -webkit-line-clamp: 2;
    -webkit-box-orient: vertical; overflow: hidden;
  }
  .yt-author { font-size: 11px; color: var(--on-muted); }
  .yt-tags { display: flex; gap: 4px; flex-wrap: wrap; margin-top: 2px; }
  .yt-group-title {
    font-family: var(--mono); font-size: 8.5px; font-weight: 600; letter-spacing: 0.08em;
    text-transform: uppercase; color: var(--on-muted); margin-top: 2px;
  }
  .yt-format-list {
    display: flex; flex-direction: column; border: 1px solid var(--outline-soft);
    border-radius: var(--r-md); overflow: hidden; background: var(--surface);
  }
  .yt-format-row {
    display: flex; align-items: center; gap: 9px; padding: 7px 9px;
    transition: background var(--dur-fast) ease;
  }
  .yt-format-row + .yt-format-row { border-top: 1px solid var(--outline-soft); }
  .yt-format-row:hover { background: var(--surface-container); }
  .yt-format-main { flex: 1; min-width: 0; }
  .yt-format-label { font-size: 12px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .yt-format-sub { font-family: var(--mono); font-size: 9.5px; color: var(--on-muted); }
  .yt-format-row .pill-btn { height: 25px; padding: 0 8px; font-size: 10.5px; }
  .yt-note { font-size: 11px; color: var(--on-muted); line-height: 1.5; padding: 0 1px; }

  /* ── Library (Bookmarks & History) ───────────────────────────────── */
  .lib-toolbar { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; flex: 0 0 auto; }
  .search-field {
    flex: 1; min-width: 160px; display: flex; align-items: center; gap: 6px;
    height: 32px; padding: 0 9px; border: 1px solid var(--outline);
    border-radius: var(--r-md); background: var(--input-bg); color: var(--on-muted);
    transition: border-color var(--dur-fast) ease, box-shadow var(--dur-fast) ease;
  }
  .search-field:focus-within { border-color: var(--brand); box-shadow: 0 0 0 2px var(--brand-soft); }
  .search-field input {
    flex: 1; min-width: 0; height: 100%; border: none; outline: none;
    background: transparent; color: var(--on-surface); font-size: 12px;
  }
  .search-field input::placeholder { color: var(--on-muted); }

  .row-card {
    display: flex; align-items: center; gap: 9px; padding: 7px 8px 7px 10px;
    border-radius: var(--r-md); background: var(--surface-container);
    border: 1px solid var(--outline-soft);
    transition: border-color var(--dur-fast) ease, background var(--dur-fast) ease;
  }
  .row-card:hover { border-color: var(--outline); background: var(--surface-high); }
  .row-card .row-fav { background: var(--surface); }
  .row-main {
    flex: 1; min-width: 0; text-align: left; border: none; background: transparent;
    color: inherit; padding: 2px 0; display: block;
  }
  .row-title { display: block; font-size: 12.5px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .row-sub { display: block; font-size: 11px; color: var(--on-muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }

  /* ── Import, forms, page info ────────────────────────────────────── */
  .check-row { display: flex; gap: 8px; flex-wrap: wrap; }
  .check-pill {
    display: inline-flex; align-items: center; gap: 7px; height: 32px; padding: 0 10px;
    border-radius: var(--r-md); background: var(--surface-container);
    border: 1px solid var(--outline-soft); font-size: 12px; cursor: pointer;
  }
  .check-pill:hover { border-color: var(--outline); }
  .status-msg {
    display: none; padding: 9px 11px; border-radius: var(--r-md);
    background: var(--success-soft); color: var(--success); font-size: 12px; line-height: 1.45;
  }
  .status-msg.show { display: flex; align-items: center; gap: 7px; }
  .form-stack { display: flex; flex-direction: column; gap: 10px; }
  .modal-foot { display: flex; justify-content: flex-end; gap: 8px; flex: 0 0 auto; padding-top: 2px; }
  .info-stack { display: flex; flex-direction: column; gap: 6px; }
  .info-block {
    display: flex; align-items: center; gap: 10px; padding: 9px 10px;
    border-radius: var(--r-md); background: var(--surface-container);
    border: 1px solid var(--outline-soft);
  }
  .info-block .glyph-box { width: 32px; height: 32px; }
  .info-block .info-text { flex: 1; min-width: 0; }
  .info-block strong { display: block; font-size: 12px; font-weight: 600; }
  .info-block .info-text span { display: block; font-size: 11px; color: var(--on-muted); word-break: break-word; line-height: 1.45; }
  .info-block #pageInfoUrl { font-family: var(--mono); font-size: 10px; word-break: break-all; }

  /* ── Confirmation dialog ─────────────────────────────────────────── */
  .confirm-body { display: flex; flex-direction: column; gap: 8px; }
  .confirm-detail {
    display: flex; flex-direction: column; gap: 3px; padding: 8px 10px;
    border: 1px solid var(--outline-soft); border-radius: var(--r-md); background: var(--surface-container);
  }
  .confirm-detail > span:first-child {
    font-family: var(--mono); font-size: 8.5px; font-weight: 600;
    letter-spacing: 0.08em; text-transform: uppercase; color: var(--on-muted);
  }
  .confirm-detail code {
    font-family: var(--mono); font-size: 10.5px; color: var(--on-surface);
    word-break: break-all; line-height: 1.45; user-select: text;
  }
  .confirm-value { font-size: 12px; font-weight: 600; }
  .confirm-note { font-size: 11px; color: var(--on-muted); line-height: 1.5; }

  /* ── Toasts ───────────────────────────────────────────────────────── */
  .toast-host {
    position: fixed; left: 50%; bottom: 20px; transform: translateX(-50%);
    z-index: 100; display: flex; flex-direction: column; align-items: center; gap: 6px;
    pointer-events: none;
  }
  .toast {
    display: flex; align-items: center; gap: 7px; padding: 8px 12px;
    border-radius: var(--r-md); background: var(--surface-high);
    color: var(--on-surface); border: 1px solid var(--outline);
    box-shadow: var(--shadow-md); font-size: 12px; font-weight: 500;
    max-width: 560px; animation: toast-in 160ms var(--ease-out);
  }
  .toast .toast-ico { color: var(--brand); }
  .toast.leaving { opacity: 0; transform: translateY(5px); transition: opacity 150ms ease, transform 150ms ease; }
  .toast-host.toolbar-mode { top: 4px; bottom: auto; }
  .toast-host.toolbar-mode .toast { padding: 4px 10px; font-size: 11px; background: var(--surface); box-shadow: var(--shadow-sm); }

  @media (max-width: 780px) {
    .modal-backdrop { padding: 12px; }
    .modal { padding: 14px; gap: 10px; }
    .modal.dl-modal { height: calc(100vh - 24px); }
    .modal.dl-modal .modal-head { flex-wrap: wrap; }
    .yt-video-card { flex-direction: column; }
    .yt-thumb { width: 100%; }
    .dl-pathbar { flex-direction: column; align-items: stretch; gap: 4px; }
    .dl-pathbar .path-sep { display: none; }
  }
"#;
