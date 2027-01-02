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
