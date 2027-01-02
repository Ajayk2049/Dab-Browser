pub const CSS_BOOKMARK_POP: &str = r#"
  .bm-pop-backdrop {
    position: fixed; inset: 0; z-index: 78; display: none;
  }
  .bm-pop-backdrop.open { display: block; }
  .bm-pop-card {
    position: fixed; top: calc(var(--toolbar-h) + 6px); right: 12px;
    width: 316px; padding: 14px 15px 13px;
    background: var(--surface); border: 1px solid var(--outline);
    border-radius: 14px; box-shadow: var(--shadow-lg);
    display: flex; flex-direction: column; gap: 11px;
    animation: pop-in 140ms var(--ease-out);
  }
  .bm-pop-head {
    display: flex; align-items: center; justify-content: space-between; gap: 8px;
    padding-bottom: 8px; border-bottom: 1px solid var(--outline-soft);
  }
  .bm-pop-head > div { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .bm-pop-head strong {
    font-family: var(--display-font); font-size: 13.5px; font-weight: 700;
    letter-spacing: -0.01em; color: var(--on-surface);
  }
  .bm-pop-status {
    font-size: 10.5px; color: var(--on-muted);
  }
  .bm-pop-field { display: flex; flex-direction: column; gap: 5px; }
  .bm-pop-field label {
    font-size: 11px; font-weight: 600; color: var(--on-muted);
  }
  .bm-pop-input, .bm-pop-select {
    width: 100%; height: 34px; padding: 0 10px;
    border: 1px solid var(--outline); border-radius: 999px;
    background: var(--surface-container); color: var(--on-surface);
    font-size: 12.5px; outline: none;
    transition: border-color var(--dur-fast) ease, background var(--dur-fast) ease;
  }
  .bm-pop-input:focus, .bm-pop-select:focus {
    border-color: var(--brand); background: var(--surface);
  }
  .bm-pop-actions {
    display: flex; align-items: center; justify-content: flex-end; gap: 8px;
    margin-top: 2px;
  }
  .bm-pop-remove { margin-right: auto; color: var(--danger); }
"#;
