pub mod config;
pub mod engine;
pub mod error;
pub mod priority;
pub mod readiness;
pub mod scheduler;
pub mod search;
pub mod simd;
pub mod source;
pub mod streaming;
pub mod trackers;

use std::collections::VecDeque;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use tauri::menu::{MenuBuilder, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
use tauri_plugin_deep_link::DeepLinkExt;
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

use config::{load_settings, FetcherSettings};
use engine::{
    AddTorrentRequest, CompletedEvent, FetcherEngine, ResolvedMetadata, TelemetryPayload,
    TorrentDetail,
};
use priority::FilePriorityEntry;
use search::types::{MediaCategory, ProviderMeta, SearchResponse, SearchResult, SearchSortKey};

struct AppState {
    engine: Arc<FetcherEngine>,
    pending_sources: Mutex<VecDeque<String>>,
    recent_opens: Mutex<VecDeque<(String, Instant)>>,
    quitting: AtomicBool,
}

const MAX_PENDING_SOURCES: usize = 64;
const OPEN_DEDUP_WINDOW: Duration = Duration::from_millis(1500);

fn normalize_open_target(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.starts_with('-') {
        return None;
    }
    if trimmed.to_ascii_lowercase().starts_with("magnet:") {
        return Some(trimmed.to_string());
    }
    if trimmed.to_ascii_lowercase().starts_with("file://") {
        if let Ok(parsed) = url::Url::parse(trimmed) {
            if let Ok(path) = parsed.to_file_path() {
                let s = path.to_string_lossy();
                if s.to_ascii_lowercase().ends_with(".torrent") && path.exists() {
                    return Some(s.into_owned());
                }
            }
        }
        return None;
    }
    let path = Path::new(trimmed);
    if trimmed.to_ascii_lowercase().ends_with(".torrent") && path.exists() {
        return Some(trimmed.to_string());
    }
    None
}

fn enqueue_open_sources<I: IntoIterator<Item = String>>(app: &AppHandle, candidates: I) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let now = Instant::now();
    let mut newly_added = Vec::new();
    {
        let mut recent = state.recent_opens.lock();
        recent.retain(|(_, ts)| now.saturating_duration_since(*ts) < OPEN_DEDUP_WINDOW);

        let mut pending = state.pending_sources.lock();
        for raw in candidates {
            let Some(normalized) = normalize_open_target(&raw) else {
                continue;
            };
            if recent.iter().any(|(prev, _)| prev == &normalized) {
                continue;
            }
            recent.push_back((normalized.clone(), now));
            if pending.len() >= MAX_PENDING_SOURCES {
                pending.pop_front();
            }
            pending.push_back(normalized.clone());
            newly_added.push(normalized);
        }
    }
    for src in newly_added {
        let _ = app.emit("fetcher://open-source", src);
    }
}

fn show_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
    }
}

fn send_completion_notification(app: &AppHandle, done: &CompletedEvent) {
    let kind = match done.category {
        Some(MediaCategory::Anime) => "Anime",
        Some(MediaCategory::Tv) => "TV Show",
        Some(MediaCategory::Movies) => "Movie",
        _ => "Torrent",
    };
    let _ = app
        .notification()
        .builder()
        .title(format!("{kind} Download Complete"))
        .body(format!("{} is ready.", done.name))
        .show();
}

#[tauri::command]
fn get_telemetry(state: State<'_, AppState>) -> TelemetryPayload {
    state.engine.telemetry()
}

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> FetcherSettings {
    state.engine.settings.lock().clone()
}

#[tauri::command]
fn update_settings(
    state: State<'_, AppState>,
    settings: FetcherSettings,
) -> Result<FetcherSettings, String> {
    state.engine.update_settings(settings)
}

#[tauri::command]
async fn resolve_metadata(
    state: State<'_, AppState>,
    source: String,
) -> Result<ResolvedMetadata, String> {
    state.engine.resolve_metadata(&source).await
}

#[tauri::command]
async fn add_torrent(
    state: State<'_, AppState>,
    req: AddTorrentRequest,
) -> Result<String, String> {
    state.engine.add_torrent(req).await
}

#[tauri::command]
fn get_torrent_detail(state: State<'_, AppState>, id: String) -> Result<TorrentDetail, String> {
    state.engine.detail(&id)
}

