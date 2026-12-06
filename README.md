<div align="center">
  <img src="src/assets/fetcher-logo.png" alt="Fetcher Logo" width="88" height="88" />
  <h1>Fetcher</h1>
  <p>A fast, standalone desktop torrent download manager dedicated to <strong>movies, TV shows, and anime</strong>, built with <strong>Rust</strong> (<code>librqbit</code> + <strong>Tauri v2</strong>).</p>
</div>

![Downloads and Inspector (Light Theme)](docs/screenshots/transfers-light.png)

| Movies, TV & Anime Search (Dark Theme) | Settings & Integration (Dark Theme) |
| :---: | :---: |
| ![Movies, TV & Anime Search](docs/screenshots/search-dark.png) | ![Settings View](docs/screenshots/settings-dark.png) |

## Download

Available for **Windows**, **macOS**, and **Linux**. Direct downloads for `v0.1.0` (or browse [all releases](https://github.com/vladanila/Fetcher/releases)):

| Installer (`v0.1.0`) | Platform | Download |
| --- | --- | --- |
| `Fetcher_0.1.0_x64-setup.exe` | Windows 10/11 64-bit installer (recommended) | [Download](https://github.com/vladanila/Fetcher/releases/download/v0.1.0/Fetcher_0.1.0_x64-setup.exe) |
| `Fetcher_0.1.0_x64_en-US.msi` | Windows 10/11 64-bit MSI installer | [Download](https://github.com/vladanila/Fetcher/releases/download/v0.1.0/Fetcher_0.1.0_x64_en-US.msi) |
| `Fetcher_0.1.0_universal.dmg` | macOS Universal (M-series & Intel) | [Download](https://github.com/vladanila/Fetcher/releases/download/v0.1.0/Fetcher_0.1.0_universal.dmg) |
| `Fetcher_0.1.0_amd64.AppImage` | Linux x86_64 AppImage (portable) | [Download](https://github.com/vladanila/Fetcher/releases/download/v0.1.0/Fetcher_0.1.0_amd64.AppImage) |
| `Fetcher_0.1.0_amd64.deb` | Debian / Ubuntu x86_64 `.deb` | [Download](https://github.com/vladanila/Fetcher/releases/download/v0.1.0/Fetcher_0.1.0_amd64.deb) |
| `Fetcher-0.1.0-1.x86_64.rpm` | Fedora / RHEL x86_64 `.rpm` | [Download](https://github.com/vladanila/Fetcher/releases/download/v0.1.0/Fetcher-0.1.0-1.x86_64.rpm) |

<details>
<summary>Verify SHA-256 checksums</summary>

| File | SHA-256 |
| --- | --- |
| `Fetcher_0.1.0_x64-setup.exe` | `c0739c2b9b473c550ce0ad6c1ffe03b5a32f32daf332ad219a4d102e27bb469c` |
| `Fetcher_0.1.0_x64_en-US.msi` | `ff9d528f4e26487cb17df9034a0dd518667d3e21bb0a273583d90555461e64ca` |
| `Fetcher_0.1.0_universal.dmg` | `feb631f22b9475da5be5e09e7abc03b178efd68db7b60a539c02a89fcd5f2b73` |
| `Fetcher_0.1.0_amd64.AppImage` | `8ff642b7889fb8c4c636987418987c6fb103c8901ae06c845e5a79a2662bc302` |
| `Fetcher_0.1.0_amd64.deb` | `2b732baf48b46487a65ee4e64c5f8ab47cd4cc31ad6ccbecbd7bbde66bea71a2` |
| `Fetcher-0.1.0-1.x86_64.rpm` | `d1d1b835db7bd6c628c2b4f648cfb0513490eff24fcdd9f555a223c8338c8338` |
| `Fetcher_universal.app.tar.gz` | `3fb471bba24f7be227845e59e2524278b74addff45c9313279f688d81dcd7369` |

</details>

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

Pushing a version tag (for example `v0.1.0`) triggers [`.github/workflows/release.yml`](.github/workflows/release.yml) to build macOS (`.dmg`), Windows (`.exe`/`.msi`), and Linux (`.AppImage`/`.deb`/`.rpm`) GitHub Release drafts automatically.

## License

MIT License — see [LICENSE](LICENSE).
