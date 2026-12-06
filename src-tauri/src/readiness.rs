pub fn have_piece(raw: &[u8], piece: u32) -> bool {
    raw.get((piece / 8) as usize)
        .is_some_and(|b| b & (0x80u8 >> (piece % 8)) != 0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileReadiness {
    pub stream_ready_bytes: u64,
    pub tail_ready: bool,
}

pub fn file_readiness(
    offset: u64,
    len: u64,
    piece_length: u64,
    have: impl Fn(u32) -> bool,
) -> FileReadiness {
    if len == 0 {
        return FileReadiness {
            stream_ready_bytes: 0,
            tail_ready: true,
        };
    }
    if piece_length == 0 {
        return FileReadiness {
            stream_ready_bytes: 0,
            tail_ready: false,
        };
    }
    let end = offset.saturating_add(len);
    let first = offset / piece_length;
    let last = (end - 1) / piece_length;
    let mut ready_end = offset;
    let mut p = first;
    while p <= last && have(p as u32) {
        ready_end = (p + 1).saturating_mul(piece_length).min(end);
        p += 1;
    }
    FileReadiness {
        stream_ready_bytes: ready_end - offset,
        tail_ready: have(last as u32),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readiness_checks_contiguous_prefix_and_tail() {
        let raw = [0b1100_1000u8];
        let r = file_readiness(0, 500, 100, |p| have_piece(&raw, p));
        assert_eq!(
            r,
            FileReadiness {
                stream_ready_bytes: 200,
                tail_ready: true
            }
        );
    }
}