#[tauri::command]
fn get_piece_bitfield(state: State<'_, AppState>, id: String) -> Result<Vec<u8>, String> {
    state.engine.piece_bitfield(&id)
}

#[tauri::command]
async fn pause_torrent(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.engine.pause(&id).await
}

#[tauri::command]
async fn resume_torrent(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.engine.resume(&id).await
}

#[tauri::command]
async fn pause_all(state: State<'_, AppState>) -> Result<(), String> {
    state.engine.pause_all().await
}

#[tauri::command]
async fn resume_all(state: State<'_, AppState>) -> Result<(), String> {
    state.engine.resume_all().await
}

#[tauri::command]
async fn delete_torrent(
    state: State<'_, AppState>,
    id: String,
    delete_files: bool,
) -> Result<(), String> {
    state.engine.delete(&id, delete_files).await
}

#[tauri::command]
async fn set_file_priorities(
    state: State<'_, AppState>,
    id: String,
    entries: Vec<FilePriorityEntry>,
) -> Result<(), String> {
    state.engine.set_file_priorities(&id, entries).await
}

#[tauri::command]
fn set_torrent_limits(
    state: State<'_, AppState>,
    id: String,
    down_bps: u64,
    up_bps: u64,
) -> Result<(), String> {
    state.engine.set_torrent_limits(&id, down_bps, up_bps)
}

#[tauri::command]
fn add_trackers(
    state: State<'_, AppState>,
    id: String,
    urls: Vec<String>,
) -> Result<usize, String> {
    state.engine.add_trackers(&id, urls)
}

#[tauri::command]
fn remove_tracker(state: State<'_, AppState>, id: String, url: String) -> Result<(), String> {
    state.engine.remove_tracker(&id, url)
}

#[tauri::command]
async fn reannounce_torrent(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.engine.reannounce(&id).await
}

#[tauri::command]
fn get_stream_url(state: State<'_, AppState>, id: String, file_index: u32) -> Result<String, String> {
    state.engine.stream_url(&id, file_index)
}

