import {
  AlertCircle,
  ArrowDown,
  ArrowDownUp,
  ArrowUp,
  Check,
  Download,
  Film,
  FolderOpen,
  Pause,
  Play,
  Sparkles,
  Trash2,
  Tv,
} from "lucide-react";
import type {
  RowDensity,
  TorrentSnapshot,
  TransferSortKey,
} from "../types/fetcher";
import {
  formatBytes,
  formatPercent,
  formatSpeed,
  parseMediaBadges,
  transferStatusLabel,
} from "../lib/format";

interface TransferListProps {
  torrents: TorrentSnapshot[];
  totalCount: number;
  selectedId: string | null;
  sortKey: TransferSortKey;
  sortDir: "asc" | "desc";
  density: RowDensity;
  onSelect: (id: string) => void;
  onChangeSort: (key: TransferSortKey) => void;
  onToggleDir: () => void;
  onPause: (id: string) => void;
  onResume: (id: string) => void;
  onRevealFolder: (folder: string) => void;
  onRequestDelete: (t: TorrentSnapshot) => void;
  onOpenAdd: () => void;
  onGoSearch: () => void;
}

const SORT_LABELS: { key: TransferSortKey; label: string }[] = [
  { key: "added", label: "Date Added" },
  { key: "progress", label: "Progress" },
  { key: "downSpeed", label: "Download Speed" },
  { key: "size", label: "Size" },
  { key: "name", label: "Name" },
];

