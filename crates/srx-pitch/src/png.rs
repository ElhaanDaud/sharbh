//! Deterministic minimal pure-Rust RGBA PNG encoder (zero external image crates).

use crate::error::PitchError;
use flate2::write::ZlibEncoder;
use flate2::{Compression, Crc};
use std::io::Write;

const PNG_SIGNATURE: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

/// Encodes an `RGBA` buffer (`width * height * 4` bytes) into a deterministic PNG byte stream.
pub fn encode_rgba_png(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, PitchError> {
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|px| px.checked_mul(4))
        .ok_or_else(|| PitchError::InvalidSpec("PNG dimensions overflow.".to_owned()))?;
    if rgba.len() != expected {
        return Err(PitchError::InvalidSpec(format!(
            "PNG buffer length {} does not match {width}x{height} RGBA ({expected}).",
            rgba.len()
        )));
    }

    let stride = (width as usize) * 4;
    let mut raw = Vec::with_capacity((stride + 1) * (height as usize));
    for y in 0..height as usize {
        raw.push(0); // filter type 0 (None)
        let row_start = y * stride;
        raw.extend_from_slice(&rgba[row_start..row_start + stride]);
    }

    let mut enc = ZlibEncoder::new(Vec::new(), Compression::new(6));
    enc.write_all(&raw)?;
    let idat = enc.finish()?;

    let mut out = Vec::with_capacity(64 + idat.len());
    out.extend_from_slice(&PNG_SIGNATURE);

    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&width.to_be_bytes());
    ihdr[4..8].copy_from_slice(&height.to_be_bytes());
    ihdr[8] = 8; // bit depth
    ihdr[9] = 6; // color type RGBA
    ihdr[10] = 0; // compression
    ihdr[11] = 0; // filter
    ihdr[12] = 0; // interlace
    write_chunk(&mut out, b"IHDR", &ihdr)?;
    write_chunk(&mut out, b"IDAT", &idat)?;
    write_chunk(&mut out, b"IEND", &[])?;
    Ok(out)
}

/// Converts an `RGBA` buffer into tightly packed `RGB` bytes for PDF `FlateDecode` image XObjects.
#[must_use]
pub fn rgba_to_rgb(rgba: &[u8]) -> Vec<u8> {
    let mut rgb = Vec::with_capacity((rgba.len() / 4) * 3);
    let (chunks, _) = rgba.as_chunks::<4>();
    for &[r, g, b, _a] in chunks {
        rgb.push(r);
        rgb.push(g);
        rgb.push(b);
    }
    rgb
}

fn write_chunk(out: &mut Vec<u8>, chunk_type: &[u8; 4], data: &[u8]) -> Result<(), PitchError> {
    let len = u32::try_from(data.len())
        .map_err(|_| PitchError::BudgetExceeded("PNG chunk exceeds u32::MAX.".to_owned()))?;
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(chunk_type);
    out.extend_from_slice(data);
    let mut crc = Crc::new();
    crc.update(chunk_type);
    crc.update(data);
    out.extend_from_slice(&crc.sum().to_be_bytes());
    Ok(())
}
