pub const CSS_PAGES: &str = r##"
  /* ── Full-Viewport Chrome-Style Internal Tabs (`dab://*`) ────────────── */
  .internal-page-host {
    position: fixed;
    top: var(--toolbar-h);
    left: 0;
    right: 0;
    bottom: 0;
    background: var(--bg);
    color: var(--on-surface);
    z-index: 30;
    display: none;
    overflow: hidden;
  }
  body.internal-active .internal-page-host { display: flex; flex-direction: column; }
  body.internal-active .home { display: none !important; }

  body.internal-active #downloadsModal.internal-tab-mounted,
  body.internal-active #settingsModal.internal-tab-mounted,
  body.internal-active #libraryModal.internal-tab-mounted {
    position: static;
    inset: auto;
    display: flex;
    flex: 1;
    width: 100%;
    height: 100%;
    background: var(--bg);
    padding: 0;
    z-index: auto;
  }
  body.internal-active #downloadsModal.internal-tab-mounted > .modal,
  body.internal-active #settingsModal.internal-tab-mounted > .modal,
  body.internal-active #libraryModal.internal-tab-mounted > .modal {
    width: 100%;
    max-width: none;
    height: 100%;
    max-height: none;
    border: none;
    border-radius: 0;
    box-shadow: none;
    transform: none;
    animation: none;
    background: var(--bg);
  }
  body.internal-active #downloadsModal.internal-tab-mounted .modal-close,
  body.internal-active #settingsModal.internal-tab-mounted .modal-close,
  body.internal-active #libraryModal.internal-tab-mounted .modal-close {
    display: none;
  }

  /* ── Tablet Two-Pane Download Manager Shell ─────────────────────────── */
  .modal.dl-tablet-modal {
    padding: 0;
    gap: 0;
    overflow: hidden;
    width: min(1020px, calc(100vw - 40px));
    max-width: 1020px;
    height: min(740px, calc(100vh - 40px));
  }
  .dl-shell {
    display: grid;
    grid-template-columns: 264px minmax(0, 1fr);
    height: 100%;
    min-height: 0;
  }
  .dl-side {
    display: flex;
    flex-direction: column;
    min-height: 0;
    background: var(--surface-container);
    border-right: 1px solid var(--outline-soft);
  }
  .dl-side-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 14px 10px 10px 12px;
  }
  .dl-side-title {
    display: flex;
    align-items: center;
    gap: 9px;
    min-width: 0;
  }
  .dl-side-title h3 {
    font-family: var(--display-font);
    font-size: 16px;
    font-weight: 700;
    letter-spacing: -0.02em;
    line-height: 1.2;
  }
  .dl-side-title p {
    font-family: var(--mono);
    font-size: 9.5px;
    color: var(--on-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    margin-top: 1px;
  }
  .dl-nav {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 2px 8px 12px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .dl-nav-count {
    font-family: var(--mono);
    font-size: 10px;
    color: var(--on-muted);
    padding: 1px 6px;
    border: 1px solid var(--outline-soft);
    border-radius: 4px;
    flex-shrink: 0;
  }
  .settings-nav-item.active .dl-nav-count {
    color: var(--brand);
    border-color: var(--brand-soft);
  }
  .dl-side-foot {
    border-top: 1px solid var(--outline-soft);
    padding: 8px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .dl-foot-btn {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 7px 9px;
    border: none;
    border-radius: var(--r-md);
    background: transparent;
    color: var(--on-muted);
    font-size: 11.5px;
    text-align: left;
  }
  .dl-foot-btn:hover { background: var(--hover); color: var(--on-surface); }

  .dl-pane {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    background: var(--surface);
  }
  .dl-pane-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 16px 22px 12px;
    border-bottom: 1px solid var(--outline-soft);
    flex-shrink: 0;
  }
  .dl-pane .dl-source-panel {
    margin: 14px 22px 0;
    padding: 12px;
    border: 1px solid var(--outline-soft);
    border-radius: var(--r-md);
    background: var(--surface-container);
    flex-shrink: 0;
  }
  .dl-pane .dl-list-wrap {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 14px 22px 20px;
  }
  .dl-pane .dl-pathbar {
    padding: 9px 22px;
    border-top: 1px solid var(--outline-soft);
    flex-shrink: 0;
  }

  /* Torrent file list drawer inside dab://downloads */
  .torrent-files-panel {
    margin-top: 8px;
    padding: 8px;
    border: 1px solid var(--outline-soft);
    border-radius: var(--r-md);
    background: var(--surface-container);
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .torrent-file-row {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    padding: 6px 8px;
    border-radius: var(--r-sm);
  }
  .torrent-file-row:hover { background: var(--hover); }
  .torrent-file-main { min-width: 0; display: flex; flex-direction: column; gap: 3px; }
  .torrent-file-name {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    font-weight: 500;
  }
  .torrent-file-prog {
    display: flex;
    align-items: center;
    gap: 7px;
  }
  .tfile-bar {
    flex: 1;
    height: 3px;
    border-radius: 2px;
    background: var(--surface-high);
    overflow: hidden;
    min-width: 48px;
  }
  .tfile-bar > span {
    display: block;
    height: 100%;
    background: var(--on-surface);
    opacity: 0.78;
    border-radius: 2px;
    transition: width 220ms ease;
  }
  .torrent-file-size {
    color: var(--on-muted);
    font-family: var(--mono);
    font-size: 10px;
    flex-shrink: 0;
    white-space: nowrap;
  }
  .dl-pick-btn { flex-shrink: 0; }

  @media (max-width: 720px) {
    .dl-shell { grid-template-columns: 1fr; }
    .dl-side { border-right: none; border-bottom: 1px solid var(--outline-soft); max-height: 220px; }
  }
"##;
