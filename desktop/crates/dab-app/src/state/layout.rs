use tao::dpi::{LogicalPosition, LogicalSize};
use tao::window::Window;
use wry::{Rect, WebView};

use super::AppState;

impl AppState {
    pub fn sync_layout(&self, window: &Window, chrome: &WebView) {
        let size = window.inner_size().to_logical::<f64>(window.scale_factor());
        let active = self.active_tab();
        let has_content = active.is_some_and(|t| {
            !t.is_home && !t.url.starts_with("dab://") && t.webview.is_some()
        });

        let toolbar_h = self.toolbar_height();
        let chrome_height = if has_content && !self.overlay_open {
            toolbar_h
        } else {
            size.height
        };
        // Expand/position chrome BEFORE hiding the previous tab WebView so
        // Windows never exposes an unpainted white background frame in between.
        let _ = chrome.set_bounds(Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: LogicalSize::new(size.width, chrome_height).into(),
        });

        let content_rect = Rect {
            position: LogicalPosition::new(0.0, toolbar_h).into(),
            size: LogicalSize::new(size.width, (size.height - toolbar_h).max(0.0)).into(),
        };
        if !has_content {
            crate::webview_ops::raise_chrome_above_tabs(window);
        }
        for tab in &self.tabs {
            if let Some(wv) = &tab.webview {
                let visible = has_content && tab.id == self.active_tab_id;
                let _ = wv.set_bounds(content_rect);
                let _ = wv.set_visible(visible);
            }
        }
        if self.overlay_open && has_content {
            crate::webview_ops::raise_chrome_above_tabs(window);
        }
    }
}

pub fn compact_title(url: &str) -> String {
    let after_scheme = url
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("file://");
    let no_www = after_scheme.trim_start_matches("www.");
    let host = no_www
        .split(['/', '?', '#'])
        .next()
        .unwrap_or(no_www)
        .trim();
    if host.is_empty() {
        url.to_string()
    } else {
        host.to_string()
    }
}

pub fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn is_web_url(url: &str) -> bool {
    url.starts_with("https://") || url.starts_with("http://") || url.starts_with("file://")
}

pub(super) fn is_recordable(url: &str) -> bool {
    is_web_url(url)
}
