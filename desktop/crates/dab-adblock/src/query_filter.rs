//! Brave-style tracking query parameter stripper (pure std, zero extra deps).

const TRACKING_PARAMS: &[&str] = &[
    "fbclid",
    "gclid",
    "gclsrc",
    "dclid",
    "msclkid",
    "yclid",
    "twclid",
    "ttclid",
    "mc_eid",
    "mc_cid",
    "igsh",
    "igshid",
    "si",
    "spm",
    "ref_src",
    "ref_url",
    "oly_anon_id",
    "oly_enc_id",
    "vero_id",
    "vero_conv",
    "mkt_tok",
    "_hsenc",
    "_hsmi",
    "hsctatracking",
    "guccounter",
    "guce_referrer",
    "guce_referrer_sig",
];

fn is_tracking_param(key: &str) -> bool {
    let lower = key.to_ascii_lowercase();
    lower.starts_with("utm_") || TRACKING_PARAMS.contains(&lower.as_str())
}

/// Strips known tracking query parameters from an `http://` or `https://` URL.
/// Returns the original URL unchanged if nothing is stripped or if it is not HTTP(S).
pub fn strip_tracking_params(raw_url: &str) -> String {
    if !(raw_url.starts_with("https://") || raw_url.starts_with("http://")) {
        return raw_url.to_string();
    }
    let (without_hash, hash) = match raw_url.split_once('#') {
        Some((before, h)) => (before, Some(h)),
        None => (raw_url, None),
    };
    let Some((base, query)) = without_hash.split_once('?') else {
        return raw_url.to_string();
    };
    let mut kept: Vec<&str> = Vec::new();
    let mut removed = false;
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let key = pair.split_once('=').map(|(k, _)| k).unwrap_or(pair);
        if is_tracking_param(key) {
            removed = true;
        } else {
            kept.push(pair);
        }
    }
    if !removed {
        return raw_url.to_string();
    }
    let mut out = String::with_capacity(raw_url.len());
    out.push_str(base);
    if !kept.is_empty() {
        out.push('?');
        out.push_str(&kept.join("&"));
    }
    if let Some(h) = hash {
        out.push('#');
        out.push_str(h);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::strip_tracking_params;

    #[test]
    fn strips_utm_and_click_ids_keeping_real_params_and_hash() {
        assert_eq!(
            strip_tracking_params("https://example.com/post?id=42&utm_source=x&fbclid=abc#top"),
            "https://example.com/post?id=42#top"
        );
        assert_eq!(
            strip_tracking_params("https://example.com/?gclid=123&utm_campaign=test"),
            "https://example.com/"
        );
        assert_eq!(
            strip_tracking_params("https://example.com/watch?v=dQw4w9WgXcQ"),
            "https://example.com/watch?v=dQw4w9WgXcQ"
        );
        assert_eq!(
            strip_tracking_params("dab://settings?utm_source=ignore"),
            "dab://settings?utm_source=ignore"
        );
    }
}
