pub const CSS_BROWSING: &str = r#"
  /* ── Tab loading spinner & audio/mute button ─────────────────────── */
  .tab-spinner {
    width: 13px; height: 13px; border-radius: 50%;
    border: 1.8px solid var(--outline-strong);
    border-top-color: var(--brand);
    animation: dab-spin 0.7s linear infinite;
    flex-shrink: 0;
  }
  .tab-audio-btn {
    width: 19px; height: 19px; border: none; border-radius: var(--r-sm);
    background: transparent; color: var(--on-muted);
    display: inline-flex; align-items: center; justify-content: center;
    flex-shrink: 0;
    transition: background var(--dur-fast) ease, color var(--dur-fast) ease;
  }
  .tab-audio-btn:hover { background: var(--hover); color: var(--on-surface); }
  .tab-audio-btn.muted { color: var(--danger); }

  /* ── Zoom badge inside omnibox ───────────────────────────────────── */
  .omnibox-zoom {
    height: 22px; padding: 0 6px; border: 1px solid var(--outline-soft);
    border-radius: var(--r-sm); background: var(--surface);
    color: var(--on-muted); font-family: var(--mono); font-size: 10px;
    font-weight: 600; display: none; align-items: center; justify-content: center;
    flex-shrink: 0; white-space: nowrap;
    transition: background var(--dur-fast) ease, color var(--dur-fast) ease, border-color var(--dur-fast) ease;
  }
  .omnibox-zoom.show { display: inline-flex; }
  .omnibox-zoom:hover { background: var(--hover); color: var(--on-surface); border-color: var(--outline); }

  /* ── Floating Find-in-Page Bar (Ctrl+F) ──────────────────────────── */
  .find-backdrop {
    position: fixed; inset: 0; z-index: 62; display: none; pointer-events: none;
  }
  .find-backdrop.open { display: block; }
  .find-bar {
    position: fixed; top: calc(var(--toolbar-h) + 8px); right: 16px;
    height: 40px; width: min(360px, calc(100vw - 32px));
    padding: 0 6px 0 12px; gap: 4px;
    background: var(--surface); border: 1px solid var(--outline);
    border-radius: var(--r-lg); box-shadow: var(--shadow-lg);
    display: flex; align-items: center; pointer-events: auto;
    animation: menu-in 120ms var(--ease-out);
  }
  .find-input {
    flex: 1; min-width: 0; height: 100%; border: none; outline: none;
    background: transparent; color: var(--on-surface); font-size: 13px;
  }
  .find-input::placeholder { color: var(--on-muted); }
  .find-sep { width: 1px; height: 18px; background: var(--outline-soft); margin: 0 2px; flex-shrink: 0; }
  .find-btn {
    width: 26px; height: 26px; border: none; border-radius: var(--r-sm);
    background: transparent; color: var(--on-muted);
    display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0;
    transition: background var(--dur-fast) ease, color var(--dur-fast) ease;
  }
  .find-btn:hover { background: var(--hover); color: var(--on-surface); }

  /* ── Omnibox Autocomplete Dropdown ───────────────────────────────── */
  .suggest-backdrop {
    position: fixed; inset: 0; z-index: 61; display: none;
  }
  .suggest-backdrop.open { display: block; }
  .omni-suggest {
    position: fixed; padding: 5px;
    background: var(--surface); border: 1px solid var(--outline);
    border-radius: var(--r-lg); box-shadow: var(--shadow-lg);
    display: flex; flex-direction: column; gap: 1px;
    max-height: 360px; overflow-y: auto;
    animation: menu-in 100ms var(--ease-out);
  }
  .suggest-row {
    width: 100%; border: none; border-radius: 6px; background: transparent;
    color: var(--on-surface); padding: 7px 10px; text-align: left;
    display: flex; align-items: center; gap: 10px;
    transition: background var(--dur-fast) ease;
  }
  .suggest-row:hover, .suggest-row.active { background: var(--surface-container); }
  .suggest-ico {
    width: 20px; height: 20px; border-radius: 4px;
    display: inline-flex; align-items: center; justify-content: center;
    color: var(--on-muted); flex-shrink: 0;
  }
  .suggest-row.active .suggest-ico { color: var(--brand); }
  .suggest-text {
    flex: 1; min-width: 0; display: flex; align-items: baseline; gap: 8px;
  }
  .suggest-title {
    font-size: 12.5px; font-weight: 500;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
    max-width: 55%;
  }
  .suggest-url {
    font-size: 11px; color: var(--on-muted);
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
    flex: 1; min-width: 0;
  }
  .suggest-kind {
    font-family: var(--mono); font-size: 9px; letter-spacing: 0.05em;
    text-transform: uppercase; color: var(--on-muted); flex-shrink: 0;
  }
"#;
