pub mod parse;
pub mod providers;
pub mod types;

use std::collections::{HashMap, HashSet};
use std::time::Instant;

use futures::future::join_all;

use crate::config::FetcherSettings;
use providers::{all_providers, make_http_client, resolve_magnet_detail, run_provider_search, FetchErr};
use types::{
    MediaCategory, ProviderMeta, SearchResponse, SearchResult, SearchSortKey, SourceState,
    SourceStatus,
};

pub fn list_providers() -> Vec<ProviderMeta> {
    all_providers().into_iter().map(|p| p.meta).collect()
}

pub async fn search_torrents(
    query: &str,
    category: MediaCategory,
    sort: SearchSortKey,
    settings: &FetcherSettings,
) -> SearchResponse {
    let client = make_http_client(settings.search_wait_seconds);
    let enabled_set: HashSet<&str> = settings.enabled_providers.iter().map(|s| s.as_str()).collect();
    let all = all_providers();
    let active: Vec<_> = all
        .into_iter()
        .filter(|p| {
            enabled_set.contains(p.meta.id.as_str())
                && (category == MediaCategory::All || p.meta.categories.contains(&category))
        })
        .collect();

    let limit = settings.search_result_limit.clamp(10, 100);
    let wait = std::time::Duration::from_secs(u64::from(settings.search_wait_seconds.clamp(3, 30)));

    let tasks = active.into_iter().map(|p| {
        let client = client.clone();
        let q = query.to_string();
        async move {
            let started = Instant::now();
            let fut = run_provider_search(&client, &p.meta.id, p.mirrors, &q, category, limit);
            match tokio::time::timeout(wait, fut).await {
                Ok(Ok(mut rows)) => {
                    if settings.hide_dead_torrents {
                        rows.retain(|r| r.seeders != Some(0));
                    }
                    let count = rows.len();
                    let status = SourceStatus {
                        provider_id: p.meta.id.clone(),
                        name: p.meta.name.clone(),
                        abbr: p.meta.abbr.clone(),
                        state: if count == 0 {
                            SourceState::Empty
                        } else {
                            SourceState::Done
                        },
                        count,
                        ms: started.elapsed().as_millis() as u64,
                        message: None,
                    };
                    (status, rows)
                }
                Ok(Err(FetchErr::Blocked(msg))) => (
                    SourceStatus {
                        provider_id: p.meta.id,
                        name: p.meta.name,
                        abbr: p.meta.abbr,
                        state: SourceState::Blocked,
                        count: 0,
                        ms: started.elapsed().as_millis() as u64,
                        message: Some(msg),
                    },
                    vec![],
                ),
                Ok(Err(FetchErr::Other(msg))) => (
                    SourceStatus {
                        provider_id: p.meta.id,
                        name: p.meta.name,
                        abbr: p.meta.abbr,
                        state: SourceState::Error,
                        count: 0,
                        ms: started.elapsed().as_millis() as u64,
                        message: Some(msg),
                    },
                    vec![],
                ),
                Err(_) => (
                    SourceStatus {
                        provider_id: p.meta.id,
                        name: p.meta.name,
                        abbr: p.meta.abbr,
                        state: SourceState::Timeout,
                        count: 0,
                        ms: started.elapsed().as_millis() as u64,
                        message: Some("Timed out".into()),
                    },
                    vec![],
                ),
            }
        }
    });

    let outcomes = join_all(tasks).await;
    let mut sources = Vec::with_capacity(outcomes.len());
    let mut all_rows = Vec::new();
    for (st, rows) in outcomes {
        sources.push(st);
        all_rows.extend(rows);
    }

    let mut merged = merge_by_hash(all_rows);
    sort_results(&mut merged, sort, query);
    SearchResponse {
        results: merged,
        sources,
    }
}

pub async fn resolve_result_magnet(mut item: SearchResult) -> Result<SearchResult, String> {
    if !item.magnet.is_empty() {
        return Ok(item);
    }
    let client = make_http_client(12);
    let (magnet, hash) = resolve_magnet_detail(&client, &item).await?;
    item.magnet = magnet;
    item.info_hash = hash;
    Ok(item)
}

