import { useEffect, useMemo, useState } from "react";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { Download } from "lucide-react";
import { api } from "./lib/api";
import { matchesTransferFilter, sortTorrents } from "./lib/format";
import { Sidebar, type ActiveTab } from "./components/Sidebar";
import { Toolbar } from "./components/Toolbar";
import { TransferList } from "./components/TransferList";
import { InspectorPane } from "./components/InspectorPane";
import { SearchView, type SearchViewState } from "./components/SearchView";
import { SettingsView } from "./components/SettingsView";
import { AddTorrentModal } from "./components/AddTorrentModal";
import { DeleteModal } from "./components/DeleteModal";
import { PlayerModal } from "./components/PlayerModal";
import type {
  FetcherSettings,
  MediaCategory,
  ProviderMeta,
  TelemetryPayload,
  TorrentSnapshot,
  TransferFilter,
  TransferSortKey,
} from "./types/fetcher";

const EMPTY_TELEMETRY: TelemetryPayload = {
  torrents: [],
  totalDownBps: 0,
  totalUpBps: 0,
  streamPort: 0,
  dhtEnabled: true,
  listenPort: 0,
  defaultFolder: "",
  freeSpaceBytes: null,
};

export function App() {
  const [activeTab, setActiveTab] = useState<ActiveTab>("transfers");
  const [transferFilter, setTransferFilter] = useState<TransferFilter>("all");
  const [filterText, setFilterText] = useState("");
  const [sortKey, setSortKey] = useState<TransferSortKey>("added");
  const [sortDir, setSortDir] = useState<"asc" | "desc">("desc");
  const [telemetry, setTelemetry] = useState<TelemetryPayload>(EMPTY_TELEMETRY);
  const [settings, setSettings] = useState<FetcherSettings | null>(null);
  const [providers, setProviders] = useState<ProviderMeta[]>([]);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [addModal, setAddModal] = useState<{
    open: boolean;
    source: string | null;
    category: MediaCategory;
  }>({ open: false, source: null, category: "all" });
  const [deleteTarget, setDeleteTarget] = useState<TorrentSnapshot | null>(null);
  const [playerTarget, setPlayerTarget] = useState<{ url: string; fileName: string } | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [dragActive, setDragActive] = useState(false);
  const [searchState, setSearchState] = useState<SearchViewState>({
    query: "",
    category: "all",
    sort: "best",
    sourceFilter: null,
    response: null,
  });

  const defaultAddCategory: MediaCategory =
    transferFilter === "movies" || transferFilter === "tv" || transferFilter === "anime"
      ? transferFilter
      : "all";

  const showNotice = (msg: string) => {
    setNotice(msg);
    setTimeout(() => {
      setNotice((curr) => (curr === msg ? null : curr));
    }, 3400);
  };

  useEffect(() => {
    let unlistenTelemetry: (() => void) | undefined;
    let unlistenOpen: (() => void) | undefined;
    void api.getTelemetry().then(setTelemetry).catch(() => {});
    void api.getSettings().then(setSettings).catch(() => {});
    void api.listSearchProviders().then(setProviders).catch(() => {});
    void api
      .takePendingSources()
      .then((pending) => {
        if (pending.length > 0) {
          setAddModal({ open: true, source: pending[pending.length - 1], category: "all" });
        }
      })
      .catch(() => {});
    void api
      .onTelemetry((payload) => {
        setTelemetry(payload);
      })
      .then((fn) => {
        unlistenTelemetry = fn;
      });
    void api
      .onOpenSource((src) => {
        setAddModal({ open: true, source: src, category: "all" });
      })
      .then((fn) => {
        unlistenOpen = fn;
      });
    return () => {
      unlistenTelemetry?.();
      unlistenOpen?.();
    };
  }, []);

  // Drag-and-drop .torrent file support on the desktop window
  useEffect(() => {
    let unlisten: (() => void) | undefined;
    try {
      void getCurrentWebview()
        .onDragDropEvent((event) => {
          if (event.payload.type === "enter" || event.payload.type === "over") {
            setDragActive(true);
          } else if (event.payload.type === "leave") {
            setDragActive(false);
          } else if (event.payload.type === "drop") {
            setDragActive(false);
            const torrentPath = event.payload.paths.find((p) =>
              p.toLowerCase().endsWith(".torrent"),
            );
            if (torrentPath) {
              setAddModal({ open: true, source: torrentPath, category: defaultAddCategory });
            } else if (event.payload.paths.length > 0) {
              showNotice("Drop a .torrent file to start a download.");
            }
          }
        })
        .then((fn) => {
          unlisten = fn;
        })
        .catch(() => {});
    } catch {
      // Running in non-Tauri browser preview
    }
    return () => {
      unlisten?.();
    };
  }, [defaultAddCategory]);

  // Apply light/dark theme and accent color to document root
  useEffect(() => {
    if (!settings) return;
    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    const apply = () => {
      const dark =
        settings.themeMode === "dark" ||
        (settings.themeMode === "system" && mq.matches);
      document.documentElement.setAttribute("data-theme", dark ? "dark" : "light");
      document.documentElement.setAttribute("data-accent", settings.accent);
    };
    apply();
    mq.addEventListener("change", apply);
    return () => mq.removeEventListener("change", apply);
  }, [settings]);

  // Desktop keyboard shortcuts
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        if (playerTarget) setPlayerTarget(null);
        else if (deleteTarget) setDeleteTarget(null);
        else if (addModal.open) setAddModal({ open: false, source: null, category: "all" });
      } else if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "n") {
        e.preventDefault();
        setAddModal({ open: true, source: null, category: defaultAddCategory });
      } else if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setActiveTab("search");
      } else if ((e.metaKey || e.ctrlKey) && e.key === ",") {
        e.preventDefault();
        setActiveTab("settings");
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [playerTarget, deleteTarget, addModal.open, defaultAddCategory]);

  const counts = useMemo<Record<TransferFilter, number>>(() => {
    const out: Record<TransferFilter, number> = {
      all: telemetry.torrents.length,
      downloading: 0,
      seeding: 0,
      paused: 0,
      completed: 0,
      movies: 0,
      tv: 0,
      anime: 0,
    };
    for (const t of telemetry.torrents) {
      if (matchesTransferFilter(t, "downloading")) out.downloading += 1;
      if (matchesTransferFilter(t, "seeding")) out.seeding += 1;
      if (matchesTransferFilter(t, "paused")) out.paused += 1;
      if (matchesTransferFilter(t, "completed")) out.completed += 1;
      if (matchesTransferFilter(t, "movies")) out.movies += 1;
      if (matchesTransferFilter(t, "tv")) out.tv += 1;
      if (matchesTransferFilter(t, "anime")) out.anime += 1;
    }
    return out;
  }, [telemetry.torrents]);

  const visibleTorrents = useMemo(() => {
    const q = filterText.trim().toLowerCase();
    const filtered = telemetry.torrents.filter(
      (t) =>
        matchesTransferFilter(t, transferFilter) &&
        (!q || t.name.toLowerCase().includes(q)),
    );
    return sortTorrents(filtered, sortKey, sortDir);
  }, [telemetry.torrents, transferFilter, filterText, sortKey, sortDir]);

  const selectedSnapshot = useMemo(
    () => telemetry.torrents.find((t) => t.id === selectedId) ?? null,
    [telemetry.torrents, selectedId],
  );

  useEffect(() => {
    if (selectedId && !selectedSnapshot) {
      setSelectedId(null);
    }
  }, [selectedId, selectedSnapshot]);

  const addedHashes = useMemo(
    () => new Set(telemetry.torrents.map((t) => t.id.toLowerCase())),
    [telemetry.torrents],
  );

  const anyRunning = telemetry.torrents.some(
    (t) =>
      t.state === "DOWNLOADING" ||
      t.state === "SEEDING" ||
      t.state === "QUEUED" ||
      t.state === "INITIALIZING",
  );
  const anyPaused = telemetry.torrents.some((t) => t.state === "PAUSED");

  const toolbarTitle =
    activeTab === "search"
      ? "Movies, TV & Anime"
      : activeTab === "settings"
        ? "Settings"
        : transferFilter === "all"
          ? "All Downloads"
          : transferFilter === "tv"
            ? "TV Shows"
            : transferFilter.charAt(0).toUpperCase() + transferFilter.slice(1);

  const handleSaveSettings = async (next: FetcherSettings) => {
    setSettings(next);
    try {
      const saved = await api.updateSettings(next);
      setSettings(saved);
    } catch (e) {
      showNotice(String(e));
    }
  };

  const handleStreamFile = async (id: string, fileIndex: number, fileName: string) => {
    try {
      const url = await api.streamUrl(id, fileIndex);
      setPlayerTarget({ url, fileName });
    } catch (e) {
      showNotice(String(e));
    }
  };

  return (
    <div className="app-shell">
      <Sidebar
        activeTab={activeTab}
        transferFilter={transferFilter}
        counts={counts}
        freeSpaceBytes={telemetry.freeSpaceBytes}
        dhtEnabled={telemetry.dhtEnabled}
        listenPort={telemetry.listenPort}
        onSelectTransfers={(f) => {
          setTransferFilter(f);
          setActiveTab("transfers");
        }}
        onSelectTab={setActiveTab}
      />

      <div className="main-pane">
        <Toolbar
          activeTab={activeTab}
          title={toolbarTitle}
          filterText={filterText}
          onFilterTextChange={setFilterText}
          totalDownBps={telemetry.totalDownBps}
          totalUpBps={telemetry.totalUpBps}
          anyRunning={anyRunning}
          anyPaused={anyPaused}
          onPauseAll={() => void api.pauseAll().catch((e) => showNotice(String(e)))}
          onResumeAll={() => void api.resumeAll().catch((e) => showNotice(String(e)))}
          onOpenAdd={() =>
            setAddModal({ open: true, source: null, category: defaultAddCategory })
          }
        />

        <div className="workspace-split">
          <main className="list-scroll">
            {activeTab === "transfers" && (
              <TransferList
                torrents={visibleTorrents}
                totalCount={telemetry.torrents.length}
                selectedId={selectedId}
                sortKey={sortKey}
                sortDir={sortDir}
                density={settings?.rowDensity ?? "comfortable"}
                onSelect={(id) => setSelectedId((curr) => (curr === id ? null : id))}
                onChangeSort={setSortKey}
                onToggleDir={() => setSortDir((d) => (d === "desc" ? "asc" : "desc"))}
                onPause={(id) => void api.pauseTorrent(id).catch((e) => showNotice(String(e)))}
                onResume={(id) => void api.resumeTorrent(id).catch((e) => showNotice(String(e)))}
                onRevealFolder={(folder) =>
                  void api.revealFolder(folder).catch((e) => showNotice(String(e)))
                }
                onRequestDelete={setDeleteTarget}
                onOpenAdd={() =>
                  setAddModal({ open: true, source: null, category: defaultAddCategory })
                }
                onGoSearch={() => setActiveTab("search")}
              />
            )}

            {activeTab === "search" && (
              <SearchView
                state={searchState}
                onChangeState={setSearchState}
                addedHashes={addedHashes}
                warnUnsafeSources={settings?.warnUnsafeSources ?? true}
                onAddMagnet={(magnet, category) =>
                  setAddModal({ open: true, source: magnet, category })
                }
                onNotice={showNotice}
              />
            )}

            {activeTab === "settings" && settings && (
              <SettingsView
                settings={settings}
                providers={providers}
                onSave={(next) => void handleSaveSettings(next)}
              />
            )}
          </main>

          {activeTab === "transfers" && selectedId && (
            <InspectorPane
              torrentId={selectedId}
              snapshot={selectedSnapshot}
              onClose={() => setSelectedId(null)}
              onPause={(id) => void api.pauseTorrent(id).catch((e) => showNotice(String(e)))}
              onResume={(id) => void api.resumeTorrent(id).catch((e) => showNotice(String(e)))}
              onDelete={setDeleteTarget}
              onStreamFile={(id, idx, name) => void handleStreamFile(id, idx, name)}
              onRevealFolder={(folder) =>
                void api.revealFolder(folder).catch((e) => showNotice(String(e)))
              }
              onNotice={showNotice}
            />
          )}
        </div>
      </div>

      {addModal.open && (
        <AddTorrentModal
          initialSource={addModal.source}
          initialCategory={addModal.category}
          defaultFolder={telemetry.defaultFolder}
          freeSpaceBytes={telemetry.freeSpaceBytes}
          onClose={() => setAddModal({ open: false, source: null, category: "all" })}
          onAdded={(id) => {
            setAddModal({ open: false, source: null, category: "all" });
            setActiveTab("transfers");
            setSelectedId(id);
            showNotice("Added torrent to queue.");
          }}
        />
      )}

      {deleteTarget && (
        <DeleteModal
          torrent={deleteTarget}
          onClose={() => setDeleteTarget(null)}
          onConfirm={(deleteFiles) => {
            const target = deleteTarget;
            setDeleteTarget(null);
            void api
              .deleteTorrent(target.id, deleteFiles)
              .then(() => {
                if (selectedId === target.id) setSelectedId(null);
                showNotice(
                  deleteFiles
                    ? "Removed torrent and deleted files."
                    : "Removed torrent from list.",
                );
              })
              .catch((e) => showNotice(String(e)));
          }}
        />
      )}

      {playerTarget && (
        <PlayerModal
          url={playerTarget.url}
          fileName={playerTarget.fileName}
          onClose={() => setPlayerTarget(null)}
          onNotice={showNotice}
        />
      )}

      {notice && (
        <div
          style={{
            position: "fixed",
            bottom: 18,
            right: 22,
            zIndex: 80,
            background: "var(--bg-sheet)",
            backdropFilter: "blur(20px)",
            padding: "9px 14px",
            borderRadius: 10,
            boxShadow: "var(--shadow-sheet)",
            fontSize: 12.5,
            fontWeight: 500,
          }}
        >
          {notice}
        </div>
      )}

      {dragActive && (
        <div className="drop-overlay">
          <div className="drop-card">
            <Download size={28} style={{ color: "var(--accent)" }} />
            <div style={{ fontSize: 16, fontWeight: 600 }}>Drop .torrent file to download</div>
            <div style={{ fontSize: 12.5, color: "var(--text-secondary)" }}>
              Inspect files and start downloading to your library
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
export default App;
