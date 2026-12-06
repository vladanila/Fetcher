<div align="center">
  <img src="src/assets/fetcher-logo.png" alt="Fetcher Logo" width="88" height="88" />
  <h1>Fetcher</h1>
  <p>A fast, standalone desktop torrent download manager dedicated to <strong>movies, TV shows, and anime</strong>, built with <strong>Rust</strong> (<code>librqbit</code> + <strong>Tauri v2</strong>).</p>
</div>

## Screenshots

![Downloads and Inspector (Light Theme)](docs/screenshots/transfers-light.png)

| Movies, TV & Anime Search (Dark Theme) | Settings & Integration (Dark Theme) |
| :---: | :---: |
| ![Movies, TV & Anime Search](docs/screenshots/search-dark.png) | ![Settings View](docs/screenshots/settings-dark.png) |

## Features

- **Native Rust BitTorrent Engine (`librqbit` 9.1)**
  - Fast DHT, UPnP, Local Service Discovery (LSD), and persistent fast-resume sessions.
  - Pure Rust queue and seed-limit scheduler (`scheduler.rs`) supporting max active downloads, max active seeds, ratio caps, and seeding duration limits.
  - Per-file selection and download priorities (`First`, `Normal`, `Skip`).
  - Live transfer telemetry, speed sparkline, connected peers inspector, tracker editor, and a `16×16` piece completion matrix.
  - Built-in `127.0.0.1` loopback HTTP Range streaming server (`streaming.rs`) to preview or play movie, TV, and anime video files while downloading.
- **Movies, TV & Anime Search**
  - Concurrent search across media indexers (`YTS`, `EZTV`, `ShowRSS`, `Nyaa`, `Knaben`, `SubsPlease`, `AnimeTosho`, `NekoBT`, `Tokyo Toshokan`, `Bangumi Moe`, `AniLibria`, `AniRena`, `Mikan`, `BitSearch`, `The Pirate Bay`, `1337x`, `TheRarBg`, `LimeTorrents`, `TorrentDownload`, `TorrentDownloads`).
  - Automatic info-hash deduplication, dead-torrent filtering, per-source status pills, and release tag parsing (`2160p`, `1080p`, `HEVC`, `BluRay`, `FLAC`, release groups).
- **Clean Desktop Interface & Native Integration**
  - Translucent frosted sidebar, unified toolbar, light & dark themes, customizable accent colors, `DM Sans` typography, and tabular numeric metrics.
  - Auto-sorting into `Movies/`, `TV/`, and `Anime/` subfolders inside your download directory.
  - System tray controls (`Show Fetcher`, `Pause All Downloads`, `Resume All Downloads`, `Quit Fetcher`), close-to-tray background seeding, desktop completion alerts, single-instance focus, `.torrent` file association, and `magnet:` deep-link handling.
  - Two-step removal safety (`Remove from List` vs. `Delete Files`).

## Keyboard Shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl/Cmd + N` | Open Add Torrent dialog |
| `Ctrl/Cmd + K` | Jump to Movies, TV & Anime search |
| `Ctrl/Cmd + ,` | Open Settings |
| `Esc` | Close active dialog or video player |

## Development

### Prerequisites
- [Rust](https://www.rust-lang.org/tools/install) (stable toolchain)
- [Node.js](https://nodejs.org/) 20+
- Windows WebView2 (built into Windows 11) / macOS WebKit / Linux WebKitGTK

### Run locally
```bash
npm install
npm run tauri dev
```

### Build release installer
```bash
npm run tauri build
```

Pushing a version tag (for example `v0.1.0`) triggers [`.github/workflows/release.yml`](.github/workflows/release.yml) to build macOS (`.dmg`), Windows (`.exe`/`.msi`), and Linux (`.AppImage`/`.deb`) GitHub Release drafts automatically.

## License

MIT License — see [LICENSE](LICENSE).
