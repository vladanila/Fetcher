use std::collections::{BTreeMap, HashMap, HashSet};
use std::net::{Ipv4Addr, Ipv6Addr};
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use librqbit::api::{Api, TorrentIdOrHash};
use librqbit::dht::{DhtPersistenceConfig, Id20};
use librqbit::limits::LimitsConfig;
use librqbit::{
    AddTorrent, AddTorrentOptions, AddTorrentResponse, ConnectionOptions, DhtSessionConfig,
    ListenerMode, ListenerOptions, ManagedTorrent, PeerConnectionOptions, Session, SessionOptions,
    SessionPersistenceConfig, TorrentStats, TorrentStatsState,
};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};

use crate::config::{save_settings, write_atomic, FetcherSettings};
use crate::error::{classify_error, ErrorInfo};
use crate::priority::{plan_priorities, priority_of_file, FilePriorityEntry, PriorityStore};
use crate::readiness::{file_readiness, have_piece};
use crate::scheduler::{
    derive_state, plan, uploaded_total, Action, RqState, SchedulerConfig, StateInputs,
    TorrentFacts, TorrentState, PAUSED_BY_USER,
};
use crate::search::types::MediaCategory;
use crate::simd::{downsample_bitfield, MATRIX_SIZE};
use crate::source::{infer_media_category, parse_source, Source};
use crate::streaming::StreamServer;
use crate::trackers::{validate_tracker_url, TrackerStore};

type Handle = Arc<ManagedTorrent>;

fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn nonzero_bps(v: u64) -> Option<NonZeroU32> {
    NonZeroU32::new(v.min(u64::from(u32::MAX)) as u32)
}

fn rq_state(stats: &TorrentStats) -> RqState {
    match stats.state {
        TorrentStatsState::Initializing { paused } => RqState::Initializing { paused },
        TorrentStatsState::Live => RqState::Live,
        TorrentStatsState::Paused => RqState::Paused,
        TorrentStatsState::Error => RqState::Error,
    }
}

