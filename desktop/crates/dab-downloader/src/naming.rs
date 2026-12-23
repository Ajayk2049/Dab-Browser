use std::path::Path;
use uuid::Uuid;

/// Splits `total_bytes` into inclusive `(start, end)` byte ranges.
pub fn split_ranges(total_bytes: u64, parts: usize) -> Vec<(u64, u64)> {
    let parts = parts.max(1).min(total_bytes.max(1) as usize);
    let chunk = total_bytes / parts as u64;
    let mut ranges = Vec::with_capacity(parts);
    let mut start = 0u64;
    for i in 0..parts {
        let end = if i + 1 == parts {
            total_bytes - 1
        } else {
            start + chunk - 1
        };
        ranges.push((start, end));
        start = end + 1;
    }
    ranges
}

pub fn infer_filename(url: &str, content_disposition: Option<&str>) -> String {
    if let Some(cd) = content_disposition {
        for part in cd.split(';') {
            let trimmed = part.trim();
            if let Some(val) = trimmed.strip_prefix("filename=") {
                let clean = val.trim_matches('"').trim_matches('\'').trim();
                if !clean.is_empty() {
                    return sanitize_filename(clean);
                }
            }
        }
    }
    let without_query = url.split(['?', '#']).next().unwrap_or(url);
    let candidate = without_query.rsplit('/').next().unwrap_or("download");
    if candidate.is_empty() {
        "download.bin".to_string()
    } else {
        sanitize_filename(candidate)
    }
}

pub(crate) fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            _ => c,
        })
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        "download.bin".to_string()
    } else {
        trimmed.to_string()
    }
}

pub(crate) fn unique_filename(dir: &Path, desired: &str) -> String {
    if !dir.join(desired).exists() {
        return desired.to_string();
    }
    let path = Path::new(desired);
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("download");
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .map(|e| format!(".{e}"))
        .unwrap_or_default();
    for i in 1..1000 {
        let candidate = format!("{stem} ({i}){ext}");
        if !dir.join(&candidate).exists() {
            return candidate;
        }
    }
    format!("{stem}_{}{ext}", Uuid::new_v4())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_ranges_cleanly_without_gaps() {
        let r = split_ranges(100, 3);
        assert_eq!(r, vec![(0, 32), (33, 65), (66, 99)]);
        let r2 = split_ranges(10, 16);
        assert_eq!(r2.len(), 10);
        assert_eq!(r2.last().copied(), Some((9, 9)));
    }

    #[test]
    fn infers_filename_from_cd_or_url() {
        assert_eq!(
            infer_filename("https://example.com/file.zip?token=1", None),
            "file.zip"
        );
        assert_eq!(
            infer_filename(
                "https://example.com/dl",
                Some("attachment; filename=\"installer.exe\"")
            ),
            "installer.exe"
        );
    }
}
