use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::config::write_atomic;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FilePriority {
    First,
    Normal,
    Skip,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilePriorityEntry {
    pub index: u32,
    pub priority: FilePriority,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriorityPlan {
    pub included: HashSet<usize>,
    pub first: Vec<u32>,
}

pub fn plan_priorities(
    entries: &[FilePriorityEntry],
    valid: &[usize],
) -> Result<PriorityPlan, String> {
    let valid_set: HashSet<usize> = valid.iter().copied().collect();
    let mut chosen: HashMap<usize, FilePriority> = HashMap::new();
    for e in entries {
        let idx = e.index as usize;
        if !valid_set.contains(&idx) {
            return Err("One of the selected files isn't in this torrent.".to_string());
        }
        chosen.insert(idx, e.priority);
    }
    let prio_of = |i: usize| chosen.get(&i).copied().unwrap_or(FilePriority::Normal);
    let included: HashSet<usize> = valid
        .iter()
        .copied()
        .filter(|i| prio_of(*i) != FilePriority::Skip)
        .collect();
    if included.is_empty() {
        return Err("Pick at least one file to download.".to_string());
    }
    let mut first: Vec<u32> = valid
        .iter()
        .copied()
        .filter(|i| prio_of(*i) == FilePriority::First)
        .map(|i| i as u32)
        .collect();
    first.sort_unstable();
    Ok(PriorityPlan { included, first })
}

pub fn priority_of_file(index: u32, included: bool, first: &[u32]) -> FilePriority {
    if !included {
        FilePriority::Skip
    } else if first.binary_search(&index).is_ok() {
        FilePriority::First
    } else {
        FilePriority::Normal
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct PriorityFile {
    torrents: BTreeMap<String, Vec<u32>>,
}

pub struct PriorityStore {
    path: PathBuf,
    data: PriorityFile,
}

impl PriorityStore {
    pub fn load(session_dir: &Path) -> Self {
        let path = session_dir.join("fetcher-priorities.json");
        let data = std::fs::read(&path)
            .ok()
            .and_then(|b| serde_json::from_slice::<PriorityFile>(&b).ok())
            .unwrap_or_default();
        Self { path, data }
    }

    pub fn get(&self, id: &str) -> Vec<u32> {
        self.data.torrents.get(id).cloned().unwrap_or_default()
    }

    pub fn set(&mut self, id: &str, mut first: Vec<u32>) {
        first.sort_unstable();
        first.dedup();
        if first.is_empty() {
            self.data.torrents.remove(id);
        } else {
            self.data.torrents.insert(id.to_string(), first);
        }
    }

    pub fn remove(&mut self, id: &str) {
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
    fn rejects_skipping_all_files() {
        let entries = vec![FilePriorityEntry {
            index: 0,
            priority: FilePriority::Skip,
        }];
        assert!(plan_priorities(&entries, &[0]).is_err());
    }

    #[test]
    fn plans_first_and_normal_files() {
        let entries = vec![
            FilePriorityEntry {
                index: 0,
                priority: FilePriority::First,
            },
            FilePriorityEntry {
                index: 1,
                priority: FilePriority::Skip,
            },
            FilePriorityEntry {
                index: 2,
                priority: FilePriority::Normal,
            },
        ];
        let plan = plan_priorities(&entries, &[0, 1, 2]).unwrap();
        assert_eq!(plan.first, vec![0]);
        assert!(plan.included.contains(&0));
        assert!(!plan.included.contains(&1));
        assert!(plan.included.contains(&2));
    }
}

