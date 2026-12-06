import { Trash2, X } from "lucide-react";
import type { TorrentSnapshot } from "../types/fetcher";
import { formatBytes } from "../lib/format";

interface DeleteModalProps {
  torrent: TorrentSnapshot;
  onClose: () => void;
  onConfirm: (deleteFiles: boolean) => void;
}

export function DeleteModal({ torrent, onClose, onConfirm }: DeleteModalProps) {
  return (
    <div className="modal-scrim" onClick={onClose}>
      <div className="modal-sheet" style={{ width: "min(440px, 100%)" }} onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <div className="modal-title">Remove Torrent</div>
          <button type="button" className="icon-btn" onClick={onClose} aria-label="Close">
            <X size={16} />
          </button>
        </div>

        <div className="modal-body">
          <p style={{ margin: "0 0 8px", fontWeight: 600 }}>{torrent.name}</p>
          <p style={{ margin: 0, fontSize: 12.5, color: "var(--text-secondary)" }}>
            Choose whether to remove only the entry from Fetcher or also delete{" "}
            <span className="tabular">{formatBytes(torrent.heldBytes)}</span> of downloaded files on disk.
          </p>
        </div>

        <div className="modal-footer">
          <button type="button" className="btn" onClick={onClose}>
            Cancel
          </button>
          <button type="button" className="btn" onClick={() => onConfirm(false)}>
            Remove from List
          </button>
          <button type="button" className="btn btn-danger" onClick={() => onConfirm(true)}>
            <Trash2 size={13} />
            <span>Delete Files</span>
          </button>
        </div>
      </div>
    </div>
  );
}
