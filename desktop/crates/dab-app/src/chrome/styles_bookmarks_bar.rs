pub const CSS_BOOKMARKS_BAR: &str = r#"
  /* ── Optional slim Bookmarks Bar (Ctrl+Shift+B) ──────────────────── */
  .bookmarks-bar {
    height: 30px; display: none; align-items: center; gap: 3px;
    padding: 0 10px; background: var(--chrome);
    border-bottom: 1px solid var(--outline-soft);
    overflow-x: auto; overflow-y: hidden; scrollbar-width: none;
    position: relative; z-index: 18;
  }
  .bookmarks-bar::-webkit-scrollbar { display: none; }
  body.bookmarks-bar-on .bookmarks-bar { display: flex; }
  body.private .bookmarks-bar { background: var(--private-chrome); }

  .bm-bar-item {
    height: 22px; max-width: 170px; padding: 0 7px; border: none;
    border-radius: var(--r-sm); background: transparent; color: var(--on-surface);
    font-size: 11.5px; font-weight: 500;
    display: inline-flex; align-items: center; gap: 6px;
    flex-shrink: 0; white-space: nowrap;
    transition: background var(--dur-fast) ease;
  }
  .bm-bar-item:hover { background: var(--hover); }
  .bm-bar-item img { width: 13px; height: 13px; object-fit: contain; flex-shrink: 0; }
  .bm-bar-item .bm-bar-label {
    overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  }
  .bm-bar-empty {
    font-size: 11px; color: var(--on-muted); padding: 0 6px; white-space: nowrap;
  }
"#;