export function TransferList({
  torrents,
  totalCount,
  selectedId,
  sortKey,
  sortDir,
  density,
  onSelect,
  onChangeSort,
  onToggleDir,
  onPause,
  onResume,
  onRevealFolder,
  onRequestDelete,
  onOpenAdd,
  onGoSearch,
}: TransferListProps) {
  if (totalCount === 0) {
    return (
      <div className="empty-state">
        <div className="empty-icon">
          <Film size={24} />
        </div>
        <div className="empty-title">No movie, TV, or anime torrents yet</div>
        <div className="empty-sub">
          Add a magnet link or .torrent file, or discover movies, TV shows, and anime across indexed sources.
        </div>
        <div style={{ display: "flex", gap: 8 }}>
          <button type="button" className="btn btn-primary" onClick={onOpenAdd}>
            <Download size={14} />
            <span>Add Torrent</span>
          </button>
          <button type="button" className="btn" onClick={onGoSearch}>
            <span>Browse Movies, TV &amp; Anime</span>
          </button>
        </div>
      </div>
    );
  }

  return (
    <div>
      <div className="list-subheader">
        <span style={{ fontSize: 12, color: "var(--text-secondary)" }}>
          {torrents.length} {torrents.length === 1 ? "transfer" : "transfers"}
        </span>

        <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
          <select
            className="input"
            style={{ height: 28, fontSize: 12 }}
            value={sortKey}
            onChange={(e) => onChangeSort(e.target.value as TransferSortKey)}
            aria-label="Sort transfers"
          >
            {SORT_LABELS.map((s) => (
              <option key={s.key} value={s.key}>
                Sort: {s.label}
              </option>
            ))}
          </select>
          <button
            type="button"
            className="icon-btn"
            style={{ width: 28, height: 28 }}
            onClick={onToggleDir}
            title={sortDir === "desc" ? "Descending" : "Ascending"}
            aria-label="Toggle sort order"
          >
            <ArrowDownUp size={14} />
          </button>
        </div>
      </div>

      {torrents.length === 0 ? (
        <div className="empty-state" style={{ padding: "48px 16px" }}>
          <div className="empty-title">No matching transfers</div>
          <div className="empty-sub">Try clearing the filter or switching library views.</div>
        </div>
      ) : (
        <div className="transfer-stack">
          {torrents.map((t) => {
            const target = t.includedBytes > 0 ? t.includedBytes : t.totalBytes;
            const pctVal = target > 0 ? Math.min(100, (t.progressBytes / target) * 100) : 0;
            const status = transferStatusLabel(t);
            const badges = parseMediaBadges(t.name);
            const isRunning =
              t.state === "DOWNLOADING" ||
              t.state === "SEEDING" ||
              t.state === "QUEUED" ||
              t.state === "INITIALIZING" ||
              t.state === "CHECKING";
            const isSelected = selectedId === t.id;
            const TileBadgeIcon =
              t.state === "ERROR"
                ? AlertCircle
                : t.state === "SEEDING"
                  ? ArrowUp
                  : t.state === "COMPLETED" || (t.state === "PAUSED" && t.pausedBy === "seed_limit")
                    ? Check
                    : t.state === "PAUSED"
                      ? Pause
                      : ArrowDown;

            return (
              <div
                key={t.id}
                className={`transfer-card ${density === "compact" ? "compact" : ""} ${
                  isSelected ? "selected" : ""
                }`}
                onClick={() => onSelect(t.id)}
              >
                <div className="transfer-icon-tile">
                  {t.category === "tv" ? (
                    <Tv size={18} />
                  ) : t.category === "anime" ? (
                    <Sparkles size={18} />
                  ) : (
                    <Film size={18} />
                  )}
                  <span className={`tile-status-badge ${status.tone}`} aria-hidden="true">
                    <TileBadgeIcon size={10} strokeWidth={2.7} />
                  </span>
                </div>

                <div className="transfer-body">
                  <div className="transfer-title-row">
                    <span className="transfer-name" title={t.name}>
                      {t.name}
                    </span>
                    {t.category && t.category !== "all" && (
                      <span className="tag-pill accent">
                        {t.category === "anime" ? "Anime" : t.category === "tv" ? "TV" : "Movie"}
                      </span>
                    )}
                    {badges.episode && <span className="tag-pill">{badges.episode}</span>}
                    {badges.resolution && <span className="tag-pill">{badges.resolution}</span>}
                    {badges.codec && <span className="tag-pill">{badges.codec}</span>}
                  </div>

                  <div className="progress-track">
                    <div
                      className={`progress-fill ${status.tone}`}
                      style={{ width: `${t.finished ? 100 : pctVal}%` }}
                    />
                  </div>

                  <div className="status-line">
                    <div className="status-left">
                      <span className={`tone-${status.tone}`} style={{ fontWeight: 500 }}>
                        {status.lead}
                      </span>
                      {!t.finished && target > 0 && (
                        <span>· {formatPercent(t.progressBytes, target)}</span>
                      )}
                      {t.peersLive > 0 && <span>· {t.peersLive} peers</span>}
                    </div>

                    <div className="status-right">
                      {t.downBps > 0 && (
                        <span className="tone-blue">↓ {formatSpeed(t.downBps)}</span>
                      )}
                      {t.upBps > 0 && (
                        <span className="tone-green">↑ {formatSpeed(t.upBps)}</span>
                      )}
                      <span>
                        {t.finished
                          ? formatBytes(target)
                          : `${formatBytes(t.progressBytes)} / ${formatBytes(target)}`}
                      </span>
                    </div>
                  </div>
                </div>

                <div className="transfer-actions" onClick={(e) => e.stopPropagation()}>
                  {isRunning ? (
                    <button
                      type="button"
                      className="icon-btn"
                      title="Pause"
                      aria-label={`Pause ${t.name}`}
                      onClick={() => onPause(t.id)}
                    >
                      <Pause size={15} />
                    </button>
                  ) : (
                    <button
                      type="button"
                      className="icon-btn"
                      title="Resume"
                      aria-label={`Resume ${t.name}`}
                      onClick={() => onResume(t.id)}
                    >
                      <Play size={15} />
                    </button>
                  )}
                  <button
                    type="button"
                    className="icon-btn"
                    title="Reveal in Folder"
                    aria-label={`Reveal ${t.name} in folder`}
                    onClick={() => onRevealFolder(t.outputFolder)}
                  >
                    <FolderOpen size={15} />
                  </button>
                  <button
                    type="button"
                    className="icon-btn"
                    title="Remove"
                    aria-label={`Remove ${t.name}`}
                    onClick={() => onRequestDelete(t)}
                  >
                    <Trash2 size={15} />
                  </button>
                </div>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}
