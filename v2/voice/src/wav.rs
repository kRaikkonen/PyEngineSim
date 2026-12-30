//! WAV files, written whole.

use std::io::Write;

/// `x`: interleaved samples.  `float`: 32-bit float (for measuring), else
/// 16-bit PCM.
pub fn write(path: &std::path::Path, x: &[f32], channels: u16, sr: u32, float: bool) -> std::io::Result<()> {
    let bytes: u16 = if float { 4 } else { 2 };
    let data = x.len() as u32 * bytes as u32;
    let mut h: Vec<u8> = Vec::with_capacity(44 + data as usize);
    h.extend(b"RIFF");
    h.extend((36 + data).to_le_bytes());
    h.extend(b"WAVEfmt ");
    h.extend(16u32.to_le_bytes());
    h.extend((if float { 3u16 } else { 1 }).to_le_bytes());
    h.extend(channels.to_le_bytes());
    h.extend(sr.to_le_bytes());
    h.extend((sr * channels as u32 * bytes as u32).to_le_bytes());
    h.extend((channels * bytes).to_le_bytes());
    h.extend((bytes * 8).to_le_bytes());
    h.extend(b"data");
    h.extend(data.to_le_bytes());
    for s in x {
        if float {
            h.extend(s.to_le_bytes());
        } else {
            h.extend(((s.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes());
        }
    }
    std::fs::File::create(path)?.write_all(&h)
}
