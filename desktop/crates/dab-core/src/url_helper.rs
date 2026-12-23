use crate::models::{SafeSearch, SearchEngine};
use url::Url;

/// Normalizes omnibox input into a navigable URL, mirroring Dab Browser's
/// smart URL/query detection behavior.
pub fn resolve_omnibox_input(raw: &str, engine: &SearchEngine) -> String {
    resolve_omnibox_input_with_safe(raw, engine, SafeSearch::Off)
}

pub fn resolve_omnibox_input_with_safe(
    raw: &str,
    engine: &SearchEngine,
    safe: SafeSearch,
) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "dab://home" {
        return "dab://home".to_string();
    }

    if trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("file://")
        || trimmed.starts_with("about:")
    {
        return trimmed.to_string();
    }

    if trimmed.starts_with("localhost")
        || trimmed.starts_with("127.0.0.1")
        || trimmed.starts_with("[::1]")
    {
        return format!("http://{trimmed}");
    }

    let has_whitespace = trimmed.chars().any(char::is_whitespace);
    let looks_like_host = !has_whitespace
        && trimmed.contains('.')
        && !trimmed.starts_with('.')
        && !trimmed.ends_with('.');

    if looks_like_host {
        let candidate = format!("https://{trimmed}");
        if Url::parse(&candidate).is_ok() {
            return candidate;
        }
    }

    engine.search_url_with_safe(trimmed, safe)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_urls_and_queries() {
        let engine = SearchEngine::DuckDuckGo;
        assert_eq!(resolve_omnibox_input("", &engine), "dab://home");
        assert_eq!(
            resolve_omnibox_input("https://example.com", &engine),
            "https://example.com"
        );
        assert_eq!(
            resolve_omnibox_input("rust-lang.org", &engine),
            "https://rust-lang.org"
        );
        assert_eq!(
            resolve_omnibox_input("localhost:3000", &engine),
            "http://localhost:3000"
        );
        assert_eq!(
            resolve_omnibox_input("dab browser rust", &engine),
            "https://duckduckgo.com/?q=dab+browser+rust"
        );
    }
}
