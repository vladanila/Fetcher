import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { FolderOpen } from "lucide-react";
import type {
  AccentName,
  FetcherSettings,
  ProviderMeta,
  RowDensity,
  ThemeMode,
} from "../types/fetcher";

interface SettingsViewProps {
  settings: FetcherSettings;
  providers: ProviderMeta[];
  onSave: (next: FetcherSettings) => void;
}

function ToggleSwitch({
  checked,
  onChange,
  label,
}: {
  checked: boolean;
  onChange: (val: boolean) => void;
  label: string;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      className={`toggle-switch ${checked ? "on" : ""}`}
      onClick={() => onChange(!checked)}
    >
      <span className="toggle-switch-knob" />
    </button>
  );
}

const ACCENTS: { id: AccentName; label: string; color: string }[] = [
  { id: "blue", label: "Blue", color: "#007aff" },
  { id: "indigo", label: "Indigo", color: "#5856d6" },
  { id: "purple", label: "Purple", color: "#af52de" },
  { id: "pink", label: "Pink", color: "#ff2d55" },
  { id: "orange", label: "Orange", color: "#ff9500" },
  { id: "green", label: "Green", color: "#28a745" },
];

export function SettingsView({ settings, providers, onSave }: SettingsViewProps) {
  const patch = (partial: Partial<FetcherSettings>) => {
    onSave({ ...settings, ...partial });
  };

  const pickFolder = async () => {
    const dir = await openDialog({ directory: true, multiple: false });
    if (typeof dir === "string") {
      patch({ downloadFolder: dir });
    }
  };

  const toggleProvider = (id: string) => {
    const has = settings.enabledProviders.includes(id);
    const enabledProviders = has
      ? settings.enabledProviders.filter((x) => x !== id)
      : [...settings.enabledProviders, id];
    patch({ enabledProviders });
  };

  return (
    <div className="settings-wrap">
      <div className="settings-group">
        <div className="settings-group-title">Appearance</div>
        <div className="settings-card">
          <div className="settings-row">
            <div>
              <div className="settings-row-title">Theme</div>
              <div className="settings-row-sub">Matches your system light and dark appearance.</div>
            </div>
            <div className="segmented">
              {(["system", "light", "dark"] as ThemeMode[]).map((mode) => (
                <button
                  key={mode}
                  type="button"
                  className={settings.themeMode === mode ? "active" : ""}
                  style={{ textTransform: "capitalize" }}
                  onClick={() => patch({ themeMode: mode })}
                >
                  {mode}
                </button>
              ))}
            </div>
          </div>

          <div className="settings-row">
            <div>
              <div className="settings-row-title">Accent Color</div>
              <div className="settings-row-sub">Used for active controls, progress, and highlights.</div>
            </div>
            <div style={{ display: "flex", gap: 8 }}>
              {ACCENTS.map((a) => (
                <button
                  key={a.id}
                  type="button"
                  title={a.label}
                  aria-label={`${a.label} accent`}
                  onClick={() => patch({ accent: a.id })}
                  style={{
                    width: 22,
                    height: 22,
                    borderRadius: "50%",
                    border: settings.accent === a.id ? "2px solid var(--text-primary)" : "2px solid transparent",
                    background: a.color,
                    cursor: "pointer",
                  }}
                />
              ))}
            </div>
          </div>

          <div className="settings-row">
            <div>
              <div className="settings-row-title">List Density</div>
              <div className="settings-row-sub">Adjust vertical padding in the transfer queue.</div>
            </div>
            <div className="segmented">
              {(["comfortable", "compact"] as RowDensity[]).map((d) => (
                <button
                  key={d}
                  type="button"
                  className={settings.rowDensity === d ? "active" : ""}
                  style={{ textTransform: "capitalize" }}
                  onClick={() => patch({ rowDensity: d })}
                >
                  {d}
                </button>
              ))}
            </div>
          </div>
        </div>
      </div>

      <div className="settings-group">
        <div className="settings-group-title">Desktop Integration</div>
        <div className="settings-card">
          <div className="settings-row">
            <div>
              <div className="settings-row-title">Close Window to System Tray</div>
              <div className="settings-row-sub">
                Keep active downloads and seeding running in the tray when closing the window.
              </div>
            </div>
            <ToggleSwitch
              checked={settings.closeToTray}
              onChange={(v) => patch({ closeToTray: v })}
              label="Close Window to System Tray"
            />
          </div>

          <div className="settings-row">
            <div>
              <div className="settings-row-title">Desktop Completion Alerts</div>
              <div className="settings-row-sub">
                Show a native notification when a movie, TV show, or anime finishes downloading.
              </div>
            </div>
            <ToggleSwitch
              checked={settings.notifyOnComplete}
              onChange={(v) => patch({ notifyOnComplete: v })}
              label="Desktop Completion Alerts"
            />
          </div>
        </div>
      </div>

      <div className="settings-group">
        <div className="settings-group-title">Storage & Media Folders</div>
        <div className="settings-card">
          <div className="settings-row">
            <div style={{ minWidth: 0, flex: 1 }}>
              <div className="settings-row-title">Default Download Folder</div>
              <div className="settings-row-sub mono" style={{ wordBreak: "break-all" }}>
                {settings.downloadFolder}
              </div>
            </div>
            <button type="button" className="btn" onClick={() => void pickFolder()}>
              <FolderOpen size={14} />
              <span>Choose…</span>
            </button>
          </div>

          <div className="settings-row">
            <div>
              <div className="settings-row-title">Sort Movies, TV &amp; Anime into Subfolders</div>
              <div className="settings-row-sub">
                Automatically routes tagged releases into {settings.moviesFolderName}/,{" "}
                {settings.tvFolderName}/, or {settings.animeFolderName}/.
              </div>
            </div>
            <ToggleSwitch
              checked={settings.sortMoviesAndAnimeFolders}
              onChange={(v) => patch({ sortMoviesAndAnimeFolders: v })}
              label="Sort Movies, TV and Anime into Subfolders"
            />
          </div>

          {settings.sortMoviesAndAnimeFolders && (
            <div className="settings-row">
              <div>
                <div className="settings-row-title">Subfolder Names</div>
                <div className="settings-row-sub">Customize destination folder names inside downloads.</div>
              </div>
              <div style={{ display: "flex", gap: 6 }}>
                <input
                  type="text"
                  className="input"
                  style={{ width: 92 }}
                  aria-label="Movies folder name"
                  value={settings.moviesFolderName}
                  onChange={(e) => patch({ moviesFolderName: e.target.value })}
                  onBlur={() => {
                    if (!settings.moviesFolderName.trim()) patch({ moviesFolderName: "Movies" });
                  }}
                />
                <input
                  type="text"
                  className="input"
                  style={{ width: 80 }}
                  aria-label="TV folder name"
                  value={settings.tvFolderName}
                  onChange={(e) => patch({ tvFolderName: e.target.value })}
                  onBlur={() => {
                    if (!settings.tvFolderName.trim()) patch({ tvFolderName: "TV" });
                  }}
                />
                <input
                  type="text"
                  className="input"
                  style={{ width: 92 }}
                  aria-label="Anime folder name"
                  value={settings.animeFolderName}
                  onChange={(e) => patch({ animeFolderName: e.target.value })}
                  onBlur={() => {
                    if (!settings.animeFolderName.trim()) patch({ animeFolderName: "Anime" });
                  }}
                />
              </div>
            </div>
          )}
        </div>
      </div>

      <div className="settings-group">
        <div className="settings-group-title">Bandwidth & Queue</div>
        <div className="settings-card">
          <div className="settings-row">
            <div>
              <div className="settings-row-title">Download Speed Limit</div>
              <div className="settings-row-sub">0 means unlimited.</div>
            </div>
            <select
              className="input"
              value={settings.downloadLimitBps}
              onChange={(e) => patch({ downloadLimitBps: Number(e.target.value) })}
            >
              <option value={0}>Unlimited</option>
              <option value={2 * 1024 * 1024}>2 MB/s</option>
              <option value={5 * 1024 * 1024}>5 MB/s</option>
              <option value={10 * 1024 * 1024}>10 MB/s</option>
              <option value={25 * 1024 * 1024}>25 MB/s</option>
            </select>
          </div>

          <div className="settings-row">
            <div>
              <div className="settings-row-title">Upload Speed Limit</div>
              <div className="settings-row-sub">0 means unlimited.</div>
            </div>
            <select
              className="input"
              value={settings.uploadLimitBps}
              onChange={(e) => patch({ uploadLimitBps: Number(e.target.value) })}
            >
              <option value={0}>Unlimited</option>
              <option value={512 * 1024}>512 KB/s</option>
              <option value={2 * 1024 * 1024}>2 MB/s</option>
              <option value={5 * 1024 * 1024}>5 MB/s</option>
            </select>
          </div>

          <div className="settings-row">
            <div>
              <div className="settings-row-title">Max Active Downloads</div>
              <div className="settings-row-sub">Additional torrents wait in the queue.</div>
            </div>
            <select
              className="input"
              value={settings.maxActiveDownloads}
              onChange={(e) => patch({ maxActiveDownloads: Number(e.target.value) })}
            >
              {[1, 2, 3, 5, 10, 0].map((n) => (
                <option key={n} value={n}>
                  {n === 0 ? "Unlimited" : n}
                </option>
              ))}
            </select>
          </div>

          <div className="settings-row">
            <div>
              <div className="settings-row-title">Max Active Seeds</div>
            </div>
            <select
              className="input"
              value={settings.maxActiveSeeds}
              onChange={(e) => patch({ maxActiveSeeds: Number(e.target.value) })}
            >
              {[1, 2, 3, 5, 10, 0].map((n) => (
                <option key={n} value={n}>
                  {n === 0 ? "Unlimited" : n}
                </option>
              ))}
            </select>
          </div>

          <div className="settings-row">
            <div>
              <div className="settings-row-title">Stop Seeding at Ratio</div>
            </div>
            <select
              className="input"
              value={settings.seedRatioLimit}
              onChange={(e) => patch({ seedRatioLimit: Number(e.target.value) })}
            >
              <option value={0}>Unlimited</option>
              <option value={1}>1.0×</option>
              <option value={1.5}>1.5×</option>
              <option value={2}>2.0×</option>
              <option value={3}>3.0×</option>
            </select>
          </div>

          <div className="settings-row">
            <div>
              <div className="settings-row-title">Stop Seeding After Time</div>
            </div>
            <select
              className="input"
              value={settings.seedTimeLimitMins}
              onChange={(e) => patch({ seedTimeLimitMins: Number(e.target.value) })}
            >
              <option value={0}>Unlimited</option>
              <option value={30}>30 minutes</option>
              <option value={120}>2 hours</option>
              <option value={720}>12 hours</option>
              <option value={1440}>24 hours</option>
              <option value={10080}>7 days</option>
            </select>
          </div>
        </div>
      </div>

      <div className="settings-group">
        <div className="settings-group-title">Network & Peers (applies on next launch)</div>
        <div className="settings-card">
          <div className="settings-row">
            <div>
              <div className="settings-row-title">Incoming Port</div>
              <div className="settings-row-sub">0 picks an automatic port.</div>
            </div>
            <input
              type="number"
              className="input mono"
              style={{ width: 96 }}
              value={settings.listenPort}
              min={0}
              max={65535}
              onChange={(e) => patch({ listenPort: Number(e.target.value) || 0 })}
            />
          </div>

          <div className="settings-row">
            <div>
              <div className="settings-row-title">DHT (Distributed Hash Table)</div>
              <div className="settings-row-sub">Find peers without relying on trackers.</div>
            </div>
            <ToggleSwitch
              checked={settings.enableDht}
              onChange={(v) => patch({ enableDht: v })}
              label="Enable DHT"
            />
          </div>

          <div className="settings-row">
            <div>
              <div className="settings-row-title">UPnP Port Forwarding</div>
            </div>
            <ToggleSwitch
              checked={settings.enableUpnp}
              onChange={(v) => patch({ enableUpnp: v })}
              label="Enable UPnP"
            />
          </div>

          <div className="settings-row">
            <div>
              <div className="settings-row-title">Local Peer Discovery</div>
            </div>
            <ToggleSwitch
              checked={settings.enableLsd}
              onChange={(v) => patch({ enableLsd: v })}
              label="Enable LSD"
            />
          </div>

          <div className="settings-row">
            <div>
              <div className="settings-row-title">Max Connections per Torrent</div>
              <div className="settings-row-sub">0 means unlimited.</div>
            </div>
            <select
              className="input"
              value={settings.maxConnectionsPerTorrent}
              onChange={(e) => patch({ maxConnectionsPerTorrent: Number(e.target.value) })}
            >
              <option value={40}>40 peers</option>
              <option value={80}>80 peers</option>
              <option value={150}>150 peers</option>
              <option value={0}>Unlimited</option>
            </select>
          </div>

          <div className="settings-row">
            <div>
              <div className="settings-row-title">Proxy URL</div>
              <div className="settings-row-sub">Optional SOCKS5 proxy for peer traffic.</div>
            </div>
            <input
              type="text"
              className="input mono"
              style={{ width: 220, fontSize: 12 }}
              placeholder="socks5://127.0.0.1:1080"
              value={settings.proxyUrl ?? ""}
              onChange={(e) => patch({ proxyUrl: e.target.value.trim() || null })}
            />
          </div>
        </div>
      </div>

      <div className="settings-group">
        <div className="settings-group-title">Movies, TV &amp; Anime Search Sources</div>
        <div className="settings-card">
          <div className="settings-row">
            <div>
              <div className="settings-row-title">Hide Dead Torrents (0 Seeders)</div>
            </div>
            <ToggleSwitch
              checked={settings.hideDeadTorrents}
              onChange={(v) => patch({ hideDeadTorrents: v })}
              label="Hide Dead Torrents"
            />
          </div>

          <div className="settings-row">
            <div>
              <div className="settings-row-title">Warn on Public Indexers</div>
              <div className="settings-row-sub">Shows a “Check files” reminder on general trackers.</div>
            </div>
            <ToggleSwitch
              checked={settings.warnUnsafeSources}
              onChange={(v) => patch({ warnUnsafeSources: v })}
              label="Warn on Public Indexers"
            />
          </div>

          <div className="settings-row">
            <div>
              <div className="settings-row-title">Search Timeout &amp; Result Limit</div>
            </div>
            <div style={{ display: "flex", gap: 8 }}>
              <select
                className="input"
                value={settings.searchWaitSeconds}
                onChange={(e) => patch({ searchWaitSeconds: Number(e.target.value) })}
                aria-label="Search timeout seconds"
              >
                <option value={5}>5s timeout</option>
                <option value={8}>8s timeout</option>
                <option value={12}>12s timeout</option>
                <option value={20}>20s timeout</option>
              </select>
              <select
                className="input"
                value={settings.searchResultLimit}
                onChange={(e) => patch({ searchResultLimit: Number(e.target.value) })}
                aria-label="Search result limit"
              >
                <option value={25}>25 results</option>
                <option value={50}>50 results</option>
                <option value={100}>100 results</option>
                <option value={150}>150 results</option>
              </select>
            </div>
          </div>
          {providers.map((p) => {
            const on = settings.enabledProviders.includes(p.id);
            return (
              <div key={p.id} className="settings-row">
                <div>
                  <div className="settings-row-title">
                    {p.name}{" "}
                    <span className="tag-pill" style={{ marginLeft: 4 }}>
                      {p.categories.join(" · ")}
                    </span>
                  </div>
                  <div className="settings-row-sub">
                    {p.unsafeReason ? p.unsafeReason : `${p.homepage} (${p.method.toUpperCase()})`}
                  </div>
                </div>
                <ToggleSwitch
                  checked={on}
                  onChange={() => toggleProvider(p.id)}
                  label={`Enable ${p.name}`}
                />
              </div>
            );
          })}
        </div>
      </div>
    </div>
  );
}
