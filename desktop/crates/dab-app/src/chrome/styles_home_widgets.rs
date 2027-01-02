pub const CSS_HOME_WIDGETS: &str = r#"
  /* ── Centered Start Page Brand Header ────────────────────────────── */
  .home-brand-corner {
    display: flex; align-items: center; justify-content: center; gap: 16px;
    user-select: none; pointer-events: none; margin: 0 auto -8px;
  }
  .home-brand-corner img {
    width: 60px; height: 60px; object-fit: contain; display: block;
    filter: none;
  }
  .home-brand-corner span {
    font-family: var(--display-font); font-size: 32px; font-weight: 700;
    letter-spacing: -0.03em; color: var(--on-surface); line-height: 1;
  }

  /* ── Dual Widgets Row (Weather + Privacy Report) ─────────────────── */
  .home-widgets-row {
    width: 100%; max-width: 780px; margin: 4px auto 0;
    display: grid; grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 18px;
  }
  .home-widget-card {
    background: linear-gradient(145deg, #2a2e37 0%, #1b1e25 52%, #13151b 100%);
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 16px;
    padding: 18px 20px 16px;
    display: flex; flex-direction: column; justify-content: space-between;
    gap: 14px; min-height: 178px;
    color: #F3F4F6;
    box-shadow: 0 10px 28px rgba(0, 0, 0, 0.28);
  }
  html[data-theme="light"] .home-widget-card {
    background: linear-gradient(145deg, #ffffff 0%, #f1f3f7 55%, #e5e8ef 100%);
    border-color: rgba(15, 23, 42, 0.1);
    color: #0F172A;
    box-shadow: 0 8px 22px rgba(15, 23, 42, 0.08);
  }
  .hw-head {
    display: flex; align-items: center; justify-content: space-between; gap: 8px;
  }
  .hw-title {
    font-size: 12px; font-weight: 600; opacity: 0.72; letter-spacing: 0.01em;
  }
  .hw-refresh {
    border: none; background: transparent; color: inherit; opacity: 0.55;
    width: 24px; height: 24px; border-radius: 6px;
    display: inline-flex; align-items: center; justify-content: center;
    cursor: pointer; transition: opacity 120ms ease, background 120ms ease;
  }
  .hw-refresh:hover { opacity: 1; background: rgba(255, 255, 255, 0.08); }
  html[data-theme="light"] .hw-refresh:hover { background: rgba(15, 23, 42, 0.07); }

  /* Weather widget body */
  .hw-weather-body {
    display: flex; align-items: center; justify-content: space-between; gap: 16px;
  }
  .hw-weather-main { min-width: 0; display: flex; flex-direction: column; gap: 4px; }
  .hw-city {
    font-family: var(--display-font); font-size: 20px; font-weight: 700;
    letter-spacing: -0.02em; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .hw-day { font-size: 12px; opacity: 0.68; }
  .hw-temp-row {
    display: flex; align-items: center; gap: 10px; margin-top: 6px;
  }
  .hw-w-ico {
    display: inline-flex; align-items: center; justify-content: center;
    color: #FACC15; flex-shrink: 0;
  }
  html[data-theme="light"] .hw-w-ico { color: #D97706; }
  .hw-temp {
    font-family: var(--display-font); font-size: 28px; font-weight: 700;
    letter-spacing: -0.03em; line-height: 1;
  }
  .hw-weather-stats {
    display: flex; flex-direction: column; gap: 7px; font-size: 12px; flex-shrink: 0;
  }
  .hw-stat-line {
    display: flex; align-items: center; justify-content: space-between; gap: 12px;
  }
  .hw-stat-lbl { opacity: 0.66; white-space: nowrap; }
  .hw-stat-val { font-weight: 600; font-family: var(--mono); font-size: 11.5px; white-space: nowrap; }

  /* Privacy report body */
  .hw-priv-hero {
    display: flex; flex-direction: column; gap: 6px;
  }
  .hw-priv-sub { font-size: 12px; opacity: 0.7; }
  .hw-priv-count-row {
    display: flex; align-items: center; gap: 10px;
  }
  .hw-priv-count-row .ph { opacity: 0.85; }
  .hw-priv-count {
    font-family: var(--display-font); font-size: 28px; font-weight: 700;
    letter-spacing: -0.02em; line-height: 1;
  }
  .hw-priv-grid {
    display: grid; grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 10px; padding-top: 2px;
  }
  .hw-priv-cell { display: flex; flex-direction: column; gap: 3px; min-width: 0; }
  .hw-priv-cell span { font-size: 11px; opacity: 0.62; line-height: 1.25; }
  .hw-priv-cell strong {
    font-family: var(--mono); font-size: 13px; font-weight: 700;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }

  .hw-foot {
    display: flex; align-items: center; justify-content: space-between;
    font-size: 10.5px; opacity: 0.52; gap: 8px;
  }

  @media (max-width: 760px) {
    .home-brand-corner { gap: 12px; margin-bottom: -4px; }
    .home-brand-corner img { width: 48px; height: 48px; }
    .home-brand-corner span { font-size: 25px; }
    .home-widgets-row { grid-template-columns: 1fr; }
  }
"#;
