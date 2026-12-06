use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use regex::Regex;
use reqwest::Client;
use serde_json::Value;

use super::parse::{
    build_magnet, decode_entities, info_hash_from_magnet, magnet_param, parse_rfc2822_or_iso,
    parse_size, strip_tags, url_encode,
};
use super::types::{MediaCategory, ProviderMeta, ProviderMethod, SearchResult};
use crate::source::{infer_media_category, normalize_btih};

pub struct ProviderDef {
    pub meta: ProviderMeta,
    pub mirrors: &'static [&'static str],
}

pub fn all_providers() -> Vec<ProviderDef> {
    vec![
        ProviderDef {
            meta: ProviderMeta {
                id: "yts".into(),
                name: "YTS".into(),
                abbr: "YT".into(),
                homepage: "https://yts.bz".into(),
                categories: vec![MediaCategory::Movies],
                method: ProviderMethod::Json,
                enabled_by_default: true,
                unsafe_reason: None,
            },
            mirrors: &["https://yts.bz", "https://movies-api.accel.li"],
        },
        ProviderDef {
            meta: ProviderMeta {
                id: "eztv".into(),
                name: "EZTV".into(),
                abbr: "EZ".into(),
                homepage: "https://eztvx.to".into(),
                categories: vec![MediaCategory::Tv],
                method: ProviderMethod::Json,
                enabled_by_default: true,
                unsafe_reason: None,
            },
            mirrors: &["https://eztvx.to", "https://eztv.wf", "https://eztv.tf"],
        },
        ProviderDef {
            meta: ProviderMeta {
                id: "showrss".into(),
                name: "ShowRSS".into(),
                abbr: "SR".into(),
                homepage: "https://showrss.info".into(),
                categories: vec![MediaCategory::Tv],
                method: ProviderMethod::Rss,
                enabled_by_default: true,
                unsafe_reason: None,
            },
            mirrors: &["https://showrss.info"],
        },
        ProviderDef {
            meta: ProviderMeta {
                id: "nyaa".into(),
                name: "Nyaa".into(),
                abbr: "NY".into(),
                homepage: "https://nyaa.si".into(),
                categories: vec![MediaCategory::Anime],
                method: ProviderMethod::Rss,
                enabled_by_default: true,
                unsafe_reason: None,
            },
            mirrors: &["https://nyaa.si", "https://nyaa.iss.ink"],
        },
        ProviderDef {
            meta: ProviderMeta {
                id: "knaben".into(),
                name: "Knaben".into(),
                abbr: "KN".into(),
                homepage: "https://knaben.org".into(),
                categories: vec![MediaCategory::Movies, MediaCategory::Tv, MediaCategory::Anime],
                method: ProviderMethod::Json,
                enabled_by_default: true,
                unsafe_reason: None,
            },
            mirrors: &["https://api.knaben.org"],
        },
        ProviderDef {
            meta: ProviderMeta {
                id: "subsplease".into(),
                name: "SubsPlease".into(),
                abbr: "SP".into(),
                homepage: "https://subsplease.org".into(),
                categories: vec![MediaCategory::Anime],
                method: ProviderMethod::Json,
                enabled_by_default: true,
                unsafe_reason: None,
            },
            mirrors: &["https://subsplease.org"],
        },
        ProviderDef {
            meta: ProviderMeta {
                id: "animetosho".into(),
                name: "AnimeTosho".into(),
                abbr: "AT".into(),
                homepage: "https://animetosho.org".into(),
                categories: vec![MediaCategory::Anime],
                method: ProviderMethod::Html,
                enabled_by_default: true,
                unsafe_reason: None,
            },
            mirrors: &["https://animetosho.org"],
        },
        ProviderDef {
            meta: ProviderMeta {
                id: "nekobt".into(),
                name: "NekoBT".into(),
                abbr: "NK".into(),
                homepage: "https://nekobt.to".into(),
                categories: vec![MediaCategory::Anime],
                method: ProviderMethod::Json,
                enabled_by_default: true,
                unsafe_reason: None,
            },
            mirrors: &["https://nekobt.to"],
        },
        ProviderDef {
            meta: ProviderMeta {
                id: "tokyotoshokan".into(),
                name: "Tokyo Toshokan".into(),
                abbr: "TT".into(),
                homepage: "https://www.tokyotosho.info".into(),
                categories: vec![MediaCategory::Anime, MediaCategory::Tv],
                method: ProviderMethod::Html,
                enabled_by_default: false,
                unsafe_reason: None,
            },
            mirrors: &["https://www.tokyotosho.info"],
        },
        ProviderDef {
            meta: ProviderMeta {
                id: "bangumimoe".into(),
                name: "Bangumi Moe".into(),
                abbr: "BM".into(),
                homepage: "https://bangumi.moe".into(),
                categories: vec![MediaCategory::Anime],
                method: ProviderMethod::Json,
                enabled_by_default: false,
                unsafe_reason: None,
            },
            mirrors: &["https://bangumi.moe"],
        },
        ProviderDef {
            meta: ProviderMeta {
                id: "anilibria".into(),
                name: "AniLibria".into(),
                abbr: "AL".into(),
                homepage: "https://anilibria.top".into(),
                categories: vec![MediaCategory::Anime],
                method: ProviderMethod::Json,
                enabled_by_default: false,
                unsafe_reason: None,
            },
            mirrors: &["https://anilibria.top"],
        },
        ProviderDef {
            meta: ProviderMeta {
                id: "anirena".into(),
                name: "AniRena".into(),
                abbr: "AR".into(),
                homepage: "https://www.anirena.com".into(),
                categories: vec![MediaCategory::Anime, MediaCategory::Tv],
                method: ProviderMethod::Rss,
                enabled_by_default: false,
                unsafe_reason: None,
            },
            mirrors: &["https://www.anirena.com"],
        },
        ProviderDef {
            meta: ProviderMeta {
                id: "mikan".into(),
                name: "Mikan".into(),
                abbr: "MK".into(),
                homepage: "https://mikanani.me".into(),
                categories: vec![MediaCategory::Anime],
                method: ProviderMethod::Html,
                enabled_by_default: false,
                unsafe_reason: None,
            },
            mirrors: &["https://mikanani.me"],
        },
        ProviderDef {
            meta: ProviderMeta {
                id: "bitsearch".into(),
                name: "BitSearch".into(),
                abbr: "BS".into(),
                homepage: "https://bitsearch.eu".into(),
                categories: vec![MediaCategory::Movies, MediaCategory::Tv, MediaCategory::Anime],
                method: ProviderMethod::Html,
                enabled_by_default: false,
                unsafe_reason: Some("Verify files before opening.".into()),
            },
            mirrors: &["https://bitsearch.eu"],
        },
        ProviderDef {
            meta: ProviderMeta {
                id: "tpb".into(),
                name: "The Pirate Bay".into(),
                abbr: "PB".into(),
                homepage: "https://thepiratebay.org".into(),
                categories: vec![MediaCategory::Movies, MediaCategory::Tv],
                method: ProviderMethod::Json,
                enabled_by_default: false,
                unsafe_reason: Some("Public index with unverified uploaders. Inspect files before opening.".into()),
            },
            mirrors: &["https://apibay.org"],
        },
        ProviderDef {
            meta: ProviderMeta {
                id: "x1337".into(),
                name: "1337x".into(),
                abbr: "13".into(),
                homepage: "https://1337x.to".into(),
                categories: vec![MediaCategory::Movies, MediaCategory::Tv, MediaCategory::Anime],
                method: ProviderMethod::Html,
                enabled_by_default: false,
                unsafe_reason: Some("Inspect files before opening.".into()),
            },
            mirrors: &["https://1337x.to", "https://1337x.st", "https://x1337x.ws"],
        },
        ProviderDef {
            meta: ProviderMeta {
                id: "therarbg".into(),
                name: "TheRarBg".into(),
                abbr: "RB".into(),
                homepage: "https://therarbg.com".into(),
                categories: vec![MediaCategory::Movies, MediaCategory::Tv, MediaCategory::Anime],
                method: ProviderMethod::Html,
                enabled_by_default: false,
                unsafe_reason: Some("Inspect files before opening.".into()),
            },
            mirrors: &["https://therarbg.com", "https://therarbg.to"],
        },
        ProviderDef {
            meta: ProviderMeta {
                id: "limetorrents".into(),
                name: "LimeTorrents".into(),
                abbr: "LT".into(),
                homepage: "https://limetorrents.fun".into(),
                categories: vec![MediaCategory::Movies, MediaCategory::Tv, MediaCategory::Anime],
                method: ProviderMethod::Html,
                enabled_by_default: false,
                unsafe_reason: Some("Inspect files before opening.".into()),
            },
            mirrors: &["https://limetorrents.fun", "https://www.limetorrents.lol"],
        },
        ProviderDef {
            meta: ProviderMeta {
                id: "torrentdownload".into(),
                name: "TorrentDownload".into(),
                abbr: "TD".into(),
                homepage: "https://torrentdownload.info".into(),
                categories: vec![MediaCategory::Movies, MediaCategory::Tv, MediaCategory::Anime],
                method: ProviderMethod::Html,
                enabled_by_default: false,
                unsafe_reason: Some("Inspect files before opening.".into()),
            },
            mirrors: &["https://www.torrentdownload.info", "https://torrentdownload.info"],
        },
        ProviderDef {
            meta: ProviderMeta {
                id: "torrentdownloads".into(),
                name: "TorrentDownloads".into(),
                abbr: "TL".into(),
                homepage: "https://torrentdownloads.pro".into(),
                categories: vec![MediaCategory::Movies, MediaCategory::Tv, MediaCategory::Anime],
                method: ProviderMethod::Html,
                enabled_by_default: false,
                unsafe_reason: Some("Inspect files before opening.".into()),
            },
            mirrors: &["https://torrentdownloads.pro", "https://www.torrentdownloads.pro"],
        },
    ]
}

