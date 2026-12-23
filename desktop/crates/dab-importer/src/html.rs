use dab_core::Bookmark;

/// Parses a standard Netscape Bookmark HTML file exported by any major browser.
pub fn parse_netscape_html(html: &str, source_label: &str) -> Vec<Bookmark> {
    let mut out = Vec::new();
    let lower = html.to_ascii_lowercase();
    let mut cursor = 0;

    while let Some(rel_start) = lower[cursor..].find("<a ") {
        let start = cursor + rel_start;
        let Some(rel_end) = lower[start..].find("</a>") else {
            break;
        };
        let end = start + rel_end;
        let fragment = &html[start..end];
        let frag_lower = &lower[start..end];

        if let Some(gt) = fragment.find('>') {
            let attrs = &fragment[..gt];
            let attrs_lower = &frag_lower[..gt];
            let title = fragment[gt + 1..].trim();
            if let Some(href) = extract_href(attrs, attrs_lower) {
                if href.starts_with("http://") || href.starts_with("https://") {
                    let clean_title = if title.is_empty() { href } else { title };
                    out.push(Bookmark::new(
                        clean_title,
                        href,
                        "Imported HTML",
                        Some(source_label.to_string()),
                    ));
                }
            }
        }
        cursor = end + 4;
    }

    out
}

fn extract_href<'a>(attrs: &'a str, attrs_lower: &str) -> Option<&'a str> {
    let pos = attrs_lower.find("href=")?;
    let rest = &attrs[pos + 5..];
    let mut chars = rest.chars();
    let quote = chars.next()?;
    if quote == '"' || quote == '\'' {
        let inner = &rest[1..];
        let end = inner.find(quote)?;
        Some(&inner[..end])
    } else {
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        Some(&rest[..end])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_netscape_bookmark_links() {
        let html = r#"<DL><p><DT><A HREF="https://example.com" ADD_DATE="1">Example</A></DL>"#;
        let items = parse_netscape_html(html, "HTML File");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].url, "https://example.com");
        assert_eq!(items[0].title, "Example");
    }
}