fn merge_by_hash(rows: Vec<SearchResult>) -> Vec<SearchResult> {
    let mut map: HashMap<String, SearchResult> = HashMap::new();
    for r in rows {
        if let Some(existing) = map.get_mut(&r.info_hash) {
            if !existing.sources.contains(&r.provider_id) {
                existing.sources.push(r.provider_id.clone());
            }
            if r.seeders.unwrap_or(0) > existing.seeders.unwrap_or(0) {
                existing.seeders = r.seeders;
            }
            if r.leechers.unwrap_or(0) > existing.leechers.unwrap_or(0) {
                existing.leechers = r.leechers;
            }
            if existing.size_bytes.is_none() {
                existing.size_bytes = r.size_bytes;
            }
            if existing.magnet.is_empty() && !r.magnet.is_empty() {
                existing.magnet = r.magnet;
            }
        } else {
            map.insert(r.info_hash.clone(), r);
        }
    }
    map.into_values().collect()
}

fn sort_results(results: &mut [SearchResult], sort: SearchSortKey, query: &str) {
    let tokens: Vec<String> = query
        .split_whitespace()
        .map(|s| s.to_ascii_lowercase())
        .filter(|s| s.len() > 1)
        .collect();
    match sort {
        SearchSortKey::Best => {
            results.sort_by(|a, b| {
                let ma = missing_count(&tokens, &a.name);
                let mb = missing_count(&tokens, &b.name);
                ma.cmp(&mb)
                    .then_with(|| b.seeders.unwrap_or(0).cmp(&a.seeders.unwrap_or(0)))
            });
        }
        SearchSortKey::Seeders => {
            results.sort_by_key(|a| std::cmp::Reverse(a.seeders.unwrap_or(0)));
        }
        SearchSortKey::Newest => {
            results.sort_by(|a, b| {
                b.published_at
                    .unwrap_or(0)
                    .cmp(&a.published_at.unwrap_or(0))
                    .then_with(|| b.seeders.unwrap_or(0).cmp(&a.seeders.unwrap_or(0)))
            });
        }
        SearchSortKey::Size => {
            results.sort_by_key(|a| std::cmp::Reverse(a.size_bytes.unwrap_or(0)));
        }
        SearchSortKey::Name => {
            results.sort_by_key(|a| a.name.to_ascii_lowercase());
        }
    }
}

fn missing_count(tokens: &[String], title: &str) -> usize {
    let low = title.to_ascii_lowercase();
    tokens.iter().filter(|t| !low.contains(t.as_str())).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk(provider: &str, hash: &str, name: &str, seeds: u32, cat: MediaCategory) -> SearchResult {
        SearchResult {
            provider_id: provider.to_string(),
            name: name.to_string(),
            info_hash: hash.to_string(),
            magnet: format!("magnet:?xt=urn:btih:{hash}"),
            size_bytes: Some(1_000_000),
            seeders: Some(seeds),
            leechers: Some(2),
            published_at: Some(1_700_000_000_000),
            category: cat,
            detail_url: None,
            sources: vec![provider.to_string()],
        }
    }

    #[test]
    fn merges_duplicate_hashes_and_keeps_max_seeders() {
        let a = mk("yts", "aaa", "Movie 1080p", 12, MediaCategory::Movies);
        let b = mk("knaben", "aaa", "Movie 1080p", 40, MediaCategory::Movies);
        let merged = merge_by_hash(vec![a, b]);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].seeders, Some(40));
        assert_eq!(merged[0].sources, vec!["yts", "knaben"]);
    }

    #[test]
    fn sorts_best_match_with_missing_tokens_last() {
        let mut rows = vec![
            mk("nyaa", "111", "Other Anime 1080p", 500, MediaCategory::Anime),
            mk("nyaa", "222", "[SubsPlease] Frieren - 01 (1080p)", 80, MediaCategory::Anime),
        ];
        sort_results(&mut rows, SearchSortKey::Best, "Frieren 1080p");
        assert_eq!(rows[0].info_hash, "222");
    }
}

