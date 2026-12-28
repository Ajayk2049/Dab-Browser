pub const CSS_TAB_CTX: &str = r#"
  /* ── Pinned tabs ─────────────────────────────────────────────────── */
  .tab.pinned {
    min-width: 38px; max-width: 38px; flex: 0 0 38px;
    padding: 0; justify-content: center; gap: 0;
  }
  .tab.pinned .tab-title,
  .tab.pinned .tab-close,
  .tab.pinned .tab-audio-btn { display: none; }

  /* ── Drag-to-reorder drop indicator ──────────────────────────────── */
  .tab.dragging { opacity: 0.45; }
  .tab.drop-left::after,
  .tab.drop-right::after {
    content: ""; position: absolute; top: 4px; bottom: 4px; width: 2px;
    background: var(--brand); border-radius: 2px; z-index: 3; pointer-events: none;
  }
  .tab.drop-left::after { left: -1px; }
  .tab.drop-right::after { right: -1px; }

  /* ── Tab right-click context menu ────────────────────────────────── */
  .tab-ctx-backdrop {
    position: fixed; inset: 0; z-index: 66; display: none;
  }
  .tab-ctx-backdrop.open { display: block; }
  .tab-ctx-menu {
    position: fixed; min-width: 210px; padding: 5px;
    background: var(--surface); border: 1px solid var(--outline);
    border-radius: var(--r-lg); box-shadow: var(--shadow-lg);
    display: flex; flex-direction: column; gap: 1px;
    animation: menu-in 110ms var(--ease-out);
  }
  .tab-ctx-item {
    width: 100%; min-height: 31px; padding: 0 9px; border: none;
    border-radius: 5px; background: transparent; color: var(--on-surface);
    font-size: 12px; font-weight: 500; text-align: left;
    display: flex; align-items: center; gap: 9px;
    transition: background var(--dur-fast) ease;
  }
  .tab-ctx-item:hover { background: var(--hover); }
  .tab-ctx-item:disabled { opacity: 0.38; pointer-events: none; }
  .tab-ctx-item .ctx-ico { color: var(--on-muted); width: 16px; display: inline-flex; justify-content: center; }
  .tab-ctx-item .ctx-label { flex: 1; }
  .tab-ctx-item .ctx-key { font-family: var(--mono); font-size: 9.5px; color: var(--on-muted); }
  .tab-ctx-sep { height: 1px; background: var(--outline-soft); margin: 4px 6px; }
"#;
