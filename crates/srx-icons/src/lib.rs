//! Pure-Rust color token palette, static theme tables, `ThemeResolver`, embedded
//! SVG registry, TUI fallbacks, and `AccessKit` labels for Sharbh
//! (`brand/tokens.toml`, `brand/DESIGN.md`, `brand/ICONOGRAPHY.md`, `specs/surfaces.md` §2.7).
//!
//! Contains zero network calls, zero filesystem I/O, zero runtime font fetches, and compiles cleanly on `wasm32`.

#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

pub mod glyphs;
pub mod ir;
pub mod palette;
pub mod repo_icon;
pub mod theme;
pub mod trinity_vectors;

pub use glyphs::{
    GlyphGroup, GlyphSpec, IconMode, SHARBH_PUA_END, SHARBH_PUA_START, group_specs,
    resolve_reduced_motion, total_embedded_bytes,
};
pub use ir::{
    IconStyle, IrError, OpticalSize, PaintMode, VectorCmd, VectorIter, render_svg,
    validate_bytecode,
};
pub use palette::{
    ColorToken, Rgb, ThemeVariant, contrast_ratio, meets_wcag_aa, meets_wcag_aaa,
    relative_luminance,
};
pub use repo_icon::{
    MAX_JPEG_SEGMENTS, MAX_REPO_ICON_DIM, MAX_REPO_ICON_RASTER_BYTES, MAX_REPO_ICON_SVG_BYTES,
    MAX_REPO_ICON_SVG_DEPTH, MAX_REPO_ICON_SVG_ELEMENTS, REPO_ICON_CANDIDATES, RepoIconError,
    RepoIconFormat, ValidatedRepoIcon, is_bidi_control, select_repo_icon, validate_repo_icon,
};
pub use trinity_vectors::{TRINITY_VECTORS, lookup_trinity_vector, total_trinity_vector_bytes};

use glyphs::{ALL_GLYPH_SPECS, GLYPH_ENTRIES};

/// Canonical glyph registry trait (`specs/surfaces.md` Section 2.7).
pub trait IconRegistry: Send + Sync {
    /// Looks up a glyph by canonical ID or icon alias.
    fn lookup(&self, id: &str) -> Option<&'static GlyphSpec>;

    /// Resolves the terminal text symbol for a glyph and mode.
    fn text_symbol(&self, id: &str, mode: IconMode) -> &'static str;

    /// Returns all registered canonical glyph specifications.
    fn all_specs(&self) -> &'static [GlyphSpec];
}

/// Zero-size default registry backed by compile-time embedded Sharbh glyphs.
#[derive(Debug, Clone, Copy, Default)]
pub struct DefaultIconRegistry;

impl DefaultIconRegistry {
    /// Creates a handle to the static embedded glyph registry.
    pub const fn new() -> Self {
        Self
    }

    /// Returns `(symbol, a11y_label, color)` so status never relies on color alone (`INV-SURF-13`).
    pub fn status_label(
        &self,
        id: &str,
        mode: IconMode,
        reduced_motion: bool,
    ) -> Option<(&'static str, &'static str, ColorToken)> {
        let resolved_id = resolve_reduced_motion(id, reduced_motion);
        let spec = self.lookup(resolved_id)?;
        let symbol = match mode {
            IconMode::AsciiOnly => spec.tui_ascii,
            IconMode::BmpUnicode => spec.tui_unicode,
            IconMode::NerdFontOptIn => spec.tui_nerd_font,
        };
        Some((symbol, spec.a11y_label, spec.color))
    }
}

impl IconRegistry for DefaultIconRegistry {
    fn lookup(&self, id: &str) -> Option<&'static GlyphSpec> {
        GLYPH_ENTRIES
            .iter()
            .position(|entry| entry.spec.id == id || entry.alias == Some(id))
            .and_then(|idx| ALL_GLYPH_SPECS.get(idx))
    }

    fn text_symbol(&self, id: &str, mode: IconMode) -> &'static str {
        let Some(spec) = self.lookup(id) else {
            return "?";
        };
        match mode {
            IconMode::AsciiOnly => spec.tui_ascii,
            IconMode::BmpUnicode => spec.tui_unicode,
            IconMode::NerdFontOptIn => spec.tui_nerd_font,
        }
    }

    fn all_specs(&self) -> &'static [GlyphSpec] {
        ALL_GLYPH_SPECS
    }
}
