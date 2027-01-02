use crate::webview_ops;
use dab_core::QuickLink;
use std::path::Path;
use wry::WebView;

pub fn toast(chrome: &WebView, message: &str) {
    if let Ok(json) = serde_json::to_string(message) {
        let _ = chrome.evaluate_script(&format!("window.__dabToast({json});"));
    }
}

pub(super) fn normalize_quick_link(title: &str, raw_url: &str) -> Option<QuickLink> {
    let url = raw_url.trim();
    if url.is_empty() {
        return None;
    }
    let normalized = if url.starts_with("http://") || url.starts_with("https://") {
        url.to_string()
    } else if !url.contains(char::is_whitespace)
        && (url.contains('.') || url.starts_with("localhost"))
    {
        format!("https://{url}")
    } else {
        return None;
    };
    let parsed = url::Url::parse(&normalized).ok()?;
    if parsed.host_str().is_none() {
        return None;
    }
    let title = if title.trim().is_empty() {
        parsed
            .host_str()
            .unwrap_or("Quick link")
            .trim_start_matches("www.")
            .to_string()
    } else {
        title.trim().to_string()
    };
    Some(QuickLink::new(title, normalized))
}

pub fn is_external_scheme(url: &str) -> bool {
    let Some(scheme) = url.split(':').next() else {
        return false;
    };
    !scheme.is_empty()
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
}

pub(super) fn open_folder(path: &Path) {
    webview_ops::open_external(&path.to_string_lossy());
}

pub(super) fn open_file(path: &Path) {
    webview_ops::open_external(&path.to_string_lossy());
}
