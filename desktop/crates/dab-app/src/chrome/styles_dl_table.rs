pub const CSS_DL_TABLE: &str = r##"
  /* ── Single-Screen Tabular Download Manager ─────────────────────────── */
  .modal.dl-tablet-modal {
    padding: 0;
    gap: 0;
    overflow: hidden;
    width: min(1160px, calc(100vw - 32px));
    max-width: 1160px;
    height: min(760px, calc(100vh - 32px));
  }
  .dl-single {
    position: relative;
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 0;
    background: var(--bg);
    color: var(--on-surface);
  }
  .dl-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 16px 24px 12px;
    border-bottom: 1px solid var(--outline-soft);
    flex-shrink: 0;
    background: var(--surface);
  }
  .dl-top-left {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }
  .dl-top-left h3 {
    font-family: var(--display-font);
    font-size: 18px;
    font-weight: 700;
    letter-spacing: -0.02em;
    line-height: 1.2;
  }
  .dl-top-left p {
    font-family: var(--mono);
    font-size: 10px;
    color: var(--on-muted);
    margin-top: 2px;
  }
  .dl-top-ico {
    width: 32px;
    height: 32px;
    border-radius: var(--r-md);
    border: 1px solid var(--outline-soft);
    background: var(--surface-container);
    color: var(--on-surface);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  .dl-top-right {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-shrink: 0;
  }
  .dl-top-search {
    margin: 0 !important;
    width: 220px;
  }

  /* Pill bar */
  .dl-pillbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 10px 24px;
    border-bottom: 1px solid var(--outline-soft);
    background: var(--surface);
    flex-shrink: 0;
    flex-wrap: wrap;
  }
  .dl-pill-group {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }
  .dl-pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 30px;
    padding: 0 12px;
    border: 1px solid var(--outline-soft);
    border-radius: 999px;
    background: var(--bg);
    color: var(--on-muted);
    font-size: 12px;
    font-weight: 500;
    transition: background var(--dur-fast) ease, color var(--dur-fast) ease, border-color var(--dur-fast) ease;
  }
  .dl-pill:hover { background: var(--hover); color: var(--on-surface); border-color: var(--outline); }
  .dl-pill.active {
    background: var(--on-surface);
    color: var(--bg);
    border-color: var(--on-surface);
  }
  .dl-pill-count {
    font-family: var(--mono);
    font-size: 10px;
    opacity: 0.78;
  }

  .dl-single .dl-source-panel {
    margin: 12px 24px 0;
    padding: 12px;
    border: 1px solid var(--outline-soft);
    border-radius: var(--r-md);
    background: var(--surface);
    flex-shrink: 0;
  }
  .dl-single .dl-source-panel[hidden] { display: none; }

  /* Body split: table + optional right-hand inspector drawer */
  .dl-workspace {
    position: relative;
    flex: 1;
    min-height: 0;
    display: flex;
    overflow: hidden;
  }
  .dl-table-area {
    flex: 1;
    min-width: 0;
    min-height: 0;
    overflow-y: auto;
    padding: 12px 24px 20px;
  }
  .dl-date-hdr {
    font-family: var(--mono);
    font-size: 10px;
    font-weight: 600;
    letter-spacing: 0.07em;
    text-transform: uppercase;
    color: var(--on-muted);
    padding: 12px 4px 6px;
  }
  .dl-tbl-head,
  .dl-tbl-row {
    display: grid;
    grid-template-columns: minmax(200px, 2fr) 92px 116px 116px 82px 74px 86px 132px;
    gap: 10px;
    align-items: center;
    padding: 8px 10px;
  }
  .dl-tbl-head {
    font-family: var(--mono);
    font-size: 10px;
    font-weight: 600;
    letter-spacing: 0.05em;
    text-transform: uppercase;
    color: var(--on-muted);
    border-bottom: 1px solid var(--outline);
    padding-top: 6px;
    padding-bottom: 8px;
  }
  .dl-tbl-row {
    border-bottom: 1px solid var(--outline-soft);
    font-size: 12px;
    cursor: pointer;
    background: transparent;
    transition: background var(--dur-fast) ease;
  }
  .dl-tbl-row:hover { background: var(--hover); }
  .dl-tbl-row.selected { background: var(--surface-container); }
  .dl-col-name {
    display: flex;
    align-items: center;
    gap: 9px;
    min-width: 0;
  }
  .dl-mono-ico {
    width: 28px;
    height: 28px;
    border-radius: var(--r-sm);
    border: 1px solid var(--outline-soft);
    background: var(--surface);
    color: var(--on-muted);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  .dl-name-stack { min-width: 0; flex: 1; }
  .dl-name-title {
    font-size: 12.5px;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    color: var(--on-surface);
  }
  .dl-name-sub {
    font-size: 10.5px;
    color: var(--on-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .dl-cell-mono {
    font-family: var(--mono);
    font-size: 11px;
    color: var(--on-surface);
    white-space: nowrap;
  }
  .dl-cell-muted { color: var(--on-muted); }
  .dl-prog-col { display: flex; align-items: center; gap: 6px; min-width: 0; }
  .dl-prog-col .dl-mini-bar { flex: 1; }
  .dl-prog-pct { font-family: var(--mono); font-size: 10.5px; color: var(--on-muted); width: 32px; text-align: right; flex-shrink: 0; }
  .dl-status-label { font-size: 11px; color: var(--on-surface); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .dl-mini-bar { height: 4px; border-radius: 99px; background: var(--outline-soft); overflow: hidden; }
  .dl-mini-bar > span { display: block; height: 100%; background: var(--on-surface); }
  .dl-tbl-actions { display: flex; align-items: center; justify-content: flex-end; gap: 4px; }

  /* Slide-over right-hand Details Inspector drawer (animated width + slide) */
  .dl-inspector {
    width: 0;
    opacity: 0;
    transform: translateX(16px);
    flex-shrink: 0;
    border-left: 0 solid transparent;
    background: var(--surface);
    display: flex;
    flex-direction: column;
    min-height: 0;
    overflow: hidden;
    pointer-events: none;
    transition: width 210ms cubic-bezier(0.22, 1, 0.36, 1), opacity 170ms ease, transform 210ms cubic-bezier(0.22, 1, 0.36, 1), border-color 170ms ease;
  }
  .dl-inspector.open {
    width: 380px;
    opacity: 1;
    transform: translateX(0);
    border-left: 1px solid var(--outline-soft);
    pointer-events: auto;
  }
  .dl-insp-url-wrap { display: flex; flex-direction: column; gap: 4px; }
  .dl-insp-url {
    color: var(--on-surface);
    word-break: break-all;
    font-family: var(--mono);
    font-size: 10.5px;
    line-height: 1.45;
  }
  .dl-insp-url.clamped {
    display: -webkit-box;
    -webkit-line-clamp: 3;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .dl-insp-url-btns { display: flex; align-items: center; gap: 6px; }
  .dl-inline-btn {
    border: 1px solid var(--outline-soft);
    background: var(--bg);
    color: var(--on-muted);
    border-radius: var(--r-sm);
    padding: 2px 7px;
    font-size: 10.5px;
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  .dl-inline-btn:hover { background: var(--hover); color: var(--on-surface); border-color: var(--outline); }
  .dl-insp-head {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    padding: 14px 16px 12px;
    border-bottom: 1px solid var(--outline-soft);
  }
  .dl-insp-title { flex: 1; min-width: 0; }
  .dl-insp-title h4 { font-size: 13.5px; font-weight: 600; word-break: break-word; line-height: 1.3; }
  .dl-insp-title p { font-family: var(--mono); font-size: 10px; color: var(--on-muted); margin-top: 2px; }
  .dl-insp-body {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 14px 16px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .dl-insp-grid {
    display: grid;
    grid-template-columns: 108px minmax(0, 1fr);
    gap: 8px 10px;
    font-size: 11.5px;
  }
  .dl-insp-k { color: var(--on-muted); font-family: var(--mono); font-size: 10px; text-transform: uppercase; letter-spacing: 0.04em; padding-top: 2px; }
  .dl-insp-v { color: var(--on-surface); word-break: break-all; }
  .dl-insp-actions { display: flex; flex-wrap: wrap; gap: 6px; padding-top: 4px; border-top: 1px solid var(--outline-soft); }
  .dl-single .dl-pathbar { padding: 8px 24px; border-top: 1px solid var(--outline-soft); background: var(--surface); flex-shrink: 0; }

  @media (max-width: 960px) {
    .dl-inspector.open {
      position: absolute;
      top: 0;
      right: 0;
      bottom: 0;
      z-index: 40;
      width: min(380px, 100%);
      box-shadow: -6px 0 20px rgba(0, 0, 0, 0.25);
    }
    .dl-tbl-head,
    .dl-tbl-row {
      grid-template-columns: minmax(170px, 2fr) 82px 96px 86px 74px 116px;
    }
    .dl-hide-md { display: none; }
  }
"##;
