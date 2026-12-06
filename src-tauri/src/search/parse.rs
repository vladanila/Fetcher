use crate::source::{normalize_btih, percent_decode};
use regex::Regex;
use std::sync::OnceLock;

pub const DEFAULT_TRACKERS: &[&str] = &[
    "udp://tracker.opentrackr.org:1337/announce",
    "udp://open.demonii.com:1337/announce",
    "udp://tracker.torrent.eu.org:451/announce",
    "udp://open.stealth.si:80/announce",
    "udp://exodus.desync.com:6969/announce",
    "udp://tracker.tiny-vps.com:6969/announce",
];

pub fn build_magnet(info_hash: &str, name: &str, extra_trackers: &[&str]) -> String {
    let mut out = format!(
        "magnet:?xt=urn:btih:{}&dn={}",
        info_hash.to_ascii_lowercase(),
        url_encode(name)
    );
    for t in extra_trackers.iter().chain(DEFAULT_TRACKERS.iter()) {
        out.push_str("&tr=");
        out.push_str(&url_encode(t));
    }
    out
}

pub fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char);
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn info_hash_from_magnet(magnet: &str) -> Option<String> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"(?i)[?&]xt=urn:btih:([0-9A-Za-z]+)").unwrap());
    re.captures(magnet)
        .and_then(|c| c.get(1))
        .and_then(|m| normalize_btih(m.as_str()))
}

pub fn magnet_param(magnet: &str, key: &str) -> Option<String> {
    let re = Regex::new(&format!(r"[?&]{}=([^&]+)", regex::escape(key))).ok()?;
    re.captures(magnet)
        .and_then(|c| c.get(1))
        .map(|m| percent_decode(m.as_str()))
}

pub fn decode_entities(s: &str) -> String {
    static ENT_RE: OnceLock<Regex> = OnceLock::new();
    let re = ENT_RE.get_or_init(|| Regex::new(r"&(#x[0-9a-fA-F]+|#\d+|[a-zA-Z]+);").unwrap());
    re.replace_all(s, |caps: &regex::Captures| {
        let body = &caps[1];
        if let Some(rest) = body.strip_prefix('#') {
            let code = if let Some(hex) = rest.strip_prefix('x').or_else(|| rest.strip_prefix('X')) {
                u32::from_str_radix(hex, 16).ok()
            } else {
                rest.parse::<u32>().ok()
            };
            if let Some(ch) = code.and_then(char::from_u32) {
                return ch.to_string();
            }
            return caps[0].to_string();
        }
        match body {
            "amp" => "&",
            "lt" => "<",
            "gt" => ">",
            "quot" => "\"",
            "apos" => "'",
            "nbsp" => "\u{00a0}",
            "ndash" => "\u{2013}",
            "mdash" => "\u{2014}",
            "rsquo" => "\u{2019}",
            "lsquo" => "\u{2018}",
            "rdquo" => "\u{201d}",
            "ldquo" => "\u{201c}",
            "hellip" => "\u{2026}",
            _ => return caps[0].to_string(),
        }
        .to_string()
    })
    .into_owned()
}

pub fn strip_tags(s: &str) -> String {
    static TAG_RE: OnceLock<Regex> = OnceLock::new();
    static WS_RE: OnceLock<Regex> = OnceLock::new();
    let tag_re = TAG_RE.get_or_init(|| Regex::new(r"<[^>]*>").unwrap());
    let ws_re = WS_RE.get_or_init(|| Regex::new(r"\s+").unwrap());
    let without = tag_re.replace_all(s, " ");
    let decoded = decode_entities(&without);
    ws_re.replace_all(decoded.trim(), " ").into_owned()
}

pub fn parse_size(s: &str) -> Option<u64> {
    static SIZE_RE: OnceLock<Regex> = OnceLock::new();
    let re = SIZE_RE.get_or_init(|| Regex::new(r"^\s*([\d.,]+)\s*([A-Za-z]*)\s*$").unwrap());
    let caps = re.captures(s)?;
    let num: f64 = caps[1].replace(',', "").parse().ok()?;
    if !num.is_finite() || num < 0.0 {
        return None;
    }
    let unit = caps[2].to_ascii_lowercase();
    let mult: f64 = match unit.as_str() {
        "" | "b" | "bytes" => 1.0,
        "kb" => 1e3,
        "mb" => 1e6,
        "gb" => 1e9,
        "tb" => 1e12,
        "kib" => 1024.0,
        "mib" => 1024.0 * 1024.0,
        "gib" => 1024.0 * 1024.0 * 1024.0,
        "tib" => 1024.0 * 1024.0 * 1024.0 * 1024.0,
        _ => return None,
    };
    Some((num * mult).round() as u64)
}

pub fn parse_rfc2822_or_iso(s: &str) -> Option<i64> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return None;
    }
    // Check basic ISO YYYY-MM-DD
    static ISO_RE: OnceLock<Regex> = OnceLock::new();
    let iso = ISO_RE.get_or_init(|| Regex::new(r"^(\d{4})-(\d{2})-(\d{2})").unwrap());
    if let Some(c) = iso.captures(trimmed) {
        let y: i64 = c[1].parse().ok()?;
        let m: i64 = c[2].parse().ok()?;
        let d: i64 = c[3].parse().ok()?;
        return Some(ymd_to_epoch_ms(y, m, d));
    }
    // Check RFC2822 "Mon, 05 May 2026 ..."
    static RFC_RE: OnceLock<Regex> = OnceLock::new();
    let rfc = RFC_RE.get_or_init(|| Regex::new(r"(\d{1,2})\s+([A-Za-z]{3})\s+(\d{4})").unwrap());
    if let Some(c) = rfc.captures(trimmed) {
        let d: i64 = c[1].parse().ok()?;
        let m = match c[2].to_ascii_lowercase().as_str() {
            "jan" => 1,
            "feb" => 2,
            "mar" => 3,
            "apr" => 4,
            "may" => 5,
            "jun" => 6,
            "jul" => 7,
            "aug" => 8,
            "sep" => 9,
            "oct" => 10,
            "nov" => 11,
            "dec" => 12,
            _ => return None,
        };
        let y: i64 = c[3].parse().ok()?;
        return Some(ymd_to_epoch_ms(y, m, d));
    }
    None
}

fn ymd_to_epoch_ms(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let m = month;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    days * 86_400_000
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sizes_and_entities() {
        assert_eq!(parse_size("1.5 GiB"), Some(1_610_612_736));
        assert_eq!(parse_size("624 MB"), Some(624_000_000));
        assert_eq!(decode_entities("A &amp; B &#39;C&#39;"), "A & B 'C'");
        assert_eq!(strip_tags("<span>Hello &amp; <b>World</b></span>"), "Hello & World");
    }

    #[test]
    fn extracts_info_hash_from_magnet() {
        let m = "magnet:?xt=urn:btih:ABCDEF0123456789ABCDEF0123456789ABCDEF01&dn=Test";
        assert_eq!(
            info_hash_from_magnet(m).as_deref(),
            Some("abcdef0123456789abcdef0123456789abcdef01")
        );
    }
}

