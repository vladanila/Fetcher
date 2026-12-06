import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  AddTorrentRequest,
  FetcherSettings,
  FilePriorityEntry,
  MediaCategory,
  ProviderMeta,
  ResolvedMetadata,
  SearchResponse,
  SearchResult,
  SearchSortKey,
  TelemetryPayload,
  TorrentDetail,
} from "../types/fetcher";

export const api = {
  getTelemetry(): Promise<TelemetryPayload> {
    return invoke("get_telemetry");
  },
  getSettings(): Promise<FetcherSettings> {
    return invoke("get_settings");
  },
  updateSettings(settings: FetcherSettings): Promise<FetcherSettings> {
    return invoke("update_settings", { settings });
  },
  resolveMetadata(source: string): Promise<ResolvedMetadata> {
    return invoke("resolve_metadata", { source });
  },
  addTorrent(req: AddTorrentRequest): Promise<string> {
    return invoke("add_torrent", { req });
  },
  getTorrentDetail(id: string): Promise<TorrentDetail> {
    return invoke("get_torrent_detail", { id });
  },
  getPieceBitfield(id: string): Promise<number[]> {
    return invoke("get_piece_bitfield", { id });
  },
  pauseTorrent(id: string): Promise<void> {
    return invoke("pause_torrent", { id });
  },
  resumeTorrent(id: string): Promise<void> {
    return invoke("resume_torrent", { id });
  },
  pauseAll(): Promise<void> {
    return invoke("pause_all");
  },
  resumeAll(): Promise<void> {
    return invoke("resume_all");
  },
  deleteTorrent(id: string, deleteFiles: boolean): Promise<void> {
    return invoke("delete_torrent", { id, deleteFiles });
  },
  setFilePriorities(id: string, entries: FilePriorityEntry[]): Promise<void> {
    return invoke("set_file_priorities", { id, entries });
  },
  setTorrentLimits(id: string, downBps: number, upBps: number): Promise<void> {
    return invoke("set_torrent_limits", { id, downBps, upBps });
  },
  addTrackers(id: string, urls: string[]): Promise<number> {
    return invoke("add_trackers", { id, urls });
  },
  removeTracker(id: string, url: string): Promise<void> {
    return invoke("remove_tracker", { id, url });
  },
  reannounceTorrent(id: string): Promise<void> {
    return invoke("reannounce_torrent", { id });
  },
  streamUrl(id: string, fileIndex: number): Promise<string> {
    return invoke("get_stream_url", { id, fileIndex });
  },
  openInSystem(path: string): Promise<void> {
    return invoke("open_in_system", { path });
  },
  revealFolder(path: string): Promise<void> {
    return invoke("reveal_folder", { path });
  },
  listSearchProviders(): Promise<ProviderMeta[]> {
    return invoke("list_search_providers");
  },
  searchTorrents(
    query: string,
    category: MediaCategory,
    sort: SearchSortKey,
  ): Promise<SearchResponse> {
    return invoke("search_torrents", { query, category, sort });
  },
  resolveSearchMagnet(result: SearchResult): Promise<SearchResult> {
    return invoke("resolve_search_magnet", { result });
  },
  takePendingSources(): Promise<string[]> {
    return invoke("take_pending_sources");
  },
  onTelemetry(handler: (payload: TelemetryPayload) => void): Promise<UnlistenFn> {
    return listen<TelemetryPayload>("fetcher://telemetry", (event) => {
      handler(event.payload);
    });
  },
  onOpenSource(handler: (source: string) => void): Promise<UnlistenFn> {
    return listen<string>("fetcher://open-source", (event) => {
      handler(event.payload);
    });
  },
};
