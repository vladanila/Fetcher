use std::io::SeekFrom;
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;

use librqbit::api::TorrentIdOrHash;
use librqbit::dht::Id20;
use librqbit::Session;
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;
use tokio::time::timeout;

const HEAD_LIMIT: usize = 16 * 1024;
const HEAD_TIMEOUT: Duration = Duration::from_secs(10);
const READ_TIMEOUT: Duration = Duration::from_secs(120);
const WRITE_TIMEOUT: Duration = Duration::from_secs(60);
const CHUNK: usize = 64 * 1024;

struct Auth {
    token: String,
    port: u16,
}

pub struct StreamServer {
    pub port: u16,
    token: String,
    task: JoinHandle<()>,
}

impl Drop for StreamServer {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl StreamServer {
    pub async fn start(session: Arc<Session>) -> std::io::Result<Self> {
        let listener = TcpListener::bind(("127.0.0.1", 0)).await?;
        let port = listener.local_addr()?.port();
        let token = random_token();
        let auth = Arc::new(Auth {
            token: token.clone(),
            port,
        });
        let task = tokio::spawn(async move {
            loop {
                match listener.accept().await {
                    Ok((sock, _)) => {
                        let session = session.clone();
                        let auth = auth.clone();
                        tokio::spawn(handle_connection(sock, session, auth));
                    }
                    Err(_) => tokio::time::sleep(Duration::from_millis(200)).await,
                }
            }
        });
        Ok(Self { port, token, task })
    }

