use dab_core::{AppColors, AppMotion, AppRadius, AppSpacing, AppTypography};

pub fn css_base(strip_h: f64, nav_h: f64, toolbar_h: f64) -> String {
    format!(
        r#"
  :root {{
    --brand: {brand};
    --brand-hover: #57428F;
    --on-brand: #FFFFFF;
    --brand-soft: rgba(103, 80, 164, 0.12);
    --brand-softer: rgba(103, 80, 164, 0.06);
    --danger-solid: #B93A2F;
    --on-danger: #FFFFFF;
    --success: {success};
    --success-soft: rgba(63, 154, 91, 0.15);
    --warning: {warning};
    --warning-soft: rgba(217, 164, 65, 0.16);
    --danger: {danger};
    --danger-soft: rgba(201, 64, 52, 0.12);
    --info: {info};
    --info-soft: rgba(74, 127, 201, 0.13);

    /* Tight desktop geometry: 2–12px instead of pill-heavy mobile radii */
    --r-xs: {r_xs}px;
    --r-sm: {r_sm}px;
    --r-md: {r_md}px;
    --r-lg: {r_lg}px;
    --r-xl: {r_xl}px;
    --r-pill: {r_pill}px;

    --s-1: {s1}px;
    --s-2: {s2}px;
    --s-3: {s3}px;
    --s-4: {s4}px;
    --s-6: {s6}px;
    --s-8: {s8}px;
    --s-12: {s12}px;

    --ease-out: {ease_out};
    --ease-spring: {spring};
    --dur-fast: {fast}ms;
    --dur-base: {base}ms;
    --dur-slow: {slow}ms;
    --dur-press: {press}ms;

    --strip-h: {strip_h}px;
    --nav-h: {nav_h}px;
    --toolbar-h: {toolbar_h}px;
    --body-md: {body_md}px;
    --body-sm: {body_sm}px;
    --body-xs: {body_xs}px;
    --body-lg: {body_lg}px;
    --display-sm: {display_sm}px;
    --display-md: {display_md}px;
    --display-lg: {display_lg}px;

    --sans: "Segoe UI Variable Text", "Segoe UI Variable", "Segoe UI", system-ui, sans-serif;
    --display-font: "Segoe UI Variable Display", "Segoe UI Variable", "Segoe UI", system-ui, sans-serif;
    --mono: "Cascadia Mono", "Cascadia Code", Consolas, ui-monospace, monospace;
  }}

  html[data-theme="light"] {{
    --bg: {bg_light};
    --chrome: {chrome_light};
    --strip: {strip_light};
    --surface: {surface_light};
    --surface-container: {container_light};
    --surface-high: {surface_high_light};
    --on-surface: {on_surface_light};
    --on-muted: {muted_light};
    --outline: {outline_light};
    --outline-soft: {outline_soft_light};
    --outline-strong: #BFC6D0;
    --hover: rgba(17, 24, 39, 0.055);
    --press: rgba(17, 24, 39, 0.10);
    --scrim: rgba(15, 23, 42, 0.34);
    --private-bg: {private_bg_light};
    --private-chrome: {private_chrome_light};
    --private-strip: {private_strip_light};
    --shadow-sm: 0 1px 2px rgba(15, 23, 42, 0.06);
    --shadow-md: 0 8px 24px rgba(15, 23, 42, 0.12), 0 1px 3px rgba(15, 23, 42, 0.06);
    --shadow-lg: 0 18px 48px rgba(15, 23, 42, 0.18), 0 2px 6px rgba(15, 23, 42, 0.08);
    --brand-container: {brand_container};
    --on-brand-container: #21005D;
    --radio-off: #C2C9D2;
    --logo-filter: none;
    --input-bg: #FFFFFF;
  }}

  html[data-theme="dark"] {{
    --bg: {bg_dark};
    --chrome: {chrome_dark};
    --strip: {strip_dark};
    --surface: {surface_dark};
    --surface-container: {container_dark};
    --surface-high: {surface_high_dark};
    --on-surface: {on_surface_dark};
    --on-muted: {muted_dark};
    --outline: {outline_dark};
    --outline-soft: {outline_soft_dark};
    --outline-strong: #3B4459;
    --hover: rgba(255, 255, 255, 0.065);
    --press: rgba(255, 255, 255, 0.11);
    --scrim: rgba(3, 5, 9, 0.62);
    --private-bg: {private_bg_dark};
    --private-chrome: {private_chrome_dark};
    --private-strip: {private_strip_dark};
    --shadow-sm: 0 1px 2px rgba(0, 0, 0, 0.35);
    --shadow-md: 0 10px 28px rgba(0, 0, 0, 0.42), 0 1px 3px rgba(0, 0, 0, 0.3);
    --shadow-lg: 0 22px 56px rgba(0, 0, 0, 0.55), 0 2px 8px rgba(0, 0, 0, 0.35);
    --brand: {brand_dark};
    --brand-hover: #E0D2FF;
    --on-brand: {on_brand_dark};
    --brand-soft: rgba(208, 188, 255, 0.15);
    --brand-softer: rgba(208, 188, 255, 0.07);
    --danger: #F2B8B5;
    --danger-soft: rgba(242, 184, 181, 0.13);
    --success: #8ED6A4;
    --success-soft: rgba(142, 214, 164, 0.13);
    --warning: #F2CC85;
    --warning-soft: rgba(242, 204, 133, 0.13);
    --info: #A6C8FF;
    --info-soft: rgba(166, 200, 255, 0.13);
    --brand-container: {brand_container_dark};
    --on-brand-container: {on_brand_container_dark};
    --radio-off: #4A5468;
    --logo-filter: none;
    --input-bg: #181D2A;
  }}

  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  [hidden] {{ display: none !important; }}
  html, body {{
    width: 100%; height: 100%; overflow: hidden;
    background: transparent; color: var(--on-surface);
    font-family: var(--sans);
    font-size: var(--body-md); line-height: 1.45;
    user-select: none; -webkit-font-smoothing: antialiased;
  }}
  body.home-active, body.internal-active {{ background: var(--bg) !important; }}
  html.overlay-open, body.overlay-open {{ background: transparent !important; }}
  button, input, select, textarea {{ font-family: inherit; color: inherit; font-size: inherit; }}
  button {{ cursor: pointer; }}
  input {{ user-select: text; }}
  svg {{ display: block; flex-shrink: 0; }}
  .ph {{ display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0; }}
  .ph-svg {{ display: block; }}
  img.fav-img {{ display: inline-block; object-fit: contain; }}
  html[data-theme="dark"] img.fav-img {{
    background: #FFFFFF; border-radius: 3px; padding: 1px; box-sizing: border-box;
  }}
  a {{ color: inherit; }}
  kbd {{
    font-family: var(--mono); font-size: 10px; line-height: 1;
    padding: 2px 5px; border-radius: 3px; border: 1px solid var(--outline);
    border-bottom-width: 2px; background: var(--surface-container); color: var(--on-muted);
  }}
  code {{ font-family: var(--mono); font-size: 11px; }}
  ::selection {{ background: var(--brand-soft); }}
  ::-webkit-scrollbar {{ width: 10px; height: 10px; }}
  ::-webkit-scrollbar-track {{ background: transparent; }}
  ::-webkit-scrollbar-thumb {{
    background: var(--outline-strong); border-radius: 3px;
    border: 3px solid transparent; background-clip: content-box;
  }}
  ::-webkit-scrollbar-thumb:hover {{ background-color: var(--on-muted); }}
  button:focus-visible, .settings-nav-item:focus-visible {{
    outline: 2px solid var(--brand); outline-offset: 1px;
  }}
  @media (prefers-reduced-motion: reduce) {{
    *, *::before, *::after {{ animation-duration: 1ms !important; transition-duration: 1ms !important; }}
  }}

  /* ── Icon buttons ─────────────────────────────────────────────────── */
  .icon-btn {{
    width: 32px; height: 32px; border: none; border-radius: var(--r-md);
    background: transparent; color: var(--on-surface);
    display: inline-flex; align-items: center; justify-content: center;
    position: relative; flex-shrink: 0;
    transition: background var(--dur-fast) ease, color var(--dur-fast) ease, transform 90ms ease;
  }}
  .icon-btn:hover {{ background: var(--hover); }}
  .icon-btn:active {{ transform: scale(0.94); background: var(--press); }}
  .icon-btn.active {{ background: var(--brand-soft); color: var(--brand); }}
  .icon-btn.subtle {{ color: var(--on-muted); }}
  .icon-btn.subtle:hover {{ color: var(--on-surface); }}
  .icon-btn:disabled {{ opacity: 0.35; cursor: default; pointer-events: none; }}
  .icon-btn.sm {{ width: 26px; height: 26px; }}
  .icon-btn.xs {{ width: 24px; height: 24px; border-radius: var(--r-sm); }}

  /* ── Rectangular buttons ──────────────────────────────────────────── */
  .pill-btn {{
    height: 32px; padding: 0 12px; border-radius: var(--r-md);
    border: 1px solid var(--outline); background: var(--surface);
    color: var(--on-surface); font-size: 12.5px; font-weight: 600;
    display: inline-flex; align-items: center; justify-content: center; gap: 6px;
    white-space: nowrap; flex-shrink: 0;
    transition: background var(--dur-fast) ease, border-color var(--dur-fast) ease, color var(--dur-fast) ease, transform 80ms ease;
  }}
  .pill-btn:hover {{ border-color: var(--outline-strong); background: var(--surface-container); }}
  .pill-btn:active {{ transform: translateY(1px); }}
  .pill-btn.primary {{ background: var(--brand); border-color: var(--brand); color: var(--on-brand); }}
  .pill-btn.primary:hover {{ background: var(--brand-hover); border-color: var(--brand-hover); }}
  .pill-btn.tonal {{ background: var(--brand-soft); border-color: transparent; color: var(--brand); }}
  .pill-btn.tonal:hover {{ border-color: var(--brand); background: var(--brand-softer); }}
  .pill-btn.ghost {{ background: transparent; border-color: transparent; color: var(--on-muted); }}
  .pill-btn.ghost:hover {{ background: var(--hover); color: var(--on-surface); }}
  .pill-btn.danger {{ color: var(--danger); border-color: var(--outline); }}
  .pill-btn.danger:hover {{ border-color: var(--danger); background: var(--danger-soft); }}
  .pill-btn.danger-solid {{ background: var(--danger-solid); border-color: var(--danger-solid); color: var(--on-danger); }}
  .pill-btn.danger-solid:hover {{ background: #A33329; border-color: #A33329; }}
  .pill-btn.sm {{ height: 28px; padding: 0 10px; font-size: 11.5px; }}
  .pill-btn.xs {{ height: 24px; padding: 0 8px; font-size: 11px; }}
  .pill-btn:disabled {{ opacity: 0.45; pointer-events: none; }}

  /* ── Status tags ──────────────────────────────────────────────────── */
  .chip {{
    display: inline-flex; align-items: center; gap: 4px;
    height: 20px; padding: 0 6px; border-radius: 3px;
    border: 1px solid var(--outline-soft); background: transparent; color: var(--on-muted);
    font-size: 10.5px; font-weight: 600; letter-spacing: 0.01em; white-space: nowrap;
  }}
  .chip.brand {{ background: var(--brand-soft); border-color: transparent; color: var(--brand); }}
  .chip.success {{ background: var(--success-soft); border-color: transparent; color: var(--success); }}
  .chip.warning {{ background: var(--warning-soft); border-color: transparent; color: var(--warning); }}
  .chip.danger {{ background: var(--danger-soft); border-color: transparent; color: var(--danger); }}
  .chip.info {{ background: var(--info-soft); border-color: transparent; color: var(--info); }}

  .mini-tag {{
    display: inline-flex; align-items: center; gap: 3px;
    height: 17px; padding: 0 5px; border-radius: 3px;
    background: var(--surface-high); color: var(--on-muted);
    font-family: var(--mono); font-size: 9px; font-weight: 600;
    letter-spacing: 0.03em; text-transform: uppercase; white-space: nowrap; vertical-align: middle;
  }}
  .mini-tag.brand {{ background: var(--brand-soft); color: var(--brand); }}
  .mini-tag.warning {{ background: var(--warning-soft); color: var(--warning); }}
  .mini-tag.info {{ background: var(--info-soft); color: var(--info); }}

  /* ── Flat glyph boxes (replace rounded pastel tiles) ─────────────── */
  .glyph-box {{
    width: 30px; height: 30px; border-radius: var(--r-md);
    border: 1px solid var(--outline-soft); background: var(--surface-container);
    color: var(--on-muted); display: inline-flex; align-items: center; justify-content: center;
    flex-shrink: 0;
  }}
  .glyph-box.lg {{ width: 40px; height: 40px; border-radius: var(--r-lg); }}
  .glyph-box.brand {{ background: var(--brand-soft); border-color: transparent; color: var(--brand); }}
  .glyph-box.success {{ background: var(--success-soft); border-color: transparent; color: var(--success); }}
  .glyph-box.warning {{ background: var(--warning-soft); border-color: transparent; color: var(--warning); }}
  .glyph-box.danger {{ background: var(--danger-soft); border-color: transparent; color: var(--danger); }}
  .glyph-box.info {{ background: var(--info-soft); border-color: transparent; color: var(--info); }}
  .glyph-box.ext {{
    font-family: var(--mono); font-size: 9.5px; font-weight: 700;
    letter-spacing: 0.01em; text-transform: uppercase;
  }}

  /* ── Inputs ───────────────────────────────────────────────────────── */
  .text-input, .select-input {{
    height: 32px; padding: 0 10px; border-radius: var(--r-md);
    border: 1px solid var(--outline); background: var(--input-bg);
    color: var(--on-surface); font-size: 12.5px; outline: none;
    transition: border-color var(--dur-fast) ease, box-shadow var(--dur-fast) ease, background var(--dur-fast) ease;
  }}
  .text-input::placeholder {{ color: var(--on-muted); }}
  .text-input:hover, .select-input:hover {{ border-color: var(--outline-strong); }}
  .text-input:focus, .select-input:focus {{
    border-color: var(--brand); box-shadow: 0 0 0 2px var(--brand-soft);
  }}
  .select-input {{ padding-right: 6px; cursor: pointer; }}
  .select-input.sm {{ height: 28px; font-size: 12px; }}
  .select-input option {{ background: var(--surface); color: var(--on-surface); }}
  input[type="checkbox"] {{ accent-color: var(--brand); width: 15px; height: 15px; cursor: pointer; flex-shrink: 0; }}
  input[type="range"].range {{ accent-color: var(--brand); }}

  /* ── Switches: crisp rectangular hardware toggles ─────────────────── */
  .switch {{
    position: relative; width: 38px; height: 20px; border-radius: 5px;
    background: var(--surface-high); border: 1px solid var(--outline-strong);
    flex-shrink: 0; transition: background var(--dur-fast) ease, border-color var(--dur-fast) ease;
  }}
  .switch::after {{
    content: ""; position: absolute; top: 2px; left: 2px;
    width: 12px; height: 12px; border-radius: 2px;
    background: var(--on-muted);
    transition: transform var(--dur-base) var(--ease-out), background var(--dur-fast) ease;
  }}
  .switch:hover {{ border-color: var(--on-muted); }}
  .switch[aria-checked="true"] {{ background: var(--brand); border-color: var(--brand); }}
  .switch[aria-checked="true"]::after {{ transform: translateX(18px); background: var(--on-brand); }}
  .switch:disabled {{ opacity: 0.4; pointer-events: none; }}

  /* ── Radios: monochrome rings mirrored from mobile settings ───────── */
  .radio {{
    width: 18px; height: 18px; border-radius: 50%;
    border: 1.5px solid var(--radio-off); background: transparent;
    flex-shrink: 0; transition: border-color var(--dur-fast) ease;
  }}
  .radio.on {{
    border: 5px solid var(--on-surface);
    background: var(--surface);
  }}

  /* ── Segmented control: ink-filled active segment ─────────────────── */
  .seg {{
    display: inline-flex; align-items: center; gap: 2px; padding: 2px;
    border-radius: var(--r-md); background: var(--surface-container);
    border: 1px solid var(--outline-soft); flex-shrink: 0;
  }}
  .seg-btn {{
    height: 24px; padding: 0 10px; border: none; border-radius: var(--r-sm);
    background: transparent; color: var(--on-muted); font-size: 11.5px; font-weight: 600;
    display: inline-flex; align-items: center; gap: 5px;
    transition: background var(--dur-fast) ease, color var(--dur-fast) ease;
  }}
  .seg-btn:hover {{ color: var(--on-surface); }}
  .seg-btn.active {{ background: var(--on-surface); color: var(--surface); }}
  .seg.sm .seg-btn {{ height: 22px; padding: 0 8px; font-size: 11px; }}

  .empty-state {{
    display: flex; flex-direction: column; align-items: center; justify-content: center;
    gap: 8px; padding: 32px 20px; text-align: center; color: var(--on-muted);
  }}
  .empty-state strong {{ color: var(--on-surface); font-size: 13px; font-weight: 600; }}
  .empty-state span {{ font-size: 12px; max-width: 360px; line-height: 1.5; }}
  .divider {{ height: 1px; background: var(--outline-soft); }}
  .spinner {{
    width: 18px; height: 18px; border-radius: 50%;
    border: 2px solid var(--outline); border-top-color: var(--brand);
    animation: spin 700ms linear infinite; flex-shrink: 0;
  }}

  @keyframes pop-in {{
    from {{ opacity: 0; transform: translateY(5px); }}
    to {{ opacity: 1; transform: translateY(0); }}
  }}
  @keyframes menu-in {{
    from {{ opacity: 0; transform: translateY(-4px); }}
    to {{ opacity: 1; transform: translateY(0); }}
  }}
  @keyframes toast-in {{
    from {{ opacity: 0; transform: translateY(8px); }}
    to {{ opacity: 1; transform: translateY(0); }}
  }}
  @keyframes spin {{ to {{ transform: rotate(360deg); }} }}
"#,
        brand = AppColors::BRAND_SEED,
        brand_dark = AppColors::BRAND_DARK,
        on_brand_dark = AppColors::ON_BRAND_DARK,
        brand_container = AppColors::BRAND_CONTAINER,
        brand_container_dark = AppColors::BRAND_CONTAINER_DARK,
        on_brand_container_dark = AppColors::ON_BRAND_CONTAINER_DARK,
        success = AppColors::SUCCESS,
        warning = AppColors::WARNING,
        danger = AppColors::DANGER,
        info = AppColors::INFO,
        bg_dark = AppColors::HOME_BACKGROUND_DARK,
        bg_light = AppColors::HOME_BACKGROUND_LIGHT,
        chrome_dark = AppColors::CHROME_DARK,
        chrome_light = AppColors::CHROME_LIGHT,
        strip_dark = AppColors::STRIP_DARK,
        strip_light = AppColors::STRIP_LIGHT,
        surface_dark = AppColors::SURFACE_DARK,
        surface_light = AppColors::SURFACE_LIGHT,
        container_dark = AppColors::SURFACE_CONTAINER_DARK,
        container_light = AppColors::SURFACE_CONTAINER_LIGHT,
        surface_high_dark = AppColors::SURFACE_HIGH_DARK,
        surface_high_light = AppColors::SURFACE_HIGH_LIGHT,
        on_surface_dark = AppColors::ON_SURFACE_DARK,
        on_surface_light = AppColors::ON_SURFACE_LIGHT,
        muted_dark = AppColors::ON_SURFACE_VARIANT_DARK,
        muted_light = AppColors::ON_SURFACE_VARIANT_LIGHT,
        outline_dark = AppColors::OUTLINE_DARK,
        outline_light = AppColors::OUTLINE_LIGHT,
        outline_soft_dark = AppColors::OUTLINE_SOFT_DARK,
        outline_soft_light = AppColors::OUTLINE_SOFT_LIGHT,
        private_bg_dark = AppColors::PRIVATE_BG_DARK,
        private_bg_light = AppColors::PRIVATE_BG_LIGHT,
        private_chrome_dark = AppColors::PRIVATE_CHROME_DARK,
        private_chrome_light = AppColors::PRIVATE_CHROME_LIGHT,
        private_strip_dark = AppColors::PRIVATE_STRIP_DARK,
        private_strip_light = AppColors::PRIVATE_STRIP_LIGHT,
        r_xs = AppRadius::UI_XS,
        r_sm = AppRadius::UI_SM,
        r_md = AppRadius::UI_MD,
        r_lg = AppRadius::UI_LG,
        r_xl = AppRadius::UI_XL,
        r_pill = AppRadius::PILL,
        s1 = AppSpacing::X1,
        s2 = AppSpacing::X2,
        s3 = AppSpacing::X3,
        s4 = AppSpacing::X4,
        s6 = AppSpacing::X6,
        s8 = AppSpacing::X8,
        s12 = AppSpacing::X12,
        spring = AppMotion::SPRING,
        ease_out = AppMotion::EASE_OUT,
        fast = AppMotion::FAST_MS,
        base = AppMotion::BASE_MS,
        slow = AppMotion::SLOW_MS,
        press = AppMotion::PRESS_MS,
        strip_h = strip_h,
        nav_h = nav_h,
        toolbar_h = toolbar_h,
        body_md = AppTypography::BODY_MD_PX,
        body_sm = AppTypography::BODY_SM_PX,
        body_xs = AppTypography::BODY_XS_PX,
        body_lg = AppTypography::BODY_LG_PX,
        display_sm = AppTypography::DISPLAY_SM_PX,
        display_md = AppTypography::DISPLAY_MD_PX,
        display_lg = AppTypography::DISPLAY_LG_PX,
    )
}
