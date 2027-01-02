use crate::webview_ops;
use dab_core::QuickLink;
use std::path::Path;
use wry::WebView;

pub fn toast(chrome: &WebView, message: &str) {
    if let Ok(json) = serde_json::to_string(message) {
        let _ = chrome.evaluate_script(&format!("window.__dabToast({json});"));
    }
}

pub(crate) fn same_page_url(a: &str, b: &str) -> bool {
    fn norm(raw: &str) -> String {
        let s = raw.trim().to_ascii_lowercase();
        let s = s.trim_end_matches('/');
        s.to_string()
    }
    norm(a) == norm(b)
}

/// Removes duplicate quick links pointing to the same normalized URL, keeping
/// the most recently saved entry (last occurrence) in place of its first slot.
pub(crate) fn dedupe_quick_links(links: &mut Vec<QuickLink>) -> bool {
    let mut out: Vec<QuickLink> = Vec::with_capacity(links.len());
    let mut changed = false;
    for link in links.drain(..) {
        if let Some(pos) = out.iter().position(|existing| same_page_url(&existing.url, &link.url)) {
            out[pos] = link;
            changed = true;
        } else {
            out.push(link);
        }
    }
    *links = out;
    changed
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
    let title = title.trim().to_string();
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
