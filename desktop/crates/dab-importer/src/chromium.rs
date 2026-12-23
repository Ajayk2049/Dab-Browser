use dab_core::{Bookmark, HistoryEntry};
use rusqlite::Connection;
use serde_json::Value;
use std::path::Path;

/// Chromium stores timestamps as microseconds since 1601-01-01 UTC.
const WEBKIT_TO_UNIX_EPOCH_SECS: i64 = 11_644_473_600;

pub fn read_chromium_bookmarks(
    path: &Path,
    source_browser: &str,
) -> Result<Vec<Bookmark>, crate::ImportError> {
    let raw = std::fs::read_to_string(path)?;
    parse_chromium_bookmarks_json(&raw, source_browser)
}

pub fn parse_chromium_bookmarks_json(
    raw: &str,
    source_browser: &str,
) -> Result<Vec<Bookmark>, crate::ImportError> {
    let json: Value = serde_json::from_str(raw)?;
    let mut out = Vec::new();
    if let Some(roots) = json.get("roots").and_then(Value::as_object) {
        for (root_key, node) in roots {
            let folder = match root_key.as_str() {
                "bookmark_bar" => "Bookmarks Bar",
                "other" => "Other Bookmarks",
                "synced" => "Mobile Bookmarks",
                _ => root_key.as_str(),
            };
            walk_chromium_node(node, folder, source_browser, &mut out);
        }
    }
    Ok(out)
}

fn walk_chromium_node(node: &Value, folder: &str, source_browser: &str, out: &mut Vec<Bookmark>) {
    let Some(obj) = node.as_object() else {
        return;
    };
    let node_type = obj.get("type").and_then(Value::as_str).unwrap_or("");
    if node_type == "url" {
        if let Some(url) = obj.get("url").and_then(Value::as_str) {
            let title = obj.get("name").and_then(Value::as_str).unwrap_or(url);
            out.push(Bookmark::new(
                title,
                url,
                folder,
                Some(source_browser.to_string()),
            ));
        }
        return;
    }

    let next_folder = if node_type == "folder" {
        let name = obj.get("name").and_then(Value::as_str).unwrap_or("");
        if name.is_empty() || folder == name {
            folder.to_string()
        } else {
            format!("{folder} / {name}")
        }
    } else {
        folder.to_string()
    };

    if let Some(children) = obj.get("children").and_then(Value::as_array) {
        for child in children {
            walk_chromium_node(child, &next_folder, source_browser, out);
        }
    }
}

pub fn read_chromium_history(
    history_db_path: &Path,
    source_browser: &str,
    limit: usize,
) -> Result<Vec<HistoryEntry>, crate::ImportError> {
    let temp = crate::copy_db_to_temp(history_db_path, "chromium_history")?;
    let conn = Connection::open(&temp)?;
    let mut stmt = conn.prepare(
        "SELECT title, url, visit_count, last_visit_time
         FROM urls
         WHERE url LIKE 'http%'
         ORDER BY last_visit_time DESC
         LIMIT ?1",
    )?;
    let rows = stmt.query_map([limit as i64], |r| {
        let title: String = r.get(0)?;
        let url: String = r.get(1)?;
        let visit_count: i64 = r.get(2)?;
        let last_visit_webkit_us: i64 = r.get(3)?;
        let unix_secs = (last_visit_webkit_us / 1_000_000) - WEBKIT_TO_UNIX_EPOCH_SECS;
        let display_title = if title.is_empty() { url.clone() } else { title };
        Ok(HistoryEntry::new(
            display_title,
            url,
            visit_count,
            unix_secs.max(0),
            Some(source_browser.to_string()),
        ))
    })?;
    let items = rows.collect::<Result<Vec<_>, _>>()?;
    let _ = std::fs::remove_file(temp);
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_chromium_bookmarks_recursively() {
        let sample = r#"{
          "roots": {
            "bookmark_bar": {
              "type": "folder",
              "name": "Bookmarks Bar",
              "children": [
                { "type": "url", "name": "Rust", "url": "https://www.rust-lang.org/" },
                {
                  "type": "folder",
                  "name": "Tools",
                  "children": [
                    { "type": "url", "name": "Crates", "url": "https://crates.io/" }
                  ]
                }
              ]
            }
          }
        }"#;
        let items = parse_chromium_bookmarks_json(sample, "Google Chrome").unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].title, "Rust");
        assert_eq!(items[1].folder, "Bookmarks Bar / Tools");
    }
}
