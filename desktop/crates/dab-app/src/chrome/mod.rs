mod brand_logo;
mod markup;
mod markup_dialogs;
mod markup_home;
mod markup_modals;
mod markup_settings;
mod phosphor_icons;
mod scripts_core;
mod scripts_downloads;
mod scripts_overlays;
mod scripts_settings;
mod styles_base;
mod styles_home;
mod styles_overlays;
mod styles_settings;
mod styles_shell;

pub const TAB_STRIP_HEIGHT_PX: f64 = 40.0;
pub const NAV_BAR_HEIGHT_PX: f64 = 46.0;
pub const TOOLBAR_HEIGHT_PX: f64 = TAB_STRIP_HEIGHT_PX + NAV_BAR_HEIGHT_PX;

/// Assembles Dab Browser's modular desktop chrome HTML from token-driven
/// stylesheets, markup, official Phosphor icon paths, and IPC scripts.
pub fn build_chrome_html() -> String {
    let base = styles_base::css_base(TAB_STRIP_HEIGHT_PX, NAV_BAR_HEIGHT_PX, TOOLBAR_HEIGHT_PX);
    let html = format!(
        r#"<!DOCTYPE html>
<html lang="en" data-theme="dark">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Dab Browser</title>
<style>
{base}
{shell}
{home}
{settings}
{overlays}
</style>
</head>
<body>
<div class="overlay-stage" aria-hidden="true">
  <img class="overlay-stage-mark" src="__DAB_LOGO__" alt="">
</div>
{chrome}
{home_markup}
{modals}
{dialogs}
{settings_markup}
<div class="toast-host" id="toastHost"></div>
<script>
{phosphor}
{scripts_core}
{scripts_downloads}
{scripts_settings}
{scripts_overlays}
</script>
</body>
</html>"#,
        shell = styles_shell::CSS_SHELL,
        home = styles_home::CSS_HOME,
        settings = styles_settings::CSS_SETTINGS,
        overlays = styles_overlays::CSS_OVERLAYS,
        chrome = markup::MARKUP,
        home_markup = markup_home::MARKUP_HOME,
        modals = markup_modals::MARKUP_MODALS,
        dialogs = markup_dialogs::MARKUP_DIALOGS,
        settings_markup = markup_settings::MARKUP_SETTINGS,
        phosphor = phosphor_icons::PHOSPHOR_JS,
        scripts_core = scripts_core::SCRIPTS_CORE,
        scripts_downloads = scripts_downloads::SCRIPTS_DOWNLOADS,
        scripts_settings = scripts_settings::SCRIPTS_SETTINGS,
        scripts_overlays = scripts_overlays::SCRIPTS_OVERLAYS,
    );
    html.replace("__DAB_LOGO__", brand_logo::BRAND_LOGO_DATA_URI)
}

#[cfg(test)]
mod tests {
    #[test]
    fn writes_chrome_preview_when_requested() {
        if let Ok(path) = std::env::var("DAB_CHROME_PREVIEW") {
            std::fs::write(path, super::build_chrome_html()).expect("write chrome preview");
        }
    }
}
