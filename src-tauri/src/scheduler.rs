use serde::{Deserialize, Serialize};

pub const PAUSED_BY_USER: &str = "user";
pub const PAUSED_BY_SEED_LIMIT: &str = "seed_limit";
pub const HEALTH_NO_PEERS: &str = "no_peers";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TorrentState {
    Initializing,
    Queued,
    Downloading,
    Seeding,
    Paused,
    Checking,
    Error,
    Completed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RqState {
    Initializing { paused: bool },
    Live,
    Paused,
    Error,
}

#[derive(Debug, Clone, Copy)]
pub struct StateInputs<'a> {
    pub rq: RqState,
    pub finished: bool,
    pub paused_by: Option<&'a str>,
    pub queued: bool,
    pub has_error: bool,
}

pub fn derive_state(i: StateInputs<'_>) -> TorrentState {
    if i.has_error {
        return TorrentState::Error;
    }
    if i.queued && !i.finished {
        return TorrentState::Queued;
    }
    if let Some(by) = i.paused_by {
        return if by == PAUSED_BY_SEED_LIMIT {
            TorrentState::Completed
        } else {
            TorrentState::Paused
        };
    }
    match i.rq {
        RqState::Error => TorrentState::Error,
        RqState::Initializing { paused: false } => TorrentState::Checking,
        RqState::Initializing { paused: true } | RqState::Paused => {
            if i.finished {
                TorrentState::Completed
            } else {
                TorrentState::Paused
            }
        }
        RqState::Live => {
            if i.finished {
                TorrentState::Seeding
            } else {
                TorrentState::Downloading
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct SchedulerConfig {
    pub max_active_downloads: u32,
    pub max_active_seeds: u32,
    pub seed_ratio_limit: f64,
    pub seed_time_limit_mins: u32,
}

#[derive(Debug, Clone)]
pub struct TorrentFacts {
    pub id: String,
    pub added_at: i64,
    pub finished: bool,
    pub running: bool,
    pub paused_by: Option<String>,
    pub queued: bool,
    pub errored: bool,
    pub ratio: f64,
    pub seeding_secs: i64,
    pub limits_waived: bool,
    pub health: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Pause { id: String, reason: String },
    Queue { id: String },
    Park { id: String },
    Resume { id: String },
}

fn seed_limit_hit(f: &TorrentFacts, cfg: &SchedulerConfig) -> bool {
    if !f.finished || f.limits_waived {
        return false;
    }
    let by_ratio = cfg.seed_ratio_limit > 0.0 && f.ratio >= cfg.seed_ratio_limit;
    let by_time =
        cfg.seed_time_limit_mins > 0 && f.seeding_secs >= i64::from(cfg.seed_time_limit_mins) * 60;
    by_ratio || by_time
}

pub fn plan(facts: &[TorrentFacts], cfg: &SchedulerConfig) -> Vec<Action> {
    let mut actions = Vec::new();
    let mut remaining: Vec<&TorrentFacts> = Vec::new();

    for f in facts.iter().filter(|f| !f.errored) {
        if let Some(tag) = f.health.as_deref() {
            let user_or_limit = matches!(
                f.paused_by.as_deref(),
                Some(PAUSED_BY_USER) | Some(PAUSED_BY_SEED_LIMIT)
            );
            let already = f.paused_by.as_deref() == Some(tag) && !f.running;
            if !user_or_limit && !already {
                actions.push(Action::Pause {
                    id: f.id.clone(),
                    reason: tag.to_string(),
                });
            }
            continue;
        }
        if matches!(
            f.paused_by.as_deref(),
            Some(PAUSED_BY_USER) | Some(PAUSED_BY_SEED_LIMIT)
        ) {
            continue;
        }
        if seed_limit_hit(f, cfg) {
            actions.push(Action::Pause {
                id: f.id.clone(),
                reason: PAUSED_BY_SEED_LIMIT.to_string(),
            });
        } else {
            remaining.push(f);
        }
    }

    for (want_finished, max) in [
        (false, cfg.max_active_downloads),
        (true, cfg.max_active_seeds),
    ] {
        let mut group: Vec<&TorrentFacts> = remaining
            .iter()
            .copied()
            .filter(|f| f.finished == want_finished)
            .collect();
        group.sort_by(|a, b| a.added_at.cmp(&b.added_at).then_with(|| a.id.cmp(&b.id)));
        for (idx, f) in group.into_iter().enumerate() {
            let has_slot = max == 0 || idx < max as usize;
            if has_slot {
                if !f.running || f.queued || f.paused_by.is_some() {
                    actions.push(Action::Resume { id: f.id.clone() });
                }
            } else if want_finished {
                if f.running || f.queued || f.paused_by.is_some() {
                    actions.push(Action::Park { id: f.id.clone() });
                }
            } else if f.running || !f.queued || f.paused_by.is_some() {
                actions.push(Action::Queue { id: f.id.clone() });
            }
        }
    }

    actions
}

pub fn uploaded_total(base: u64, last_seen: u64, current: u64) -> (u64, u64, u64) {
    let base = if current < last_seen {
        base.saturating_add(last_seen)
    } else {
        base
    };
    (base.saturating_add(current), base, current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_orders_by_added_at() {
        let mk = |id: &str, added_at: i64| TorrentFacts {
            id: id.to_string(),
            added_at,
            finished: false,
            running: true,
            paused_by: None,
            queued: false,
            errored: false,
            ratio: 0.0,
            seeding_secs: 0,
            limits_waived: false,
            health: None,
        };
        let cfg = SchedulerConfig {
            max_active_downloads: 1,
            max_active_seeds: 1,
            seed_ratio_limit: 0.0,
            seed_time_limit_mins: 0,
        };
        let actions = plan(&[mk("a", 10), mk("b", 20)], &cfg);
        assert_eq!(actions, vec![Action::Queue { id: "b".to_string() }]);
    }
}
