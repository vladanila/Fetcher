use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorInfo {
    pub code: String,
    pub message: String,
}

pub fn classify_error(raw: &str) -> ErrorInfo {
    let lower = raw.to_ascii_lowercase();
    if lower.contains("no space") || lower.contains("disk full") || lower.contains("112") {
        ErrorInfo {
            code: "DISK_FULL".to_string(),
            message: "Storage is full. Free up space and try again.".to_string(),
        }
    } else if lower.contains("permission denied") || lower.contains("access is denied") {
        ErrorInfo {
            code: "PERMISSION".to_string(),
            message: "Can't write to the destination folder.".to_string(),
        }
    } else if lower.contains("timeout") || lower.contains("timed out") {
        ErrorInfo {
            code: "METADATA_TIMEOUT".to_string(),
            message: "Timed out waiting for torrent metadata.".to_string(),
        }
    } else if lower.contains("not found") || lower.contains("no such file") {
        ErrorInfo {
            code: "FILES_MISSING".to_string(),
            message: "Some files are missing from disk.".to_string(),
        }
    } else {
        ErrorInfo {
            code: "INTERNAL".to_string(),
            message: raw.lines().next().unwrap_or("Torrent error").to_string(),
        }
    }
}
