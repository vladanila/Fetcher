import { useState } from "react";
import { AlertCircle, ExternalLink, X } from "lucide-react";
import { api } from "../lib/api";

interface PlayerModalProps {
  url: string;
  fileName: string;
  onClose: () => void;
  onNotice: (msg: string) => void;
}

export function PlayerModal({ url, fileName, onClose, onNotice }: PlayerModalProps) {
  const [codecError, setCodecError] = useState(false);

  return (
    <div className="modal-scrim" onClick={onClose}>
      <div className="modal-sheet" style={{ width: "min(760px, 100%)" }} onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <div className="modal-title" style={{ overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
            {fileName}
          </div>
          <div style={{ display: "flex", gap: 6, alignItems: "center" }}>
            <button
              type="button"
              className="btn"
              onClick={() =>
                void api.openInSystem(url).catch((e) => onNotice(String(e)))
              }
            >
              <ExternalLink size={13} />
              <span>Open in External Player</span>
            </button>
            <button type="button" className="icon-btn" onClick={onClose} aria-label="Close player">
              <X size={16} />
            </button>
          </div>
        </div>
        <div className="modal-body" style={{ padding: 0, background: "#000", position: "relative" }}>
          <video
            src={url}
            controls
            autoPlay
            onError={() => setCodecError(true)}
            style={{ width: "100%", maxHeight: "65vh", display: "block" }}
          />
          {codecError && (
            <div
              style={{
                padding: "20px 24px",
                background: "var(--bg-surface)",
                display: "flex",
                alignItems: "center",
                justifyContent: "space-between",
                gap: 12,
                borderTop: "1px solid var(--border-hairline)",
              }}
            >
              <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
                <AlertCircle size={18} className="tone-orange" />
                <div>
                  <div style={{ fontWeight: 600, fontSize: 13 }}>
                    Built-in preview couldn&apos;t decode this container or codec
                  </div>
                  <div style={{ fontSize: 12, color: "var(--text-secondary)" }}>
                    Many MKV / HEVC / 10-bit anime releases require an external player such as VLC, mpv, or IINA.
                  </div>
                </div>
              </div>
              <button
                type="button"
                className="btn btn-primary"
                onClick={() =>
                  void api.openInSystem(url).catch((e) => onNotice(String(e)))
                }
              >
                <ExternalLink size={13} />
                <span>Launch Player</span>
              </button>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