#[derive(Debug, Clone)]
pub struct CompletedEvent {
    pub id: String,
    pub name: String,
    pub category: Option<MediaCategory>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TorrentSnapshot {
    pub id: String,
    pub name: String,
    pub state: TorrentState,
    pub paused_by: Option<String>,
    pub finished: bool,
    pub progress_bytes: u64,
    pub total_bytes: u64,
    pub included_bytes: u64,
    pub held_bytes: u64,
    pub uploaded_bytes: u64,
    pub down_bps: u64,
    pub up_bps: u64,
    pub peers_live: u32,
    pub peers_seen: Option<u32>,
    pub seeds_live: Option<u32>,
    pub eta_secs: i64,
    pub ratio: f64,
    pub seeding_secs: i64,
    pub added_at: i64,
    pub finished_at: i64,
    pub output_folder: String,
    pub error: Option<ErrorInfo>,
    pub down_limit_bps: u64,
    pub up_limit_bps: u64,
    pub main_file: Option<String>,
    pub resolving_secs: Option<i64>,
    pub stalled_secs: Option<i64>,
    pub category: Option<MediaCategory>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileDetail {
    pub index: u32,
    pub path: String,
    pub length: u64,
    pub progress_bytes: u64,
    pub included: bool,
    pub priority: crate::priority::FilePriority,
    pub stream_ready_bytes: u64,
    pub tail_ready: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PeerDetail {
    pub addr: String,
    pub client: String,
    pub down_bps: u64,
    pub up_bps: u64,
    pub progress: f64,
    pub state: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackerDetail {
    pub url: String,
    pub status: String,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TorrentDetail {
    pub snapshot: TorrentSnapshot,
    pub files: Vec<FileDetail>,
    pub peers: Vec<PeerDetail>,
    pub trackers: Vec<TrackerDetail>,
    pub piece_count: u32,
    pub piece_length: u32,
    pub magnet_uri: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TelemetryPayload {
    pub torrents: Vec<TorrentSnapshot>,
    pub total_down_bps: u64,
    pub total_up_bps: u64,
    pub stream_port: u16,
    pub dht_enabled: bool,
    pub listen_port: u16,
    pub default_folder: String,
    pub free_space_bytes: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    pub index: u32,
    pub path: String,
    pub length: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedMetadata {
    pub info_hash: String,
    pub name: String,
    pub total_bytes: u64,
    pub files: Vec<FileEntry>,
    pub suggested_category: MediaCategory,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddTorrentRequest {
    pub source: String,
    pub output_folder: Option<String>,
    pub category: Option<MediaCategory>,
    pub paused: bool,
    pub file_priorities: Option<Vec<FilePriorityEntry>>,
    pub down_limit_bps: Option<u64>,
    pub up_limit_bps: Option<u64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct TorrentMeta {
    added_at: i64,
    finished_at: i64,
    paused_by: Option<String>,
    queued: bool,
    seeding_ms: u64,
    uploaded_base: u64,
    last_uploaded_seen: u64,
    limits_waived: bool,
    down_limit_bps: u64,
    up_limit_bps: u64,
    category: Option<MediaCategory>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct MetaFile {
    torrents: BTreeMap<String, TorrentMeta>,
}

struct MetaStore {
    path: PathBuf,
    torrents: BTreeMap<String, TorrentMeta>,
    dirty: bool,
}

impl MetaStore {
    fn load(session_dir: &Path) -> Self {
        let path = session_dir.join("fetcher-meta.json");
        let torrents = std::fs::read(&path)
            .ok()
            .and_then(|b| serde_json::from_slice::<MetaFile>(&b).ok())
            .map(|m| m.torrents)
            .unwrap_or_default();
        Self {
            path,
            torrents,
            dirty: false,
        }
    }

    fn save(&mut self) {
        if !self.dirty {
            return;
        }
        let f = MetaFile {
            torrents: self.torrents.clone(),
        };
        if let Ok(bytes) = serde_json::to_vec(&f) {
            if write_atomic(&self.path, &bytes).is_ok() {
                self.dirty = false;
            }
        }
    }
}

pub struct FetcherEngine {
    pub data_dir: PathBuf,
    pub session_dir: PathBuf,
    pub session: Arc<Session>,
    pub api: Api,
    pub stream: StreamServer,
    pub settings: Mutex<FetcherSettings>,
    meta: Mutex<MetaStore>,
    priorities: Mutex<PriorityStore>,
    trackers: Mutex<TrackerStore>,
    peer_rates: Mutex<HashMap<String, (u64, u64, Instant)>>,
    last_tick: Mutex<Instant>,
}

impl FetcherEngine {
    pub async fn start(data_dir: PathBuf, settings: FetcherSettings) -> Result<Arc<Self>, String> {
        let session_dir = data_dir.join("session");
        std::fs::create_dir_all(&session_dir).map_err(|e| e.to_string())?;
        let dl_dir = PathBuf::from(&settings.download_folder);
        let _ = std::fs::create_dir_all(&dl_dir);

        let dht = if settings.enable_dht {
            Some(DhtSessionConfig {
                bootstrap_addrs: None,
                port: None,
                persistence: Some(DhtPersistenceConfig {
                    dump_interval: None,
                    config_filename: Some(session_dir.join("dht.json")),
                }),
            })
        } else {
            None
        };

        let opts = SessionOptions {
            dht,
            fastresume: true,
            persistence: Some(SessionPersistenceConfig::Json {
                folder: Some(session_dir.clone()),
            }),
            listen: Some(ListenerOptions {
                mode: if settings.proxy_url.as_deref().is_some_and(|p| !p.trim().is_empty()) {
                    ListenerMode::TcpOnly
                } else {
                    ListenerMode::TcpAndUtp
                },
                listen_addr: (Ipv6Addr::UNSPECIFIED, settings.listen_port).into(),
                enable_upnp_port_forwarding: settings.enable_upnp,
                ipv4_only: false,
                ..Default::default()
            }),
            connect: Some(ConnectionOptions {
                proxy_url: settings.proxy_url.clone(),
                enable_tcp: true,
                peer_opts: Some(PeerConnectionOptions {
                    connect_timeout: Some(Duration::from_secs(4)),
                    ..Default::default()
                }),
            }),
            ratelimits: LimitsConfig {
                download_bps: nonzero_bps(settings.download_limit_bps),
                upload_bps: nonzero_bps(settings.upload_limit_bps),
            },
            peer_limit: if settings.max_connections_per_torrent > 0 {
                Some(settings.max_connections_per_torrent as usize)
            } else {
                None
            },
            disable_local_service_discovery: !settings.enable_lsd,
            ..Default::default()
        };

        let session = match Session::new_with_opts(dl_dir.clone(), opts).await {
            Ok(s) => s,
            Err(_) => {
                // Fallback to IPv4 random port if dualstack or port is busy
                let fallback_opts = SessionOptions {
                    fastresume: true,
                    persistence: Some(SessionPersistenceConfig::Json {
                        folder: Some(session_dir.clone()),
                    }),
                    listen: Some(ListenerOptions {
                        mode: ListenerMode::TcpAndUtp,
                        listen_addr: (Ipv4Addr::UNSPECIFIED, 0).into(),
                        enable_upnp_port_forwarding: settings.enable_upnp,
                        ipv4_only: true,
                        ..Default::default()
                    }),
                    ipv4_only: true,
                    ..Default::default()
                };
                Session::new_with_opts(dl_dir, fallback_opts)
                    .await
                    .map_err(|e| format!("Failed to start torrent engine: {e:#}"))?
            }
        };

        let stream = StreamServer::start(session.clone())
            .await
            .map_err(|e| format!("Failed to start stream server: {e}"))?;

        let api = Api::new(session.clone(), None);
        let meta = MetaStore::load(&session_dir);
        let priorities = PriorityStore::load(&session_dir);
        let trackers = TrackerStore::load(&session_dir);

        Ok(Arc::new(Self {
            data_dir,
            session_dir,
            session,
            api,
            stream,
            settings: Mutex::new(settings),
            meta: Mutex::new(meta),
            priorities: Mutex::new(priorities),
            trackers: Mutex::new(trackers),
            peer_rates: Mutex::new(HashMap::new()),
            last_tick: Mutex::new(Instant::now()),
        }))
    }

    fn handles(&self) -> Vec<Handle> {
        self.session
            .with_torrents(|it| it.map(|(_, h)| h.clone()).collect())
    }

    fn find(&self, id: &str) -> Result<Handle, String> {
        let hash = Id20::from_str(id.trim()).map_err(|_| "Invalid torrent id".to_string())?;
        self.session
            .get(TorrentIdOrHash::Hash(hash))
            .ok_or_else(|| "Torrent not found".to_string())
    }

    pub async fn tick(&self) -> Vec<CompletedEvent> {
        let now_inst = Instant::now();
        let delta = {
            let mut last = self.last_tick.lock();
            let d = now_inst.saturating_duration_since(*last).min(Duration::from_secs(5));
            *last = now_inst;
            d
        };

        let handles = self.handles();
        let cfg = {
            let s = self.settings.lock();
            SchedulerConfig {
                max_active_downloads: s.max_active_downloads,
                max_active_seeds: s.max_active_seeds,
                seed_ratio_limit: s.seed_ratio_limit,
                seed_time_limit_mins: s.seed_time_limit_mins,
            }
        };

        let mut facts = Vec::with_capacity(handles.len());
        let mut completed = Vec::new();
        {
            let mut meta = self.meta.lock();
            let now = now_secs();
            let mut dirty = false;
            for h in &handles {
                let id = h.info_hash().as_string();
                let stats = h.stats();
                let rq = rq_state(&stats);
                let finished = stats.finished && (stats.total_bytes > 0);
                let running = matches!(
                    rq,
                    RqState::Live | RqState::Initializing { paused: false }
                );
                let display_name = h.name().unwrap_or_else(|| "Unnamed torrent".to_string());
                let existed = meta.torrents.contains_key(&id);
                let m = meta.torrents.entry(id.clone()).or_insert_with(|| TorrentMeta {
                    added_at: now,
                    finished_at: if finished { now } else { 0 },
                    category: Some(infer_media_category(&display_name)),
                    ..Default::default()
                });

                let (uploaded, new_base, new_last) =
                    uploaded_total(m.uploaded_base, m.last_uploaded_seen, stats.uploaded_bytes);
                if new_base != m.uploaded_base || new_last != m.last_uploaded_seen {
                    m.uploaded_base = new_base;
                    m.last_uploaded_seen = new_last;
                    dirty = true;
                }
                if finished && m.finished_at == 0 {
                    m.finished_at = now;
                    dirty = true;
                    if existed {
                        completed.push(CompletedEvent {
                            id: id.clone(),
                            name: display_name,
                            category: m.category,
                        });
                    }
                }
                if finished && rq == RqState::Live {
                    m.seeding_ms = m.seeding_ms.saturating_add(delta.as_millis() as u64);
                    dirty = true;
                }
                let denom = stats.progress_bytes.max(1);
                let ratio = uploaded as f64 / denom as f64;
                facts.push(TorrentFacts {
                    id,
                    added_at: m.added_at,
                    finished,
                    running,
                    paused_by: m.paused_by.clone(),
                    queued: m.queued,
                    errored: rq == RqState::Error,
                    ratio,
                    seeding_secs: (m.seeding_ms / 1000) as i64,
                    limits_waived: m.limits_waived,
                    health: None,
                });
            }
            if dirty {
                meta.dirty = true;
            }
        }

        let actions = plan(&facts, &cfg);
        for action in actions {
            match action {
                Action::Pause { id, reason } => {
                    if let Ok(h) = self.find(&id) {
                        let _ = self.session.pause(&h).await;
                        let mut meta = self.meta.lock();
                        if let Some(m) = meta.torrents.get_mut(&id) {
                            m.paused_by = Some(reason);
                            m.queued = false;
                            meta.dirty = true;
                        }
                    }
                }
                Action::Queue { id } => {
                    if let Ok(h) = self.find(&id) {
                        let _ = self.session.pause(&h).await;
                        let mut meta = self.meta.lock();
                        if let Some(m) = meta.torrents.get_mut(&id) {
                            m.paused_by = None;
                            m.queued = true;
                            meta.dirty = true;
                        }
                    }
                }
                Action::Park { id } => {
                    if let Ok(h) = self.find(&id) {
                        let _ = self.session.pause(&h).await;
                        let mut meta = self.meta.lock();
                        if let Some(m) = meta.torrents.get_mut(&id) {
                            m.paused_by = None;
                            m.queued = false;
                            meta.dirty = true;
                        }
                    }
                }
                Action::Resume { id } => {
                    if let Ok(h) = self.find(&id) {
                        let _ = self.session.unpause(&h).await;
                        let mut meta = self.meta.lock();
                        if let Some(m) = meta.torrents.get_mut(&id) {
                            m.paused_by = None;
                            m.queued = false;
                            meta.dirty = true;
                        }
                    }
                }
            }
        }

        self.meta.lock().save();
        completed
    }

    pub fn telemetry(&self) -> TelemetryPayload {
        let handles = self.handles();
        let meta = self.meta.lock();
        let settings = self.settings.lock().clone();
        let mut torrents = Vec::with_capacity(handles.len());
        let mut total_down_bps = 0u64;
        let mut total_up_bps = 0u64;

        for h in &handles {
            let id = h.info_hash().as_string();
            let stats = h.stats();
            let m = meta.torrents.get(&id).cloned().unwrap_or_default();
            let snap = self.build_snapshot(&id, h, &m, &stats);
            total_down_bps = total_down_bps.saturating_add(snap.down_bps);
            total_up_bps = total_up_bps.saturating_add(snap.up_bps);
            torrents.push(snap);
        }
        torrents.sort_by(|a, b| b.added_at.cmp(&a.added_at).then_with(|| a.id.cmp(&b.id)));

        let free_space_bytes = fs2::available_space(Path::new(&settings.download_folder)).ok();

        TelemetryPayload {
            torrents,
            total_down_bps,
            total_up_bps,
            stream_port: self.stream.port,
            dht_enabled: settings.enable_dht,
            listen_port: self
                .session
                .listen_addr()
                .map(|a| a.port())
                .unwrap_or(settings.listen_port),
            default_folder: settings.download_folder,
            free_space_bytes,
        }
    }

    fn build_snapshot(
        &self,
        id: &str,
        h: &Handle,
        m: &TorrentMeta,
        stats: &TorrentStats,
    ) -> TorrentSnapshot {
        let rq = rq_state(stats);
        let finished = stats.finished && stats.total_bytes > 0;
        let error = if rq == RqState::Error {
            Some(classify_error(stats.error.as_deref().unwrap_or("Error")))
        } else {
            None
        };
        let state = derive_state(StateInputs {
            rq,
            finished,
            paused_by: m.paused_by.as_deref(),
            queued: m.queued,
            has_error: error.is_some(),
        });

        let (down_bps, up_bps, peers_live, peers_seen, seeds_live) = match &stats.live {
            Some(l) => (
                l.download_speed.as_bytes(),
                l.upload_speed.as_bytes(),
                l.snapshot.peer_stats.live,
                Some(l.snapshot.peer_stats.seen),
                Some(l.snapshot.peer_stats.live_seeders),
            ),
            None => (0, 0, 0, None, None),
        };

        let only: Option<HashSet<usize>> = h.only_files().map(|o| o.into_iter().collect());
        let (included_bytes, progress_bytes, held_bytes, main_file) = h
            .with_metadata(|md| {
                let mut inc = 0u64;
                let mut prog = 0u64;
                let mut held = 0u64;
                let mut largest: Option<(String, u64)> = None;
                for (i, fi) in md.file_infos.iter().enumerate() {
                    if fi.attrs.padding {
                        continue;
                    }
                    let have = stats.file_progress.get(i).copied().unwrap_or(0).min(fi.len);
                    held = held.saturating_add(have);
                    let is_inc = only.as_ref().is_none_or(|s| s.contains(&i));
                    if is_inc {
                        inc = inc.saturating_add(fi.len);
                        prog = prog.saturating_add(have);
                        if largest.as_ref().is_none_or(|(_, l)| fi.len > *l) {
                            if let Some(fname) = fi.relative_filename.file_name() {
                                largest = Some((fname.to_string_lossy().into_owned(), fi.len));
                            }
                        }
                    }
                }
                (inc, prog, held, largest.map(|(n, _)| n))
            })
            .unwrap_or((
                stats.total_bytes,
                stats.progress_bytes.min(stats.total_bytes),
                stats.progress_bytes,
                None,
            ));

        let remaining = included_bytes.saturating_sub(progress_bytes);
        let eta_secs = if finished || down_bps == 0 || remaining == 0 {
            -1
        } else {
            (remaining / down_bps) as i64
        };
        let (uploaded, _, _) =
            uploaded_total(m.uploaded_base, m.last_uploaded_seen, stats.uploaded_bytes);
        let ratio = if progress_bytes == 0 {
            0.0
        } else {
            uploaded as f64 / progress_bytes as f64
        };

        TorrentSnapshot {
            id: id.to_string(),
            name: h.name().unwrap_or_else(|| "Unnamed torrent".to_string()),
            state,
            paused_by: m.paused_by.clone(),
            finished,
            progress_bytes,
            total_bytes: stats.total_bytes,
            included_bytes,
            held_bytes,
            uploaded_bytes: uploaded,
            down_bps,
            up_bps,
            peers_live,
            peers_seen,
            seeds_live,
            eta_secs,
            ratio,
            seeding_secs: (m.seeding_ms / 1000) as i64,
            added_at: m.added_at,
            finished_at: m.finished_at,
            output_folder: h.output_folder().to_string_lossy().into_owned(),
            error,
            down_limit_bps: m.down_limit_bps,
            up_limit_bps: m.up_limit_bps,
            main_file,
            resolving_secs: None,
            stalled_secs: None,
            category: m.category,
        }
    }

    pub async fn resolve_metadata(&self, raw: &str) -> Result<ResolvedMetadata, String> {
        let add = source_to_add_torrent(raw)?;
        let opts = AddTorrentOptions {
            list_only: true,
            ..Default::default()
        };
        let res = tokio::time::timeout(
            Duration::from_secs(45),
            self.session.add_torrent(add, Some(opts)),
        )
        .await
        .map_err(|_| "Timed out waiting for metadata from peers.".to_string())?
        .map_err(|e| format!("Failed to read torrent: {e:#}"))?;

        match res {
            AddTorrentResponse::ListOnly(r) => {
                let name = r
                    .info
                    .name()
                    .map(|n| n.into_owned())
                    .unwrap_or_else(|| "Unnamed torrent".to_string());
                let files: Vec<FileEntry> = r
                    .info
                    .iter_file_details()
                    .enumerate()
                    .filter(|(_, d)| !d.attrs().padding)
                    .map(|(i, d)| FileEntry {
                        index: i as u32,
                        path: d.filename.to_string(),
                        length: d.len,
                    })
                    .collect();
                let suggested_category = infer_media_category(&name);
                Ok(ResolvedMetadata {
                    info_hash: r.info_hash.as_string(),
                    name,
                    total_bytes: r.info.lengths().total_length(),
                    files,
                    suggested_category,
                })
            }
            _ => Err("Unexpected response while inspecting torrent.".to_string()),
        }
    }

    pub async fn add_torrent(&self, req: AddTorrentRequest) -> Result<String, String> {
        let add = source_to_add_torrent(&req.source)?;

        let settings = self.settings.lock().clone();
        let base_dir = req
            .output_folder
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                let root = PathBuf::from(&settings.download_folder);
                if settings.sort_movies_and_anime_folders {
                    match req.category {
                        Some(MediaCategory::Movies) => root.join(&settings.movies_folder_name),
                        Some(MediaCategory::Tv) => root.join(&settings.tv_folder_name),
                        Some(MediaCategory::Anime) => root.join(&settings.anime_folder_name),
                        _ => root,
                    }
                } else {
                    root
                }
            });
        let _ = std::fs::create_dir_all(&base_dir);

        let mut only_files: Option<Vec<usize>> = None;
        let mut first_indices: Vec<u32> = Vec::new();
        if let Some(entries) = &req.file_priorities {
            let valid: Vec<usize> = entries.iter().map(|e| e.index as usize).collect();
            let plan = plan_priorities(entries, &valid)?;
            only_files = Some(plan.included.into_iter().collect());
            first_indices = plan.first;
        }

        let opts = AddTorrentOptions {
            paused: req.paused,
            overwrite: true,
            only_files,
            output_folder: Some(base_dir.to_string_lossy().into_owned()),
            ratelimits: LimitsConfig {
                download_bps: req.down_limit_bps.and_then(nonzero_bps),
                upload_bps: req.up_limit_bps.and_then(nonzero_bps),
            },
            ..Default::default()
        };

        let resp = self
            .session
            .add_torrent(add, Some(opts))
            .await
            .map_err(|e| format!("Couldn't add torrent: {e:#}"))?;

        match resp {
            AddTorrentResponse::Added(_, handle) => {
                let id = handle.info_hash().as_string();
                let name = handle.name().unwrap_or_default();
                let cat = req
                    .category
                    .filter(|c| *c != MediaCategory::All)
                    .or_else(|| {
                        let inf = infer_media_category(&name);
                        (inf != MediaCategory::All).then_some(inf)
                    });
                {
                    let mut meta = self.meta.lock();
                    meta.torrents.insert(
                        id.clone(),
                        TorrentMeta {
                            added_at: now_secs(),
                            paused_by: req.paused.then(|| PAUSED_BY_USER.to_string()),
                            queued: !req.paused,
                            down_limit_bps: req.down_limit_bps.unwrap_or(0),
                            up_limit_bps: req.up_limit_bps.unwrap_or(0),
                            category: cat,
                            ..Default::default()
                        },
                    );
                    meta.dirty = true;
                    meta.save();
                }
                if !first_indices.is_empty() {
                    let mut prio = self.priorities.lock();
                    prio.set(&id, first_indices);
                    prio.save();
                }
                Ok(id)
            }
            AddTorrentResponse::AlreadyManaged(_, handle) => {
                Err(format!("Already in queue: {}", handle.name().unwrap_or_default()))
            }
            AddTorrentResponse::ListOnly(_) => Err("Torrent added as list-only".into()),
        }
    }

    pub fn detail(&self, id: &str) -> Result<TorrentDetail, String> {
        let id = id.trim().to_ascii_lowercase();
        let h = self.find(&id)?;
        let stats = h.stats();
        let m = self
            .meta
            .lock()
            .torrents
            .get(&id)
            .cloned()
            .unwrap_or_default();
        let snapshot = self.build_snapshot(&id, &h, &m, &stats);

        let only = h.only_files();
        let first = self.priorities.lock().get(&id);
        let hash = h.info_hash();
        let have_raw: Vec<u8> = self
            .api
            .api_dump_haves(TorrentIdOrHash::Hash(hash))
            .map(|(bf, _)| bf.as_raw_slice().to_vec())
            .unwrap_or_default();

        let files: Vec<FileDetail> = h
            .with_metadata(|md| {
                let piece_length = md.lengths().default_piece_length() as u64;
                md.file_infos
                    .iter()
                    .enumerate()
                    .filter(|(_, fi)| !fi.attrs.padding)
                    .map(|(i, fi)| {
                        let included = only.as_ref().is_none_or(|o| o.contains(&i));
                        let ready =
                            file_readiness(fi.offset_in_torrent, fi.len, piece_length, |p| {
                                have_piece(&have_raw, p)
                            });
                        FileDetail {
                            index: i as u32,
                            path: fi.relative_filename.to_string_lossy().into_owned(),
                            length: fi.len,
                            progress_bytes: stats.file_progress.get(i).copied().unwrap_or(0),
                            included,
                            priority: priority_of_file(i as u32, included, &first),
                            stream_ready_bytes: ready.stream_ready_bytes,
                            tail_ready: ready.tail_ready,
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();

        let (piece_count, piece_length) = h
            .with_metadata(|md| {
                (
                    md.lengths().total_pieces(),
                    md.lengths().default_piece_length(),
                )
            })
            .unwrap_or((0, 0));

        let base_trackers: Vec<String> = h
            .shared()
            .trackers
            .iter()
            .map(|u| u.to_string())
            .collect();
        let merged_trackers = {
            let tr_store = self.trackers.lock();
            crate::trackers::apply_edits(&base_trackers, tr_store.get(&id))
        };
        let trackers: Vec<TrackerDetail> = merged_trackers
            .into_iter()
            .map(|url| TrackerDetail {
                url,
                status: "active".to_string(),
                message: None,
            })
            .collect();

        let mut peers = Vec::new();
        if let Ok(ps) = self
            .api
            .api_peer_stats(TorrentIdOrHash::Hash(hash), Default::default())
        {
            let now = Instant::now();
            let mut cache = self.peer_rates.lock();
            for (addr, p) in ps.peers.iter() {
                let key = format!("{id}|{addr}");
                let fetched = p.counters.fetched_bytes;
                let uploaded = p.counters.uploaded_bytes;
                let (down_bps, up_bps) = match cache.get(&key) {
                    Some((pf, pu, at)) => {
                        let dt = now.duration_since(*at).as_secs_f64();
                        if dt >= 0.2 {
                            (
                                (fetched.saturating_sub(*pf) as f64 / dt) as u64,
                                (uploaded.saturating_sub(*pu) as f64 / dt) as u64,
                            )
                        } else {
                            (0, 0)
                        }
                    }
                    None => (0, 0),
                };
                cache.insert(key, (fetched, uploaded, now));
                peers.push(PeerDetail {
                    addr: addr.to_string(),
                    client: p
                        .client_name
                        .clone()
                        .unwrap_or_else(|| "Unknown".to_string()),
                    down_bps,
                    up_bps,
                    progress: 0.0,
                    state: p.state.to_string(),
                });
            }
            peers.sort_by(|a, b| b.down_bps.cmp(&a.down_bps).then_with(|| a.addr.cmp(&b.addr)));
            peers.truncate(100);
        }

        let mut magnet_uri = format!(
            "magnet:?xt=urn:btih:{}&dn={}",
            id,
            crate::search::parse::url_encode(&snapshot.name)
        );
        for tr in &trackers {
            magnet_uri.push_str("&tr=");
            magnet_uri.push_str(&crate::search::parse::url_encode(&tr.url));
        }

        Ok(TorrentDetail {
            snapshot,
            files,
            peers,
            trackers,
            piece_count,
            piece_length,
            magnet_uri,
        })
    }

    pub fn piece_bitfield(&self, id: &str) -> Result<Vec<u8>, String> {
        let h = self.find(id)?;
        let mut out = [0u8; MATRIX_SIZE];
        if let Ok((bf, total)) = self.api.api_dump_haves(TorrentIdOrHash::Hash(h.info_hash())) {
            downsample_bitfield(bf.as_raw_slice(), total as usize, &mut out);
        }
        Ok(out.to_vec())
    }

    pub async fn pause(&self, id: &str) -> Result<(), String> {
        let id = id.trim().to_ascii_lowercase();
        let h = self.find(&id)?;
        self.session.pause(&h).await.map_err(|e| format!("{e:#}"))?;
        let mut meta = self.meta.lock();
        let entry = meta.torrents.entry(id).or_default();
        entry.paused_by = Some(PAUSED_BY_USER.to_string());
        entry.queued = false;
        meta.dirty = true;
        meta.save();
        Ok(())
    }

    pub async fn resume(&self, id: &str) -> Result<(), String> {
        let id = id.trim().to_ascii_lowercase();
        let h = self.find(&id)?;
        {
            let mut meta = self.meta.lock();
            let entry = meta.torrents.entry(id).or_default();
            if entry.paused_by.as_deref() == Some(crate::scheduler::PAUSED_BY_SEED_LIMIT) {
                entry.limits_waived = true;
            }
            entry.paused_by = None;
            entry.queued = true;
            meta.dirty = true;
            meta.save();
        }
        self.session.unpause(&h).await.map_err(|e| format!("{e:#}"))?;
        Ok(())
    }

    pub async fn pause_all(&self) -> Result<(), String> {
        for h in self.handles() {
            let id = h.info_hash().as_string();
            let _ = self.pause(&id).await;
        }
        Ok(())
    }

    pub async fn resume_all(&self) -> Result<(), String> {
        for h in self.handles() {
            let id = h.info_hash().as_string();
            let _ = self.resume(&id).await;
        }
        Ok(())
    }

    pub async fn delete(&self, id: &str, delete_files: bool) -> Result<(), String> {
        let id = id.trim().to_ascii_lowercase();
        let hash = Id20::from_str(&id).map_err(|_| "Invalid torrent id".to_string())?;
        self.session
            .delete(TorrentIdOrHash::Hash(hash), delete_files)
            .await
            .map_err(|e| format!("Failed to delete torrent: {e:#}"))?;
        {
            let mut meta = self.meta.lock();
            meta.torrents.remove(&id);
            meta.dirty = true;
            meta.save();
        }
        {
            let mut p = self.priorities.lock();
            p.remove(&id);
            p.save();
        }
        {
            let mut tr = self.trackers.lock();
            tr.drop_torrent(&id);
            tr.save();
        }
        Ok(())
    }

    pub async fn set_file_priorities(
        &self,
        id: &str,
        entries: Vec<FilePriorityEntry>,
    ) -> Result<(), String> {
        let id = id.trim().to_ascii_lowercase();
        let h = self.find(&id)?;
        let valid: Vec<usize> = h
            .with_metadata(|md| {
                md.file_infos
                    .iter()
                    .enumerate()
                    .filter(|(_, fi)| !fi.attrs.padding)
                    .map(|(i, _)| i)
                    .collect()
            })
            .map_err(|e| format!("{e:#}"))?;

        let current_only: HashSet<usize> = h
            .only_files()
            .map(|o| o.into_iter().collect())
            .unwrap_or_else(|| valid.iter().copied().collect());
        let first_now = self.priorities.lock().get(&id);
        let mut full_entries: Vec<FilePriorityEntry> = valid
            .iter()
            .map(|&idx| FilePriorityEntry {
                index: idx as u32,
                priority: priority_of_file(idx as u32, current_only.contains(&idx), &first_now),
            })
            .collect();
        for e in entries {
            if let Some(slot) = full_entries.iter_mut().find(|x| x.index == e.index) {
                slot.priority = e.priority;
            }
        }
        let plan = plan_priorities(&full_entries, &valid)?;
        self.session
            .update_only_files(&h, &plan.included)
            .await
            .map_err(|e| format!("Failed to update file selection: {e:#}"))?;
        let mut prio = self.priorities.lock();
        prio.set(&id, plan.first);
        prio.save();
        Ok(())
    }

    pub fn set_torrent_limits(&self, id: &str, down_bps: u64, up_bps: u64) -> Result<(), String> {
        let id = id.trim().to_ascii_lowercase();
        let _ = self.find(&id)?;
        let mut meta = self.meta.lock();
        let m = meta.torrents.entry(id).or_default();
        m.down_limit_bps = down_bps;
        m.up_limit_bps = up_bps;
        meta.dirty = true;
        meta.save();
        Ok(())
    }

    pub fn add_trackers(&self, id: &str, urls: Vec<String>) -> Result<usize, String> {
        let id = id.trim().to_ascii_lowercase();
        let _ = self.find(&id)?;
        let mut valid = Vec::new();
        for u in urls {
            valid.push(validate_tracker_url(&u)?);
        }
        let count = valid.len();
        let mut tr = self.trackers.lock();
        tr.add(&id, &valid);
        tr.save();
        Ok(count)
    }

    pub fn remove_tracker(&self, id: &str, url: String) -> Result<(), String> {
        let id = id.trim().to_ascii_lowercase();
        let _ = self.find(&id)?;
        let mut tr = self.trackers.lock();
        tr.remove_tracker(&id, &url);
        tr.save();
        Ok(())
    }

    pub async fn reannounce(&self, id: &str) -> Result<(), String> {
        let h = self.find(id)?;
        let was_paused = rq_state(&h.stats()) == RqState::Paused;
        if !was_paused {
            self.session.pause(&h).await.map_err(|e| format!("{e:#}"))?;
            self.session.unpause(&h).await.map_err(|e| format!("{e:#}"))?;
        }
        Ok(())
    }

    pub fn stream_url(&self, id: &str, file_index: u32) -> Result<String, String> {
        let id = id.trim().to_ascii_lowercase();
        let h = self.find(&id)?;
        let included = h
            .only_files()
            .is_none_or(|o| o.contains(&(file_index as usize)));
        if !included {
            return Err("Include this file before playing it.".to_string());
        }
        Ok(self.stream.url(&id, file_index))
    }

    pub fn update_settings(&self, next: FetcherSettings) -> Result<FetcherSettings, String> {
        self.session
            .ratelimits
            .set_download_bps(nonzero_bps(next.download_limit_bps));
        self.session
            .ratelimits
            .set_upload_bps(nonzero_bps(next.upload_limit_bps));
        save_settings(&self.data_dir, &next).map_err(|e| e.to_string())?;
        *self.settings.lock() = next.clone();
        Ok(next)
    }
}

fn normalized_magnet_or_url(raw: &str) -> Result<Option<String>, String> {
    match parse_source(raw)? {
        Source::Magnet(info) => {
            let trimmed = raw.trim();
            if trimmed.to_ascii_lowercase().starts_with("magnet:") {
                Ok(Some(trimmed.to_string()))
            } else {
                Ok(Some(format!("magnet:?xt=urn:btih:{}", info.info_hash)))
            }
        }
        Source::Url(url) => Ok(Some(url)),
        Source::File(_) => Ok(None),
    }
}

fn source_to_add_torrent(raw: &str) -> Result<AddTorrent<'static>, String> {
    if let Some(url) = normalized_magnet_or_url(raw)? {
        return Ok(AddTorrent::from_url(url));
    }
    match parse_source(raw)? {
        Source::File(path) => {
            let bytes =
                std::fs::read(&path).map_err(|e| format!("Couldn't open .torrent file: {e}"))?;
            Ok(AddTorrent::from_bytes(bytes))
        }
        _ => unreachable!(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_bare_info_hash_into_magnet() {
        let hex = "0123456789abcdef0123456789abcdef01234567";
        let out = normalized_magnet_or_url(hex).unwrap().unwrap();
        assert_eq!(out, format!("magnet:?xt=urn:btih:{hex}"));

        let full = format!("magnet:?xt=urn:btih:{hex}&dn=Example");
        assert_eq!(normalized_magnet_or_url(&full).unwrap().unwrap(), full);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn engine_starts_and_reports_telemetry() {
        let base = std::env::temp_dir().join(format!(
            "fetcher-engine-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&base);
        let dl = base.join("downloads");
        let settings = FetcherSettings {
            download_folder: dl.to_string_lossy().into_owned(),
            listen_port: 0,
            enable_dht: false,
            enable_upnp: false,
            enable_lsd: false,
            ..FetcherSettings::default()
        };

        let engine = FetcherEngine::start(base.clone(), settings)
            .await
            .expect("FetcherEngine::start failed");
        let completed = engine.tick().await;
        assert!(completed.is_empty());
        let payload = engine.telemetry();
        assert_eq!(payload.torrents.len(), 0);
        assert!(payload.stream_port > 0);
        assert!(payload.listen_port > 0);

        let current = engine.settings.lock().clone();
        let updated = engine
            .update_settings(FetcherSettings {
                download_limit_bps: 1_048_576,
                ..current
            })
            .expect("update_settings failed");
        assert_eq!(updated.download_limit_bps, 1_048_576);

        drop(engine);
        let _ = std::fs::remove_dir_all(&base);
    }
}
