use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Bookmark {
    pub id: String,
    pub title: String,
    pub url: String,
    pub folder: String,
    pub source_browser: Option<String>,
    pub created_at: i64,
}

impl Bookmark {
    pub fn new(
        title: impl Into<String>,
        url: impl Into<String>,
        folder: impl Into<String>,
        source_browser: Option<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            title: title.into(),
            url: url.into(),
            folder: folder.into(),
            source_browser,
            created_at: chrono::Utc::now().timestamp(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HistoryEntry {
    pub id: String,
    pub title: String,
    pub url: String,
    pub visit_count: i64,
    pub last_visited_at: i64,
    pub source_browser: Option<String>,
}

impl HistoryEntry {
    pub fn new(
        title: impl Into<String>,
        url: impl Into<String>,
        visit_count: i64,
        last_visited_at: i64,
        source_browser: Option<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            title: title.into(),
            url: url.into(),
            visit_count: visit_count.max(1),
            last_visited_at,
            source_browser,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SearchEngine {
    Google,
    DuckDuckGo,
    Bing,
    Brave,
    Startpage,
    Custom(String),
}

impl Default for SearchEngine {
    fn default() -> Self {
        Self::DuckDuckGo
    }
}

impl SearchEngine {
    pub fn id(&self) -> &'static str {
        match self {
            Self::Google => "google",
            Self::DuckDuckGo => "duckduckgo",
            Self::Bing => "bing",
            Self::Brave => "brave",
            Self::Startpage => "startpage",
            Self::Custom(_) => "custom",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Google => "Google",
            Self::DuckDuckGo => "DuckDuckGo",
            Self::Bing => "Bing",
            Self::Brave => "Brave",
            Self::Startpage => "Startpage",
            Self::Custom(_) => "Custom",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "google" => Some(Self::Google),
            "duckduckgo" => Some(Self::DuckDuckGo),
            "bing" => Some(Self::Bing),
            "brave" => Some(Self::Brave),
            "startpage" => Some(Self::Startpage),
            _ => None,
        }
    }

    pub fn search_url(&self, query: &str) -> String {
        self.search_url_with_safe(query, SafeSearch::Off)
    }

    pub fn search_url_with_safe(&self, query: &str, safe: SafeSearch) -> String {
        let encoded = urlencoding_encode(query);
        let safe_pair = if safe == SafeSearch::Off {
            ""
        } else {
            match self {
                Self::Google | Self::Startpage => match safe {
                    SafeSearch::Off => "",
                    SafeSearch::Moderate => "&safe=moderate",
                    SafeSearch::Strict => "&safe=strict",
                },
                Self::DuckDuckGo => match safe {
                    SafeSearch::Off => "",
                    SafeSearch::Moderate => "&kp=0",
                    SafeSearch::Strict => "&kp=2",
                },
                Self::Bing => match safe {
                    SafeSearch::Off => "",
                    SafeSearch::Moderate => "&adlt=moderate",
                    SafeSearch::Strict => "&adlt=strict",
                },
                Self::Brave => match safe {
                    SafeSearch::Off => "",
                    SafeSearch::Moderate => "",
                    SafeSearch::Strict => "&safesearch=strict",
                },
                Self::Custom(_) => "",
            }
        };
        match self {
            Self::Google => format!("https://www.google.com/search?q={encoded}{safe_pair}"),
            Self::DuckDuckGo => format!("https://duckduckgo.com/?q={encoded}{safe_pair}"),
            Self::Bing => format!("https://www.bing.com/search?q={encoded}{safe_pair}"),
            Self::Brave => format!("https://search.brave.com/search?q={encoded}{safe_pair}"),
            Self::Startpage => {
                format!("https://www.startpage.com/sp/search?query={encoded}{safe_pair}")
            }
            Self::Custom(template) => template.replace("{query}", &encoded),
        }
    }
}

fn urlencoding_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl Default for ThemeMode {
    fn default() -> Self {
        Self::System
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StartupMode {
    Homepage,
    ContinueLast,
    Google,
    YouTube,
    Custom,
}

impl Default for StartupMode {
    fn default() -> Self {
        Self::Homepage
    }
}

impl StartupMode {
    pub fn id(&self) -> &'static str {
        match self {
            Self::Homepage => "homepage",
            Self::ContinueLast => "continue_last",
            Self::Google => "google",
            Self::YouTube => "youtube",
            Self::Custom => "custom",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "homepage" => Some(Self::Homepage),
            "continue_last" => Some(Self::ContinueLast),
            "google" => Some(Self::Google),
            "youtube" => Some(Self::YouTube),
            "custom" => Some(Self::Custom),
            _ => None,
        }
    }

    pub fn launch_url(&self, custom_url: &str) -> Option<String> {
        match self {
            Self::Homepage | Self::ContinueLast => None,
            Self::Google => Some("https://www.google.com".to_string()),
            Self::YouTube => Some("https://www.youtube.com".to_string()),
            Self::Custom => {
                let trimmed = custom_url.trim();
                if trimmed.is_empty() {
                    None
                } else if trimmed.contains("://") {
                    Some(trimmed.to_string())
                } else {
                    Some(format!("https://{trimmed}"))
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TabAutoClose {
    Never,
    Days3,
    Days7,
    Days15,
    Days30,
}

impl Default for TabAutoClose {
    fn default() -> Self {
        Self::Never
    }
}

impl TabAutoClose {
    pub fn days(&self) -> Option<u64> {
        match self {
            Self::Never => None,
            Self::Days3 => Some(3),
            Self::Days7 => Some(7),
            Self::Days15 => Some(15),
            Self::Days30 => Some(30),
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "never" => Some(Self::Never),
            "days3" => Some(Self::Days3),
            "days7" => Some(Self::Days7),
            "days15" => Some(Self::Days15),
            "days30" => Some(Self::Days30),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SafeSearch {
    Off,
    Moderate,
    Strict,
}

impl Default for SafeSearch {
    fn default() -> Self {
        Self::Moderate
    }
}

impl SafeSearch {
    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "off" => Some(Self::Off),
            "moderate" => Some(Self::Moderate),
            "strict" => Some(Self::Strict),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DownloadSortBy {
    Date,
    Name,
    Size,
}

impl Default for DownloadSortBy {
    fn default() -> Self {
        Self::Date
    }
}

impl DownloadSortBy {
    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "date" => Some(Self::Date),
            "name" => Some(Self::Name),
            "size" => Some(Self::Size),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AppLinksMode {
    Prompt,
    Always,
    Browser,
}

impl Default for AppLinksMode {
    fn default() -> Self {
        Self::Prompt
    }
}

impl AppLinksMode {
    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "prompt" => Some(Self::Prompt),
            "always" => Some(Self::Always),
            "browser" => Some(Self::Browser),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DnsProvider {
    System,
    Cloudflare,
    Google,
    Quad9,
    AdGuard,
    Custom,
}

impl Default for DnsProvider {
    fn default() -> Self {
        Self::System
    }
}

impl DnsProvider {
    pub fn id(&self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Cloudflare => "cloudflare",
            Self::Google => "google",
            Self::Quad9 => "quad9",
            Self::AdGuard => "ad_guard",
            Self::Custom => "custom",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "system" => Some(Self::System),
            "cloudflare" => Some(Self::Cloudflare),
            "google" => Some(Self::Google),
            "quad9" => Some(Self::Quad9),
            "ad_guard" | "adguard" => Some(Self::AdGuard),
            "custom" => Some(Self::Custom),
            _ => None,
        }
    }

    pub fn doh_url(&self) -> &'static str {
        match self {
            Self::System => "",
            Self::Cloudflare => "https://cloudflare-dns.com/dns-query",
            Self::Google => "https://dns.google/dns-query",
            Self::Quad9 => "https://dns.quad9.net/dns-query",
            Self::AdGuard => "https://dns.adguard-dns.com/dns-query",
            Self::Custom => "",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ToolbarPosition {
    Top,
    Bottom,
}

impl Default for ToolbarPosition {
    fn default() -> Self {
        Self::Top
    }
}

impl ToolbarPosition {
    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "top" => Some(Self::Top),
            "bottom" => Some(Self::Bottom),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionTab {
    pub url: String,
    pub title: String,
    #[serde(default)]
    pub last_active_at: i64,
    #[serde(default)]
    pub is_pinned: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct QuickLink {
    pub id: String,
    pub title: String,
    pub url: String,
}

impl QuickLink {
    pub fn new(title: impl Into<String>, url: impl Into<String>) -> Self {
        Self {
            id: format!("ql-{}", Uuid::new_v4()),
            title: title.into(),
            url: url.into(),
        }
    }

    pub fn defaults() -> Vec<Self> {
        vec![
            Self {
                id: "google".into(),
                title: "Google".into(),
                url: "https://www.google.com".into(),
            },
            Self {
                id: "youtube".into(),
                title: "YouTube".into(),
                url: "https://www.youtube.com".into(),
            },
            Self {
                id: "facebook".into(),
                title: "Facebook".into(),
                url: "https://www.facebook.com".into(),
            },
            Self {
                id: "reddit".into(),
                title: "Reddit".into(),
                url: "https://www.reddit.com".into(),
            },
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BrowserSettings {
    pub search_engine: SearchEngine,
    pub theme_mode: ThemeMode,
    pub homepage_url: Option<String>,
    pub suggest_enabled: bool,
    pub adblock_enabled: bool,
    pub quick_links: Vec<QuickLink>,
    pub startup_mode: StartupMode,
    pub custom_homepage_url: String,
    pub show_top_sites: bool,
    pub show_bookmarks_bar: bool,
    pub auto_close_tabs: TabAutoClose,
    pub search_suggestions: bool,
    pub safe_search: SafeSearch,
    pub custom_search_name: String,
    pub custom_search_url: String,
    pub download_confirm_direct: bool,
    pub download_confirm_torrent: bool,
    pub download_parts: u8,
    pub download_max_concurrent: u16,
    pub download_sort: DownloadSortBy,
    pub app_links_mode: AppLinksMode,
    pub background_play: bool,
    pub media_controls: bool,
    pub secure_dns: DnsProvider,
    pub custom_doh_url: String,
    pub text_zoom_percent: u16,
    pub toolbar_position: ToolbarPosition,
    pub autofill_enabled: bool,
    pub save_passwords: bool,
    pub session_tabs: Vec<SessionTab>,
    #[serde(default)]
    pub adblock_allowlist: Vec<String>,
    #[serde(default)]
    pub site_permissions: std::collections::BTreeMap<String, std::collections::BTreeMap<String, bool>>,
    #[serde(default)]
    pub bookmarks_bar_enabled: bool,
}

impl Default for BrowserSettings {
    fn default() -> Self {
        Self {
            search_engine: SearchEngine::default(),
            theme_mode: ThemeMode::default(),
            homepage_url: None,
            suggest_enabled: true,
            adblock_enabled: true,
            quick_links: QuickLink::defaults(),
            startup_mode: StartupMode::Homepage,
            custom_homepage_url: String::new(),
            show_top_sites: true,
            show_bookmarks_bar: true,
            auto_close_tabs: TabAutoClose::Never,
            search_suggestions: true,
            safe_search: SafeSearch::Moderate,
            custom_search_name: String::new(),
            custom_search_url: String::new(),
            download_confirm_direct: false,
            download_confirm_torrent: true,
            download_parts: 8,
            download_max_concurrent: 3,
            download_sort: DownloadSortBy::Date,
            app_links_mode: AppLinksMode::Prompt,
            background_play: true,
            media_controls: true,
            secure_dns: DnsProvider::System,
            custom_doh_url: String::new(),
            text_zoom_percent: 100,
            toolbar_position: ToolbarPosition::Top,
            autofill_enabled: true,
            save_passwords: true,
            session_tabs: Vec::new(),
            adblock_allowlist: Vec::new(),
            site_permissions: std::collections::BTreeMap::new(),
            bookmarks_bar_enabled: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabSummary {
    pub id: String,
    pub title: String,
    pub url: String,
    pub is_private: bool,
    pub is_loading: bool,
    pub is_home: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ImportSummary {
    pub source_name: String,
    pub bookmarks_imported: usize,
    pub bookmarks_skipped: usize,
    pub history_imported: usize,
    pub history_skipped: usize,
    pub warnings: Vec<String>,
}
