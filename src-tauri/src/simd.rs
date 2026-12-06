pub const MATRIX_SIZE: usize = 256;

pub fn downsample_bitfield(bitfield: &[u8], total_pieces: usize, output: &mut [u8; MATRIX_SIZE]) {
    if total_pieces == 0 {
        output.fill(0);
        return;
    }
    for (cell, out) in output.iter_mut().enumerate() {
        let start = (cell * total_pieces / MATRIX_SIZE).min(total_pieces - 1);
        let end = ((cell + 1) * total_pieces / MATRIX_SIZE)
            .max(start + 1)
            .min(total_pieces);
        let span = end - start;
        let have = (start..end).filter(|&b| bit_at(bitfield, b)).count();
        *out = if have == 0 {
            0
        } else if have >= span {
            1
        } else {
            2
        };
    }
}

fn bit_at(data: &[u8], bit: usize) -> bool {
    data.get(bit / 8)
        .is_some_and(|b| b & (1 << (7 - (bit % 8))) != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn downsamples_half_complete_torrent() {
        let mut out = [0u8; MATRIX_SIZE];
        downsample_bitfield(&[0b1100_0000], 4, &mut out);
        assert!(out[..128].iter().all(|&v| v == 1));
        assert!(out[128..].iter().all(|&v| v == 0));
    }
}

