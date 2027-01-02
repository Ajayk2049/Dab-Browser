use crate::models::{Bookmark, BrowserSettings, HistoryEntry};
use rusqlite::{params, Connection};
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("database error: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
}

pub struct DabStore {
    conn: Connection,
}

impl DabStore {
    /// Returns the default Dab Browser desktop data directory under `%LOCALAPPDATA%\DabBrowser`.
    pub fn default_data_dir() -> PathBuf {
        dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("DabBrowser")
    }

    pub fn open_default() -> Result<Self, StorageError> {
        let dir = Self::default_data_dir();
        std::fs::create_dir_all(&dir)?;
        Self::open(dir.join("dab_browser.sqlite"))
    }

    pub fn open(path: impl AsRef<Path>) -> Result<Self, StorageError> {
        let conn = Connection::open(path)?;
        let store = Self { conn };
        store.init_schema()?;
        Ok(store)
    }

    pub fn open_in_memory() -> Result<Self, StorageError> {
        let conn = Connection::open_in_memory()?;
        let store = Self { conn };
        store.init_schema()?;
        Ok(store)
    }

    fn init_schema(&self) -> Result<(), StorageError> {
        self.conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            CREATE TABLE IF NOT EXISTS bookmarks (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                url TEXT NOT NULL UNIQUE,
                folder TEXT NOT NULL DEFAULT 'Bookmarks',
                source_browser TEXT,
                created_at INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS history (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                url TEXT NOT NULL UNIQUE,
                visit_count INTEGER NOT NULL DEFAULT 1,
                last_visited_at INTEGER NOT NULL,
                source_browser TEXT
            );
            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            ",
        )?;
        Ok(())
    }