#[derive(Debug)]
pub enum FetchErr {
    Blocked(String),
    Other(String),
}

async fn http_get(client: &Client, url: &str, accept: &str) -> Result<String, FetchErr> {
    let resp = client
        .get(url)
        .header("Accept", accept)
        .header("User-Agent", "Fetcher/0.1.0 (Desktop)")
        .send()
        .await
        .map_err(|e| FetchErr::Other(e.to_string()))?;
    let status = resp.status();
    let text = resp
        .text()
        .await
        .map_err(|e| FetchErr::Other(e.to_string()))?;
    if status.as_u16() == 403 || status.as_u16() == 503 {
        let low = text.to_ascii_lowercase();
        if low.contains("cloudflare") || low.contains("just a moment") || low.contains("cf-chl") {
            return Err(FetchErr::Blocked("Blocked by bot check".into()));
        }
    }
    if !status.is_success() {
        return Err(FetchErr::Other(format!("HTTP {}", status.as_u16())));
    }
    Ok(text)
}

pub async fn run_provider_search(
    client: &Client,
    id: &str,
    mirrors: &[&str],
    q: &str,
    cat: MediaCategory,
    limit: usize,
) -> Result<Vec<SearchResult>, FetchErr> {
    let mut last_err = FetchErr::Other("No mirrors configured".into());
    for base in mirrors.iter().take(2) {
        let base = base.trim_end_matches('/');
        let res = match id {
            "yts" => search_yts(client, base, q, limit).await,
            "eztv" => search_eztv(client, base, q, limit).await,
            "showrss" => search_showrss(client, base, q, cat, limit).await,
            "nyaa" => search_nyaa(client, base, q, limit).await,
            "knaben" => search_knaben(client, base, q, cat, limit).await,
            "subsplease" => search_subsplease(client, base, q, limit).await,
            "animetosho" => search_animetosho(client, base, q, limit).await,
            "nekobt" => search_nekobt(client, base, q, limit).await,
            "tokyotoshokan" => search_tokyotosho(client, base, q, cat, limit).await,
            "bangumimoe" => search_bangumimoe(client, base, q, limit).await,
            "anilibria" => search_anilibria(client, base, q, limit).await,
            "anirena" => search_anirena(client, base, q, cat, limit).await,
            "mikan" => search_mikan(client, base, q, limit).await,
            "bitsearch" => search_bitsearch(client, base, q, cat, limit).await,
            "tpb" => search_tpb(client, base, q, cat, limit).await,
            "x1337" => search_1337x(client, base, q, cat, limit).await,
            "therarbg" => search_therarbg(client, base, q, cat, limit).await,
            "limetorrents" => search_limetorrents(client, base, q, cat, limit).await,
            "torrentdownload" => search_torrentdownload(client, base, q, cat, limit).await,
            "torrentdownloads" => search_torrentdownloads(client, base, q, cat, limit).await,
            _ => return Ok(vec![]),
        };
        match res {
            Ok(v) => return Ok(v),
            Err(FetchErr::Blocked(m)) => return Err(FetchErr::Blocked(m)),
            Err(e) => last_err = e,
        }
    }
    Err(last_err)
}

