use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AccentName {
    Blue,
    Indigo,
    Purple,
    Pink,
    Orange,
    Green,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RowDensity {
    Comfortable,
    Compact,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FetcherSettings {
    pub download_folder: String,
    pub sort_movies_and_anime_folders: bool,
    pub movies_folder_name: String,
    pub tv_folder_name: String,
    pub anime_folder_name: String,
    pub max_active_downloads: u32,
    pub max_active_seeds: u32,
    pub download_limit_bps: u64,
    pub upload_limit_bps: u64,
    pub seed_ratio_limit: f64,
    pub seed_time_limit_mins: u32,
    pub peer_timeout_secs: u32,
    pub max_connections_per_torrent: u32,
    pub listen_port: u16,
    pub enable_dht: bool,
    pub enable_upnp: bool,
    pub enable_lsd: bool,
    pub proxy_url: Option<String>,
    pub enabled_providers: Vec<String>,
    pub search_wait_seconds: u32,
    pub search_result_limit: usize,
    pub hide_dead_torrents: bool,
    pub warn_unsafe_sources: bool,
    pub close_to_tray: bool,
    pub notify_on_complete: bool,
    pub theme_mode: ThemeMode,
    pub accent: AccentName,
    pub row_density: RowDensity,
}

impl Default for FetcherSettings {
    fn default() -> Self {
        let default_dl = dirs::download_dir()
            .unwrap_or_else(|| dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")).join("Downloads"))
            .join("Fetcher");
        Self {
            download_folder: default_dl.to_string_lossy().into_owned(),
            sort_movies_and_anime_folders: true,
            movies_folder_name: "Movies".to_string(),
            tv_folder_name: "TV".to_string(),
            anime_folder_name: "Anime".to_string(),
            max_active_downloads: 3,
            max_active_seeds: 3,
            download_limit_bps: 0,
            upload_limit_bps: 0,
            seed_ratio_limit: 0.0,
            seed_time_limit_mins: 0,
            peer_timeout_secs: 600,
            max_connections_per_torrent: 80,
            listen_port: 6881,
            enable_dht: true,
            enable_upnp: true,
            enable_lsd: true,
            proxy_url: None,
            enabled_providers: vec![
                "yts".to_string(),
                "eztv".to_string(),
                "showrss".to_string(),
                "nyaa".to_string(),
                "knaben".to_string(),
                "subsplease".to_string(),
                "animetosho".to_string(),
                "nekobt".to_string(),
            ],
            search_wait_seconds: 8,
            search_result_limit: 50,
            hide_dead_torrents: true,
            warn_unsafe_sources: true,
            close_to_tray: true,
            notify_on_complete: true,
            theme_mode: ThemeMode::System,
            accent: AccentName::Blue,
            row_density: RowDensity::Comfortable,
        }
    }
}

pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)
}

pub fn load_settings(data_dir: &Path) -> FetcherSettings {
    let path = data_dir.join("settings.json");
    std::fs::read(&path)
        .ok()
        .and_then(|b| serde_json::from_slice::<FetcherSettings>(&b).ok())
        .unwrap_or_default()
}

pub fn save_settings(data_dir: &Path, settings: &FetcherSettings) -> std::io::Result<()> {
    let path = data_dir.join("settings.json");
    let bytes = serde_json::to_vec_pretty(settings).map_err(std::io::Error::other)?;
    write_atomic(&path, &bytes)
}
