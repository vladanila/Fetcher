import {
  ArrowDownCircle,
  CheckCircle2,
  Clapperboard,
  Film,
  HardDrive,
  Layers,
  PauseCircle,
  Settings,
  Sparkles,
  Tv,
  UploadCloud,
} from "lucide-react";
import fetcherLogo from "../assets/fetcher-logo.png";
import type { TransferFilter } from "../types/fetcher";
import { formatBytes } from "../lib/format";

export type ActiveTab = "transfers" | "search" | "settings";

interface SidebarProps {
  activeTab: ActiveTab;
  transferFilter: TransferFilter;
  counts: Record<TransferFilter, number>;
  freeSpaceBytes: number | null;
  dhtEnabled: boolean;
  listenPort: number;
  onSelectTransfers: (filter: TransferFilter) => void;
  onSelectTab: (tab: ActiveTab) => void;
}

const LIBRARY_ITEMS: { id: TransferFilter; label: string; icon: typeof Layers }[] = [
  { id: "all", label: "All Downloads", icon: Layers },
  { id: "downloading", label: "Downloading", icon: ArrowDownCircle },
  { id: "seeding", label: "Seeding", icon: UploadCloud },
  { id: "paused", label: "Paused", icon: PauseCircle },
  { id: "completed", label: "Completed", icon: CheckCircle2 },
];

const MEDIA_ITEMS: { id: TransferFilter; label: string; icon: typeof Film }[] = [
  { id: "movies", label: "Movies", icon: Film },
  { id: "tv", label: "TV Shows", icon: Tv },
  { id: "anime", label: "Anime", icon: Sparkles },
];

export function Sidebar({
  activeTab,
  transferFilter,
  counts,
  freeSpaceBytes,
  dhtEnabled,
  listenPort,
  onSelectTransfers,
  onSelectTab,
}: SidebarProps) {
  return (
    <aside className="sidebar">
      <div className="brand-header">
        <img src={fetcherLogo} alt="Fetcher" className="brand-logo" />
        <div>
          <div className="brand-name">Fetcher</div>
          <div className="brand-sub">Movies · TV · Anime</div>
        </div>
      </div>

      <div className="sidebar-section">
        <div className="sidebar-label">Downloads</div>
        {LIBRARY_ITEMS.map((item) => {
          const Icon = item.icon;
          const active = activeTab === "transfers" && transferFilter === item.id;
          return (
            <button
              key={item.id}
              type="button"
              className={`nav-item ${active ? "active" : ""}`}
              onClick={() => onSelectTransfers(item.id)}
            >
              <Icon size={16} strokeWidth={1.8} />
              <span>{item.label}</span>
              {counts[item.id] > 0 && <span className="nav-badge">{counts[item.id]}</span>}
            </button>
          );
        })}
      </div>

      <div className="sidebar-section">
        <div className="sidebar-label">Media</div>
        {MEDIA_ITEMS.map((item) => {
          const Icon = item.icon;
          const active = activeTab === "transfers" && transferFilter === item.id;
          return (
            <button
              key={item.id}
              type="button"
              className={`nav-item ${active ? "active" : ""}`}
              onClick={() => onSelectTransfers(item.id)}
            >
              <Icon size={16} strokeWidth={1.8} />
              <span>{item.label}</span>
              {counts[item.id] > 0 && <span className="nav-badge">{counts[item.id]}</span>}
            </button>
          );
        })}
      </div>

      <div className="sidebar-section">
        <div className="sidebar-label">Discover</div>
        <button
          type="button"
          className={`nav-item ${activeTab === "search" ? "active" : ""}`}
          onClick={() => onSelectTab("search")}
        >
          <Clapperboard size={16} strokeWidth={1.8} />
          <span>Movies, TV &amp; Anime</span>
        </button>
      </div>

      <div className="sidebar-section">
        <div className="sidebar-label">System</div>
        <button
          type="button"
          className={`nav-item ${activeTab === "settings" ? "active" : ""}`}
          onClick={() => onSelectTab("settings")}
        >
          <Settings size={16} strokeWidth={1.8} />
          <span>Settings</span>
        </button>
      </div>

      <div className="sidebar-footer">
        <div className="sidebar-stat">
          <span style={{ display: "inline-flex", alignItems: "center", gap: 5 }}>
            <HardDrive size={13} />
            Free Space
          </span>
          <span className="tabular" style={{ fontWeight: 600 }}>
            {freeSpaceBytes != null ? formatBytes(freeSpaceBytes) : "—"}
          </span>
        </div>
        <div className="sidebar-stat">
          <span>Engine</span>
          <span className="mono" style={{ fontSize: 11 }}>
            {dhtEnabled ? "DHT" : "No DHT"} · :{listenPort || "Auto"}
          </span>
        </div>
      </div>
    </aside>
  );
}
