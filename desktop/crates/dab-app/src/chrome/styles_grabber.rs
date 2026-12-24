pub const CSS_GRABBER: &str = r##"
  /* ── Anchored Teardrop Media / File Grabber Popover ─────────────────── */
  .grabber-backdrop {
    position: fixed;
    inset: 0;
    z-index: 68;
    display: none;
    background: transparent;
  }
  .grabber-backdrop.open { display: block; }

  .grabber-popover {
    position: fixed;
    top: calc(var(--toolbar-h) + 8px);
    right: 52px;
    width: 340px;
    max-width: calc(100vw - 24px);
    max-height: min(460px, calc(100vh - var(--toolbar-h) - 24px));
    background: var(--surface);
    color: var(--on-surface);
    border: 1px solid var(--outline);
    /* Teardrop corner pointing toward the toolbar download icon */
    border-radius: 14px 2px 14px 14px;
    box-shadow: 0 4px 14px rgba(0, 0, 0, 0.18);
    display: flex;
    flex-direction: column;
    overflow: hidden;
    transform-origin: top right;
    animation: grabberPop var(--dur-fast) ease;
  }

  .grabber-popover::before {
    content: "";
    position: absolute;
    top: -6px;
    right: 8px;
    width: 10px;
    height: 10px;
    background: var(--surface);
    border-top: 1px solid var(--outline);
    border-left: 1px solid var(--outline);
    transform: rotate(45deg);
    pointer-events: none;
  }

  @keyframes grabberPop {
    from { opacity: 0; transform: translateY(-4px) scale(0.97); }
    to { opacity: 1; transform: translateY(0) scale(1); }
  }

  .grabber-head {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 12px 12px 10px;
    border-bottom: 1px solid var(--outline-soft);
    flex-shrink: 0;
  }
  .grabber-head-icon {
    width: 28px;
    height: 28px;
    border-radius: var(--r-md);
    background: var(--surface-container);
    color: var(--brand);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  .grabber-head-meta { min-width: 0; flex: 1; }
  .grabber-title {
    font-size: 13px;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .grabber-sub {
    font-size: 11px;
    color: var(--on-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .grabber-body {
    overflow-y: auto;
    padding: 8px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .grabber-thumb {
    width: 100%;
    height: 92px;
    border-radius: var(--r-md);
    object-fit: cover;
    border: 1px solid var(--outline-soft);
    margin-bottom: 4px;
    display: block;
    background: var(--surface-container);
  }

  .grabber-group {
    font-family: var(--mono);
    font-size: 9.5px;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--on-muted);
    padding: 6px 6px 2px;
  }

  .grabber-row {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 7px 8px;
    border: 1px solid var(--outline-soft);
    border-radius: var(--r-md);
    background: var(--bg);
  }
  .grabber-row:hover {
    border-color: var(--outline);
    background: var(--hover);
  }
  .grabber-row-main { min-width: 0; flex: 1; }
  .grabber-row-label {
    font-size: 12.5px;
    font-weight: 600;
    color: var(--on-surface);
  }
  .grabber-row-sub {
    font-size: 11px;
    color: var(--on-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .grabber-state {
    padding: 20px 12px;
    text-align: center;
    color: var(--on-muted);
    font-size: 12px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
  }

  .grabber-spinner {
    width: 20px;
    height: 20px;
    border: 2px solid var(--outline);
    border-top-color: var(--on-surface);
    border-radius: 999px;
    animation: grabberSpin 0.7s linear infinite;
  }
  @keyframes grabberSpin {
    to { transform: rotate(360deg); }
  }

  .toast-anchored {
    padding: 7px 12px;
    border-radius: 999px;
    background: var(--surface);
    color: var(--on-surface);
    border: 1px solid var(--outline);
    font-size: 11.5px;
    font-weight: 500;
    box-shadow: 0 4px 14px rgba(0, 0, 0, 0.22);
    white-space: nowrap;
    pointer-events: none;
  }
"##;
