import type { TorrentSnapshot, TransferFilter, TransferSortKey } from "../types/fetcher";

export function formatBytes(bytes: number | null | undefined): string {
  if (bytes == null || !Number.isFinite(bytes) || bytes < 0) return "—";
  if (bytes === 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB"];
  let value = bytes;
  let idx = 0;
  while (value >= 1024 && idx < units.length - 1) {
    value /= 1024;
    idx += 1;
  }
  const decimals = idx === 0 ? 0 : value >= 100 ? 0 : value >= 10 ? 1 : 2;
  return `${value.toFixed(decimals)} ${units[idx]}`;
}

export function formatSpeed(bps: number | null | undefined): string {
  if (bps == null || !Number.isFinite(bps) || bps <= 0) return "0 B/s";
  return `${formatBytes(bps)}/s`;
}

export function formatEta(secs: number | null | undefined): string {
  if (secs == null || !Number.isFinite(secs) || secs <= 0) return "—";
  if (secs < 60) return `${Math.round(secs)}s`;
  const mins = Math.floor(secs / 60);
  if (mins < 60) return `${mins}m ${Math.round(secs % 60)}s`;
  const hours = Math.floor(mins / 60);
  if (hours < 24) return `${hours}h ${mins % 60}m`;
  const days = Math.floor(hours / 24);
  return `${days}d ${hours % 24}h`;
}

export function formatPercent(progress: number, total: number): string {
  if (total <= 0) return "0%";
  const pct = Math.min(100, Math.max(0, (progress / total) * 100));
  return pct >= 99.95 ? "100%" : `${pct.toFixed(1)}%`;
}

export function formatRelativeAge(epochMs: number | null | undefined): string {
  if (!epochMs || !Number.isFinite(epochMs)) return "—";
  const diffSec = Math.max(0, Math.floor((Date.now() - epochMs) / 1000));
  if (diffSec < 60) return "Just now";
  const mins = Math.floor(diffSec / 60);
  if (mins < 60) return `${mins}m ago`;
  const hours = Math.floor(mins / 60);
  if (hours < 24) return `${hours}h ago`;
  const days = Math.floor(hours / 24);
  if (days < 30) return `${days}d ago`;
  const months = Math.floor(days / 30);
  if (months < 12) return `${months}mo ago`;
  return `${Math.floor(months / 12)}y ago`;
}

export interface MediaBadges {
  resolution?: string;
  codec?: string;
  source?: string;
  audio?: string;
  group?: string;
  episode?: string;
}

const GROUP_RE = /^\[([^\]]{2,24})\]/;
const EPISODE_RE = /\b(S\d{1,2}E\d{1,3}(?:-?E\d{1,3})?|S\d{1,2}|Season\s+\d+)\b/i;
const RES_RE = /\b(2160p|4K|1080p|720p|480p)\b/i;
const CODEC_RE = /\b(x265|HEVC|H\.?265|x264|H\.?264|AV1|10-?bit|10bit)\b/i;
const SOURCE_RE = /\b(Blu-?Ray|BDRip|REMUX|WEB-?DL|WEBRip|HDTV)\b/i;
const AUDIO_RE = /\b(FLAC|Atmos|TrueHD|DTS-?HD|DDP5\.1|Dual[- ]Audio|AAC)\b/i;

export function parseMediaBadges(name: string): MediaBadges {
  const badges: MediaBadges = {};
  const g = GROUP_RE.exec(name.trim());
  if (g) badges.group = g[1];
  const ep = EPISODE_RE.exec(name);
  if (ep) badges.episode = ep[1].toUpperCase().replace(/^SEASON\s+/, "S");
  const r = RES_RE.exec(name);
  if (r) badges.resolution = r[1].toUpperCase() === "4K" ? "2160p" : r[1].toLowerCase();
  const c = CODEC_RE.exec(name);
  if (c) badges.codec = c[1].toUpperCase().replace("H265", "HEVC").replace("H.265", "HEVC");
  const s = SOURCE_RE.exec(name);
  if (s) badges.source = s[1];
  const a = AUDIO_RE.exec(name);
  if (a) badges.audio = a[1];
  return badges;
}

