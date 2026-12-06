use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use crate::config::write_atomic;

pub fn validate_tracker_url(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    let parsed = url::Url::parse(trimmed).map_err(|_| "Not a valid URL".to_string())?;
    match parsed.scheme() {
        "http" | "https" | "udp" => Ok(parsed.to_string()),
        _ => Err("Tracker must start with http://, https://, or udp://".to_string()),
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackerEdits {
    pub added: Vec<String>,
    pub removed: Vec<String>,
}

pub fn apply_edits(base: &[String], edits: Option<&TrackerEdits>) -> Vec<String> {
    let Some(edits) = edits else {
        let mut out = base.to_vec();
        out.sort();
        out.dedup();
        return out;
    };
    let removed: HashSet<&str> = edits.removed.iter().map(|s| s.as_str()).collect();
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for u in base.iter().chain(edits.added.iter()) {
        if !removed.contains(u.as_str()) && seen.insert(u.clone()) {
            out.push(u.clone());
        }
    }
    out.sort();
    out
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct TrackersFile {
    torrents: BTreeMap<String, TrackerEdits>,
}

pub struct TrackerStore {
    path: PathBuf,
    data: TrackersFile,
}

impl TrackerStore {
    pub fn load(session_dir: &Path) -> Self {
        let path = session_dir.join("fetcher-trackers.json");
        let data = std::fs::read(&path)
            .ok()
            .and_then(|b| serde_json::from_slice::<TrackersFile>(&b).ok())
            .unwrap_or_default();
        Self { path, data }
    }

    pub fn get(&self, id: &str) -> Option<&TrackerEdits> {
        self.data.torrents.get(id)
    }

    pub fn add(&mut self, id: &str, urls: &[String]) {
        let entry = self.data.torrents.entry(id.to_string()).or_default();
        for u in urls {
            entry.removed.retain(|r| r != u);
            if !entry.added.contains(u) {
                entry.added.push(u.clone());
            }
        }
    }

    pub fn remove_tracker(&mut self, id: &str, url: &str) {
        let entry = self.data.torrents.entry(id.to_string()).or_default();
        entry.added.retain(|a| a != url);
        if !entry.removed.iter().any(|r| r == url) {
            entry.removed.push(url.to_string());
        }
    }

    pub fn drop_torrent(&mut self, id: &str) {
        self.data.torrents.remove(id);
    }

    pub fn save(&self) {
        if let Ok(bytes) = serde_json::to_vec(&self.data) {
            let _ = write_atomic(&self.path, &bytes);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_and_merges_tracker_edits() {
        assert!(validate_tracker_url("udp://tracker.opentrackr.org:1337/announce").is_ok());
        assert!(validate_tracker_url("ftp://example.com").is_err());
        let edits = TrackerEdits {
            added: vec!["https://new.example/announce".into()],
            removed: vec!["udp://old.example:80/announce".into()],
        };
        let out = apply_edits(
            &[
                "udp://old.example:80/announce".into(),
                "udp://keep.example:6969/announce".into(),
            ],
            Some(&edits),
        );
        assert_eq!(
            out,
            vec![
                "https://new.example/announce".to_string(),
                "udp://keep.example:6969/announce".to_string(),
            ]
        );
    }
}

