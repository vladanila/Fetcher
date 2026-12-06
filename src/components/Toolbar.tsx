import { ArrowDown, ArrowUp, Download, Pause, Play, Search, X } from "lucide-react";
import { formatSpeed } from "../lib/format";
import type { ActiveTab } from "./Sidebar";

interface ToolbarProps {
  activeTab: ActiveTab;
  title: string;
  filterText: string;
  onFilterTextChange: (value: string) => void;
  totalDownBps: number;
  totalUpBps: number;
  anyRunning: boolean;
  anyPaused: boolean;
  onPauseAll: () => void;
  onResumeAll: () => void;
  onOpenAdd: () => void;
}

export function Toolbar({
  activeTab,
  title,
  filterText,
  onFilterTextChange,
  totalDownBps,
  totalUpBps,
  anyRunning,
  anyPaused,
  onPauseAll,
  onResumeAll,
  onOpenAdd,
}: ToolbarProps) {
  return (
    <header className="toolbar">
      <div className="toolbar-left">
        <h1 className="toolbar-title">{title}</h1>
        <div className="speed-capsule" title="Live session transfer speed">
          <span className="speed-down">
            <ArrowDown size={13} strokeWidth={2.2} />
            {formatSpeed(totalDownBps)}
          </span>
          <span style={{ opacity: 0.28 }}>|</span>
          <span className="speed-up">
            <ArrowUp size={13} strokeWidth={2.2} />
            {formatSpeed(totalUpBps)}
          </span>
        </div>
      </div>

      <div className="toolbar-right">
        {activeTab === "transfers" && (
          <>
            <div className="search-field">
              <Search size={14} className="search-icon" />
              <input
                type="text"
                className="input search-input"
                placeholder="Filter transfers"
                value={filterText}
                onChange={(e) => onFilterTextChange(e.target.value)}
              />
              {filterText && (
                <button
                  type="button"
                  className="icon-btn"
                  style={{ position: "absolute", right: 2, width: 24, height: 24 }}
                  onClick={() => onFilterTextChange("")}
                  aria-label="Clear filter"
                >
                  <X size={13} />
                </button>
              )}
            </div>

            {anyRunning && (
              <button
                type="button"
                className="btn"
                onClick={onPauseAll}
                title="Pause all active transfers"
              >
                <Pause size={13} />
                <span>Pause All</span>
              </button>
            )}
            {anyPaused && (
              <button
                type="button"
                className="btn"
                onClick={onResumeAll}
                title="Resume paused transfers"
              >
                <Play size={13} />
                <span>Resume All</span>
              </button>
            )}
          </>
        )}

        <button type="button" className="btn btn-primary" onClick={onOpenAdd} title="Add magnet link or .torrent file (Ctrl/Cmd+N)">
          <Download size={14} strokeWidth={2.3} />
          <span>Add Torrent</span>
        </button>
      </div>
    </header>
  );
}