#[tauri::command]
fn open_in_system(app: tauri::AppHandle, path: String) -> Result<(), String> {
    app.opener()
        .open_url(path, None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn reveal_folder(app: tauri::AppHandle, path: String) -> Result<(), String> {
    app.opener()
        .open_path(path, None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn list_search_providers() -> Vec<ProviderMeta> {
    search::list_providers()
}

#[tauri::command]
async fn search_torrents(
    state: State<'_, AppState>,
    query: String,
    category: MediaCategory,
    sort: SearchSortKey,
) -> Result<SearchResponse, String> {
    let settings = state.engine.settings.lock().clone();
    Ok(search::search_torrents(&query, category, sort, &settings).await)
}

#[tauri::command]
fn take_pending_sources(state: State<'_, AppState>) -> Vec<String> {
    state.pending_sources.lock().drain(..).collect()
}

#[tauri::command]
async fn resolve_search_magnet(result: SearchResult) -> Result<SearchResult, String> {
    search::resolve_result_magnet(result).await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            enqueue_open_sources(app, argv.into_iter().skip(1));
            show_main_window(app);
        }))
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let data_dir = app
                .path()
                .app_local_data_dir()
                .unwrap_or_else(|_| std::env::temp_dir().join("fetcher"));
            let settings = load_settings(&data_dir);
            let engine = tauri::async_runtime::block_on(FetcherEngine::start(data_dir, settings))
                .expect("Failed to start Fetcher torrent engine");

            app.manage(AppState {
                engine: engine.clone(),
                pending_sources: Mutex::new(VecDeque::new()),
                recent_opens: Mutex::new(VecDeque::new()),
                quitting: AtomicBool::new(false),
            });

            #[cfg(desktop)]
            {
                let _ = app.deep_link().register_all();
            }

            let mut startup_candidates: Vec<String> = std::env::args().skip(1).collect();
            if let Ok(Some(urls)) = app.deep_link().get_current() {
                startup_candidates.extend(urls.into_iter().map(|u| u.to_string()));
            }
            enqueue_open_sources(app.handle(), startup_candidates);

            let deep_handle = app.handle().clone();
            app.deep_link().on_open_url(move |event| {
                let urls: Vec<String> = event.urls().into_iter().map(|u| u.to_string()).collect();
                enqueue_open_sources(&deep_handle, urls);
                show_main_window(&deep_handle);
            });

            let handle = app.handle();
            let sep1 = PredefinedMenuItem::separator(handle)?;
            let sep2 = PredefinedMenuItem::separator(handle)?;
            let tray_menu = MenuBuilder::new(handle)
                .text("show", "Show Fetcher")
                .item(&sep1)
                .text("pause_all", "Pause All Downloads")
                .text("resume_all", "Resume All Downloads")
                .item(&sep2)
                .text("quit", "Quit Fetcher")
                .build()?;

            let tray_icon = tauri::image::Image::from_bytes(include_bytes!("../icons/32x32.png"))?;
            let engine_menu = engine.clone();
            TrayIconBuilder::with_id("fetcher-tray")
                .icon(tray_icon)
                .tooltip("Fetcher — Movies, TV & Anime")
                .menu(&tray_menu)
                .show_menu_on_left_click(false)
                .on_menu_event(move |app, event| match event.id().as_ref() {
                    "show" => show_main_window(app),
                    "pause_all" => {
                        let eng = engine_menu.clone();
                        tauri::async_runtime::spawn(async move {
                            let _ = eng.pause_all().await;
                        });
                    }
                    "resume_all" => {
                        let eng = engine_menu.clone();
                        tauri::async_runtime::spawn(async move {
                            let _ = eng.resume_all().await;
                        });
                    }
                    "quit" => {
                        if let Some(state) = app.try_state::<AppState>() {
                            state.quitting.store(true, Ordering::Release);
                        }
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_main_window(tray.app_handle());
                    }
                })
                .build(app)?;

            let engine_bg = engine;
            let app_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let mut ticker = tokio::time::interval(Duration::from_millis(1000));
                loop {
                    ticker.tick().await;
                    let completed = engine_bg.tick().await;
                    if !completed.is_empty() && engine_bg.settings.lock().notify_on_complete {
                        for item in &completed {
                            send_completion_notification(&app_handle, item);
                        }
                    }
                    let payload = engine_bg.telemetry();
                    let _ = app_handle.emit("fetcher://telemetry", payload);
                }
            });

            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    let app = window.app_handle();
                    if let Some(state) = app.try_state::<AppState>() {
                        let should_hide = !state.quitting.load(Ordering::Acquire)
                            && state.engine.settings.lock().close_to_tray;
                        if should_hide {
                            api.prevent_close();
                            let _ = window.hide();
                        }
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_telemetry,
            get_settings,
            update_settings,
            resolve_metadata,
            add_torrent,
            get_torrent_detail,
            get_piece_bitfield,
            pause_torrent,
            resume_torrent,
            pause_all,
            resume_all,
            delete_torrent,
            set_file_priorities,
            set_torrent_limits,
            add_trackers,
            remove_tracker,
            reannounce_torrent,
            get_stream_url,
            open_in_system,
            reveal_folder,
            list_search_providers,
            search_torrents,
            resolve_search_magnet,
            take_pending_sources,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Fetcher");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_magnet_and_torrent_open_targets() {
        let magnet = "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567";
        assert_eq!(normalize_open_target(magnet).as_deref(), Some(magnet));
        assert_eq!(normalize_open_target("--minimized"), None);
        assert_eq!(normalize_open_target(""), None);
        assert_eq!(
            normalize_open_target("C:\\definitely_missing_movie_file_xyz.torrent"),
            None
        );

        let tmp = std::env::temp_dir().join(format!("fetcher-open-test-{}.torrent", std::process::id()));
        std::fs::write(&tmp, b"d4:infod4:name4:teste").unwrap();
        let path_str = tmp.to_string_lossy().into_owned();
        assert_eq!(normalize_open_target(&path_str).as_deref(), Some(path_str.as_str()));
        if let Ok(file_url) = url::Url::from_file_path(&tmp) {
            assert_eq!(
                normalize_open_target(file_url.as_str()).as_deref(),
                Some(path_str.as_str())
            );
        }
        let _ = std::fs::remove_file(&tmp);
    }
}
