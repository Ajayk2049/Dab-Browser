pub const CSS_MOTION: &str = r##"
  /* ── Lightweight Browser-Wide Transitions (<= 240ms) ─────────────────── */
  @keyframes dabFadeUp {
    from { opacity: 0; transform: translateY(6px); }
    to { opacity: 1; transform: translateY(0); }
  }
  @keyframes dabPopIn {
    from { opacity: 0; transform: translateY(-4px) scale(0.97); }
    to { opacity: 1; transform: translateY(0) scale(1); }
  }
  @keyframes dabSlideRight {
    from { opacity: 0; transform: translateX(18px); }
    to { opacity: 1; transform: translateX(0); }
  }

  /* Menus, modals & anchored popovers */
  .menu-backdrop.open .menu { animation: dabPopIn 160ms var(--ease-out, cubic-bezier(0.22, 1, 0.36, 1)); }
  .modal-backdrop.open .modal { animation: dabFadeUp 180ms var(--ease-out, cubic-bezier(0.22, 1, 0.36, 1)); }
  .grabber-backdrop.open .grabber-popover { animation: dabPopIn 150ms var(--ease-out, cubic-bezier(0.22, 1, 0.36, 1)); }

  /* Full-page view switches (Home & dab://* tabs) */
  body.home-active .home { animation: dabFadeUp 180ms var(--ease-out, cubic-bezier(0.22, 1, 0.36, 1)); }
  body.internal-active .internal-page-host { animation: dabFadeUp 160ms var(--ease-out, cubic-bezier(0.22, 1, 0.36, 1)); }

  /* Inline panels & inspector */
  .dl-source-panel:not([hidden]) { animation: dabFadeUp 150ms var(--ease-out, cubic-bezier(0.22, 1, 0.36, 1)); }
  .dl-inspector.open .dl-insp-body { animation: dabSlideRight 200ms var(--ease-out, cubic-bezier(0.22, 1, 0.36, 1)); }

  /* Tactile controls */
  .icon-btn,
  .pill-btn,
  .dl-pill,
  .tab,
  .menu-item,
  .menu-quick-btn,
  .settings-nav-item,
  .grabber-row,
  .dl-tbl-row {
    transition:
      background 130ms ease,
      color 130ms ease,
      border-color 130ms ease,
      transform 120ms ease;
  }
  .icon-btn:active,
  .pill-btn:active,
  .dl-pill:active {
    transform: scale(0.96);
  }

  /* Toasts */
  .toast { animation: dabFadeUp 160ms var(--ease-out, cubic-bezier(0.22, 1, 0.36, 1)); }
  .toast.leaving { opacity: 0; transform: translateY(4px); transition: opacity 180ms ease, transform 180ms ease; }

  /* Smooth progress fills */
  .dl-mini-bar > span { transition: width 220ms ease; }

  @media (prefers-reduced-motion: reduce) {
    *, *::before, *::after {
      animation-duration: 0.01ms !important;
      animation-iteration-count: 1 !important;
      transition-duration: 0.01ms !important;
    }
  }
"##;
