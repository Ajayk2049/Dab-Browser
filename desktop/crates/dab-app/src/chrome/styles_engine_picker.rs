pub const CSS_ENGINE_PICKER: &str = r#"
  /* ── Search engine selector inside omnibox & home search ─────────── */
  .engine-trigger {
    border: 1px solid transparent; background: transparent;
    color: var(--on-muted); border-radius: var(--r-sm);
    display: inline-flex; align-items: center; justify-content: center;
    flex-shrink: 0; position: relative;
    transition: background var(--dur-fast) ease, color var(--dur-fast) ease, border-color var(--dur-fast) ease;
  }
  .engine-trigger:hover { background: var(--hover); color: var(--on-surface); }
  .engine-trigger.open {
    background: var(--surface-high); color: var(--on-surface);
    border-color: var(--outline-soft);
  }
  .engine-trigger.omni {
    width: 26px; height: 26px; padding: 0;
  }
  .engine-trigger.home {
    width: 40px; height: 40px; padding: 0; border-radius: 10px;
  }

  .engine-icon {
    width: 16px; height: 16px; border-radius: 3px;
    display: inline-flex; align-items: center; justify-content: center;
    flex-shrink: 0; overflow: hidden;
  }
  .engine-trigger.home .engine-icon { width: 20px; height: 20px; border-radius: 4px; }
  .engine-icon img {
    width: 100%; height: 100%; object-fit: contain; display: block;
  }
  .engine-mark {
    width: 100%; height: 100%; border-radius: inherit;
    background: var(--surface-container); color: var(--on-surface);
    border: 1px solid var(--outline-soft);
    font-family: var(--display-font); font-size: 9.5px; font-weight: 700;
    line-height: 1; display: inline-flex; align-items: center; justify-content: center;
  }
  .engine-trigger.home .engine-mark { font-size: 11px; }

  /* Subtle divider separating the icon button from the text input */
  .engine-sep {
    width: 1px; height: 16px; background: var(--outline-soft);
    flex-shrink: 0; margin: 0 2px;
  }
  .home-search .engine-sep { height: 22px; margin: 0 2px; }

  /* Hide redundant magnifying glass on home tab where engine picker sits */
  body.home-active #siteInfoBtn { display: none; }

  /* Dropdown overlay (works even when chrome is collapsed over a web page) */
  .engine-backdrop {
    position: fixed; inset: 0; z-index: 65; display: none;
  }
  .engine-backdrop.open { display: block; }
  .engine-menu {
    position: fixed; min-width: 220px; max-width: 280px; padding: 6px;
    background: var(--surface); border: 1px solid var(--outline);
    border-radius: var(--r-lg); box-shadow: var(--shadow-lg);
    display: flex; flex-direction: column; gap: 2px;
    animation: menu-in 120ms var(--ease-out);
  }
  .engine-menu-head {
    padding: 5px 9px 6px;
    font-family: var(--mono); font-size: 9.5px; font-weight: 600;
    letter-spacing: 0.07em; text-transform: uppercase; color: var(--on-muted);
    border-bottom: 1px solid var(--outline-soft); margin-bottom: 3px;
  }
  .engine-option {
    width: 100%; border: none; border-radius: 6px; background: transparent;
    color: var(--on-surface); padding: 8px 9px; text-align: left;
    display: flex; align-items: center; gap: 10px;
    transition: background var(--dur-fast) ease;
  }
  .engine-option:hover { background: var(--hover); }
  .engine-option.active { background: var(--surface-container); }
  .engine-option .engine-icon { width: 18px; height: 18px; }
  .engine-option-text {
    flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 1px;
  }
  .engine-option-name {
    font-size: 12.5px; font-weight: 600; line-height: 1.2;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .engine-option-sub {
    font-size: 10.5px; color: var(--on-muted); line-height: 1.2;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .engine-option-check {
    color: var(--brand); opacity: 0; flex-shrink: 0;
    display: inline-flex; align-items: center; justify-content: center;
  }
  .engine-option.active .engine-option-check { opacity: 1; }
"#;