    pub fn insert_bookmarks_dedup(
        &self,
        items: &[Bookmark],
    ) -> Result<(usize, usize), StorageError> {
        let mut imported = 0usize;
        let mut skipped = 0usize;
        let mut stmt = self.conn.prepare(
            "INSERT OR IGNORE INTO bookmarks (id, title, url, folder, source_browser, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )?;
        for b in items {
            if b.url.trim().is_empty() {
                skipped += 1;
                continue;
            }
            let changed = stmt.execute(params![
                b.id,
                b.title,
                b.url,
                b.folder,
                b.source_browser,
                b.created_at
            ])?;
            if changed > 0 {
                imported += 1;
            } else {
                skipped += 1;
            }
        }
        Ok((imported, skipped))
    }

    pub fn list_bookmarks(&self, limit: usize) -> Result<Vec<Bookmark>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, url, folder, source_browser, created_at
             FROM bookmarks
             ORDER BY created_at DESC
             LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], |r| {
            Ok(Bookmark {
                id: r.get(0)?,
                title: r.get(1)?,
                url: r.get(2)?,
                folder: r.get(3)?,
                source_browser: r.get(4)?,
                created_at: r.get(5)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn is_bookmarked(&self, url: &str) -> Result<bool, StorageError> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM bookmarks WHERE LOWER(RTRIM(url, '/')) = LOWER(RTRIM(?1, '/'))",
            params![url.trim()],
            |r| r.get(0),
        )?;
        Ok(count > 0)
    }

    pub fn add_bookmark(&self, bookmark: &Bookmark) -> Result<(), StorageError> {
        self.remove_bookmark_by_url(&bookmark.url)?;
        self.conn.execute(
            "INSERT INTO bookmarks (id, title, url, folder, source_browser, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(url) DO UPDATE SET
               title = excluded.title,
               folder = excluded.folder",
            params![
                bookmark.id,
                bookmark.title,
                bookmark.url,
                bookmark.folder,
                bookmark.source_browser,
                bookmark.created_at
            ],
        )?;
        Ok(())
    }

    pub fn remove_bookmark_by_url(&self, url: &str) -> Result<(), StorageError> {
        self.conn.execute(
            "DELETE FROM bookmarks WHERE LOWER(RTRIM(url, '/')) = LOWER(RTRIM(?1, '/'))",
            params![url.trim()],
        )?;
        Ok(())
    }

    pub fn remove_history_by_url(&self, url: &str) -> Result<(), StorageError> {
        self.conn
            .execute("DELETE FROM history WHERE url = ?1", params![url])?;
        Ok(())
    }

    pub fn clear_history(&self) -> Result<(), StorageError> {
        self.clear_history_range(None)?;
        Ok(())
    }

    /// Clears history entries visited at or after `since` (unix seconds).
    /// Passing `None` clears all browsing history.
    pub fn clear_history_range(&self, since: Option<i64>) -> Result<usize, StorageError> {
        let removed = match since {
            Some(cutoff) => self.conn.execute(
                "DELETE FROM history WHERE last_visited_at >= ?1",
                params![cutoff],
            )?,
            None => self.conn.execute("DELETE FROM history", [])?,
        };
        Ok(removed)
    }

    pub fn replace_bookmarks(&self, items: &[Bookmark]) -> Result<(), StorageError> {
        let tx = self.conn.unchecked_transaction()?;
        self.conn.execute("DELETE FROM bookmarks", [])?;
        for b in items {
            self.conn.execute(
                "INSERT OR REPLACE INTO bookmarks (id, title, url, folder, source_browser, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![b.id, b.title, b.url, b.folder, b.source_browser, b.created_at],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn replace_history(&self, items: &[HistoryEntry]) -> Result<(), StorageError> {
        let tx = self.conn.unchecked_transaction()?;
        self.conn.execute("DELETE FROM history", [])?;
        for h in items {
            self.conn.execute(
                "INSERT OR REPLACE INTO history (id, title, url, visit_count, last_visited_at, source_browser)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![h.id, h.title, h.url, h.visit_count, h.last_visited_at, h.source_browser],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn upsert_history(&self, entry: &HistoryEntry) -> Result<(), StorageError> {
        self.conn.execute(
            "INSERT INTO history (id, title, url, visit_count, last_visited_at, source_browser)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(url) DO UPDATE SET
               title = excluded.title,
               visit_count = history.visit_count + 1,
               last_visited_at = MAX(history.last_visited_at, excluded.last_visited_at)",
            params![
                entry.id,
                entry.title,
                entry.url,
                entry.visit_count,
                entry.last_visited_at,
                entry.source_browser
            ],
        )?;
        Ok(())
    }

    pub fn update_history_title(&self, url: &str, title: &str) -> Result<(), StorageError> {
        self.conn.execute(
            "UPDATE history SET title = ?2 WHERE url = ?1",
            params![url, title],
        )?;
        Ok(())
    }

    pub fn insert_history_dedup(
        &self,
        items: &[HistoryEntry],
    ) -> Result<(usize, usize), StorageError> {
        let mut imported = 0usize;
        let mut skipped = 0usize;
        let mut stmt = self.conn.prepare(
            "INSERT OR IGNORE INTO history (id, title, url, visit_count, last_visited_at, source_browser)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )?;
        for h in items {
            if h.url.trim().is_empty() {
                skipped += 1;
                continue;
            }
            let changed = stmt.execute(params![
                h.id,
                h.title,
                h.url,
                h.visit_count,
                h.last_visited_at,
                h.source_browser
            ])?;
            if changed > 0 {
                imported += 1;
            } else {
                skipped += 1;
            }
        }
        Ok((imported, skipped))
    }

    pub fn list_history(&self, limit: usize) -> Result<Vec<HistoryEntry>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, url, visit_count, last_visited_at, source_browser
             FROM history
             ORDER BY last_visited_at DESC
             LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], |r| {
            Ok(HistoryEntry {
                id: r.get(0)?,
                title: r.get(1)?,
                url: r.get(2)?,
                visit_count: r.get(3)?,
                last_visited_at: r.get(4)?,
                source_browser: r.get(5)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn load_settings(&self) -> Result<BrowserSettings, StorageError> {
        let mut stmt = self
            .conn
            .prepare("SELECT value FROM settings WHERE key = 'browser_settings'")?;
        let mut rows = stmt.query([])?;
        if let Some(row) = rows.next()? {
            let json: String = row.get(0)?;
            Ok(serde_json::from_str(&json)?)
        } else {
            Ok(BrowserSettings::default())
        }
    }

    pub fn save_settings(&self, settings: &BrowserSettings) -> Result<(), StorageError> {
        let json = serde_json::to_string(settings)?;
        self.conn.execute(
            "INSERT INTO settings (key, value) VALUES ('browser_settings', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![json],
        )?;
        Ok(())
    }

    pub fn counts(&self) -> Result<(usize, usize), StorageError> {
        let bookmarks: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM bookmarks", [], |r| r.get(0))?;
        let history: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM history", [], |r| r.get(0))?;
        Ok((bookmarks as usize, history as usize))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_and_deduplicates_bookmarks_and_history() {
        let store = DabStore::open_in_memory().unwrap();
        let b1 = Bookmark::new(
            "Rust",
            "https://www.rust-lang.org",
            "Dev",
            Some("Chrome".into()),
        );
        let b2 = Bookmark::new(
            "Rust Dup",
            "https://www.rust-lang.org",
            "Dev",
            Some("Edge".into()),
        );
        let (imp, skip) = store.insert_bookmarks_dedup(&[b1, b2]).unwrap();
        assert_eq!(imp, 1);
        assert_eq!(skip, 1);

        let h1 = HistoryEntry::new(
            "Rust",
            "https://www.rust-lang.org",
            2,
            1700000000,
            Some("Chrome".into()),
        );
        store.insert_history_dedup(&[h1]).unwrap();
        assert_eq!(store.counts().unwrap(), (1, 1));
    }

    #[test]
    fn toggles_bookmarks_removes_history_and_persists_quick_links() {
        let store = DabStore::open_in_memory().unwrap();
        assert!(!store.is_bookmarked("https://example.com").unwrap());
        let b = Bookmark::new("Example", "https://example.com", "Bookmarks", None);
        store.add_bookmark(&b).unwrap();
        assert!(store.is_bookmarked("https://example.com").unwrap());
        store.remove_bookmark_by_url("https://example.com").unwrap();
        assert!(!store.is_bookmarked("https://example.com").unwrap());

        let h = HistoryEntry::new("Example", "https://example.com", 1, 1700000001, None);
        store.upsert_history(&h).unwrap();
        store
            .update_history_title("https://example.com", "Example Domain")
            .unwrap();
        assert_eq!(store.list_history(5).unwrap()[0].title, "Example Domain");
        store.remove_history_by_url("https://example.com").unwrap();
        assert_eq!(store.counts().unwrap(), (0, 0));

        let mut settings = BrowserSettings::default();
        assert_eq!(settings.quick_links.len(), 4);
        settings.quick_links.push(crate::models::QuickLink::new(
            "GitHub",
            "https://github.com",
        ));
        store.save_settings(&settings).unwrap();
        let loaded = store.load_settings().unwrap();
        assert_eq!(loaded.quick_links.len(), 5);
        assert_eq!(loaded.quick_links[4].title, "GitHub");
    }
}
