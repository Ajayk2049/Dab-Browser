pub mod default_rules;

use adblock::lists::{FilterSet, ParseOptions, RuleTypes};
use adblock::request::Request;
use adblock::Engine;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

/// Thread-safe EasyList/uBlock request filter backed by `adblock-rust`.
#[derive(Clone)]
pub struct AdBlockEngine {
    engine: Arc<RwLock<Engine>>,
    enabled: Arc<AtomicBool>,
    blocked_count: Arc<AtomicU64>,
    rule_count: Arc<AtomicU64>,
}

impl AdBlockEngine {
    pub fn new(enabled: bool) -> Self {
        let mut filter_set = FilterSet::new(false);
        let list_text = default_rules::STARTER_RULES.join("\n");
        let _ = filter_set.add_filter_list(
            list_text,
            ParseOptions {
                rule_types: RuleTypes::All,
                ..Default::default()
            },
        );
        let engine = Engine::new_with_filter_set(filter_set);
        Self {
            engine: Arc::new(RwLock::new(engine)),
            enabled: Arc::new(AtomicBool::new(enabled)),
            blocked_count: Arc::new(AtomicU64::new(0)),
            rule_count: Arc::new(AtomicU64::new(default_rules::STARTER_RULES.len() as u64)),
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.store(enabled, Ordering::Relaxed);
    }

    pub fn blocked_count(&self) -> u64 {
        self.blocked_count.load(Ordering::Relaxed)
    }

    pub fn rule_count(&self) -> u64 {
        self.rule_count.load(Ordering::Relaxed)
    }

    pub fn reset_blocked_count(&self) {
        self.blocked_count.store(0, Ordering::Relaxed);
    }

    /// Replaces the active rule set with the built-in starter rules plus an
    /// external EasyList/uBlock filter list. Returns the total parsed rule lines.
    pub fn load_list(&self, list_text: &str) -> usize {
        let combined = format!("{}\n{}", default_rules::STARTER_RULES.join("\n"), list_text);
        let mut filter_set = FilterSet::new(false);
        let _ = filter_set.add_filter_list(
            combined.clone(),
            ParseOptions {
                rule_types: RuleTypes::All,
                ..Default::default()
            },
        );
        let engine = Engine::new_with_filter_set(filter_set);
        if let Ok(mut guard) = self.engine.write() {
            *guard = engine;
        }
        let count = combined
            .lines()
            .filter(|line| {
                let trimmed = line.trim();
                !trimmed.is_empty() && !trimmed.starts_with('!') && !trimmed.starts_with('[')
            })
            .count() as u64;
        self.rule_count.store(count, Ordering::Relaxed);
        count as usize
    }

    /// Serializes the compiled FlatBuffers rule engine to disk so future
    /// startups skip re-parsing raw EasyList text (mirrors Brave Shields).
    pub fn save_cache(&self, path: &std::path::Path) -> std::io::Result<()> {
        let bytes = self
            .engine
            .read()
            .map(|e| e.serialize())
            .unwrap_or_default();
        if bytes.is_empty() {
            return Ok(());
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, bytes)
    }

    /// Loads a previously serialized FlatBuffers rule engine from disk.
    pub fn load_cache(&self, path: &std::path::Path, rule_count: u64) -> bool {
        let Ok(bytes) = std::fs::read(path) else {
            return false;
        };
        let mut fresh = Engine::new_with_filter_set(FilterSet::new(false));
        if fresh.deserialize(&bytes).is_err() {
            return false;
        }
        if let Ok(mut guard) = self.engine.write() {
            *guard = fresh;
            self.rule_count.store(rule_count, Ordering::Relaxed);
            return true;
        }
        false
    }

    /// Returns `true` when `url` should be blocked for the given source page and resource type.
    pub fn should_block(&self, url: &str, source_url: &str, request_type: &str) -> bool {
        if !self.is_enabled() {
            return false;
        }
        let Ok(req) = Request::new(url, source_url, request_type, "GET") else {
            return false;
        };
        let matched = self
            .engine
            .read()
            .map(|e| e.check_network_request(&req).should_block())
            .unwrap_or(false);
        if matched {
            self.blocked_count.fetch_add(1, Ordering::Relaxed);
        }
        matched
    }

    /// Returns `true` when a top-level navigation should be blocked.
    pub fn should_block_navigation(&self, url: &str) -> bool {
        self.should_block(url, url, "document")
    }

    /// Returns site-specific cosmetic CSS rules (`display: none !important`) from
    /// loaded filter lists. Returns an empty string on YouTube so the dedicated
    /// YouTube ad blocker stays untouched.
    pub fn cosmetic_css(&self, url: &str) -> String {
        if !self.is_enabled() || !(url.starts_with("http://") || url.starts_with("https://")) {
            return String::new();
        }
        let lower = url.to_ascii_lowercase();
        if lower.contains("youtube.com") || lower.contains("youtu.be") {
            return String::new();
        }
        let Ok(guard) = self.engine.read() else {
            return String::new();
        };
        let res = guard.url_cosmetic_resources(url);
        if res.hide_selectors.is_empty() {
            return String::new();
        }
        let mut out = String::new();
        for (i, sel) in res.hide_selectors.iter().take(400).enumerate() {
            if i > 0 {
                out.push_str(",\n");
            }
            out.push_str(sel);
        }
        out.push_str(" { display: none !important; visibility: hidden !important; }");
        out
    }
}

impl Default for AdBlockEngine {
    fn default() -> Self {
        Self::new(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_known_ad_domains_and_respects_toggle() {
        let engine = AdBlockEngine::new(true);
        assert!(engine.rule_count() > 0);
        assert!(engine.should_block(
            "https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js",
            "https://example.com",
            "script"
        ));
        assert_eq!(engine.blocked_count(), 1);
        assert!(!engine.should_block(
            "https://www.rust-lang.org/",
            "https://www.rust-lang.org/",
            "document"
        ));

        engine.set_enabled(false);
        assert!(!engine.should_block(
            "https://doubleclick.net/pixel.gif",
            "https://example.com",
            "image"
        ));
    }

    #[test]
    fn loads_external_filter_list_rules() {
        let engine = AdBlockEngine::new(true);
        let added = engine.load_list("||tracker.test^\n! comment\n@@||allowed.test^");
        assert!(added >= 2);
        assert!(engine.should_block(
            "https://tracker.test/pixel.js",
            "https://example.com",
            "script"
        ));
        assert!(!engine.should_block(
            "https://allowed.test/app.js",
            "https://example.com",
            "script"
        ));
    }
}
