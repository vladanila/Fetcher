export type TorrentState =
  | "INITIALIZING"
  | "QUEUED"
  | "DOWNLOADING"
  | "SEEDING"
  | "PAUSED"
  | "CHECKING"
  | "ERROR"
  | "COMPLETED";

export type FilePriority = "first" | "normal" | "skip";

export interface ErrorInfo {
  code: string;
  message: string;
}

export interface TorrentSnapshot {
  id: string;
  name: string;
  state: TorrentState;
  pausedBy: string | null;
  finished: boolean;
  progressBytes: number;
  totalBytes: number;
  includedBytes: number;
  heldBytes: number;
  uploadedBytes: number;
  downBps: number;
  upBps: number;
  peersLive: number;
  peersSeen: number | null;
  seedsLive: number | null;
  etaSecs: number;
  ratio: number;
  seedingSecs: number;
  addedAt: number;
  finishedAt: number;
  outputFolder: string;
  error: ErrorInfo | null;
  downLimitBps: number;
  upLimitBps: number;
  mainFile: string | null;
  resolvingSecs: number | null;
  stalledSecs: number | null;
  category: MediaCategory | null;
}

export interface FileDetail {
  index: number;
  path: string;
  length: number;
  progressBytes: number;
  included: boolean;
  priority: FilePriority;
  streamReadyBytes: number;
  tailReady: boolean;
}

export interface PeerDetail {
  addr: string;
  client: string;
  downBps: number;
  upBps: number;
  progress: number;
  state: string;
}

export interface TrackerDetail {
  url: string;
  status: string;
  message: string | null;
}

export interface TorrentDetail {
  snapshot: TorrentSnapshot;
  files: FileDetail[];
  peers: PeerDetail[];
  trackers: TrackerDetail[];
  pieceCount: number;
  pieceLength: number;
  magnetUri: string;
}

export interface TelemetryPayload {
  torrents: TorrentSnapshot[];
  totalDownBps: number;
  totalUpBps: number;
  streamPort: number;
  dhtEnabled: boolean;
  listenPort: number;
  defaultFolder: string;
  freeSpaceBytes: number | null;
}

export interface FileEntry {
  index: number;
  path: string;
  length: number;
}

export interface ResolvedMetadata {
  infoHash: string;
  name: string;
  totalBytes: number;
  files: FileEntry[];
  suggestedCategory: MediaCategory;
}

export interface FilePriorityEntry {
  index: number;
  priority: FilePriority;
}

export interface AddTorrentRequest {
  source: string;
  outputFolder: string | null;
  category: MediaCategory | null;
  paused: boolean;
  filePriorities: FilePriorityEntry[] | null;
  downLimitBps: number | null;
  upLimitBps: number | null;
}

export type MediaCategory = "all" | "movies" | "tv" | "anime";

export type SearchSortKey = "best" | "seeders" | "newest" | "size" | "name";

export interface SearchResult {
  providerId: string;
  name: string;
  infoHash: string;
  magnet: string;
  sizeBytes: number | null;
  seeders: number | null;
  leechers: number | null;
  publishedAt: number | null;
  category: MediaCategory;
  detailUrl: string | null;
  sources: string[];
}

export type SourceState =
  | "searching"
  | "done"
  | "empty"
  | "timeout"
  | "error"
  | "blocked";

export interface SourceStatus {
  providerId: string;
  name: string;
  abbr: string;
  state: SourceState;
  count: number;
  ms: number;
  message: string | null;
}

export interface SearchResponse {
  results: SearchResult[];
  sources: SourceStatus[];
}

export interface ProviderMeta {
  id: string;
  name: string;
  abbr: string;
  homepage: string;
  categories: MediaCategory[];
  method: "json" | "rss" | "html";
  enabledByDefault: boolean;
  unsafeReason: string | null;
}

export type ThemeMode = "system" | "light" | "dark";
export type AccentName = "blue" | "indigo" | "purple" | "pink" | "orange" | "green";
export type RowDensity = "comfortable" | "compact";

export interface FetcherSettings {
  downloadFolder: string;
  sortMoviesAndAnimeFolders: boolean;
  moviesFolderName: string;
  tvFolderName: string;
  animeFolderName: string;
  maxActiveDownloads: number;
  maxActiveSeeds: number;
  downloadLimitBps: number;
  uploadLimitBps: number;
  seedRatioLimit: number;
  seedTimeLimitMins: number;
  peerTimeoutSecs: number;
  maxConnectionsPerTorrent: number;
  listenPort: number;
  enableDht: boolean;
  enableUpnp: boolean;
  enableLsd: boolean;
  proxyUrl: string | null;
  enabledProviders: string[];
  searchWaitSeconds: number;
  searchResultLimit: number;
  hideDeadTorrents: boolean;
  warnUnsafeSources: boolean;
  closeToTray: boolean;
  notifyOnComplete: boolean;
  themeMode: ThemeMode;
  accent: AccentName;
  rowDensity: RowDensity;
}

export type TransferFilter =
  | "all"
  | "downloading"
  | "seeding"
  | "paused"
  | "completed"
  | "movies"
  | "tv"
  | "anime";
export type TransferSortKey = "added" | "progress" | "downSpeed" | "upSpeed" | "eta" | "size" | "name";
