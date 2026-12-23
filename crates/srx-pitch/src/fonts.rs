//! Build-time Apache-2.0 font staging from `srx-font` into gitignored `.srx/pitch-cache/fonts/`.

use crate::error::PitchError;
use srx_font::{build_all_variants, verify_ttf};
use srx_research::sha256::sha256_hex;
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct StagedFontReport {
    pub font_count: usize,
    pub total_bytes: u64,
    pub sums_sha256: String,
    pub missing_ascii_chars: Vec<char>,
}

/// Builds, verifies (`Apache-2.0` clean-room SFNT check), and writes `srx-font` TTFs into `cache_dir`.
pub fn stage_fonts(
    cache_dir: &Path,
    used_chars: &BTreeSet<char>,
) -> Result<StagedFontReport, PitchError> {
    fs::create_dir_all(cache_dir)?;
    let variants = build_all_variants()
        .map_err(|e| PitchError::VerificationFailed(format!("srx-font build failed: {e}")))?;

    let mut sums = String::new();
    let mut total_bytes = 0u64;
    for v in &variants {
        let audit = verify_ttf(&v.bytes, true).map_err(|e| {
            PitchError::VerificationFailed(format!(
                "srx-font SFNT verification failed for {}: {e}",
                v.spec.filename
            ))
        })?;
        let actual_sha = sha256_hex(&v.bytes);
        if actual_sha != audit.sha256 {
            return Err(PitchError::VerificationFailed(format!(
                "SHA-256 mismatch for {}: audit={}, actual={actual_sha}.",
                v.spec.filename, audit.sha256
            )));
        }
        let dst = cache_dir.join(v.spec.filename);
        fs::write(&dst, &v.bytes)?;
        total_bytes = total_bytes.saturating_add(v.bytes.len() as u64);
        let _ = writeln!(sums, "{actual_sha}  {}", v.spec.filename);
    }

    // Check ASCII printable glyph coverage (U+0020..=U+007E) against all strings used in deck + script.
    let missing_ascii_chars: Vec<char> = used_chars
        .iter()
        .copied()
        .filter(|c| c.is_ascii() && !c.is_ascii_graphic() && *c != ' ')
        .collect();

    let sums_path = cache_dir.join("SHA256SUMS");
    fs::write(&sums_path, sums.as_bytes())?;
    let sums_sha256 = sha256_hex(sums.as_bytes());

    Ok(StagedFontReport {
        font_count: variants.len(),
        total_bytes,
        sums_sha256,
        missing_ascii_chars,
    })
}