pub async fn resolve_magnet_detail(
    client: &Client,
    item: &SearchResult,
) -> Result<(String, String), String> {
    let Some(detail_url) = item.detail_url.as_deref() else {
        return Err("No detail URL for this result".into());
    };
    let body = http_get(client, detail_url, "text/html,application/xhtml+xml")
        .await
        .map_err(|e| match e {
            FetchErr::Blocked(m) | FetchErr::Other(m) => m,
        })?;
    if item.provider_id == "anirena" {
        let re = Regex::new(r#"data-label="Info Hash[^"]*"[^>]*>\s*([0-9a-fA-F]{40})\s*<"#).unwrap();
        let hash = re
            .captures(&body)
            .and_then(|c| normalize_btih(&c[1]))
            .ok_or_else(|| "Info hash not found on page".to_string())?;
        return Ok((build_magnet(&hash, &item.name, &[]), hash));
    }
    let mag_re = Regex::new(r#"(?i)href="(magnet:\?[^"]+)""#).unwrap();
    let magnet = mag_re
        .captures(&body)
        .map(|c| decode_entities(&c[1]))
        .ok_or_else(|| "No magnet link found on page".to_string())?;
    let hash = info_hash_from_magnet(&magnet)
        .ok_or_else(|| "Magnet had invalid info hash".to_string())?;
    Ok((magnet, hash))
}

async fn search_yts(
    client: &Client,
    base: &str,
    q: &str,
    limit: usize,
) -> Result<Vec<SearchResult>, FetchErr> {
    let url = format!(
        "{base}/api/v2/list_movies.json?query_term={}&limit={}",
        url_encode(q),
        limit.min(50)
    );
    let body = http_get(client, &url, "application/json").await?;
    let json: Value = serde_json::from_str(&body).map_err(|e| FetchErr::Other(e.to_string()))?;
    let Some(movies) = json.pointer("/data/movies").and_then(|v| v.as_array()) else {
        return Ok(vec![]);
    };
    let mut out = Vec::new();
    for m in movies {
        let title = m
            .get("title_long")
            .or_else(|| m.get("title"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let Some(torrents) = m.get("torrents").and_then(|v| v.as_array()) else {
            continue;
        };
        for t in torrents {
            let Some(hash) = t.get("hash").and_then(|v| v.as_str()).and_then(normalize_btih) else {
                continue;
            };
            let quality = t.get("quality").and_then(|v| v.as_str()).unwrap_or("");
            let rtype = t.get("type").and_then(|v| v.as_str()).unwrap_or("");
            let name = format!("{title} {quality} {rtype}").trim().to_string();
            let uploaded = t.get("date_uploaded_unix").and_then(|v| v.as_i64());
            out.push(SearchResult {
                provider_id: "yts".into(),
                name: name.clone(),
                info_hash: hash.clone(),
                magnet: build_magnet(&hash, &name, &["udp://glotorrents.pw:6969/announce"]),
                size_bytes: t.get("size_bytes").and_then(|v| v.as_u64()),
                seeders: t.get("seeds").and_then(|v| v.as_u64()).map(|n| n as u32),
                leechers: t.get("peers").and_then(|v| v.as_u64()).map(|n| n as u32),
                published_at: uploaded.map(|s| s * 1000),
                category: MediaCategory::Movies,
                detail_url: m.get("url").and_then(|v| v.as_str()).map(String::from),
                sources: vec!["yts".into()],
            });
            if out.len() >= limit {
                return Ok(out);
            }
        }
    }
    Ok(out)
}

async fn search_nyaa(
    client: &Client,
    base: &str,
    q: &str,
    limit: usize,
) -> Result<Vec<SearchResult>, FetchErr> {
    let url = format!("{base}/?page=rss&f=0&c=1_0&q={}", url_encode(q));
    let body = http_get(client, &url, "application/rss+xml, application/xml, text/xml").await?;
    let doc = roxmltree::Document::parse(&body).map_err(|e| FetchErr::Other(e.to_string()))?;
    let mut out = Vec::new();
    for item in doc.descendants().filter(|n| n.has_tag_name("item")) {
        let child_text = |name: &str| -> Option<String> {
            item.children()
                .find(|c| c.tag_name().name() == name)
                .and_then(|c| c.text())
                .map(|s| decode_entities(s.trim()))
        };
        let Some(title) = child_text("title") else {
            continue;
        };
        let Some(hash) = child_text("infoHash").as_deref().and_then(normalize_btih) else {
            continue;
        };
        out.push(SearchResult {
            provider_id: "nyaa".into(),
            name: title.clone(),
            info_hash: hash.clone(),
            magnet: build_magnet(&hash, &title, &["http://nyaa.tracker.wf:7777/announce"]),
            size_bytes: child_text("size").as_deref().and_then(parse_size),
            seeders: child_text("seeders").and_then(|s| s.parse().ok()),
            leechers: child_text("leechers").and_then(|s| s.parse().ok()),
            published_at: child_text("pubDate").as_deref().and_then(parse_rfc2822_or_iso),
            category: MediaCategory::Anime,
            detail_url: child_text("guid"),
            sources: vec!["nyaa".into()],
        });
        if out.len() >= limit {
            break;
        }
    }
    Ok(out)
}

async fn search_knaben(
    client: &Client,
    base: &str,
    q: &str,
    cat: MediaCategory,
    limit: usize,
) -> Result<Vec<SearchResult>, FetchErr> {
    let cats: Vec<u64> = match cat {
        MediaCategory::Movies => vec![3000000],
        MediaCategory::Tv => vec![2000000],
        MediaCategory::Anime => vec![6000000],
        MediaCategory::All => vec![2000000, 3000000, 6000000],
    };
    let payload = serde_json::json!({
        "query": q,
        "search_field": "title",
        "order_by": "seeders",
        "order_direction": "desc",
        "size": limit.min(300),
        "from": 0,
        "hide_unsafe": true,
        "hide_xxx": true,
        "categories": cats,
    });
    let resp = client
        .post(format!("{base}/v1"))
        .header("Accept", "application/json")
        .header("User-Agent", "Fetcher/0.1.0 (Desktop)")
        .json(&payload)
        .send()
        .await
        .map_err(|e| FetchErr::Other(e.to_string()))?;
    if !resp.status().is_success() {
        return Err(FetchErr::Other(format!("HTTP {}", resp.status().as_u16())));
    }
    let json: Value = resp
        .json()
        .await
        .map_err(|e| FetchErr::Other(e.to_string()))?;
    parse_knaben_json(&json, limit)
}

fn parse_knaben_json(json: &Value, limit: usize) -> Result<Vec<SearchResult>, FetchErr> {
    let Some(hits) = json.get("hits").and_then(|v| v.as_array()) else {
        return Ok(vec![]);
    };
    let mut out = Vec::new();
    for h in hits {
        let Some(name) = h.get("title").and_then(|v| v.as_str()) else {
            continue;
        };
        let mag_raw = h.get("magnetUrl").and_then(|v| v.as_str()).unwrap_or("");
        let hash = h
            .get("hash")
            .and_then(|v| v.as_str())
            .and_then(normalize_btih)
            .or_else(|| info_hash_from_magnet(mag_raw));
        let Some(hash) = hash else {
            continue;
        };
        let cat_id = h
            .get("categoryId")
            .and_then(|v| v.as_array())
            .and_then(|a| a.first())
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let category = if (6000000..7000000).contains(&cat_id) {
            MediaCategory::Anime
        } else if (2000000..3000000).contains(&cat_id) {
            MediaCategory::Tv
        } else if (3000000..4000000).contains(&cat_id) {
            MediaCategory::Movies
        } else {
            continue;
        };
        let magnet = if mag_raw.starts_with("magnet:") {
            mag_raw.to_string()
        } else {
            build_magnet(&hash, name, &[])
        };
        out.push(SearchResult {
            provider_id: "knaben".into(),
            name: decode_entities(name),
            info_hash: hash,
            magnet,
            size_bytes: h.get("bytes").and_then(|v| v.as_u64()),
            seeders: h.get("seeders").and_then(|v| v.as_u64()).map(|n| n as u32),
            leechers: h.get("peers").and_then(|v| v.as_u64()).map(|n| n as u32),
            published_at: h.get("date").and_then(|v| v.as_str()).and_then(parse_rfc2822_or_iso),
            category,
            detail_url: h.get("details").and_then(|v| v.as_str()).map(String::from),
            sources: vec!["knaben".into()],
        });
        if out.len() >= limit {
            break;
        }
    }
    Ok(out)
}

async fn search_subsplease(
    client: &Client,
    base: &str,
    q: &str,
    limit: usize,
) -> Result<Vec<SearchResult>, FetchErr> {
    let url = format!("{base}/api/?f=search&tz=UTC&s={}", url_encode(q));
    let body = http_get(client, &url, "application/json").await?;
    let json: Value = serde_json::from_str(&body).map_err(|e| FetchErr::Other(e.to_string()))?;
    let Some(obj) = json.as_object() else {
        return Ok(vec![]);
    };
    let mut out = Vec::new();
    for entry in obj.values() {
        let Some(downloads) = entry.get("downloads").and_then(|v| v.as_array()) else {
            continue;
        };
        let published = entry
            .get("release_date")
            .and_then(|v| v.as_str())
            .and_then(parse_rfc2822_or_iso);
        let show = entry.get("show").and_then(|v| v.as_str()).unwrap_or("");
        let ep = entry.get("episode").and_then(|v| v.as_str()).unwrap_or("");
        for d in downloads {
            let mag = d.get("magnet").and_then(|v| v.as_str()).unwrap_or("");
            let Some(hash) = info_hash_from_magnet(mag) else {
                continue;
            };
            let res = d.get("res").and_then(|v| v.as_str()).unwrap_or("");
            let name = magnet_param(mag, "dn")
                .unwrap_or_else(|| format!("[SubsPlease] {show} - {ep} ({res}p)"));
            out.push(SearchResult {
                provider_id: "subsplease".into(),
                name: name.clone(),
                info_hash: hash.clone(),
                magnet: build_magnet(&hash, &name, &["http://nyaa.tracker.wf:7777/announce"]),
                size_bytes: magnet_param(mag, "xl").and_then(|s| s.parse().ok()),
                seeders: None,
                leechers: None,
                published_at: published,
                category: MediaCategory::Anime,
                detail_url: Some("https://subsplease.org/shows/".into()),
                sources: vec!["subsplease".into()],
            });
            if out.len() >= limit {
                return Ok(out);
            }
        }
    }
    Ok(out)
}

async fn search_animetosho(
    client: &Client,
    base: &str,
    q: &str,
    limit: usize,
) -> Result<Vec<SearchResult>, FetchErr> {
    let url = format!("{base}/search?q={}", url_encode(q));
    let body = http_get(client, &url, "text/html").await?;
    let title_re = Regex::new(r#"(?s)<div class="link"><a href="([^"]*)"[^>]*>(.*?)</a>"#).unwrap();
    let mag_re = Regex::new(r#"href="(magnet:[^"]+)""#).unwrap();
    let size_re = Regex::new(r"Total file size: ([\d,]+) bytes").unwrap();
    let seeds_re = Regex::new(r"Seeders: (\d+) / Leechers: (\d+)").unwrap();

    let mut out = Vec::new();
    for entry in body.split("<div class=\"home_list_entry").skip(1) {
        let Some(tcap) = title_re.captures(entry) else {
            continue;
        };
        let Some(mcap) = mag_re.captures(entry) else {
            continue;
        };
        let magnet = decode_entities(&mcap[1]);
        let Some(hash) = info_hash_from_magnet(&magnet) else {
            continue;
        };
        let name = strip_tags(&tcap[2]);
        if name.is_empty() {
            continue;
        }
        let size = size_re
            .captures(entry)
            .and_then(|c| c[1].replace(',', "").parse::<u64>().ok());
        let sc = seeds_re.captures(entry);
        out.push(SearchResult {
            provider_id: "animetosho".into(),
            name: name.clone(),
            info_hash: hash.clone(),
            magnet: build_magnet(&hash, &name, &["http://nyaa.tracker.wf:7777/announce"]),
            size_bytes: size,
            seeders: sc.as_ref().and_then(|c| c[1].parse().ok()),
            leechers: sc.as_ref().and_then(|c| c[2].parse().ok()),
            published_at: None,
            category: MediaCategory::Anime,
            detail_url: tcap[1].starts_with("http").then(|| tcap[1].to_string()),
            sources: vec!["animetosho".into()],
        });
        if out.len() >= limit {
            break;
        }
    }
    Ok(out)
}

async fn search_nekobt(
    client: &Client,
    base: &str,
    q: &str,
    limit: usize,
) -> Result<Vec<SearchResult>, FetchErr> {
    let url = format!(
        "{base}/api/v1/torrents/search?query={}&limit={}",
        url_encode(q),
        limit.min(50)
    );
    let body = http_get(client, &url, "application/json").await?;
    let json: Value = serde_json::from_str(&body).map_err(|e| FetchErr::Other(e.to_string()))?;
    let Some(results) = json.pointer("/data/results").and_then(|v| v.as_array()) else {
        return Ok(vec![]);
    };
    let mut out = Vec::new();
    for r in results {
        if r.get("deleted").and_then(|v| v.as_bool()) == Some(true)
            || r.get("hidden").and_then(|v| v.as_bool()) == Some(true)
        {
            continue;
        }
        let Some(hash) = r.get("infohash").and_then(|v| v.as_str()).and_then(normalize_btih) else {
            continue;
        };
        let Some(name) = r.get("title").and_then(|v| v.as_str()) else {
            continue;
        };
        let num_field = |k: &str| -> Option<u64> {
            r.get(k).and_then(|v| {
                v.as_u64()
                    .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
            })
        };
        out.push(SearchResult {
            provider_id: "nekobt".into(),
            name: name.to_string(),
            info_hash: hash.clone(),
            magnet: build_magnet(
                &hash,
                name,
                &[
                    "https://tracker.nekobt.to/api/tracker/public/announce",
                    "http://nyaa.tracker.wf:7777/announce",
                ],
            ),
            size_bytes: num_field("filesize"),
            seeders: num_field("seeders").map(|n| n as u32),
            leechers: num_field("leechers").map(|n| n as u32),
            published_at: r.get("uploaded_at").and_then(|v| v.as_i64()),
            category: MediaCategory::Anime,
            detail_url: r
                .get("id")
                .and_then(|v| v.as_str().or_else(|| v.as_u64().map(|_| "")))
                .and_then(|_| r.get("id").map(|id| format!("{base}/torrents/{id}"))),
            sources: vec!["nekobt".into()],
        });
        if out.len() >= limit {
            break;
        }
    }
    Ok(out)
}

async fn search_tokyotosho(
    client: &Client,
    base: &str,
    q: &str,
    cat: MediaCategory,
    limit: usize,
) -> Result<Vec<SearchResult>, FetchErr> {
    let type_code = match cat {
        MediaCategory::Anime => "1",
        MediaCategory::Tv => "7",
        MediaCategory::All => "0",
        MediaCategory::Movies => return Ok(vec![]),
    };
    let url = format!("{base}/search.php?terms={}&type={type_code}", url_encode(q));
    let body = http_get(client, &url, "text/html").await?;
    let mag_re = Regex::new(r#"(?i)href="(magnet:[^"]+)""#).unwrap();
    let name_re = Regex::new(r#"(?is)<a [^>]*href="(?:[^"]*)"[^>]*>(.*?)</a>"#).unwrap();
    let sprite_re = Regex::new(r"sprite_cat-([a-z]+)").unwrap();
    let size_re = Regex::new(r"Size: ([\d.,]+\s*[A-Za-z]+)").unwrap();
    let stats_re = Regex::new(r"S: <span[^>]*>(\d+)</span> L: <span[^>]*>(\d+)</span>").unwrap();

    let rows: Vec<&str> = body.split("<tr class=\"category_").skip(1).collect();
    let mut out = Vec::new();
    for i in 0..rows.len() {
        let top = rows[i];
        let Some(pos) = top.find("class=\"desc-top\"") else {
            continue;
        };
        let row_cat = match sprite_re.captures(top).map(|c| c[1].to_ascii_lowercase()) {
            Some(ref s) if matches!(s.as_str(), "anime" | "batch" | "noneng" | "raw") => {
                MediaCategory::Anime
            }
            Some(ref s) if s == "drama" => MediaCategory::Tv,
            Some(_) => continue,
            None => {
                if cat == MediaCategory::Tv {
                    MediaCategory::Tv
                } else {
                    MediaCategory::Anime
                }
            }
        };
        if cat != MediaCategory::All && row_cat != cat {
            continue;
        }
        let bot = rows.get(i + 1).copied().unwrap_or("");
        let Some(mcap) = mag_re.captures(top) else {
            continue;
        };
        let magnet = decode_entities(&mcap[1]);
        let Some(hash) = info_hash_from_magnet(&magnet) else {
            continue;
        };
        let name = name_re
            .captures_iter(&top[pos..])
            .find(|c| !c[0].contains("magnet:"))
            .map(|c| strip_tags(&c[1]))
            .unwrap_or_default();
        if name.is_empty() {
            continue;
        }
        let sc = stats_re.captures(bot);
        out.push(SearchResult {
            provider_id: "tokyotoshokan".into(),
            name: name.clone(),
            info_hash: hash.clone(),
            magnet: build_magnet(&hash, &name, &["http://nyaa.tracker.wf:7777/announce"]),
            size_bytes: size_re.captures(bot).and_then(|c| parse_size(&c[1])),
            seeders: sc.as_ref().and_then(|c| c[1].parse().ok()),
            leechers: sc.as_ref().and_then(|c| c[2].parse().ok()),
            published_at: None,
            category: row_cat,
            detail_url: None,
            sources: vec!["tokyotoshokan".into()],
        });
        if out.len() >= limit {
            break;
        }
    }
    Ok(out)
}

async fn search_bangumimoe(
    client: &Client,
    base: &str,
    q: &str,
    limit: usize,
) -> Result<Vec<SearchResult>, FetchErr> {
    let resp = client
        .post(format!("{base}/api/v2/torrent/search"))
        .header("Accept", "application/json")
        .header("User-Agent", "Fetcher/0.1.0 (Desktop)")
        .json(&serde_json::json!({ "query": q }))
        .send()
        .await
        .map_err(|e| FetchErr::Other(e.to_string()))?;
    if !resp.status().is_success() {
        return Err(FetchErr::Other(format!("HTTP {}", resp.status().as_u16())));
    }
    let json: Value = resp
        .json()
        .await
        .map_err(|e| FetchErr::Other(e.to_string()))?;
    let Some(torrents) = json.get("torrents").and_then(|v| v.as_array()) else {
        return Ok(vec![]);
    };
    let mut out = Vec::new();
    for t in torrents {
        let hash = t
            .get("infoHash")
            .and_then(|v| v.as_str())
            .and_then(normalize_btih)
            .or_else(|| {
                t.get("magnet")
                    .and_then(|v| v.as_str())
                    .and_then(info_hash_from_magnet)
            });
        let Some(hash) = hash else {
            continue;
        };
        let Some(name) = t.get("title").and_then(|v| v.as_str()) else {
            continue;
        };
        out.push(SearchResult {
            provider_id: "bangumimoe".into(),
            name: name.to_string(),
            info_hash: hash.clone(),
            magnet: build_magnet(
                &hash,
                name,
                &[
                    "https://tr.bangumi.moe:9696/announce",
                    "http://nyaa.tracker.wf:7777/announce",
                ],
            ),
            size_bytes: t.get("size").and_then(|v| v.as_str()).and_then(parse_size),
            seeders: t.get("seeders").and_then(|v| v.as_u64()).map(|n| n as u32),
            leechers: t.get("leechers").and_then(|v| v.as_u64()).map(|n| n as u32),
            published_at: t
                .get("publish_time")
                .and_then(|v| v.as_str())
                .and_then(parse_rfc2822_or_iso),
            category: MediaCategory::Anime,
            detail_url: t
                .get("_id")
                .and_then(|v| v.as_str())
                .map(|id| format!("{base}/torrent/{id}")),
            sources: vec!["bangumimoe".into()],
        });
        if out.len() >= limit {
            break;
        }
    }
    Ok(out)
}

async fn search_anilibria(
    client: &Client,
    base: &str,
    q: &str,
    limit: usize,
) -> Result<Vec<SearchResult>, FetchErr> {
    let url = format!("{base}/api/v1/app/search/releases?query={}", url_encode(q));
    let body = http_get(client, &url, "application/json").await?;
    let releases: Value = serde_json::from_str(&body).map_err(|e| FetchErr::Other(e.to_string()))?;
    let Some(arr) = releases.as_array() else {
        return Ok(vec![]);
    };
    let mut out = Vec::new();
    for rel in arr.iter().take(6) {
        let Some(id) = rel.get("id").and_then(|v| v.as_u64()) else {
            continue;
        };
        let rel_name = rel
            .pointer("/name/english")
            .or_else(|| rel.pointer("/name/main"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let turl = format!("{base}/api/v1/anime/torrents/release/{id}");
        let Ok(tbody) = http_get(client, &turl, "application/json").await else {
            continue;
        };
        let Ok(Value::Array(torrents)) = serde_json::from_str::<Value>(&tbody) else {
            continue;
        };
        for t in torrents {
            let Some(hash) = t.get("hash").and_then(|v| v.as_str()).and_then(normalize_btih) else {
                continue;
            };
            let name = t
                .get("label")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or(rel_name);
            if name.is_empty() {
                continue;
            }
            out.push(SearchResult {
                provider_id: "anilibria".into(),
                name: name.to_string(),
                info_hash: hash.clone(),
                magnet: build_magnet(&hash, name, &["http://tr.libria.fun:2710/announce"]),
                size_bytes: t.get("size").and_then(|v| v.as_u64()),
                seeders: t.get("seeders").and_then(|v| v.as_u64()).map(|n| n as u32),
                leechers: t.get("leechers").and_then(|v| v.as_u64()).map(|n| n as u32),
                published_at: t
                    .get("created_at")
                    .and_then(|v| v.as_str())
                    .and_then(parse_rfc2822_or_iso),
                category: MediaCategory::Anime,
                detail_url: None,
                sources: vec!["anilibria".into()],
            });
            if out.len() >= limit {
                return Ok(out);
            }
        }
    }
    Ok(out)
}

async fn search_anirena(
    client: &Client,
    base: &str,
    q: &str,
    cat: MediaCategory,
    limit: usize,
) -> Result<Vec<SearchResult>, FetchErr> {
    if cat == MediaCategory::Movies {
        return Ok(vec![]);
    }
    let url = format!("{base}/rss?q={}", url_encode(q));
    let body = http_get(client, &url, "application/rss+xml, application/xml").await?;
    let doc = roxmltree::Document::parse(&body).map_err(|e| FetchErr::Other(e.to_string()))?;
    let id_re = Regex::new(r"/torrent/([0-9a-fA-F-]+)").unwrap();
    let size_re = Regex::new(r"Size:\s*([\d.,]+\s*[A-Za-z]+)").unwrap();
    let mut out = Vec::new();
    for item in doc.descendants().filter(|n| n.has_tag_name("item")) {
        let child_text = |name: &str| -> Option<String> {
            item.children()
                .find(|c| c.tag_name().name() == name)
                .and_then(|c| c.text())
                .map(|s| decode_entities(s.trim()))
        };
        let Some(raw_title) = child_text("title") else {
            continue;
        };
        let Some(link) = child_text("link") else {
            continue;
        };
        let Some(tid) = id_re.captures(&link).map(|c| c[1].to_string()) else {
            continue;
        };
        let (row_cat, clean_title) = match raw_title
            .strip_prefix('[')
            .and_then(|rest| rest.split_once(']'))
        {
            Some((label, title_tail)) => {
                let low = label.trim().to_ascii_lowercase();
                let parsed_cat = if low.starts_with("anime") {
                    MediaCategory::Anime
                } else if low.starts_with("live action") {
                    MediaCategory::Tv
                } else {
                    continue;
                };
                (parsed_cat, title_tail.trim().to_string())
            }
            None => (MediaCategory::Anime, raw_title),
        };
        if clean_title.is_empty() || (cat != MediaCategory::All && row_cat != cat) {
            continue;
        }
        let desc = child_text("description").unwrap_or_default();
        out.push(SearchResult {
            provider_id: "anirena".into(),
            name: clean_title,
            info_hash: format!("anirena:{tid}"),
            magnet: String::new(),
            size_bytes: size_re.captures(&desc).and_then(|c| parse_size(&c[1])),
            seeders: None,
            leechers: None,
            published_at: child_text("pubDate").as_deref().and_then(parse_rfc2822_or_iso),
            category: row_cat,
            detail_url: Some(link),
            sources: vec!["anirena".into()],
        });
        if out.len() >= limit {
            break;
        }
    }
    Ok(out)
}

async fn search_mikan(
    client: &Client,
    base: &str,
    q: &str,
    limit: usize,
) -> Result<Vec<SearchResult>, FetchErr> {
    let url = format!("{base}/Home/Search?searchstr={}", url_encode(q));
    let body = http_get(client, &url, "text/html").await?;
    let link_re = Regex::new(r#"(?is)<a href="(/Home/Episode/[^"]*)"[^>]*>(.*?)</a>"#).unwrap();
    let clip_re = Regex::new(r#"(?i)data-clipboard-text="([^"]+)""#).unwrap();
    let td_re = Regex::new(r"(?is)<td[^>]*>(.*?)</td>").unwrap();
    let mut out = Vec::new();
    for row in body.split("<tr class=\"js-search-results-row\"").skip(1) {
        let r = row.split("</tr>").next().unwrap_or(row);
        let Some(lcap) = link_re.captures(r) else {
            continue;
        };
        let Some(ccap) = clip_re.captures(r) else {
            continue;
        };
        let Some(hash) = info_hash_from_magnet(&decode_entities(&ccap[1])) else {
            continue;
        };
        let name = strip_tags(&lcap[2]);
        let cells: Vec<String> = td_re.captures_iter(r).map(|c| strip_tags(&c[1])).collect();
        out.push(SearchResult {
            provider_id: "mikan".into(),
            name: name.clone(),
            info_hash: hash.clone(),
            magnet: build_magnet(&hash, &name, &["http://nyaa.tracker.wf:7777/announce"]),
            size_bytes: cells.get(2).and_then(|s| parse_size(s)),
            seeders: None,
            leechers: None,
            published_at: None,
            category: MediaCategory::Anime,
            detail_url: Some(format!("{base}{}", decode_entities(&lcap[1]))),
            sources: vec!["mikan".into()],
        });
        if out.len() >= limit {
            break;
        }
    }
    Ok(out)
}

fn classify_media_label(label: &str) -> Option<MediaCategory> {
    let l = label.trim().to_ascii_lowercase();
    if l.is_empty() {
        return None;
    }
    if l.contains("xxx")
        || l.contains("adult")
        || l.contains("porn")
        || l.contains("music")
        || l.contains("audio")
        || l.contains("book")
        || l.contains("comic")
        || l.contains("game")
        || l.contains("software")
        || l.contains("application")
        || l.contains("apps")
    {
        return None;
    }
    if l.contains("anime") {
        Some(MediaCategory::Anime)
    } else if l == "tv" || l.starts_with("tv") || l.contains("/tv") || l.contains("television") || l.contains("series") || l.contains("drama") {
        Some(MediaCategory::Tv)
    } else if l.contains("movie") || l.contains("film") || l.contains("video") {
        Some(MediaCategory::Movies)
    } else {
        None
    }
}

fn fallback_media_category(name: &str, requested: MediaCategory) -> Option<MediaCategory> {
    if requested != MediaCategory::All {
        return Some(requested);
    }
    match infer_media_category(name) {
        MediaCategory::All => None,
        c => Some(c),
    }
}

async fn search_tpb(
    client: &Client,
    base: &str,
    q: &str,
    cat: MediaCategory,
    limit: usize,
) -> Result<Vec<SearchResult>, FetchErr> {
    let url = format!("{base}/q.php?q={}&cat=200", url_encode(q));
    let body = http_get(client, &url, "application/json").await?;
    parse_tpb_json(&body, cat, limit)
}

fn parse_tpb_json(body: &str, cat: MediaCategory, limit: usize) -> Result<Vec<SearchResult>, FetchErr> {
    let json: Value = serde_json::from_str(body).map_err(|e| FetchErr::Other(e.to_string()))?;
    let Some(rows) = json.as_array() else {
        return Ok(vec![]);
    };
    let mut out = Vec::new();
    for r in rows {
        if r.get("id").and_then(|v| v.as_str()) == Some("0") {
            continue;
        }
        let Some(hash) = r.get("info_hash").and_then(|v| v.as_str()).and_then(normalize_btih) else {
            continue;
        };
        let Some(name) = r.get("name").and_then(|v| v.as_str()) else {
            continue;
        };
        let name = decode_entities(name);
        let num = |k: &str| -> Option<u64> {
            r.get(k)
                .and_then(|v| v.as_u64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
        };
        let cat_code = num("category").unwrap_or(201);
        let row_cat = if cat_code == 205 || cat_code == 208 {
            MediaCategory::Tv
        } else if (200..300).contains(&cat_code) {
            MediaCategory::Movies
        } else {
            continue;
        };
        if cat != MediaCategory::All && row_cat != cat {
            continue;
        }
        out.push(SearchResult {
            provider_id: "tpb".into(),
            name: name.clone(),
            info_hash: hash.clone(),
            magnet: build_magnet(&hash, &name, &[]),
            size_bytes: num("size"),
            seeders: num("seeders").map(|n| n as u32),
            leechers: num("leechers").map(|n| n as u32),
            published_at: num("added").map(|s| s as i64 * 1000),
            category: row_cat,
            detail_url: r
                .get("id")
                .and_then(|v| v.as_str())
                .map(|id| format!("https://thepiratebay.org/description.php?id={id}")),
            sources: vec!["tpb".into()],
        });
        if out.len() >= limit {
            break;
        }
    }
    Ok(out)
}

async fn search_1337x(
    client: &Client,
    base: &str,
    q: &str,
    cat: MediaCategory,
    limit: usize,
) -> Result<Vec<SearchResult>, FetchErr> {
    let term = url_encode(q.trim());
    let url = match cat {
        MediaCategory::Movies => format!("{base}/category-search/{term}/Movies/1/"),
        MediaCategory::Tv => format!("{base}/category-search/{term}/TV/1/"),
        MediaCategory::Anime => format!("{base}/category-search/{term}/Anime/1/"),
        MediaCategory::All => format!("{base}/search/{term}/1/"),
    };
    let body = http_get(client, &url, "text/html").await?;
    let link_re = Regex::new(r#"(?is)<a href="(/torrent/(\d+)/[^"]*)"[^>]*>(.*?)</a>"#).unwrap();
    let icon_re = Regex::new(r#"(?i)<i class="flaticon-([a-z0-9-]+)""#).unwrap();
    let seeds_re = Regex::new(r#"(?is)<td class="[^"]*\bseeds\b[^"]*">(.*?)</td>"#).unwrap();
    let leeches_re = Regex::new(r#"(?is)<td class="[^"]*\bleeches\b[^"]*">(.*?)</td>"#).unwrap();
    let size_re = Regex::new(r#"(?is)<td class="[^"]*\bsize\b[^"]*">([^<]+)"#).unwrap();

    let mut out = Vec::new();
    for row in body.split("<tr").skip(1) {
        let Some(lcap) = link_re.captures(row) else {
            continue;
        };
        let name = strip_tags(&lcap[3]);
        if name.is_empty() {
            continue;
        }
        let icon = icon_re
            .captures(row)
            .map(|c| c[1].to_ascii_lowercase())
            .unwrap_or_default();
        let row_cat = if icon.contains("anime") {
            MediaCategory::Anime
        } else if icon == "tv" || icon.contains("tv") {
            MediaCategory::Tv
        } else if matches!(icon.as_str(), "movies" | "hd" | "dvd" | "h264" | "hevc" | "4k") {
            MediaCategory::Movies
        } else if !icon.is_empty() && cat == MediaCategory::All {
            continue;
        } else if let Some(c) = fallback_media_category(&name, cat) {
            c
        } else {
            continue;
        };
        if cat != MediaCategory::All && row_cat != cat {
            continue;
        }
        out.push(SearchResult {
            provider_id: "x1337".into(),
            name,
            info_hash: format!("x1337:{}", &lcap[2]),
            magnet: String::new(),
            size_bytes: size_re
                .captures(row)
                .and_then(|c| parse_size(&strip_tags(&c[1]))),
            seeders: seeds_re
                .captures(row)
                .and_then(|c| strip_tags(&c[1]).replace(',', "").parse().ok()),
            leechers: leeches_re
                .captures(row)
                .and_then(|c| strip_tags(&c[1]).replace(',', "").parse().ok()),
            published_at: None,
            category: row_cat,
            detail_url: Some(format!("{base}{}", decode_entities(&lcap[1]))),
            sources: vec!["x1337".into()],
        });
        if out.len() >= limit {
            break;
        }
    }
    Ok(out)
}

async fn search_therarbg(
    client: &Client,
    base: &str,
    q: &str,
    cat: MediaCategory,
    limit: usize,
) -> Result<Vec<SearchResult>, FetchErr> {
    let seg = match cat {
        MediaCategory::Movies => ":category:Movies",
        MediaCategory::Tv => ":category:Tv",
        MediaCategory::Anime => ":category:Anime",
        MediaCategory::All => "",
    };
    let url = format!("{base}/get-posts/keywords:{}{seg}/", url_encode(q.trim()));
    let body = http_get(client, &url, "text/html").await?;
    let link_re =
        Regex::new(r#"(?is)<td class="n">\s*<a href="(/post-detail/([0-9A-Za-z]+)/[^"]*)"[^>]*>(.*?)</a>"#)
            .unwrap();
    let kind_re = Regex::new(r#"(?is)<td class="k">(.*?)</td>"#).unwrap();
    let size_re = Regex::new(r#"(?is)<td class="s">(.*?)</td>"#).unwrap();
    let se_re = Regex::new(r#"(?is)<td class="se">(.*?)</td>"#).unwrap();
    let le_re = Regex::new(r#"(?is)<td class="le">(.*?)</td>"#).unwrap();

    let mut out = Vec::new();
    for row in body.split("<tr").skip(1) {
        if !row.contains("list-entry") {
            continue;
        }
        let Some(lcap) = link_re.captures(row) else {
            continue;
        };
        let name = strip_tags(&lcap[3]);
        if name.is_empty() {
            continue;
        }
        let kind_label = kind_re.captures(row).map(|c| strip_tags(&c[1])).unwrap_or_default();
        let row_cat = if !kind_label.is_empty() {
            let Some(c) = classify_media_label(&kind_label) else {
                continue;
            };
            c
        } else if let Some(c) = fallback_media_category(&name, cat) {
            c
        } else {
            continue;
        };
        if cat != MediaCategory::All && row_cat != cat {
            continue;
        }
        out.push(SearchResult {
            provider_id: "therarbg".into(),
            name,
            info_hash: format!("therarbg:{}", &lcap[2]),
            magnet: String::new(),
            size_bytes: size_re
                .captures(row)
                .and_then(|c| parse_size(&strip_tags(&c[1]))),
            seeders: se_re
                .captures(row)
                .and_then(|c| strip_tags(&c[1]).replace(',', "").parse().ok()),
            leechers: le_re
                .captures(row)
                .and_then(|c| strip_tags(&c[1]).replace(',', "").parse().ok()),
            published_at: None,
            category: row_cat,
            detail_url: Some(format!("{base}{}", decode_entities(&lcap[1]))),
            sources: vec!["therarbg".into()],
        });
        if out.len() >= limit {
            break;
        }
    }
    Ok(out)
}

async fn search_limetorrents(
    client: &Client,
    base: &str,
    q: &str,
    cat: MediaCategory,
    limit: usize,
) -> Result<Vec<SearchResult>, FetchErr> {
    let seg = match cat {
        MediaCategory::Movies => "movies",
        MediaCategory::Tv => "tv",
        MediaCategory::Anime => "anime",
        MediaCategory::All => "all",
    };
    let url = format!("{base}/search/{seg}/{}/seeds/1/", url_encode(q.trim()));
    let body = http_get(client, &url, "text/html").await?;
    let hash_re = Regex::new(r#"(?i)href="[^"]*?/torrent/([0-9A-Fa-f]{40})\.torrent"#).unwrap();
    let title_re = Regex::new(r#"(?is)<div class="tt-name">(.*?)</div>"#).unwrap();
    let anchor_re = Regex::new(r#"(?is)<a\s+href="([^"]*)"[^>]*>(.*?)</a>"#).unwrap();
    let td_re = Regex::new(r"(?is)<td[^>]*>(.*?)</td>").unwrap();

    let mut out = Vec::new();
    for row in body.split("<tr").skip(1) {
        let Some(hash) = hash_re.captures(row).and_then(|c| normalize_btih(&c[1])) else {
            continue;
        };
        let Some(block) = title_re.captures(row).map(|c| c[1].to_string()) else {
            continue;
        };
        let mut name = String::new();
        let mut href = String::new();
        for a in anchor_re.captures_iter(&block) {
            let txt = strip_tags(&a[2]);
            if !txt.is_empty() {
                name = txt;
                href = a[1].to_string();
            }
        }
        if name.is_empty() {
            continue;
        }
        let cells: Vec<String> = td_re.captures_iter(row).map(|c| strip_tags(&c[1])).collect();
        let cat_label = cells
            .get(1)
            .and_then(|c| c.split(" - in ").nth(1))
            .map(|s| s.trim_end_matches('.').trim())
            .unwrap_or("");
        let row_cat = if !cat_label.is_empty() {
            let Some(c) = classify_media_label(cat_label) else {
                continue;
            };
            c
        } else if let Some(c) = fallback_media_category(&name, cat) {
            c
        } else {
            continue;
        };
        if cat != MediaCategory::All && row_cat != cat {
            continue;
        }
        out.push(SearchResult {
            provider_id: "limetorrents".into(),
            name: name.clone(),
            info_hash: hash.clone(),
            magnet: build_magnet(&hash, &name, &[]),
            size_bytes: cells.get(2).and_then(|s| parse_size(s)),
            seeders: cells
                .get(3)
                .and_then(|s| s.replace(',', "").parse().ok()),
            leechers: cells
                .get(4)
                .and_then(|s| s.replace(',', "").parse().ok()),
            published_at: None,
            category: row_cat,
            detail_url: href.starts_with('/').then(|| format!("{base}{href}")),
            sources: vec!["limetorrents".into()],
        });
        if out.len() >= limit {
            break;
        }
    }
    Ok(out)
}

async fn search_eztv(
    client: &Client,
    base: &str,
    q: &str,
    limit: usize,
) -> Result<Vec<SearchResult>, FetchErr> {
    let term = q.trim().to_ascii_lowercase();
    if term.is_empty() {
        return Ok(vec![]);
    }
    let first = term
        .chars()
        .next()
        .filter(|c| c.is_ascii_alphanumeric())
        .unwrap_or('x');
    let suggest_url = format!(
        "https://v2.sg.media-imdb.com/suggestion/{first}/{}.json",
        url_encode(&term)
    );
    let suggest_body = http_get(client, &suggest_url, "application/json").await?;
    let Some(imdb) = parse_imdb_tv_id(&suggest_body)? else {
        return Ok(vec![]);
    };
    let req_limit = limit.clamp(1, 100);
    let url = format!("{base}/api/get-torrents?imdb_id={imdb}&limit={req_limit}&page=1");
    let body = http_get(client, &url, "application/json").await?;
    parse_eztv_torrents(&body, limit)
}

fn parse_imdb_tv_id(body: &str) -> Result<Option<String>, FetchErr> {
    let json: Value = serde_json::from_str(body).map_err(|e| FetchErr::Other(e.to_string()))?;
    let Some(rows) = json.get("d").and_then(|v| v.as_array()) else {
        return Err(FetchErr::Other("Unexpected IMDb suggestion response".into()));
    };
    for r in rows {
        let Some(qid) = r.get("qid").and_then(|v| v.as_str()) else {
            continue;
        };
        if qid != "tvSeries" && qid != "tvMiniSeries" {
            continue;
        }
        let Some(id) = r.get("id").and_then(|v| v.as_str()) else {
            continue;
        };
        if let Some(num) = id.strip_prefix("tt") {
            if !num.is_empty() && num.bytes().all(|b| b.is_ascii_digit()) {
                return Ok(Some(num.to_string()));
            }
        }
    }
    Ok(None)
}

fn parse_eztv_torrents(body: &str, limit: usize) -> Result<Vec<SearchResult>, FetchErr> {
    let json: Value = serde_json::from_str(body).map_err(|e| FetchErr::Other(e.to_string()))?;
    let Some(torrents) = json.get("torrents").and_then(|v| v.as_array()) else {
        return Ok(vec![]);
    };
    let ez_suffix = Regex::new(r"(?i)\s*(\[ez[^\]]*\]|EZTV)\s*$").unwrap();
    let mut out = Vec::new();
    for t in torrents {
        let Some(hash) = t.get("hash").and_then(|v| v.as_str()).and_then(normalize_btih) else {
            continue;
        };
        let mag_url = t.get("magnet_url").and_then(|v| v.as_str()).unwrap_or("");
        let name_raw = magnet_param(mag_url, "dn")
            .filter(|s| !s.trim().is_empty())
            .or_else(|| t.get("title").and_then(|v| v.as_str()).map(String::from))
            .unwrap_or_default();
        let name = ez_suffix.replace(name_raw.trim(), "").trim().to_string();
        if name.is_empty() {
            continue;
        }
        let num = |k: &str| -> Option<u64> {
            t.get(k)
                .and_then(|v| v.as_u64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
        };
        out.push(SearchResult {
            provider_id: "eztv".into(),
            name: name.clone(),
            info_hash: hash.clone(),
            magnet: build_magnet(&hash, &name, &[]),
            size_bytes: num("size_bytes"),
            seeders: num("seeds").map(|n| n as u32),
            leechers: num("peers").map(|n| n as u32),
            published_at: num("date_released_unix").map(|s| s as i64 * 1000),
            category: MediaCategory::Tv,
            detail_url: t.get("episode_url").and_then(|v| v.as_str()).map(String::from),
            sources: vec!["eztv".into()],
        });
        if out.len() >= limit {
            break;
        }
    }
    Ok(out)
}

#[derive(Clone)]
struct ShowRssRow {
    result: SearchResult,
    haystack_norm: String,
}

type ShowRssCache = Mutex<Option<(Instant, Vec<ShowRssRow>)>>;
static SHOWRSS_CACHE: OnceLock<ShowRssCache> = OnceLock::new();
const SHOWRSS_CACHE_TTL: Duration = Duration::from_secs(600);

fn normalize_search_text(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                ' '
            }
        })
        .collect::<String>()
}

fn parse_showrss_feed(body: &str) -> Result<Vec<ShowRssRow>, FetchErr> {
    let doc = roxmltree::Document::parse(body).map_err(|e| FetchErr::Other(e.to_string()))?;
    let mut rows = Vec::new();
    for item in doc.descendants().filter(|n| n.has_tag_name("item")) {
        let child_text = |name: &str| -> Option<String> {
            item.children()
                .find(|c| c.tag_name().name() == name)
                .and_then(|c| c.text())
                .map(|s| decode_entities(s.trim()))
        };
        let title = child_text("title").unwrap_or_default();
        let name = child_text("raw_title")
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| title.clone());
        let link = child_text("link").unwrap_or_default();
        let hash = child_text("info_hash")
            .as_deref()
            .and_then(normalize_btih)
            .or_else(|| info_hash_from_magnet(&link));
        let Some(hash) = hash else {
            continue;
        };
        if name.is_empty() {
            continue;
        }
        let magnet = if link.starts_with("magnet:") && info_hash_from_magnet(&link).as_deref() == Some(&hash) {
            link
        } else {
            build_magnet(&hash, &name, &[])
        };
        let show = child_text("show_name").unwrap_or_default();
        rows.push(ShowRssRow {
            result: SearchResult {
                provider_id: "showrss".into(),
                name: name.clone(),
                info_hash: hash,
                magnet,
                size_bytes: None,
                seeders: None,
                leechers: None,
                published_at: child_text("pubDate").as_deref().and_then(parse_rfc2822_or_iso),
                category: MediaCategory::Tv,
                detail_url: None,
                sources: vec!["showrss".into()],
            },
            haystack_norm: normalize_search_text(&format!("{show} {name} {title}")),
        });
    }
    Ok(rows)
}

fn filter_showrss_rows(rows: &[ShowRssRow], query: &str, limit: usize) -> Vec<SearchResult> {
    let tokens: Vec<String> = normalize_search_text(query)
        .split_whitespace()
        .map(String::from)
        .collect();
    if tokens.is_empty() {
        return vec![];
    }
    rows.iter()
        .filter(|r| tokens.iter().all(|t| r.haystack_norm.contains(t)))
        .take(limit)
        .map(|r| r.result.clone())
        .collect()
}

async fn search_showrss(
    client: &Client,
    base: &str,
    q: &str,
    cat: MediaCategory,
    limit: usize,
) -> Result<Vec<SearchResult>, FetchErr> {
    if cat != MediaCategory::All && cat != MediaCategory::Tv {
        return Ok(vec![]);
    }
    let cache = SHOWRSS_CACHE.get_or_init(|| Mutex::new(None));
    if let Ok(guard) = cache.lock() {
        if let Some((ts, ref rows)) = *guard {
            if ts.elapsed() < SHOWRSS_CACHE_TTL {
                return Ok(filter_showrss_rows(rows, q, limit));
            }
        }
    }
    let url = format!("{base}/other/all.rss");
    let body = http_get(client, &url, "application/rss+xml, application/xml, text/xml").await?;
    let rows = parse_showrss_feed(&body)?;
    let filtered = filter_showrss_rows(&rows, q, limit);
    if let Ok(mut guard) = cache.lock() {
        *guard = Some((Instant::now(), rows));
    }
    Ok(filtered)
}

async fn search_bitsearch(
    client: &Client,
    base: &str,
    q: &str,
    cat: MediaCategory,
    limit: usize,
) -> Result<Vec<SearchResult>, FetchErr> {
    let url = format!("{base}/search?q={}&sort=seeders&page=1", url_encode(q.trim()));
    let body = http_get(client, &url, "text/html").await?;
    parse_bitsearch_html(&body, base, cat, limit)
}

fn parse_bitsearch_html(
    body: &str,
    base: &str,
    cat: MediaCategory,
    limit: usize,
) -> Result<Vec<SearchResult>, FetchErr> {
    let mag_re = Regex::new(r#"(?i)href="(magnet:[^"]+)""#).unwrap();
    let title_re = Regex::new(r#"(?is)^[^>]*>\s*<a\s+href="([^"]*)"[^>]*>(.*?)</a>"#).unwrap();
    let cat_re = Regex::new(r"<span>([A-Za-z]+/[A-Za-z0-9 -]+)</span>").unwrap();
    let size_re = Regex::new(r#"(?i)fa-download"></i>\s*<span>([\d.,]+\s*[KMGT]i?B)</span>"#).unwrap();
    let date_re = Regex::new(r#"(?i)fa-calendar"></i>\s*<span>([^<]+)</span>"#).unwrap();
    let seeds_re = Regex::new(r#"(?i)<span class="font-medium">\s*([\d,]+)\s*</span>\s*<span>\s*seeders"#).unwrap();
    let leeches_re = Regex::new(r#"(?i)<span class="font-medium">\s*([\d,]+)\s*</span>\s*<span>\s*leechers"#).unwrap();

    let mut out = Vec::new();
    for chunk in body.split("<h3").skip(1) {
        let Some(mcap) = mag_re.captures(chunk) else {
            continue;
        };
        let Some(tcap) = title_re.captures(chunk) else {
            continue;
        };
        let magnet = decode_entities(&mcap[1]);
        let Some(hash) = info_hash_from_magnet(&magnet) else {
            continue;
        };
        let name = strip_tags(&tcap[2]);
        if name.is_empty() {
            continue;
        }
        let meta = &chunk[..mcap.get(0).map(|m| m.start()).unwrap_or(chunk.len())];
        let label = cat_re.captures(meta).map(|c| c[1].to_string()).unwrap_or_default();
        let row_cat = if !label.is_empty() {
            let Some(c) = classify_media_label(&label) else {
                continue;
            };
            c
        } else if let Some(c) = fallback_media_category(&name, cat) {
            c
        } else {
            continue;
        };
        if cat != MediaCategory::All && row_cat != cat {
            continue;
        }
        let href = &tcap[1];
        out.push(SearchResult {
            provider_id: "bitsearch".into(),
            name: name.clone(),
            info_hash: hash.clone(),
            magnet: if magnet.starts_with("magnet:?") {
                magnet
            } else {
                build_magnet(&hash, &name, &[])
            },
            size_bytes: size_re.captures(meta).and_then(|c| parse_size(&c[1])),
            seeders: seeds_re
                .captures(meta)
                .and_then(|c| c[1].replace(',', "").parse().ok()),
            leechers: leeches_re
                .captures(meta)
                .and_then(|c| c[1].replace(',', "").parse().ok()),
            published_at: date_re
                .captures(meta)
                .and_then(|c| parse_rfc2822_or_iso(c[1].trim())),
            category: row_cat,
            detail_url: href.starts_with('/').then(|| format!("{base}{href}")),
            sources: vec!["bitsearch".into()],
        });
        if out.len() >= limit {
            break;
        }
    }
    Ok(out)
}

async fn search_torrentdownload(
    client: &Client,
    base: &str,
    q: &str,
    cat: MediaCategory,
    limit: usize,
) -> Result<Vec<SearchResult>, FetchErr> {
    let url = format!("{base}/search?q={}", url_encode(q.trim()));
    let body = http_get(client, &url, "text/html").await?;
    parse_torrentdownload_html(&body, base, cat, limit)
}

fn parse_torrentdownload_html(
    body: &str,
    base: &str,
    cat: MediaCategory,
    limit: usize,
) -> Result<Vec<SearchResult>, FetchErr> {
    let link_re =
        Regex::new(r#"(?is)<div class="tt-name">\s*<a\s+href="(/([0-9A-Fa-f]{40})/[^"]*)"[^>]*>(.*?)</a>"#)
            .unwrap();
    let label_re = Regex::new(r#"(?is)<span class="smallish">(.*?)</span>"#).unwrap();
    let td_re = Regex::new(r"(?is)<td[^>]*>(.*?)</td>").unwrap();

    let mut out = Vec::new();
    for row in body.split("<tr").skip(1) {
        let Some(lcap) = link_re.captures(row) else {
            continue;
        };
        let Some(hash) = normalize_btih(&lcap[2]) else {
            continue;
        };
        let name = strip_tags(&lcap[3]);
        if name.is_empty() {
            continue;
        }
        let label = label_re
            .captures(row)
            .map(|c| strip_tags(&c[1]))
            .unwrap_or_default();
        let row_cat = if !label.is_empty() {
            let Some(c) = classify_media_label(&label) else {
                continue;
            };
            c
        } else if let Some(c) = fallback_media_category(&name, cat) {
            c
        } else {
            continue;
        };
        if cat != MediaCategory::All && row_cat != cat {
            continue;
        }
        let cells: Vec<String> = td_re.captures_iter(row).map(|c| strip_tags(&c[1])).collect();
        out.push(SearchResult {
            provider_id: "torrentdownload".into(),
            name: name.clone(),
            info_hash: hash.clone(),
            magnet: build_magnet(&hash, &name, &[]),
            size_bytes: cells.get(2).and_then(|s| parse_size(s)),
            seeders: cells.get(3).and_then(|s| s.replace(',', "").parse().ok()),
            leechers: cells.get(4).and_then(|s| s.replace(',', "").parse().ok()),
            published_at: None,
            category: row_cat,
            detail_url: Some(format!("{base}{}", decode_entities(&lcap[1]))),
            sources: vec!["torrentdownload".into()],
        });
        if out.len() >= limit {
            break;
        }
    }
    Ok(out)
}

async fn search_torrentdownloads(
    client: &Client,
    base: &str,
    q: &str,
    cat: MediaCategory,
    limit: usize,
) -> Result<Vec<SearchResult>, FetchErr> {
    let s_cat = match cat {
        MediaCategory::Anime => 1,
        MediaCategory::Movies => 4,
        MediaCategory::Tv => 8,
        MediaCategory::All => 0,
    };
    let url = format!("{base}/search/?s_cat={s_cat}&search={}", url_encode(q.trim()));
    let body = http_get(client, &url, "text/html").await?;
    let Some(pos) = body.rfind("class=\"inner_container\"") else {
        return Ok(vec![]);
    };
    let link_re = Regex::new(
        r#"(?is)<p>\s*(?:<img[^>]*?menu_icon(\d+)\.png[^>]*>)?\s*<a\s+href="(/torrent/(\d+)/[^"]*)"[^>]*>(.*?)</a>"#,
    )
    .unwrap();
    let span_re = Regex::new(r"(?is)<span\b[^>]*>(.*?)</span>").unwrap();

    let mut out = Vec::new();
    for row in body[pos..].split("<div class=\"grey_bar3").skip(1) {
        let Some(lcap) = link_re.captures(row) else {
            continue;
        };
        let name = strip_tags(&lcap[4]);
        if name.is_empty() {
            continue;
        }
        let icon_cat = lcap.get(1).map(|m| m.as_str());
        let row_cat = match icon_cat {
            Some("1") => MediaCategory::Anime,
            Some("4") => MediaCategory::Movies,
            Some("8") => MediaCategory::Tv,
            Some(_) => continue,
            None => {
                let Some(c) = fallback_media_category(&name, cat) else {
                    continue;
                };
                c
            }
        };
        if cat != MediaCategory::All && row_cat != cat {
            continue;
        }
        let tail = row.split_once("</p>").map(|(_, r)| r).unwrap_or("");
        let spans: Vec<String> = span_re.captures_iter(tail).map(|c| strip_tags(&c[1])).collect();
        out.push(SearchResult {
            provider_id: "torrentdownloads".into(),
            name,
            info_hash: format!("torrentdownloads:{}", &lcap[3]),
            magnet: String::new(),
            size_bytes: spans.get(3).and_then(|s| parse_size(s)),
            seeders: spans.get(2).and_then(|s| s.replace(',', "").parse().ok()),
            leechers: spans.get(1).and_then(|s| s.replace(',', "").parse().ok()),
            published_at: None,
            category: row_cat,
            detail_url: Some(format!("{base}{}", decode_entities(&lcap[2]))),
            sources: vec!["torrentdownloads".into()],
        });
        if out.len() >= limit {
            break;
        }
    }
    Ok(out)
}

pub fn make_http_client(timeout_secs: u32) -> Client {
    Client::builder()
        .timeout(Duration::from_secs(u64::from(timeout_secs.clamp(3, 30))))
        .build()
        .unwrap_or_else(|_| Client::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_eztv_imdb_and_torrents() {
        let suggest = r#"{"d":[{"id":"tt11280740","qid":"tvSeries","l":"Severance"}]}"#;
        assert_eq!(parse_imdb_tv_id(suggest).unwrap().as_deref(), Some("11280740"));

        let body = r#"{"torrents":[{"hash":"0123456789abcdef0123456789abcdef01234567","title":"Severance S02E01 1080p WEB EZTV","magnet_url":"magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567&dn=Severance.S02E01.1080p%5Beztv%5D","size_bytes":"1500000000","seeds":240,"peers":18,"date_released_unix":1737000000}]}"#;
        let rows = parse_eztv_torrents(body, 10).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].category, MediaCategory::Tv);
        assert_eq!(rows[0].name, "Severance.S02E01.1080p");
        assert_eq!(rows[0].seeders, Some(240));
    }

    #[test]
    fn parses_and_filters_showrss_feed() {
        let rss = r#"<?xml version="1.0"?><rss xmlns:tv="http://showrss.info"><channel>
        <item><title>Severance 2x01</title><link>magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567</link><tv:raw_title>Severance.S02E01.1080p</tv:raw_title><tv:show_name>Severance</tv:show_name><tv:info_hash>0123456789abcdef0123456789abcdef01234567</tv:info_hash></item>
        <item><title>Other Show</title><link>magnet:?xt=urn:btih:fedcba9876543210fedcba9876543210fedcba98</link><tv:raw_title>Other.S01E01</tv:raw_title><tv:show_name>Other</tv:show_name><tv:info_hash>fedcba9876543210fedcba9876543210fedcba98</tv:info_hash></item>
        </channel></rss>"#;
        let parsed = parse_showrss_feed(rss).unwrap();
        let kept = filter_showrss_rows(&parsed, "severance s02e01", 10);
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].category, MediaCategory::Tv);
        assert_eq!(kept[0].name, "Severance.S02E01.1080p");
    }

    #[test]
    fn maps_tpb_and_knaben_tv_categories() {
        let tpb_json = r#"[{"id":"12","name":"Andor.S01E01.1080p","info_hash":"0123456789abcdef0123456789abcdef01234567","size":"1073741824","seeders":"90","leechers":"12","category":"208","added":"1700000000"}]"#;
        let tpb_rows = parse_tpb_json(tpb_json, MediaCategory::Tv, 10).unwrap();
        assert_eq!(tpb_rows.len(), 1);
        assert_eq!(tpb_rows[0].category, MediaCategory::Tv);

        let knaben_json = serde_json::json!({
            "hits": [
                {"title": "Show.S01E01", "hash": "0123456789abcdef0123456789abcdef01234567", "categoryId": [2001000], "bytes": 1000, "seeders": 15, "peers": 2}
            ]
        });
        let knaben_rows = parse_knaben_json(&knaben_json, 10).unwrap();
        assert_eq!(knaben_rows[0].category, MediaCategory::Tv);
    }

    #[test]
    fn parses_bitsearch_and_torrentdownload_tv_html() {
        let bs_html = r#"<div><h3><a href="/torrents/test">The.Last.of.Us.S01E01.1080p</a></h3><span>Video/TV</span><i class="fa-download"></i><span>2.4 GB</span><span class="font-medium">150</span><span>seeders</span><span class="font-medium">22</span><span>leechers</span><a href="magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567&dn=TLOU">Mag</a></div>"#;
        let bs = parse_bitsearch_html(bs_html, "https://bitsearch.eu", MediaCategory::Tv, 10).unwrap();
        assert_eq!(bs.len(), 1);
        assert_eq!(bs[0].category, MediaCategory::Tv);
        assert_eq!(bs[0].seeders, Some(150));

        let td_html = r#"<table><tr><td><div class="tt-name"><a href="/0123456789abcdef0123456789abcdef01234567/shogun">Shogun.S01E01.1080p</a></div><span class="smallish">TV</span></td><td>1 day</td><td>1.2 GB</td><td>45</td><td>8</td></tr></table>"#;
        let td = parse_torrentdownload_html(td_html, "https://www.torrentdownload.info", MediaCategory::Tv, 10).unwrap();
        assert_eq!(td.len(), 1);
        assert_eq!(td[0].category, MediaCategory::Tv);
        assert_eq!(td[0].seeders, Some(45));
    }
}
