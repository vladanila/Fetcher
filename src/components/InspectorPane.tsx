import { useEffect, useState } from "react";
import {
  Copy,
  FolderOpen,
  Pause,
  Play,
  Plus,
  RefreshCw,
  Trash2,
  X,
} from "lucide-react";
import { api } from "../lib/api";
import {
  formatBytes,
  formatEta,
  formatPercent,
  formatSpeed,
  isVideoFilename,
  transferStatusLabel,
} from "../lib/format";
import type { FilePriority, TorrentDetail, TorrentSnapshot } from "../types/fetcher";

interface InspectorPaneProps {
  torrentId: string;
  snapshot: TorrentSnapshot | null;
  onClose: () => void;
  onPause: (id: string) => void;
  onResume: (id: string) => void;
  onDelete: (t: TorrentSnapshot) => void;
  onStreamFile: (id: string, fileIndex: number, fileName: string) => void;
  onRevealFolder: (folder: string) => void;
  onNotice: (msg: string) => void;
}

type InspectorTab = "overview" | "files" | "peers" | "trackers" | "pieces";

interface SpeedSample {
  down: number;
  up: number;
}

const MAX_SAMPLES = 36;

export function InspectorPane({
  torrentId,
  snapshot,
  onClose,
  onPause,
  onResume,
  onDelete,
  onStreamFile,
  onRevealFolder,
  onNotice,
}: InspectorPaneProps) {
  const [tab, setTab] = useState<InspectorTab>("overview");
  const [detail, setDetail] = useState<TorrentDetail | null>(null);
  const [pieces, setPieces] = useState<number[] | null>(null);
  const [history, setHistory] = useState<SpeedSample[]>([]);
  const [trackerInput, setTrackerInput] = useState("");
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    setHistory([]);
    setPieces(null);
  }, [torrentId]);

  useEffect(() => {
    if (!snapshot) return;
    setHistory((prev) => [
      ...prev.slice(-(MAX_SAMPLES - 1)),
      { down: snapshot.downBps, up: snapshot.upBps },
    ]);
  }, [torrentId, snapshot?.downBps, snapshot?.upBps, snapshot?.progressBytes, snapshot?.uploadedBytes]);

  useEffect(() => {
    let active = true;
    const load = async () => {
      try {
        const d = await api.getTorrentDetail(torrentId);
        if (active) setDetail(d);
        if (tab === "pieces") {
          const bf = await api.getPieceBitfield(torrentId);
          if (active) setPieces(bf);
        }
      } catch {
        // Handled cleanly if torrent was removed
      }
    };
    void load();
    const timer = setInterval(() => void load(), 1200);
    return () => {
      active = false;
      clearInterval(timer);
    };
  }, [torrentId, tab]);

  const snap = snapshot ?? detail?.snapshot;
  if (!snap) return null;

  const status = transferStatusLabel(snap);
  const isRunning =
    snap.state === "DOWNLOADING" ||
    snap.state === "SEEDING" ||
    snap.state === "QUEUED" ||
    snap.state === "INITIALIZING" ||
    snap.state === "CHECKING";

  const peak = Math.max(1, ...history.map((s) => Math.max(s.down, s.up)));

  const handlePriority = async (index: number, priority: FilePriority) => {
    try {
      await api.setFilePriorities(torrentId, [{ index, priority }]);
      const d = await api.getTorrentDetail(torrentId);
      setDetail(d);
    } catch (e) {
      onNotice(String(e));
    }
  };

  const handleAddTracker = async () => {
    const urls = trackerInput
      .split(/\s+/)
      .map((s) => s.trim())
      .filter(Boolean);
    if (urls.length === 0) return;
    setBusy(true);
    try {
      const added = await api.addTrackers(torrentId, urls);
      setTrackerInput("");
      onNotice(`Added ${added} tracker${added === 1 ? "" : "s"}.`);
      setDetail(await api.getTorrentDetail(torrentId));
    } catch (e) {
      onNotice(String(e));
    } finally {
      setBusy(false);
    }
  };

  const handleCopyMagnet = async () => {
    if (!detail?.magnetUri) return;
    await navigator.clipboard.writeText(detail.magnetUri);
    onNotice("Magnet link copied.");
  };

  const pieceCounts = (pieces ?? []).reduce(
    (acc, v) => {
      if (v === 1) acc.have += 1;
      else if (v === 2) acc.partial += 1;
      else acc.missing += 1;
      return acc;
    },
    { have: 0, partial: 0, missing: 0 },
  );

  return (
    <aside className="inspector">
      <div className="inspector-header">
        <div className="inspector-top-row">
          <div className="inspector-title">{snap.name}</div>
          <button
            type="button"
            className="icon-btn"
            onClick={onClose}
            aria-label="Close inspector"
          >
            <X size={16} />
          </button>
        </div>

        <div style={{ display: "flex", alignItems: "center", gap: 6, flexWrap: "wrap" }}>
          <button
            type="button"
            className="btn"
            onClick={() => (isRunning ? onPause(snap.id) : onResume(snap.id))}
          >
            {isRunning ? <Pause size={13} /> : <Play size={13} />}
            <span>{isRunning ? "Pause" : "Resume"}</span>
          </button>
          <button
            type="button"
            className="btn"
            onClick={() => onRevealFolder(snap.outputFolder)}
          >
            <FolderOpen size={13} />
            <span>Folder</span>
          </button>
          <button type="button" className="btn" onClick={() => void handleCopyMagnet()}>
            <Copy size={13} />
            <span>Magnet</span>
          </button>
          <button
            type="button"
            className="icon-btn"
            title="Remove torrent"
            onClick={() => onDelete(snap)}
          >
            <Trash2 size={15} />
          </button>
        </div>

        <div className="segmented" style={{ width: "100%", justifyContent: "space-between" }}>
          {(["overview", "files", "peers", "trackers", "pieces"] as const).map((t) => (
            <button
              key={t}
              type="button"
              className={tab === t ? "active" : ""}
              style={{ flex: 1, textTransform: "capitalize" }}
              onClick={() => setTab(t)}
            >
              {t}
            </button>
          ))}
        </div>
      </div>

      <div className="inspector-scroll">
        {tab === "overview" && (
          <>
            <div className="inspector-card">
              <div style={{ display: "flex", justifyContent: "space-between", marginBottom: 8 }}>
                <span className={`tone-${status.tone}`} style={{ fontWeight: 600, fontSize: 12.5 }}>
                  {status.lead}
                </span>
                <span className="tabular" style={{ fontSize: 12.5, fontWeight: 600 }}>
                  {formatPercent(snap.progressBytes, snap.includedBytes || snap.totalBytes)}
                </span>
              </div>
              <div className="progress-track">
                <div
                  className={`progress-fill ${status.tone}`}
                  style={{
                    width: `${
                      snap.finished
                        ? 100
                        : snap.includedBytes > 0
                          ? Math.min(100, (snap.progressBytes / snap.includedBytes) * 100)
                          : 0
                    }%`,
                  }}
                />
              </div>
              <div className="stat-grid" style={{ marginTop: 12 }}>
                <div>
                  <div className="stat-cell-label">Downloaded</div>
                  <div className="stat-cell-val">
                    {formatBytes(snap.progressBytes)} /{" "}
                    {formatBytes(snap.includedBytes || snap.totalBytes)}
                  </div>
                </div>
                <div>
                  <div className="stat-cell-label">Uploaded</div>
                  <div className="stat-cell-val">
                    {formatBytes(snap.uploadedBytes)} (Ratio {snap.ratio.toFixed(2)})
                  </div>
                </div>
                <div>
                  <div className="stat-cell-label">ETA</div>
                  <div className="stat-cell-val">{formatEta(snap.etaSecs)}</div>
                </div>
                <div>
                  <div className="stat-cell-label">Peers / Seeds</div>
                  <div className="stat-cell-val">
                    {snap.peersLive} connected{snap.seedsLive != null ? ` (${snap.seedsLive} seeds)` : ""}
                  </div>
                </div>
              </div>
            </div>

            <div className="inspector-card">
              <div style={{ display: "flex", justifyContent: "space-between", fontSize: 12 }}>
                <span style={{ fontWeight: 600 }}>Transfer Activity</span>
                <span className="tabular" style={{ color: "var(--text-secondary)" }}>
                  Peak {formatSpeed(peak === 1 ? 0 : peak)}
                </span>
              </div>
              <div className="sparkline-bars">
                {history.map((s, idx) => (
                  <div key={idx} className="spark-col">
                    <div
                      className="spark-down"
                      style={{ height: `${Math.max(4, (s.down / peak) * 100)}%` }}
                    />
                    <div
                      className="spark-up"
                      style={{ height: `${Math.max(4, (s.up / peak) * 100)}%` }}
                    />
                  </div>
                ))}
              </div>
              <div style={{ display: "flex", gap: 14, marginTop: 8, fontSize: 11.5 }}>
                <span className="tone-blue tabular">↓ {formatSpeed(snap.downBps)}</span>
                <span className="tone-green tabular">↑ {formatSpeed(snap.upBps)}</span>
              </div>
            </div>

            <div className="inspector-card">
              <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", marginBottom: 8 }}>
                <span style={{ fontWeight: 600, fontSize: 12.5 }}>Bandwidth Caps</span>
                <span style={{ fontSize: 11, color: "var(--text-tertiary)" }}>Applies on restart</span>
              </div>
              <div className="stat-grid">
                <div>
                  <div className="stat-cell-label">Download Cap</div>
                  <select
                    className="input"
                    style={{ width: "100%", height: 28, fontSize: 12 }}
                    value={snap.downLimitBps}
                    onChange={(e) =>
                      void api
                        .setTorrentLimits(snap.id, Number(e.target.value), snap.upLimitBps)
                        .catch((err) => onNotice(String(err)))
                    }
                  >
                    <option value={0}>Unlimited</option>
                    <option value={2 * 1024 * 1024}>2 MB/s</option>
                    <option value={5 * 1024 * 1024}>5 MB/s</option>
                    <option value={10 * 1024 * 1024}>10 MB/s</option>
                    <option value={25 * 1024 * 1024}>25 MB/s</option>
                  </select>
                </div>
                <div>
                  <div className="stat-cell-label">Upload Cap</div>
                  <select
                    className="input"
                    style={{ width: "100%", height: 28, fontSize: 12 }}
                    value={snap.upLimitBps}
                    onChange={(e) =>
                      void api
                        .setTorrentLimits(snap.id, snap.downLimitBps, Number(e.target.value))
                        .catch((err) => onNotice(String(err)))
                    }
                  >
                    <option value={0}>Unlimited</option>
                    <option value={512 * 1024}>512 KB/s</option>
                    <option value={2 * 1024 * 1024}>2 MB/s</option>
                    <option value={5 * 1024 * 1024}>5 MB/s</option>
                  </select>
                </div>
              </div>
            </div>

            <div className="inspector-card">
              <div className="stat-cell-label">Save Location</div>
              <div
                className="mono"
                style={{ fontSize: 11.5, wordBreak: "break-all", marginBottom: 10, userSelect: "text" }}
              >
                {snap.outputFolder}
              </div>
              <div className="stat-cell-label">Info Hash</div>
              <div className="mono" style={{ fontSize: 11.5, wordBreak: "break-all", userSelect: "text" }}>
                {snap.id}
              </div>
            </div>
          </>
        )}

        {tab === "files" && (
          <div className="inspector-card" style={{ padding: "6px 10px" }}>
            {!detail || detail.files.length === 0 ? (
              <div style={{ padding: 12, color: "var(--text-secondary)", fontSize: 12.5 }}>
                Waiting for torrent file list…
              </div>
            ) : (
              detail.files.map((f) => {
                const video = isVideoFilename(f.path);
                const fileName = f.path.split(/[\\/]/).pop() || f.path;
                return (
                  <div key={f.index} className="file-row">
                    <div style={{ flex: 1, minWidth: 0 }}>
                      <div className="file-name">{f.path}</div>
                      <div className="file-meta">
                        {formatBytes(f.progressBytes)} / {formatBytes(f.length)} ·{" "}
                        {formatPercent(f.progressBytes, f.length)}
                        {video && f.streamReadyBytes > 256 * 1024 ? " · Stream ready" : ""}
                      </div>
                    </div>

                    {video && f.included && (
                      <button
                        type="button"
                        className="btn"
                        style={{ height: 26, padding: "0 9px", fontSize: 11.5 }}
                        onClick={() => onStreamFile(snap.id, f.index, fileName)}
                        title="Stream or play video"
                      >
                        <Play size={12} />
                        <span>Play</span>
                      </button>
                    )}

                    <select
                      className="input"
                      style={{ height: 26, fontSize: 11.5, padding: "0 6px" }}
                      value={f.priority}
                      onChange={(e) => void handlePriority(f.index, e.target.value as FilePriority)}
                      aria-label={`Priority for ${f.path}`}
                    >
                      <option value="first">First</option>
                      <option value="normal">Normal</option>
                      <option value="skip">Skip</option>
                    </select>
                  </div>
                );
              })
            )}
          </div>
        )}

        {tab === "peers" && (
          <div className="inspector-card" style={{ padding: "6px 10px" }}>
            {!detail || detail.peers.length === 0 ? (
              <div style={{ padding: 12, color: "var(--text-secondary)", fontSize: 12.5 }}>
                No connected peers right now.
              </div>
            ) : (
              detail.peers.map((p) => (
                <div key={p.addr} className="file-row">
                  <div style={{ flex: 1, minWidth: 0 }}>
                    <div className="mono" style={{ fontSize: 12, fontWeight: 500 }}>
                      {p.addr}
                    </div>
                    <div className="file-meta">
                      {p.client || "Unknown client"} · {p.state}
                    </div>
                  </div>
                  <div style={{ textAlign: "right", fontSize: 11.5 }} className="tabular">
                    <div className="tone-blue">↓ {formatSpeed(p.downBps)}</div>
                    <div className="tone-green">↑ {formatSpeed(p.upBps)}</div>
                  </div>
                </div>
              ))
            )}
          </div>
        )}

        {tab === "trackers" && (
          <>
            <div style={{ display: "flex", gap: 6, marginBottom: 10 }}>
              <input
                type="text"
                className="input"
                style={{ flex: 1 }}
                placeholder="Add tracker URL (udp:// or https://)"
                value={trackerInput}
                onChange={(e) => setTrackerInput(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === "Enter" && trackerInput.trim() && !busy) {
                    e.preventDefault();
                    void handleAddTracker();
                  }
                }}
              />
              <button
                type="button"
                className="btn btn-primary"
                disabled={busy || !trackerInput.trim()}
                onClick={() => void handleAddTracker()}
              >
                <Plus size={14} />
              </button>
              <button
                type="button"
                className="btn"
                title="Reannounce to trackers"
                onClick={() =>
                  void api
                    .reannounceTorrent(torrentId)
                    .then(() => onNotice("Asked trackers for peers."))
                    .catch((e) => onNotice(String(e)))
                }
              >
                <RefreshCw size={13} />
              </button>
            </div>
            <div className="inspector-card" style={{ padding: "6px 10px" }}>
              {!detail || detail.trackers.length === 0 ? (
                <div style={{ padding: 12, color: "var(--text-secondary)", fontSize: 12.5 }}>
                  Using DHT & PEX (no trackers configured).
                </div>
              ) : (
                detail.trackers.map((tr) => (
                  <div key={tr.url} className="file-row">
                    <div style={{ flex: 1, minWidth: 0 }}>
                      <div className="mono" style={{ fontSize: 11.5, wordBreak: "break-all" }}>
                        {tr.url}
                      </div>
                      <div className="file-meta">
                        {tr.status}
                        {tr.message ? ` · ${tr.message}` : ""}
                      </div>
                    </div>
                    <button
                      type="button"
                      className="icon-btn"
                      title="Remove tracker"
                      onClick={() =>
                        void api
                          .removeTracker(torrentId, tr.url)
                          .then(async () => setDetail(await api.getTorrentDetail(torrentId)))
                          .catch((e) => onNotice(String(e)))
                      }
                    >
                      <X size={13} />
                    </button>
                  </div>
                ))
              )}
            </div>
          </>
        )}

        {tab === "pieces" && (
          <div className="inspector-card">
            <div style={{ display: "flex", justifyContent: "space-between", marginBottom: 10 }}>
              <span style={{ fontWeight: 600, fontSize: 12.5 }}>Piece Map (16 × 16)</span>
              <span className="tabular" style={{ fontSize: 11.5, color: "var(--text-secondary)" }}>
                {detail ? `${detail.pieceCount} pieces (${formatBytes(detail.pieceLength)} each)` : "—"}
              </span>
            </div>
            <div className="piece-grid">
              {(pieces ?? Array.from({ length: 256 }, () => 0)).map((v, idx) => (
                <div
                  key={idx}
                  className={`piece-cell ${v === 1 ? "have" : v === 2 ? "partial" : "missing"}`}
                />
              ))}
            </div>
            <div style={{ display: "flex", gap: 12, marginTop: 10, fontSize: 11.5, color: "var(--text-secondary)" }}>
              <span>Have {pieceCounts.have}</span>
              <span>Partial {pieceCounts.partial}</span>
              <span>Missing {pieceCounts.missing}</span>
            </div>
          </div>
        )}
      </div>
    </aside>
  );
}
