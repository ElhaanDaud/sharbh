//! Deterministic pure-Rust ZIP writer for reproducible OOXML `.pptx` archives.

use crate::error::PitchError;
use flate2::write::DeflateEncoder;
use flate2::{Compression, Crc};
use std::collections::BTreeMap;
use std::io::Write;

const DOS_MTIME: u16 = 0x0000;
/// 1980-01-01 in MS-DOS date format.
const DOS_MDATE: u16 = 0x0021;
const UTF8_FLAG: u16 = 0x0800;

#[derive(Debug, Clone, Copy)]
struct ZipEntryData<'a> {
    bytes: &'a [u8],
    deflate: bool,
}

#[derive(Default)]
pub struct DeterministicZip {
    entries: BTreeMap<String, (Vec<u8>, bool)>,
}

impl DeterministicZip {
    #[must_use]
    pub fn new() -> Self {
        Self {
            entries: BTreeMap::new(),
        }
    }

    pub fn add_stored(&mut self, path: impl Into<String>, bytes: Vec<u8>) {
        self.entries.insert(path.into(), (bytes, false));
    }

    pub fn add_deflated(&mut self, path: impl Into<String>, bytes: Vec<u8>) {
        self.entries.insert(path.into(), (bytes, true));
    }

    pub fn finish(&self) -> Result<Vec<u8>, PitchError> {
        let mut out = Vec::new();
        let mut central = Vec::new();
        let mut entry_count: u16 = 0;

        for (name, (bytes, deflate)) in &self.entries {
            let data = ZipEntryData {
                bytes,
                deflate: *deflate,
            };
            let local_offset = u32::try_from(out.len())
                .map_err(|_| PitchError::BudgetExceeded("ZIP archive exceeds 4 GiB.".to_owned()))?;
            let name_bytes = name.as_bytes();
            let name_len = u16::try_from(name_bytes.len())
                .map_err(|_| PitchError::InvalidSpec(format!("ZIP entry name too long: {name}")))?;

            let mut crc_hasher = Crc::new();
            crc_hasher.update(data.bytes);
            let crc = crc_hasher.sum();

            let (method, payload): (u16, Vec<u8>) = if data.deflate {
                let mut enc = DeflateEncoder::new(Vec::new(), Compression::new(6));
                enc.write_all(data.bytes)?;
                let compressed = enc.finish()?;
                if compressed.len() < data.bytes.len() {
                    (8, compressed)
                } else {
                    (0, data.bytes.to_vec())
                }
            } else {
                (0, data.bytes.to_vec())
            };

            let comp_len = u32::try_from(payload.len())
                .map_err(|_| PitchError::BudgetExceeded("ZIP entry exceeds 4 GiB.".to_owned()))?;
            let raw_len = u32::try_from(data.bytes.len())
                .map_err(|_| PitchError::BudgetExceeded("ZIP entry exceeds 4 GiB.".to_owned()))?;

            // Local file header
            out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
            out.extend_from_slice(&20u16.to_le_bytes()); // version needed
            out.extend_from_slice(&UTF8_FLAG.to_le_bytes());
            out.extend_from_slice(&method.to_le_bytes());
            out.extend_from_slice(&DOS_MTIME.to_le_bytes());
            out.extend_from_slice(&DOS_MDATE.to_le_bytes());
            out.extend_from_slice(&crc.to_le_bytes());
            out.extend_from_slice(&comp_len.to_le_bytes());
            out.extend_from_slice(&raw_len.to_le_bytes());
            out.extend_from_slice(&name_len.to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes()); // extra len
            out.extend_from_slice(name_bytes);
            out.extend_from_slice(&payload);

            // Central directory header
            central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
            central.extend_from_slice(&20u16.to_le_bytes()); // version made by
            central.extend_from_slice(&20u16.to_le_bytes()); // version needed
            central.extend_from_slice(&UTF8_FLAG.to_le_bytes());
            central.extend_from_slice(&method.to_le_bytes());
            central.extend_from_slice(&DOS_MTIME.to_le_bytes());
            central.extend_from_slice(&DOS_MDATE.to_le_bytes());
            central.extend_from_slice(&crc.to_le_bytes());
            central.extend_from_slice(&comp_len.to_le_bytes());
            central.extend_from_slice(&raw_len.to_le_bytes());
            central.extend_from_slice(&name_len.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes()); // extra len
            central.extend_from_slice(&0u16.to_le_bytes()); // comment len
            central.extend_from_slice(&0u16.to_le_bytes()); // disk start
            central.extend_from_slice(&0u16.to_le_bytes()); // internal attr
            central.extend_from_slice(&0u32.to_le_bytes()); // external attr
            central.extend_from_slice(&local_offset.to_le_bytes());
            central.extend_from_slice(name_bytes);

            entry_count = entry_count.checked_add(1).ok_or_else(|| {
                PitchError::BudgetExceeded("ZIP entry count exceeds u16::MAX.".to_owned())
            })?;
        }

        let cd_offset = u32::try_from(out.len())
            .map_err(|_| PitchError::BudgetExceeded("ZIP archive exceeds 4 GiB.".to_owned()))?;
        let cd_size = u32::try_from(central.len())
            .map_err(|_| PitchError::BudgetExceeded("ZIP central dir exceeds 4 GiB.".to_owned()))?;
        out.extend_from_slice(&central);

        // End of central directory record
        out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // disk number
        out.extend_from_slice(&0u16.to_le_bytes()); // cd disk
        out.extend_from_slice(&entry_count.to_le_bytes());
        out.extend_from_slice(&entry_count.to_le_bytes());
        out.extend_from_slice(&cd_size.to_le_bytes());
        out.extend_from_slice(&cd_offset.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // comment len

        Ok(out)
    }
}

/// Lists entry names from a non-ZIP64 archive produced by `DeterministicZip` (used in tests and verification).
pub fn list_zip_entries(archive: &[u8]) -> Result<Vec<String>, PitchError> {
    if archive.len() < 22 {
        return Err(PitchError::VerificationFailed(
            "ZIP archive is shorter than EOCD record.".to_owned(),
        ));
    }
    let eocd_pos = archive.len() - 22;
    if &archive[eocd_pos..eocd_pos + 4] != b"PK\x05\x06" {
        return Err(PitchError::VerificationFailed(
            "ZIP archive missing EOCD signature.".to_owned(),
        ));
    }
    let cd_size = read_u32_le(archive, eocd_pos + 12)? as usize;
    let cd_offset = read_u32_le(archive, eocd_pos + 16)? as usize;
    let cd_end = cd_offset
        .checked_add(cd_size)
        .filter(|&end| end <= eocd_pos)
        .ok_or_else(|| {
            PitchError::VerificationFailed("ZIP central directory bounds invalid.".to_owned())
        })?;

    let mut names = Vec::new();
    let mut pos = cd_offset;
    while pos < cd_end {
        if pos + 46 > cd_end || &archive[pos..pos + 4] != b"PK\x01\x02" {
            return Err(PitchError::VerificationFailed(
                "Corrupt ZIP central directory entry.".to_owned(),
            ));
        }
        let name_len = read_u16_le(archive, pos + 28)? as usize;
        let extra_len = read_u16_le(archive, pos + 30)? as usize;
        let comment_len = read_u16_le(archive, pos + 32)? as usize;
        let name_start = pos + 46;
        let name_end = name_start + name_len;
        if name_end > cd_end {
            return Err(PitchError::VerificationFailed(
                "ZIP entry name out of bounds.".to_owned(),
            ));
        }
        let name = String::from_utf8(archive[name_start..name_end].to_vec()).map_err(|_| {
            PitchError::VerificationFailed("ZIP entry name is not valid UTF-8.".to_owned())
        })?;
        names.push(name);
        pos = name_end + extra_len + comment_len;
    }
    Ok(names)
}

fn read_u16_le(buf: &[u8], off: usize) -> Result<u16, PitchError> {
    let slice = buf
        .get(off..off + 2)
        .ok_or_else(|| PitchError::VerificationFailed("Unexpected EOF in ZIP.".to_owned()))?;
    Ok(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u32_le(buf: &[u8], off: usize) -> Result<u32, PitchError> {
    let slice = buf
        .get(off..off + 4)
        .ok_or_else(|| PitchError::VerificationFailed("Unexpected EOF in ZIP.".to_owned()))?;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}