    pub fn url(&self, id: &str, file_index: u32) -> String {
        format!(
            "http://127.0.0.1:{}/stream/{}/{}/{}",
            self.port, self.token, id, file_index
        )
    }
}

fn random_token() -> String {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let mut bytes = [0u8; 16];
    for (i, chunk) in bytes.chunks_mut(8).enumerate() {
        let mut h = RandomState::new().build_hasher();
        h.write_u128(nanos);
        h.write_usize(i);
        h.write_u32(std::process::id());
        for (b, m) in chunk.iter_mut().zip(h.finish().to_le_bytes()) {
            *b = m;
        }
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn mime_for_extension(ext: &str) -> &'static str {
    match ext.to_ascii_lowercase().as_str() {
        "mp4" | "m4v" => "video/mp4",
        "mkv" => "video/x-matroska",
        "webm" => "video/webm",
        "avi" => "video/x-msvideo",
        "mov" => "video/quicktime",
        "ts" | "m2ts" => "video/mp2t",
        "mp3" => "audio/mpeg",
        "m4a" | "aac" => "audio/mp4",
        "flac" => "audio/flac",
        "ogg" | "opus" => "audio/ogg",
        "srt" | "vtt" | "ass" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

enum RangeSpec {
    Full,
    Partial { start: u64, end: u64 },
    Unsatisfiable,
}

fn parse_range(header: Option<&str>, len: u64) -> RangeSpec {
    let Some(h) = header.map(str::trim) else {
        return RangeSpec::Full;
    };
    let Some(spec) = h
        .strip_prefix("bytes=")
        .map(|s| s.split(',').next().unwrap_or("").trim())
    else {
        return RangeSpec::Full;
    };
    let Some((a, b)) = spec.split_once('-') else {
        return RangeSpec::Full;
    };
    let (a, b) = (a.trim(), b.trim());
    if len == 0 {
        return RangeSpec::Full;
    }
    if a.is_empty() {
        return match b.parse::<u64>() {
            Ok(0) => RangeSpec::Unsatisfiable,
            Ok(n) => RangeSpec::Partial {
                start: len.saturating_sub(n),
                end: len - 1,
            },
            Err(_) => RangeSpec::Full,
        };
    }
    let Ok(start) = a.parse::<u64>() else {
        return RangeSpec::Full;
    };
    let end = if b.is_empty() {
        None
    } else {
        match b.parse::<u64>() {
            Ok(e) => Some(e),
            Err(_) => return RangeSpec::Full,
        }
    };
    if end.is_some_and(|e| e < start) {
        return RangeSpec::Full;
    }
    if start >= len {
        return RangeSpec::Unsatisfiable;
    }
    RangeSpec::Partial {
        start,
        end: end.map_or(len - 1, |e| e.min(len - 1)),
    }
}

async fn read_head(sock: &mut TcpStream) -> Option<String> {
    let mut buf = Vec::with_capacity(1024);
    let mut tmp = [0u8; 1024];
    loop {
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            buf.truncate(pos);
            return String::from_utf8(buf).ok();
        }
        if buf.len() > HEAD_LIMIT {
            return None;
        }
        let n = sock.read(&mut tmp).await.ok()?;
        if n == 0 {
            return None;
        }
        buf.extend_from_slice(&tmp[..n]);
    }
}

async fn write_simple(sock: &mut TcpStream, status: &str, body: &str) {
    let resp = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = timeout(WRITE_TIMEOUT, sock.write_all(resp.as_bytes())).await;
}

async fn handle_connection(mut sock: TcpStream, session: Arc<Session>, auth: Arc<Auth>) {
    let Ok(Some(head)) = timeout(HEAD_TIMEOUT, read_head(&mut sock)).await else {
        write_simple(&mut sock, "400 Bad Request", "Bad request").await;
        return;
    };
    let mut lines = head.split("\r\n");
    let Some(first) = lines.next() else {
        write_simple(&mut sock, "400 Bad Request", "Bad request").await;
        return;
    };
    let mut parts = first.split_whitespace();
    let (Some(method), Some(path), Some(_ver)) = (parts.next(), parts.next(), parts.next()) else {
        write_simple(&mut sock, "400 Bad Request", "Bad request").await;
        return;
    };
    let method = method.to_ascii_uppercase();
    if method != "GET" && method != "HEAD" {
        write_simple(&mut sock, "405 Method Not Allowed", "Use GET").await;
        return;
    }

    let mut range: Option<String> = None;
    let mut host: Option<String> = None;
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("range") {
                range = Some(v.trim().to_string());
            } else if k.trim().eq_ignore_ascii_case("host") {
                host = Some(v.trim().to_string());
            }
        }
    }

    let expected_host = format!("127.0.0.1:{}", auth.port);
    if !host
        .as_deref()
        .is_some_and(|h| h.eq_ignore_ascii_case(&expected_host))
    {
        write_simple(&mut sock, "403 Forbidden", "Forbidden").await;
        return;
    }

    let clean_path = path.split(['?', '#']).next().unwrap_or(path);
    let segs: Vec<&str> = clean_path.split('/').collect();
    if segs.len() < 5 || segs[1] != "stream" || segs[2] != auth.token {
        write_simple(&mut sock, "404 Not Found", "Not found").await;
        return;
    }
    let Ok(hash) = Id20::from_str(segs[3]) else {
        write_simple(&mut sock, "404 Not Found", "Not found").await;
        return;
    };
    let Ok(file_idx) = segs[4].parse::<usize>() else {
        write_simple(&mut sock, "404 Not Found", "Not found").await;
        return;
    };
    let Some(handle) = session.get(TorrentIdOrHash::Hash(hash)) else {
        write_simple(&mut sock, "404 Not Found", "Torrent not found").await;
        return;
    };

    let mime = handle
        .with_metadata(|m| {
            m.file_infos
                .get(file_idx)
                .and_then(|fi| fi.relative_filename.extension())
                .and_then(|e| e.to_str())
                .map(mime_for_extension)
                .unwrap_or("application/octet-stream")
        })
        .unwrap_or("application/octet-stream");

    let Ok(mut stream) = handle.clone().stream(file_idx).await else {
        write_simple(&mut sock, "404 Not Found", "File unavailable").await;
        return;
    };

    let len = stream.len();
    let (status, start, end, content_range) = match parse_range(range.as_deref(), len) {
        RangeSpec::Full => ("200 OK", 0u64, len.saturating_sub(1), None),
        RangeSpec::Partial { start, end } => (
            "206 Partial Content",
            start,
            end,
            Some(format!("bytes {start}-{end}/{len}")),
        ),
        RangeSpec::Unsatisfiable => {
            let resp = format!(
                "HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */{len}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            );
            let _ = timeout(WRITE_TIMEOUT, sock.write_all(resp.as_bytes())).await;
            return;
        }
    };

    let body_len = if len == 0 { 0 } else { end - start + 1 };
    let mut headers = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {body_len}\r\nAccept-Ranges: bytes\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n"
    );
    if let Some(cr) = content_range {
        headers.push_str(&format!("Content-Range: {cr}\r\n"));
    }
    headers.push_str("\r\n");

    if timeout(WRITE_TIMEOUT, sock.write_all(headers.as_bytes()))
        .await
        .map(|r| r.is_err())
        .unwrap_or(true)
    {
        return;
    }
    if method == "HEAD" || body_len == 0 {
        return;
    }
    if start > 0 && stream.seek(SeekFrom::Start(start)).await.is_err() {
        return;
    }

    let mut remaining = body_len;
    let mut buf = vec![0u8; CHUNK];
    while remaining > 0 {
        let want = (remaining as usize).min(CHUNK);
        let n = match timeout(READ_TIMEOUT, stream.read(&mut buf[..want])).await {
            Ok(Ok(0)) | Ok(Err(_)) | Err(_) => break,
            Ok(Ok(n)) => n,
        };
        if timeout(WRITE_TIMEOUT, sock.write_all(&buf[..n]))
            .await
            .map(|r| r.is_err())
            .unwrap_or(true)
        {
            break;
        }
        remaining -= n as u64;
    }
    let _ = sock.shutdown().await;
}
