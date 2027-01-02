mod brand_logo;
mod markup;
mod markup_dialogs;
mod markup_home;
mod markup_modals;
mod markup_settings;
mod phosphor_icons;
mod scripts_anchored_popups;
mod scripts_bookmarks_bar;
mod scripts_bookmark_pop;
mod scripts_shortcut_ctx;
mod scripts_browsing;
mod scripts_core;
mod scripts_core_render;
mod scripts_dossier;
mod scripts_dossier_files;
mod scripts_downloads;
mod scripts_downloads_table;
mod scripts_downloads_yt;
mod scripts_engine_picker;
mod scripts_grabber;
mod scripts_home_widgets;
mod scripts_overlays;
mod scripts_pages;
mod scripts_settings;
mod scripts_settings_actions;
mod scripts_settings_pages;
mod scripts_settings_privacy;
mod scripts_tab_ctx;
mod scripts_tab_search;
mod styles_base;
mod styles_bookmarks_bar;
mod styles_bookmark_pop;
mod styles_browsing;
mod styles_dl_table;
mod styles_dossier;
mod styles_engine_picker;
mod styles_grabber;
mod styles_home;
mod styles_home_widgets;
mod styles_motion;
mod styles_overlays;
mod styles_pages;
mod styles_settings;
mod styles_shell;
mod styles_tab_ctx;
mod styles_tab_search;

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
{home_widgets_css}
{settings}
{overlays}
{grabber_css}
{pages_css}
{dl_table_css}
{dossier_css}
{engine_picker_css}
{browsing_css}
{tab_ctx_css}
{tab_search_css}
{bookmarks_bar_css}
{bookmark_pop_css}
{motion_css}
</style>
</head>
<body>
<div class="overlay-stage" aria-hidden="true">
  <img class="overlay-stage-mark" src="__DAB_LOGO__" alt="">
</div>
{chrome}
<div class="internal-page-host" id="internalPageHost"></div>
{home_markup}
{modals}
{dialogs}
{settings_markup}
<div class="toast-host" id="toastHost"></div>
<script>
{phosphor}
{scripts_core}
{scripts_core_render}
{scripts_downloads}
{scripts_downloads_yt}
{scripts_dossier}
{scripts_dossier_files}
{scripts_downloads_table}
{scripts_engine_picker}
{scripts_browsing}
{scripts_tab_ctx}
{scripts_tab_search}
{scripts_anchored_popups}
{scripts_bookmarks_bar}
{scripts_bookmark_pop}
{scripts_shortcut_ctx}
{scripts_grabber}
{scripts_home_widgets}
{scripts_pages}
{scripts_settings}
{scripts_settings_pages}
{scripts_settings_privacy}
{scripts_settings_actions}
{scripts_overlays}
</script>
</body>
</html>"#,
        shell = styles_shell::CSS_SHELL,
        home = styles_home::CSS_HOME,
        home_widgets_css = styles_home_widgets::CSS_HOME_WIDGETS,
        settings = styles_settings::CSS_SETTINGS,
        overlays = styles_overlays::CSS_OVERLAYS,
        grabber_css = styles_grabber::CSS_GRABBER,
        pages_css = styles_pages::CSS_PAGES,
        dl_table_css = styles_dl_table::CSS_DL_TABLE,
        dossier_css = styles_dossier::CSS_DOSSIER,
        engine_picker_css = styles_engine_picker::CSS_ENGINE_PICKER,
        browsing_css = styles_browsing::CSS_BROWSING,
        tab_ctx_css = styles_tab_ctx::CSS_TAB_CTX,
        tab_search_css = styles_tab_search::CSS_TAB_SEARCH,
        bookmarks_bar_css = styles_bookmarks_bar::CSS_BOOKMARKS_BAR,
        bookmark_pop_css = styles_bookmark_pop::CSS_BOOKMARK_POP,
        motion_css = styles_motion::CSS_MOTION,
        chrome = markup::MARKUP,
        home_markup = markup_home::MARKUP_HOME,
        modals = markup_modals::MARKUP_MODALS,
        dialogs = markup_dialogs::MARKUP_DIALOGS,
        settings_markup = markup_settings::MARKUP_SETTINGS,
        phosphor = phosphor_icons::PHOSPHOR_JS,
        scripts_core = scripts_core::SCRIPTS_CORE,
        scripts_core_render = scripts_core_render::SCRIPTS_CORE_RENDER,
        scripts_downloads = scripts_downloads::SCRIPTS_DOWNLOADS,
        scripts_downloads_yt = scripts_downloads_yt::SCRIPTS_DOWNLOADS_YT,
        scripts_dossier = scripts_dossier::SCRIPTS_DOSSIER,
        scripts_dossier_files = scripts_dossier_files::SCRIPTS_DOSSIER_FILES,
        scripts_downloads_table = scripts_downloads_table::SCRIPTS_DOWNLOADS_TABLE,
        scripts_engine_picker = scripts_engine_picker::SCRIPTS_ENGINE_PICKER,
        scripts_browsing = scripts_browsing::SCRIPTS_BROWSING,
        scripts_tab_ctx = scripts_tab_ctx::SCRIPTS_TAB_CTX,
        scripts_tab_search = scripts_tab_search::SCRIPTS_TAB_SEARCH,
        scripts_anchored_popups = scripts_anchored_popups::SCRIPTS_ANCHORED_POPUPS,
        scripts_bookmarks_bar = scripts_bookmarks_bar::SCRIPTS_BOOKMARKS_BAR,
        scripts_bookmark_pop = scripts_bookmark_pop::SCRIPTS_BOOKMARK_POP,
        scripts_shortcut_ctx = scripts_shortcut_ctx::SCRIPTS_SHORTCUT_CTX,
        scripts_grabber = scripts_grabber::SCRIPTS_GRABBER,
        scripts_home_widgets = scripts_home_widgets::SCRIPTS_HOME_WIDGETS,
        scripts_pages = scripts_pages::SCRIPTS_PAGES,
        scripts_settings = scripts_settings::SCRIPTS_SETTINGS,
        scripts_settings_pages = scripts_settings_pages::SCRIPTS_SETTINGS_PAGES,
        scripts_settings_privacy = scripts_settings_privacy::SCRIPTS_SETTINGS_PRIVACY,
        scripts_settings_actions = scripts_settings_actions::SCRIPTS_SETTINGS_ACTIONS,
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
