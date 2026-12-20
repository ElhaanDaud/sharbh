//! Pure-Rust bounded seqlock reader for `PackedViewportFrameV1` SHM snapshots (`PTY-17`, `INV-GUI-12`).

use srx_kit::SurfaceError;
use srx_proto::{PackedCell, PackedViewportFrameV1};

/// Maximum seqlock read attempts before returning a contention error (`INV-GUI-12`).
pub const MAX_SEQLOCK_RETRIES: usize = 4;
/// Canonical magic identifier for `PackedViewportFrameV1` frames (`"SRXV"` little-endian).
pub const VIEWPORT_MAGIC: u32 = u32::from_le_bytes(*b"SRXV");
/// Supported `PackedViewportFrameV1` format version.
pub const VIEWPORT_VERSION: u16 = 1;
/// Hard ceiling on columns accepted from an SHM viewport header.
pub const MAX_VIEWPORT_COLS: u16 = 1024;
/// Hard ceiling on rows accepted from an SHM viewport header.
pub const MAX_VIEWPORT_ROWS: u16 = 512;
/// Fixed encoded header size in bytes (matches `PackedViewportFrameV1` layout).
pub const VIEWPORT_HEADER_LEN: usize = 48;
/// Fixed encoded cell size in bytes (`4 * u32`).
pub const PACKED_CELL_LEN: usize = 16;

/// Validated viewport snapshot decoded from double-buffered SHM bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewportSnapshot {
    pub header: PackedViewportFrameV1,
    pub cells: Vec<PackedCell>,
}

/// Safe checked reader for `PackedViewportFrameV1` byte slices (zero `unsafe`).
#[derive(Debug, Default, Clone, Copy)]
pub struct ShmViewportReader;

impl ShmViewportReader {
    /// Creates a new bounded SHM viewport reader.
    pub const fn new() -> Self {
        Self
    }

    /// Reads one consistent snapshot using at most [`MAX_SEQLOCK_RETRIES`] attempts.
    pub fn read_consistent<F>(&self, mut sample_slot: F) -> Result<ViewportSnapshot, SurfaceError>
    where
        F: FnMut() -> Vec<u8>,
    {
        for _ in 0..MAX_SEQLOCK_RETRIES {
            let first = sample_slot();
            let header = decode_header(&first)?;
            // Odd active_slot_gen marks an in-flight writer update.
            if header.active_slot_gen & 1 != 0 {
                continue;
            }
            let cells = decode_cells(&first, &header)?;
            let second = sample_slot();
            let confirm = decode_header(&second)?;
            if confirm.active_slot_gen == header.active_slot_gen
                && confirm.sync_frame_gen == header.sync_frame_gen
                && confirm.cols == header.cols
                && confirm.rows == header.rows
                && confirm.palette_gen == header.palette_gen
            {
                return Ok(ViewportSnapshot { header, cells });
            }
        }
        Err(SurfaceError::Platform(
            "SHM viewport seqlock retry budget exceeded".to_owned(),
        ))
    }

    /// Decodes and validates a single static frame slice without retry sampling.
    pub fn decode_frame(&self, bytes: &[u8]) -> Result<ViewportSnapshot, SurfaceError> {
        let header = decode_header(bytes)?;
        if header.active_slot_gen & 1 != 0 {
            return Err(SurfaceError::Platform(
                "SHM viewport frame has odd active_slot_gen".to_owned(),
            ));
        }
        let cells = decode_cells(bytes, &header)?;
        Ok(ViewportSnapshot { header, cells })
    }
}

/// Encodes a `PackedViewportFrameV1` header and cells into little-endian bytes.
pub fn encode_viewport_frame(
    header: &PackedViewportFrameV1,
    cells: &[PackedCell],
) -> Result<Vec<u8>, SurfaceError> {
    if header.magic != VIEWPORT_MAGIC {
        return Err(SurfaceError::Platform(format!(
            "invalid SHM viewport magic: {:#010x}",
            header.magic
        )));
    }
    if header.version != VIEWPORT_VERSION {
        return Err(SurfaceError::Platform(format!(
            "unsupported SHM viewport version: {}",
            header.version
        )));
    }
    if header.cols == 0
        || header.rows == 0
        || header.cols > MAX_VIEWPORT_COLS
        || header.rows > MAX_VIEWPORT_ROWS
    {
        return Err(SurfaceError::Platform(format!(
            "SHM viewport dimensions out of range: {}x{}",
            header.cols, header.rows
        )));
    }
    let expected_cells = (header.cols as usize)
        .checked_mul(header.rows as usize)
        .ok_or_else(|| SurfaceError::Platform("viewport cell count overflow".to_owned()))?;
    if cells.len() != expected_cells {
        return Err(SurfaceError::Platform(format!(
            "cell count {} does not match {}x{}",
            cells.len(),
            header.cols,
            header.rows
        )));
    }
    let cells_bytes = cells
        .len()
        .checked_mul(PACKED_CELL_LEN)
        .ok_or_else(|| SurfaceError::Platform("viewport cell bytes overflow".to_owned()))?;
    let total_bytes = VIEWPORT_HEADER_LEN
        .checked_add(cells_bytes)
        .ok_or_else(|| SurfaceError::Platform("viewport total bytes overflow".to_owned()))?;
    let mut out = Vec::with_capacity(total_bytes);
    out.extend_from_slice(&header.magic.to_le_bytes());
    out.extend_from_slice(&header.version.to_le_bytes());
    out.extend_from_slice(&header.cols.to_le_bytes());
    out.extend_from_slice(&header.rows.to_le_bytes());
    out.extend_from_slice(&header.cursor_col.to_le_bytes());
    out.extend_from_slice(&header.cursor_row.to_le_bytes());
    out.push(header.cursor_style);
    out.push(header.flags);
    out.extend_from_slice(&header.active_slot_gen.to_le_bytes());
    out.extend_from_slice(&header.sync_frame_gen.to_le_bytes());
    out.extend_from_slice(&header.palette_gen.to_le_bytes());
    out.extend_from_slice(&header.grapheme_pool_off.to_le_bytes());
    out.extend_from_slice(&header.image_count.to_le_bytes());
    out.extend_from_slice(&header.dirty_row_bitmap_len.to_le_bytes());
    for cell in cells {
        out.extend_from_slice(&cell.codepoint_or_pool_idx.to_le_bytes());
        out.extend_from_slice(&cell.fg.to_le_bytes());
        out.extend_from_slice(&cell.bg.to_le_bytes());
        out.extend_from_slice(&cell.attrs_flags.to_le_bytes());
    }
    Ok(out)
}

