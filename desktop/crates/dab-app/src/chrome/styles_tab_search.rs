pub const CSS_TAB_SEARCH: &str = r#"
  .tab-search-backdrop {
    position: fixed; inset: 0; z-index: 82; display: none;
    align-items: flex-start; justify-content: center;
    padding-top: calc(var(--toolbar-h) + 18px);
    background: var(--scrim);
  }
  .tab-search-backdrop.open { display: flex; }
  .tab-search-card {
    width: min(460px, calc(100vw - 32px));
    max-height: min(480px, calc(100vh - var(--toolbar-h) - 64px));
    background: var(--surface); border: 1px solid var(--outline);
    border-radius: var(--r-xl); box-shadow: var(--shadow-lg);
    display: flex; flex-direction: column; overflow: hidden;
  }
  .tab-search-input-wrap {
    display: flex; align-items: center; gap: 8px;
    padding: 12px 14px; border-bottom: 1px solid var(--outline-soft);
    color: var(--on-muted);
  }
  .tab-search-input {
    flex: 1; border: none; outline: none; background: transparent;
    color: var(--on-surface); font-size: 13px;
  }
  .tab-search-list {
    overflow-y: auto; padding: 6px; display: flex; flex-direction: column; gap: 2px;
  }
  .tab-search-label {
    font-family: var(--mono); font-size: 9px; font-weight: 600;
    letter-spacing: 0.08em; text-transform: uppercase;
    color: var(--on-muted); padding: 8px 10px 4px;
  }
  .tab-search-item {
    display: flex; align-items: center; gap: 10px; width: 100%;
    padding: 8px 10px; border: none; border-radius: var(--r-md);
    background: transparent; color: var(--on-surface); text-align: left; cursor: pointer;
  }
  .tab-search-item:hover, .tab-search-item.active { background: var(--hover); }
  .tab-search-meta { flex: 1; min-width: 0; }
  .tab-search-meta strong {
    display: block; font-size: 12.5px; font-weight: 600;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .tab-search-meta span {
    display: block; font-size: 11px; color: var(--on-muted);
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .tab-search-empty {
    padding: 24px 14px; text-align: center; color: var(--on-muted); font-size: 12px;
  }
"#;
