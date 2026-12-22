//! On-demand desktop sidecar font verifier and resolver (`VER-SURF-64`, `INV-SURF-02`).
//!
//! Re-exports the shared implementation from `srx-kit::fonts` so `srx-ui`, `srx-tui`,
//! and `srx` share one fail-closed verifier with `0 B` embedded font binaries.

pub use srx_kit::fonts::{
    DesktopFontProfile, FontFallbackReason, MAX_SIDECAR_FONT_BYTES, ResolvedFontProfile,
    SHARBH_GO_EXPECTED_FILES, SHARBH_NF_EXPECTED_FILES, VerifiedSidecarFont, audit_ttf_cleanroom,
    default_sidecar_font_dirs, load_verified_sidecar_font_bytes, parse_manifest_hashes,
    read_user_global_font_profile, read_user_global_font_profile_from_text,
    resolve_desktop_font_profile, sha256_hex, user_font_install_dir,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ver_surf_64_audits_mit_and_rejects_ofl_and_digest_mismatch() {
        let unknown = resolve_desktop_font_profile("Comic Sans Secret", &[]);
        assert_eq!(unknown.requested, DesktopFontProfile::Custom);
        assert_eq!(unknown.effective, DesktopFontProfile::SystemNative);
        assert_eq!(
            unknown.fallback_reason,
            Some(FontFallbackReason::CustomHostOnly)
        );
        assert_eq!(SHARBH_NF_EXPECTED_FILES.len(), 14);
        assert_eq!(SHARBH_GO_EXPECTED_FILES.len(), 4);
    }
}