fn decode_header(bytes: &[u8]) -> Result<PackedViewportFrameV1, SurfaceError> {
    if bytes.len() < VIEWPORT_HEADER_LEN {
        return Err(SurfaceError::Platform(format!(
            "SHM viewport header too short: {} < {VIEWPORT_HEADER_LEN}",
            bytes.len()
        )));
    }
    let magic = read_u32(bytes, 0)?;
    if magic != VIEWPORT_MAGIC {
        return Err(SurfaceError::Platform(format!(
            "invalid SHM viewport magic: {magic:#010x}"
        )));
    }
    let version = read_u16(bytes, 4)?;
    if version != VIEWPORT_VERSION {
        return Err(SurfaceError::Platform(format!(
            "unsupported SHM viewport version: {version}"
        )));
    }
    let cols = read_u16(bytes, 6)?;
    let rows = read_u16(bytes, 8)?;
    if cols == 0 || rows == 0 || cols > MAX_VIEWPORT_COLS || rows > MAX_VIEWPORT_ROWS {
        return Err(SurfaceError::Platform(format!(
            "SHM viewport dimensions out of range: {cols}x{rows}"
        )));
    }
    Ok(PackedViewportFrameV1 {
        magic,
        version,
        cols,
        rows,
        cursor_col: read_u16(bytes, 10)?,
        cursor_row: read_u16(bytes, 12)?,
        cursor_style: bytes[14],
        flags: bytes[15],
        active_slot_gen: read_u64(bytes, 16)?,
        sync_frame_gen: read_u64(bytes, 24)?,
        palette_gen: read_u32(bytes, 32)?,
        grapheme_pool_off: read_u32(bytes, 36)?,
        image_count: read_u32(bytes, 40)?,
        dirty_row_bitmap_len: read_u32(bytes, 44)?,
    })
}

fn decode_cells(
    bytes: &[u8],
    header: &PackedViewportFrameV1,
) -> Result<Vec<PackedCell>, SurfaceError> {
    let cell_count = (header.cols as usize)
        .checked_mul(header.rows as usize)
        .ok_or_else(|| SurfaceError::Platform("viewport cell count overflow".to_owned()))?;
    let cells_bytes = cell_count
        .checked_mul(PACKED_CELL_LEN)
        .ok_or_else(|| SurfaceError::Platform("viewport cell bytes overflow".to_owned()))?;
    let total = VIEWPORT_HEADER_LEN
        .checked_add(cells_bytes)
        .ok_or_else(|| SurfaceError::Platform("viewport total bytes overflow".to_owned()))?;
    if bytes.len() < total {
        return Err(SurfaceError::Platform(format!(
            "SHM viewport payload truncated: {} < {total}",
            bytes.len()
        )));
    }
    let mut cells = Vec::with_capacity(cell_count);
    for i in 0..cell_count {
        let base = VIEWPORT_HEADER_LEN + i * PACKED_CELL_LEN;
        cells.push(PackedCell {
            codepoint_or_pool_idx: read_u32(bytes, base)?,
            fg: read_u32(bytes, base + 4)?,
            bg: read_u32(bytes, base + 8)?,
            attrs_flags: read_u32(bytes, base + 12)?,
        });
    }
    Ok(cells)
}

fn read_u16(bytes: &[u8], offset: usize) -> Result<u16, SurfaceError> {
    let slice = bytes
        .get(offset..offset + 2)
        .ok_or_else(|| SurfaceError::Platform("header slice out of bounds".to_owned()))?;
    Ok(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u32(bytes: &[u8], offset: usize) -> Result<u32, SurfaceError> {
    let slice = bytes
        .get(offset..offset + 4)
        .ok_or_else(|| SurfaceError::Platform("header slice out of bounds".to_owned()))?;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn read_u64(bytes: &[u8], offset: usize) -> Result<u64, SurfaceError> {
    let slice = bytes
        .get(offset..offset + 8)
        .ok_or_else(|| SurfaceError::Platform("header slice out of bounds".to_owned()))?;
    Ok(u64::from_le_bytes([
        slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6], slice[7],
    ]))
}
