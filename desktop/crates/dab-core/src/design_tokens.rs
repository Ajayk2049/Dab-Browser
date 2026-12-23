//! Design tokens mirrored 1:1 from `lib/theme/tokens/*` so the Windows
//! desktop browser preserves Dab Browser's Material 3 Expressive identity.

pub struct AppColors;

impl AppColors {
    pub const BRAND_SEED: &'static str = "#6750A4";
    pub const HOME_BACKGROUND_LIGHT: &'static str = "#F8FAFC";
    pub const HOME_BACKGROUND_DARK: &'static str = "#0C0E14";

    pub const SUCCESS: &'static str = "#3F9A5B";
    pub const WARNING: &'static str = "#D9A441";
    pub const DANGER: &'static str = "#C94034";
    pub const INFO: &'static str = "#4A7FC9";

    // Derived surface roles aligned with Material 3 + Dab home canvas
    pub const SURFACE_LIGHT: &'static str = "#FFFFFF";
    pub const SURFACE_CONTAINER_LIGHT: &'static str = "#EEF1F6";
    pub const ON_SURFACE_LIGHT: &'static str = "#111827";
    pub const ON_SURFACE_VARIANT_LIGHT: &'static str = "#525B6B";
    pub const OUTLINE_LIGHT: &'static str = "#D7DCE5";

    pub const SURFACE_DARK: &'static str = "#141824";
    pub const SURFACE_CONTAINER_DARK: &'static str = "#1C2232";
    pub const ON_SURFACE_DARK: &'static str = "#F1F5F9";
    pub const ON_SURFACE_VARIANT_DARK: &'static str = "#94A3B8";
    pub const OUTLINE_DARK: &'static str = "#2A3246";

    // Material 3 Expressive chrome roles (mirrors the Android theme derivation)
    pub const BRAND_DARK: &'static str = "#D0BCFF";
    pub const ON_BRAND_DARK: &'static str = "#24144D";
    pub const BRAND_CONTAINER: &'static str = "#EADDFF";
    pub const BRAND_CONTAINER_DARK: &'static str = "#4F378B";
    pub const ON_BRAND_CONTAINER_DARK: &'static str = "#EADDFF";
    pub const CHROME_DARK: &'static str = "#11141C";
    pub const CHROME_LIGHT: &'static str = "#FFFFFF";
    pub const STRIP_DARK: &'static str = "#090B10";
    pub const STRIP_LIGHT: &'static str = "#E9EDF4";
    pub const SURFACE_HIGH_DARK: &'static str = "#252D40";
    pub const SURFACE_HIGH_LIGHT: &'static str = "#E2E7EF";
    pub const OUTLINE_SOFT_DARK: &'static str = "#1E2637";
    pub const OUTLINE_SOFT_LIGHT: &'static str = "#E3E8EF";
    pub const PRIVATE_BG_DARK: &'static str = "#171326";
    pub const PRIVATE_BG_LIGHT: &'static str = "#F5F1FC";
    pub const PRIVATE_CHROME_DARK: &'static str = "#141021";
    pub const PRIVATE_CHROME_LIGHT: &'static str = "#FBF7FF";
    pub const PRIVATE_STRIP_DARK: &'static str = "#100D1A";
    pub const PRIVATE_STRIP_LIGHT: &'static str = "#EAE2F7";
}

pub struct AppMotion;

impl AppMotion {
    pub const FAST_MS: u32 = 120;
    pub const BASE_MS: u32 = 200;
    pub const SLOW_MS: u32 = 320;
    pub const PRESS_MS: u32 = 70;
    pub const SPRING: &'static str = "cubic-bezier(0.34, 1.56, 0.64, 1)";
    pub const EASE_OUT: &'static str = "cubic-bezier(0.22, 1, 0.36, 1)";
}

pub struct AppRadius;

impl AppRadius {
    pub const INPUT: f32 = 4.0;
    pub const CARD: f32 = 6.0;
    pub const MODAL: f32 = 8.0;
    pub const PILL: f32 = 999.0;

    // Material 3 Expressive corner tokens
    pub const M3_XS: f32 = 4.0;
    pub const M3_SM: f32 = 8.0;
    pub const M3_MD: f32 = 12.0;
    pub const M3_LG: f32 = 16.0;
    pub const M3_XL: f32 = 28.0;

    // Desktop shell radii: tighter, software-like geometry instead of pill-heavy
    // mobile surfaces.
    pub const UI_XS: f32 = 2.0;
    pub const UI_SM: f32 = 4.0;
    pub const UI_MD: f32 = 6.0;
    pub const UI_LG: f32 = 8.0;
    pub const UI_XL: f32 = 12.0;
}

pub struct AppSpacing;

impl AppSpacing {
    pub const X1: f32 = 4.0;
    pub const X2: f32 = 8.0;
    pub const X3: f32 = 12.0;
    pub const X4: f32 = 16.0;
    pub const X6: f32 = 24.0;
    pub const X8: f32 = 32.0;
    pub const X12: f32 = 48.0;
    pub const X16: f32 = 64.0;
}

pub struct AppTypography;

impl AppTypography {
    pub const DISPLAY_XL_PX: f32 = 48.0;
    pub const DISPLAY_LG_PX: f32 = 36.0;
    pub const DISPLAY_MD_PX: f32 = 26.0;
    pub const DISPLAY_SM_PX: f32 = 20.0;

    pub const BODY_LG_PX: f32 = 16.0;
    pub const BODY_MD_PX: f32 = 14.0;
    pub const BODY_SM_PX: f32 = 13.0;
    pub const BODY_XS_PX: f32 = 12.0;

    pub const MONO_MD_PX: f32 = 14.0;
}
