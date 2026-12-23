use dab_core::{Bookmark, HistoryEntry};
use rusqlite::Connection;
use std::path::Path;

pub fn read_firefox_bookmarks(
    places_path: &Path,
    source_browser: &str,
) -> Result<Vec<Bookmark>, crate::ImportError> {
    let temp = crate::copy_db_to_temp(places_path, "firefox_places_bm")?;
    let conn = Connection::open(&temp)?;
    let mut stmt = conn.prepare(
        "SELECT COALESCE(b.title, p.title, p.url), p.url
         FROM moz_bookmarks b
         JOIN moz_places p ON b.fk = p.id
         WHERE b.type = 1 AND p.url LIKE 'http%'
         ORDER BY b.dateAdded DESC",
    )?;
    let rows = stmt.query_map([], |r| {
        let title: String = r.get(0)?;
        let url: String = r.get(1)?;
        Ok(Bookmark::new(
            title,
            url,
            "Imported from Firefox",
            Some(source_browser.to_string()),
        ))
    })?;
    let items = rows.collect::<Result<Vec<_>, _>>()?;
    let _ = std::fs::remove_file(temp);
    Ok(items)
}

pub fn read_firefox_history(
    places_path: &Path,
    source_browser: &str,
    limit: usize,
) -> Result<Vec<HistoryEntry>, crate::ImportError> {
    let temp = crate::copy_db_to_temp(places_path, "firefox_places_hist")?;
    let conn = Connection::open(&temp)?;
    let mut stmt = conn.prepare(
        "SELECT COALESCE(title, url), url, visit_count, COALESCE(last_visit_date, 0)
         FROM moz_places
         WHERE url LIKE 'http%' AND visit_count > 0
         ORDER BY last_visit_date DESC
         LIMIT ?1",
    )?;
    let rows = stmt.query_map([limit as i64], |r| {
        let title: String = r.get(0)?;
        let url: String = r.get(1)?;
        let visit_count: i64 = r.get(2)?;
        let last_visit_us: i64 = r.get(3)?;
        Ok(HistoryEntry::new(
            title,
            url,
            visit_count,
            (last_visit_us / 1_000_000).max(0),
            Some(source_browser.to_string()),
        ))
    })?;
    let items = rows.collect::<Result<Vec<_>, _>>()?;
    let _ = std::fs::remove_file(temp);
    Ok(items)
}