export function isVideoFilename(path: string): boolean {
  return /\.(mkv|mp4|m4v|webm|avi|mov|ts|m2ts)$/i.test(path.trim());
}

export function matchesTransferFilter(t: TorrentSnapshot, filter: TransferFilter): boolean {
  switch (filter) {
    case "all":
      return true;
    case "downloading":
      return (
        t.state === "DOWNLOADING" ||
        t.state === "QUEUED" ||
        t.state === "INITIALIZING" ||
        t.state === "CHECKING"
      );
    case "seeding":
      return t.state === "SEEDING";
    case "paused":
      return t.state === "PAUSED" && t.pausedBy !== "seed_limit";
    case "completed":
      return t.finished || t.state === "COMPLETED" || t.state === "SEEDING";
    case "movies":
      return t.category === "movies";
    case "tv":
      return t.category === "tv";
    case "anime":
      return t.category === "anime";
  }
}

export function sortTorrents(
  list: readonly TorrentSnapshot[],
  key: TransferSortKey,
  dir: "asc" | "desc",
): TorrentSnapshot[] {
  const mult = dir === "asc" ? 1 : -1;
  return [...list].sort((a, b) => {
    let cmp = 0;
    switch (key) {
      case "name":
        cmp = a.name.localeCompare(b.name, undefined, { sensitivity: "base", numeric: true });
        break;
      case "progress": {
        const pa = a.includedBytes > 0 ? a.progressBytes / a.includedBytes : 0;
        const pb = b.includedBytes > 0 ? b.progressBytes / b.includedBytes : 0;
        cmp = pa - pb;
        break;
      }
      case "downSpeed":
        cmp = a.downBps - b.downBps;
        break;
      case "upSpeed":
        cmp = a.upBps - b.upBps;
        break;
      case "eta": {
        const ea = a.etaSecs > 0 ? a.etaSecs : Number.MAX_SAFE_INTEGER;
        const eb = b.etaSecs > 0 ? b.etaSecs : Number.MAX_SAFE_INTEGER;
        cmp = ea - eb;
        break;
      }
      case "size":
        cmp = a.totalBytes - b.totalBytes;
        break;
      case "added":
        cmp = a.addedAt - b.addedAt;
        break;
    }
    if (cmp !== 0) return cmp * mult;
    return a.id.localeCompare(b.id);
  });
}

export function transferStatusLabel(t: TorrentSnapshot): {
  lead: string;
  tone: "blue" | "green" | "orange" | "red" | "muted";
} {
  if (t.state === "ERROR") {
    return { lead: t.error?.message || "Transfer error", tone: "red" };
  }
  if (t.state === "INITIALIZING") {
    if (t.resolvingSecs != null) {
      const peers = t.peersSeen != null ? ` · ${t.peersSeen} peers` : "";
      return { lead: `Finding metadata (${t.resolvingSecs}s${peers})`, tone: "blue" };
    }
    return { lead: "Starting…", tone: "blue" };
  }
  if (t.state === "CHECKING") {
    return { lead: "Verifying files…", tone: "blue" };
  }
  if (t.state === "QUEUED") {
    return { lead: "Queued", tone: "muted" };
  }
  if (t.state === "DOWNLOADING") {
    if (t.stalledSecs != null && t.stalledSecs > 10 && t.downBps === 0) {
      return { lead: "Looking for peers…", tone: "orange" };
    }
    if (t.etaSecs > 0) {
      return { lead: `${formatEta(t.etaSecs)} remaining`, tone: "blue" };
    }
    return { lead: "Downloading", tone: "blue" };
  }
  if (t.state === "SEEDING") {
    return { lead: `Seeding · Ratio ${t.ratio.toFixed(2)}`, tone: "green" };
  }
  if (t.state === "COMPLETED" || (t.state === "PAUSED" && t.pausedBy === "seed_limit")) {
    return { lead: `Completed · Ratio ${t.ratio.toFixed(2)}`, tone: "green" };
  }
  if (t.pausedBy === "no_peers") {
    return { lead: "No peers sharing right now", tone: "orange" };
  }
  return { lead: "Paused", tone: "muted" };
}
