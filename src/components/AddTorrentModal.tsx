import { useEffect, useState } from "react";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { ClipboardPaste, Download, FileUp, FolderOpen, HardDrive, Loader2, X } from "lucide-react";
import { api } from "../lib/api";
import { formatBytes } from "../lib/format";
import type {
  FilePriority,
  FilePriorityEntry,
  MediaCategory,
  ResolvedMetadata,
} from "../types/fetcher";

interface AddTorrentModalProps {
  initialSource: string | null;
  initialCategory?: MediaCategory;
  defaultFolder: string;
  freeSpaceBytes: number | null;
  onClose: () => void;
  onAdded: (id: string) => void;
}

export function AddTorrentModal({
  initialSource,
  initialCategory = "all",
  defaultFolder,
  freeSpaceBytes,
  onClose,
  onAdded,
}: AddTorrentModalProps) {
  const [source, setSource] = useState(initialSource ?? "");
  const [category, setCategory] = useState<MediaCategory>(initialCategory);
  const [outputFolder, setOutputFolder] = useState<string>("");
  const [resolving, setResolving] = useState(false);
  const [adding, setAdding] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [meta, setMeta] = useState<ResolvedMetadata | null>(null);
  const [priorities, setPriorities] = useState<Record<number, FilePriority>>({});
  const [fileFilter, setFileFilter] = useState("");
  const [paused, setPaused] = useState(false);
  const [downLimitBps, setDownLimitBps] = useState<number>(0);
  const [upLimitBps, setUpLimitBps] = useState<number>(0);

  const runResolve = async (raw: string) => {
    const trimmed = raw.trim();
    if (!trimmed) return;
    setResolving(true);
    setError(null);
    setMeta(null);
    try {
      const m = await api.resolveMetadata(trimmed);
      setMeta(m);
      if (initialCategory === "all" && m.suggestedCategory !== "all") {
        setCategory(m.suggestedCategory);
      }
      const nextPrio: Record<number, FilePriority> = {};
      for (const f of m.files) nextPrio[f.index] = "normal";
      setPriorities(nextPrio);
    } catch (e) {
      setError(String(e));
    } finally {
      setResolving(false);
    }
  };

  useEffect(() => {
    if (initialSource) {
      void runResolve(initialSource);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [initialSource]);

  const handlePickTorrentFile = async () => {
    const picked = await openDialog({
      multiple: false,
      filters: [{ name: "Torrent files", extensions: ["torrent"] }],
    });
    if (typeof picked === "string") {
      setSource(picked);
      void runResolve(picked);
    }
  };

  const handlePickFolder = async () => {
    const picked = await openDialog({ directory: true, multiple: false });
    if (typeof picked === "string") {
      setOutputFolder(picked);
    }
  };

  const selectedBytes = meta
    ? meta.files.reduce(
        (sum, f) => (priorities[f.index] !== "skip" ? sum + f.length : sum),
        0,
      )
    : 0;
  const selectedCount = meta
    ? meta.files.filter((f) => priorities[f.index] !== "skip").length
    : 0;
  const spaceInsufficient =
    freeSpaceBytes != null && selectedBytes > 0 && selectedBytes > freeSpaceBytes;

  const filteredFiles = (meta?.files ?? []).filter((f) =>
    f.path.toLowerCase().includes(fileFilter.trim().toLowerCase()),
  );

  const setAllVisible = (prio: FilePriority) => {
    setPriorities((prev) => {
      const next = { ...prev };
      for (const f of filteredFiles) next[f.index] = prio;
      return next;
    });
  };

  const handleSubmit = async () => {
    const trimmed = source.trim();
    if (!trimmed) return;
    setAdding(true);
    setError(null);
    try {
      const filePriorities: FilePriorityEntry[] | null = meta
        ? meta.files.map((f) => ({
            index: f.index,
            priority: priorities[f.index] ?? "normal",
          }))
        : null;
      const id = await api.addTorrent({
        source: trimmed,
        outputFolder: outputFolder.trim() || null,
        category: category === "all" ? null : category,
        paused,
        filePriorities,
        downLimitBps: downLimitBps > 0 ? downLimitBps : null,
        upLimitBps: upLimitBps > 0 ? upLimitBps : null,
      });
      onAdded(id);
    } catch (e) {
      setError(String(e));
    } finally {
      setAdding(false);
    }
  };

  return (
    <div className="modal-scrim" onClick={onClose}>
      <div className="modal-sheet" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <div className="modal-title">Add Torrent</div>
          <button type="button" className="icon-btn" onClick={onClose} aria-label="Close">
            <X size={16} />
          </button>
        </div>

        <div className="modal-body" style={{ display: "flex", flexDirection: "column", gap: 12 }}>
          <div>
            <div style={{ fontSize: 12, fontWeight: 600, marginBottom: 6 }}>
              Magnet Link, Info Hash, or .torrent File
            </div>
            <div style={{ display: "flex", gap: 8 }}>
              <input
                type="text"
                className="input mono"
                style={{ flex: 1, fontSize: 12 }}
                placeholder="magnet:?xt=urn:btih:... , 40-char hash, or path to .torrent"
                autoFocus={!initialSource}
                value={source}
                onChange={(e) => setSource(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === "Enter" && source.trim() && !resolving) {
                    e.preventDefault();
                    void runResolve(source);
                  }
                }}
              />
              <button
                type="button"
                className="btn"
                title="Paste from clipboard"
                onClick={() =>
                  void navigator.clipboard
                    .readText()
                    .then((txt) => {
                      if (txt.trim()) {
                        setSource(txt.trim());
                        void runResolve(txt.trim());
                      }
                    })
                    .catch(() => {})
                }
              >
                <ClipboardPaste size={14} />
              </button>
              <button type="button" className="btn" onClick={() => void handlePickTorrentFile()}>
                <FileUp size={14} />
                <span>.torrent</span>
              </button>
              <button
                type="button"
                className="btn"
                disabled={resolving || !source.trim()}
                onClick={() => void runResolve(source)}
              >
                {resolving ? <Loader2 size={14} className="spin" /> : <span>Inspect</span>}
              </button>
            </div>
          </div>

          <div style={{ display: "flex", gap: 10, alignItems: "center", flexWrap: "wrap" }}>
            <div style={{ flex: 1, minWidth: 200 }}>
              <div style={{ fontSize: 12, fontWeight: 600, marginBottom: 5 }}>Category</div>
              <div className="segmented">
                {([
                  { id: "all", label: "Auto" },
                  { id: "movies", label: "Movies" },
                  { id: "tv", label: "TV" },
                  { id: "anime", label: "Anime" },
                ] as const).map((c) => (
                  <button
                    key={c.id}
                    type="button"
                    className={category === c.id ? "active" : ""}
                    onClick={() => setCategory(c.id)}
                  >
                    {c.label}
                  </button>
                ))}
              </div>
            </div>

            <div style={{ flex: 1, minWidth: 220 }}>
              <div style={{ fontSize: 12, fontWeight: 600, marginBottom: 5 }}>Save To</div>
              <div style={{ display: "flex", gap: 6 }}>
                <input
                  type="text"
                  className="input mono"
                  style={{ flex: 1, fontSize: 11.5 }}
                  placeholder={defaultFolder || "Default downloads folder"}
                  value={outputFolder}
                  onChange={(e) => setOutputFolder(e.target.value)}
                />
                <button type="button" className="btn" onClick={() => void handlePickFolder()}>
                  <FolderOpen size={14} />
                </button>
              </div>
            </div>
          </div>

          {error && (
            <div
              style={{
                padding: "9px 12px",
                borderRadius: 8,
                background: "rgba(255, 69, 58, 0.12)",
                color: "var(--status-red)",
                fontSize: 12.5,
              }}
            >
              {error}
            </div>
          )}

          {resolving && (
            <div
              style={{
                padding: 20,
                borderRadius: 10,
                background: "var(--bg-surface-secondary)",
                display: "flex",
                alignItems: "center",
                gap: 10,
                fontSize: 13,
              }}
            >
              <Loader2 size={16} className="spin" />
              <span>Resolving torrent metadata from peers and DHT…</span>
            </div>
          )}

          {meta && (
            <div
              style={{
                background: "var(--bg-surface-secondary)",
                borderRadius: 10,
                padding: 12,
                display: "flex",
                flexDirection: "column",
                gap: 8,
              }}
            >
              <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 8 }}>
                <div style={{ fontWeight: 600, fontSize: 13.5, wordBreak: "break-word" }}>
                  {meta.name}
                </div>
                <span className="tag-pill accent tabular">
                  {selectedCount}/{meta.files.length} · {formatBytes(selectedBytes)}
                </span>
              </div>

              <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 8 }}>
                <input
                  type="text"
                  className="input"
                  style={{ flex: 1, height: 26, fontSize: 12 }}
                  placeholder="Filter files…"
                  value={fileFilter}
                  onChange={(e) => setFileFilter(e.target.value)}
                />
                <button
                  type="button"
                  className="btn"
                  style={{ height: 26, fontSize: 11.5 }}
                  onClick={() => setAllVisible("normal")}
                >
                  Select All
                </button>
                <button
                  type="button"
                  className="btn"
                  style={{ height: 26, fontSize: 11.5 }}
                  onClick={() => setAllVisible("skip")}
                >
                  Skip All
                </button>
              </div>

              <div style={{ maxHeight: 220, overflowY: "auto" }}>
                {filteredFiles.map((f) => {
                  const prio = priorities[f.index] ?? "normal";
                  return (
                    <div key={f.index} className="file-row">
                      <input
                        type="checkbox"
                        checked={prio !== "skip"}
                        onChange={(e) =>
                          setPriorities((p) => ({
                            ...p,
                            [f.index]: e.target.checked ? "normal" : "skip",
                          }))
                        }
                      />
                      <div style={{ flex: 1, minWidth: 0 }}>
                        <div className="file-name">{f.path}</div>
                        <div className="file-meta">{formatBytes(f.length)}</div>
                      </div>
                      {prio !== "skip" && (
                        <select
                          className="input"
                          style={{ height: 24, fontSize: 11.5, padding: "0 5px" }}
                          value={prio}
                          onChange={(e) =>
                            setPriorities((p) => ({
                              ...p,
                              [f.index]: e.target.value as FilePriority,
                            }))
                          }
                        >
                          <option value="first">First</option>
                          <option value="normal">Normal</option>
                        </select>
                      )}
                    </div>
                  );
                })}
              </div>

              {freeSpaceBytes != null && (
                <div
                  style={{
                    display: "flex",
                    alignItems: "center",
                    gap: 6,
                    fontSize: 11.5,
                    color: spaceInsufficient ? "var(--status-red)" : "var(--text-secondary)",
                  }}
                >
                  <HardDrive size={13} />
                  <span>
                    {spaceInsufficient
                      ? `Not enough space: needs ${formatBytes(selectedBytes)}, only ${formatBytes(freeSpaceBytes)} free.`
                      : `${formatBytes(freeSpaceBytes)} available on disk`}
                  </span>
                </div>
              )}
            </div>
          )}

          <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 10, flexWrap: "wrap" }}>
            <label style={{ display: "flex", alignItems: "center", gap: 8, fontSize: 12.5 }}>
              <input
                type="checkbox"
                checked={paused}
                onChange={(e) => setPaused(e.target.checked)}
              />
              <span>Add in paused state</span>
            </label>

            <div style={{ display: "flex", alignItems: "center", gap: 6, fontSize: 12 }}>
              <span style={{ color: "var(--text-secondary)" }}>Limits</span>
              <select
                className="input"
                style={{ height: 26, fontSize: 11.5 }}
                value={downLimitBps}
                onChange={(e) => setDownLimitBps(Number(e.target.value))}
                aria-label="Per-torrent download limit"
              >
                <option value={0}>↓ Unlimited</option>
                <option value={2 * 1024 * 1024}>↓ 2 MB/s</option>
                <option value={5 * 1024 * 1024}>↓ 5 MB/s</option>
                <option value={10 * 1024 * 1024}>↓ 10 MB/s</option>
                <option value={25 * 1024 * 1024}>↓ 25 MB/s</option>
              </select>
              <select
                className="input"
                style={{ height: 26, fontSize: 11.5 }}
                value={upLimitBps}
                onChange={(e) => setUpLimitBps(Number(e.target.value))}
                aria-label="Per-torrent upload limit"
              >
                <option value={0}>↑ Unlimited</option>
                <option value={512 * 1024}>↑ 512 KB/s</option>
                <option value={2 * 1024 * 1024}>↑ 2 MB/s</option>
                <option value={5 * 1024 * 1024}>↑ 5 MB/s</option>
              </select>
            </div>
          </div>
        </div>

        <div className="modal-footer">
          <button type="button" className="btn" onClick={onClose}>
            Cancel
          </button>
          <button
            type="button"
            className="btn btn-primary"
            disabled={adding || !source.trim() || (meta != null && selectedCount === 0)}
            onClick={() => void handleSubmit()}
          >
            {adding ? <Loader2 size={14} className="spin" /> : <Download size={14} />}
            <span>{adding ? "Adding…" : "Start Download"}</span>
          </button>
        </div>
      </div>
    </div>
  );
}
