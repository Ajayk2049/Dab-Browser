pub const CSS_DOSSIER: &str = r#"
  /* ── Bottom-right Download Dossier confirmation sheet (mobile parity) ── */
  .dossier-backdrop {
    position: fixed; inset: 0; z-index: 75; display: none;
    align-items: flex-end; justify-content: flex-end; padding: 16px;
    background: rgba(3, 5, 9, 0.22);
  }
  html[data-theme="light"] .dossier-backdrop {
    background: rgba(15, 23, 42, 0.14);
  }
  .dossier-backdrop.open { display: flex; }

  .dossier-sheet {
    --d-bg: #0F1219;
    --d-card: #171C27;
    --d-card-strong: #1E2533;
    --d-border: #272E3F;
    --d-fg: #FFFFFF;
    --d-sub: #94A3B8;
    --d-input: #121722;
    --d-primary-bg: #FFFFFF;
    --d-primary-fg: #0F172A;

    width: min(430px, calc(100vw - 32px));
    max-height: calc(100vh - var(--toolbar-h) - 32px);
    display: flex; flex-direction: column; overflow: hidden;
    background: var(--d-bg); color: var(--d-fg);
    border: 1px solid var(--d-border); border-radius: 18px;
    box-shadow: var(--shadow-lg);
    animation: dossier-in 190ms var(--ease-out);
  }
  html[data-theme="light"] .dossier-sheet {
    --d-bg: #FFFFFF;
    --d-card: #F8FAFC;
    --d-card-strong: #F1F5F9;
    --d-border: #E2E8F0;
    --d-fg: #0F172A;
    --d-sub: #64748B;
    --d-input: #F8FAFC;
    --d-primary-bg: #0F172A;
    --d-primary-fg: #FFFFFF;
  }

  @keyframes dossier-in {
    from { opacity: 0; transform: translateY(14px) scale(0.985); }
    to { opacity: 1; transform: translateY(0) scale(1); }
  }

  .dossier-scroll {
    overflow-y: auto; padding: 16px 16px 14px;
    display: flex; flex-direction: column; gap: 13px;
  }

  .dossier-head {
    display: flex; align-items: center; gap: 12px;
  }
  .dossier-file-ico {
    width: 48px; height: 48px; border-radius: 14px; flex-shrink: 0;
    display: inline-flex; align-items: center; justify-content: center;
    background: var(--d-card-strong); border: 1px solid var(--d-border);
    color: var(--d-fg);
  }
  .dossier-head-text { flex: 1; min-width: 0; }
  .dossier-eyebrow {
    font-family: var(--mono); font-size: 9px; font-weight: 800;
    letter-spacing: 0.14em; text-transform: uppercase; color: var(--d-sub);
    margin-bottom: 4px;
  }
  .dossier-filename {
    font-family: var(--display-font); font-size: 14.5px; font-weight: 700;
    line-height: 1.25; color: var(--d-fg);
    display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical;
    overflow: hidden; word-break: break-word;
  }
  .dossier-filename .dossier-ext { color: var(--d-sub); }
  .dossier-close {
    width: 30px; height: 30px; border: none; border-radius: 8px; flex-shrink: 0;
    background: transparent; color: var(--d-sub);
    display: inline-flex; align-items: center; justify-content: center;
    transition: background 120ms ease, color 120ms ease;
  }
  .dossier-close:hover { background: var(--d-card-strong); color: var(--d-fg); }

  .dossier-dashed {
    height: 1px; width: 100%; flex-shrink: 0;
    border-top: 1px dashed var(--d-border);
  }

  .dossier-manifest {
    display: grid; grid-template-columns: 1.25fr 1fr 1fr;
    background: var(--d-card); border: 1px solid var(--d-border);
    border-radius: 12px; overflow: hidden; flex-shrink: 0;
  }
  .dossier-cell {
    padding: 10px 11px; min-width: 0;
    display: flex; flex-direction: column; gap: 2px;
  }
  .dossier-cell + .dossier-cell { border-left: 1px solid var(--d-border); }
  .dossier-cell-k {
    font-family: var(--mono); font-size: 8.5px; font-weight: 800;
    letter-spacing: 0.09em; text-transform: uppercase; color: var(--d-sub);
  }
  .dossier-cell-v {
    font-size: 13px; font-weight: 800; color: var(--d-fg); line-height: 1.25;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .dossier-cell-sub {
    font-size: 9px; font-weight: 500; color: var(--d-sub);
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }

  .dossier-field { display: flex; flex-direction: column; gap: 6px; }
  .dossier-label-row {
    display: flex; align-items: center; justify-content: space-between; gap: 8px;
  }
  .dossier-label {
    font-family: var(--mono); font-size: 9px; font-weight: 800;
    letter-spacing: 0.1em; text-transform: uppercase; color: var(--d-sub);
  }
  .dossier-label-ico { color: var(--d-sub); display: inline-flex; }
  .dossier-ext-pill {
    padding: 2px 7px; border-radius: 999px;
    background: var(--d-card-strong); border: 1px solid var(--d-border);
    font-family: var(--mono); font-size: 9px; font-weight: 800;
    letter-spacing: 0.06em; color: var(--d-fg); text-transform: lowercase;
  }

  .dossier-input-wrap {
    display: flex; align-items: center;
    background: var(--d-input); border: 1px solid var(--d-border);
    border-radius: 10px; overflow: hidden;
    transition: border-color 130ms ease;
  }
  .dossier-input-wrap:focus-within { border-color: var(--d-fg); }
  .dossier-input {
    flex: 1; min-width: 0; height: 36px; padding: 0 11px;
    border: none; outline: none; background: transparent;
    color: var(--d-fg); font-size: 12px; font-weight: 500;
  }
  .dossier-input-btn {
    width: 34px; height: 36px; border: none; flex-shrink: 0;
    background: transparent; color: var(--d-sub);
    display: inline-flex; align-items: center; justify-content: center;
  }
  .dossier-input-btn:hover { color: var(--d-fg); }

  .dossier-storage {
    background: var(--d-card); border: 1px solid var(--d-border);
    border-radius: 12px; padding: 10px 11px;
    display: flex; flex-direction: column; gap: 8px;
  }
  .dossier-storage-head { display: flex; align-items: center; gap: 10px; }
  .dossier-storage-ico {
    width: 32px; height: 32px; border-radius: 9px; flex-shrink: 0;
    display: inline-flex; align-items: center; justify-content: center;
    background: var(--d-card-strong); border: 1px solid var(--d-border);
    color: var(--d-fg);
  }
  .dossier-storage-text { flex: 1; min-width: 0; }
  .dossier-storage-path {
    font-size: 11px; font-weight: 600; color: var(--d-fg); margin-top: 1px;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .dossier-meter {
    height: 4px; border-radius: 3px; background: var(--d-card-strong); overflow: hidden;
  }
  .dossier-meter > span {
    display: block; height: 100%; border-radius: 3px;
    background: var(--d-fg); opacity: 0.8; width: 0%;
    transition: width 220ms ease;
  }
  .dossier-storage-foot {
    display: flex; justify-content: space-between; align-items: center;
    font-size: 9.5px; color: var(--d-sub); font-weight: 500;
  }
  .dossier-storage-foot strong { font-weight: 700; }

  .dossier-adv-toggle {
    display: flex; align-items: center; gap: 7px; width: 100%;
    padding: 4px 2px; border: none; background: transparent;
    color: var(--d-sub); font-size: 11px; font-weight: 600; text-align: left;
  }
  .dossier-adv-toggle:hover { color: var(--d-fg); }
  .dossier-adv-toggle > span:nth-child(2) { flex: 1; }
  .dossier-adv-panel {
    display: flex; flex-direction: column; gap: 8px;
    padding: 10px 11px; background: var(--d-card);
    border: 1px solid var(--d-border); border-radius: 10px;
  }
  .dossier-adv-row {
    display: flex; align-items: center; justify-content: space-between; gap: 10px;
  }
  .dossier-adv-row span { font-size: 11.5px; color: var(--d-fg); font-weight: 500; }
  .dossier-select {
    height: 28px; padding: 0 8px; border-radius: 7px;
    border: 1px solid var(--d-border); background: var(--d-input);
    color: var(--d-fg); font-size: 11px; font-weight: 600; outline: none;
  }
  .dossier-adv-note {
    font-size: 10.5px; color: var(--d-sub); line-height: 1.45;
  }

  .dossier-actions {
    display: flex; align-items: center; justify-content: space-between; gap: 10px;
    padding: 10px 16px 12px; background: var(--d-bg);
    border-top: 1px solid var(--d-border); flex-shrink: 0;
  }
  .dossier-cancel {
    height: 36px; padding: 0 10px; border: none; border-radius: 999px;
    background: transparent; color: var(--d-sub); font-size: 12px; font-weight: 700;
  }
  .dossier-cancel:hover { color: var(--d-fg); }
  .dossier-start {
    height: 36px; padding: 0 18px; border: none; border-radius: 999px;
    background: var(--d-primary-bg); color: var(--d-primary-fg);
    font-size: 12px; font-weight: 800;
    display: inline-flex; align-items: center; gap: 7px;
    transition: opacity 120ms ease, transform 120ms ease;
  }
  .dossier-start:hover { opacity: 0.92; }
  .dossier-start:active { transform: scale(0.97); }
  .dossier-start:disabled { opacity: 0.45; cursor: not-allowed; transform: none; }
  .dossier-start.full { width: 100%; justify-content: center; height: 40px; }

  /* Torrent file summary card + in-place checklist picker */
  .dossier-tfiles-card {
    display: flex; align-items: center; gap: 10px; width: 100%;
    padding: 10px 11px; border-radius: 12px;
    border: 1px solid var(--d-border); background: var(--d-card);
    color: var(--d-fg); text-align: left;
    transition: background 120ms ease, border-color 120ms ease;
  }
  .dossier-tfiles-card:hover:not(:disabled) { background: var(--d-card-strong); }
  .dossier-tfiles-card:disabled { cursor: default; }
  .dossier-tfiles-text { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 1px; }
  .dossier-tfiles-text strong { font-size: 12px; font-weight: 600; color: var(--d-fg); }
  .dossier-tfiles-text span { font-size: 10px; color: var(--d-sub); }
  .dossier-tfiles-caret { color: var(--d-sub); display: inline-flex; flex-shrink: 0; }

  .dossier-picker {
    display: flex; flex-direction: column; flex: 1; min-height: 0;
    max-height: calc(100vh - var(--toolbar-h) - 32px);
  }
  .dossier-picker[hidden], .dossier-scroll[hidden], .dossier-actions[hidden] { display: none !important; }
  .dossier-picker-head {
    display: flex; align-items: center; gap: 8px;
    padding: 12px 12px 10px; border-bottom: 1px solid var(--d-border); flex-shrink: 0;
  }
  .dossier-picker-title { font-family: var(--display-font); font-size: 15px; font-weight: 700; color: var(--d-fg); }
  .dossier-picker-sub { font-size: 11px; color: var(--d-sub); margin-top: 1px; }
  .dossier-picker-all {
    display: flex; align-items: center; gap: 10px; padding: 9px 14px;
    border-bottom: 1px solid var(--d-border); font-size: 12px; font-weight: 600;
    color: var(--d-fg); cursor: pointer; flex-shrink: 0;
  }
  .dossier-picker-list {
    flex: 1; min-height: 120px; max-height: 360px; overflow-y: auto;
  }
  .dossier-picker-row {
    display: flex; align-items: center; gap: 10px; padding: 9px 14px;
    cursor: pointer; transition: background 120ms ease;
  }
  .dossier-picker-row + .dossier-picker-row { border-top: 1px solid var(--d-border); }
  .dossier-picker-row:hover { background: var(--d-card); }
  .dossier-picker-row input[type="checkbox"],
  .dossier-picker-all input[type="checkbox"] {
    width: 15px; height: 15px; accent-color: var(--d-fg); flex-shrink: 0; cursor: pointer;
  }
  .dossier-picker-row-text { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
  .dossier-picker-row-text strong {
    font-size: 12px; font-weight: 600; color: var(--d-fg);
    display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden;
    word-break: break-word;
  }
  .dossier-picker-row-text span {
    font-size: 10px; color: var(--d-sub);
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .dossier-picker-size {
    font-family: var(--mono); font-size: 10.5px; font-weight: 600; color: var(--d-sub); flex-shrink: 0;
  }
  .dossier-picker-foot {
    padding: 10px 14px 12px; border-top: 1px solid var(--d-border); background: var(--d-bg); flex-shrink: 0;
  }
"#;
