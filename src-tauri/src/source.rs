use crate::search::types::MediaCategory;
use regex::Regex;
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    Magnet(MagnetInfo),
    Url(String),
    File(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MagnetInfo {
    pub info_hash: String,
    pub name: Option<String>,
    pub trackers: Vec<String>,
}

pub fn parse_source(raw: &str) -> Result<Source, String> {
    let s = raw.trim();
    if s.is_empty() {
        return Err("Paste a magnet link, info hash, or pick a .torrent file.".to_string());
    }
    let lower = s.to_ascii_lowercase();
    if lower.starts_with("magnet:") {
        return parse_magnet(s).map(Source::Magnet);
    }
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return Ok(Source::Url(s.to_string()));
    }
    if let Some(hex) = normalize_btih(s) {
        return Ok(Source::Magnet(MagnetInfo {
            info_hash: hex,
            name: None,
            trackers: Vec::new(),
        }));
    }
    if std::path::Path::new(s).exists() || s.to_ascii_lowercase().ends_with(".torrent") {
        return Ok(Source::File(s.to_string()));
    }
    Err("That doesn't look like a magnet link, info hash, or .torrent file.".to_string())
}

fn parse_magnet(s: &str) -> Result<MagnetInfo, String> {
    let query = s
        .split_once('?')
        .map(|(_, q)| q)
        .ok_or_else(|| "This magnet link has no info hash.".to_string())?;
    let mut info_hash: Option<String> = None;
    let mut name: Option<String> = None;
    let mut trackers: Vec<String> = Vec::new();
    for pair in query.split('&') {
        let Some((k, v)) = pair.split_once('=') else {
            continue;
        };
        let key = k.to_ascii_lowercase();
        if key == "xt" || key.starts_with("xt.") {
            let val = percent_decode(v);
            if let Some(h) = val.to_ascii_lowercase().strip_prefix("urn:btih:") {
                if info_hash.is_none() {
                    info_hash = normalize_btih(h);
                }
            }
        } else if key == "dn" && !v.is_empty() && name.is_none() {
            name = Some(percent_decode(v));
        } else if (key == "tr" || key.starts_with("tr.")) && !v.is_empty() {
            trackers.push(percent_decode(v));
        }
    }
    let info_hash = info_hash.ok_or_else(|| "This magnet link has no valid v1 info hash.".to_string())?;
    Ok(MagnetInfo {
        info_hash,
        name,
        trackers,
    })
}

pub fn normalize_btih(h: &str) -> Option<String> {
    let h = h.trim();
    if h.len() == 40 && h.bytes().all(|b| b.is_ascii_hexdigit()) {
        let low = h.to_ascii_lowercase();
        if low.bytes().all(|b| b == b'0') {
            return None;
        }
        return Some(low);
    }
    if h.len() == 32 {
        let bytes = base32_decode(h)?;
        if bytes.len() == 20 {
            let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
            return Some(hex);
        }
    }
    None
}

fn base32_decode(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(20);
    let mut buffer: u32 = 0;
    let mut bits: u32 = 0;
    for c in s.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a',
            b'2'..=b'7' => c - b'2' + 26,
            _ => return None,
        } as u32;
        buffer = (buffer << 5) | v;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push(((buffer >> bits) & 0xff) as u8);
            buffer &= (1 << bits) - 1;
        }
    }
    Some(out)
}

pub fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                if let Some(b) = std::str::from_utf8(&bytes[i + 1..i + 3])
                    .ok()
                    .and_then(|h| u8::from_str_radix(h, 16).ok())
                {
                    out.push(b);
                    i += 3;
                } else {
                    out.push(b'%');
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Heuristic to classify a torrent name into Anime, TV, or Movies when user picked Auto.
pub fn infer_media_category(name: &str) -> MediaCategory {
    static ANIME_RE: OnceLock<Regex> = OnceLock::new();
    static TV_RE: OnceLock<Regex> = OnceLock::new();
    static MOVIE_RE: OnceLock<Regex> = OnceLock::new();
    let anime_re = ANIME_RE.get_or_init(|| {
        Regex::new(r"(?i)^\[[^\]]{2,24}\]|\b(sub(s)?please|erai-raws|judas|ember|nyaa|dual[- ]audio|10-?bit|batch|ova|ona)\b").unwrap()
    });
    let tv_re = TV_RE.get_or_init(|| {
        Regex::new(r"(?i)\b(s\d{1,2}e\d{1,3}|s\d{1,2}\s*complete|season\s+\d+|\d{1,2}x\d{2}|complete\s+series|mini-?series)\b").unwrap()
    });
    let movie_re = MOVIE_RE.get_or_init(|| {
        Regex::new(r"(?i)\b(19\d{2}|20\d{2})\b.*\b(1080p|2160p|720p|bluray|web-?dl|webrip|remux)\b").unwrap()
    });
    if anime_re.is_match(name) {
        MediaCategory::Anime
    } else if tv_re.is_match(name) {
        MediaCategory::Tv
    } else if movie_re.is_match(name) {
        MediaCategory::Movies
    } else {
        MediaCategory::All
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_magnet_and_bare_hash() {
        let hex = "0123456789abcdef0123456789abcdef01234567";
        let mag = format!("magnet:?xt=urn:btih:{hex}&dn=Movie+2024");
        match parse_source(&mag).unwrap() {
            Source::Magnet(m) => {
                assert_eq!(m.info_hash, hex);
                assert_eq!(m.name.as_deref(), Some("Movie 2024"));
            }
            _ => panic!("expected magnet"),
        }
        match parse_source(&hex.to_ascii_uppercase()).unwrap() {
            Source::Magnet(m) => assert_eq!(m.info_hash, hex),
            _ => panic!("expected bare hash"),
        }
    }

    #[test]
    fn classifies_anime_tv_and_movies() {
        assert_eq!(
            infer_media_category("[SubsPlease] Frieren - 01 (1080p) [ABC123].mkv"),
            MediaCategory::Anime
        );
        assert_eq!(
            infer_media_category("Severance.S02E01.1080p.WEB-DL.DDP5.1.H264"),
            MediaCategory::Tv
        );
        assert_eq!(
            infer_media_category("Inception 2010 1080p BluRay x265"),
            MediaCategory::Movies
        );
    }
}

