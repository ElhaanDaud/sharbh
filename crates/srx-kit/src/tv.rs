//! Zero-`taffy` TV kiosk tile grid, overscan safe area, OLED shift, and D-pad reachability (`VER-SURF-15, 49, 50`).

use crate::SurfaceError;
use srx_policy::{LinearSecretMatcher, SecretMatcher};
use srx_proto::StepUpChallenge;
use std::collections::BTreeSet;

/// Disconnect threshold before TV wallboards escalate to `MutedAsh STALE` (`VER-SURF-49`).
pub const TV_STALE_THRESHOLD_SECS: u64 = 60;

/// One logical tile slot inside [`NormalizedTileGrid`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TileSlot {
    pub id: u64,
    pub row: u8,
    pub col: u8,
    pub row_span: u8,
    pub col_span: u8,
}

/// Zero-`taffy` logical TV grid with lowest-row/lowest-col spanning tie-break.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalizedTileGrid {
    pub cols: u8,
    pub rows: u8,
    pub tiles: Vec<TileSlot>,
}

impl NormalizedTileGrid {
    /// Selects the winning tile covering `(row, col)` using lowest `row`, then lowest `col`.
    pub fn tile_at(&self, row: u8, col: u8) -> Option<u64> {
        self.tiles
            .iter()
            .filter(|t| {
                row >= t.row
                    && row < t.row.saturating_add(t.row_span.max(1))
                    && col >= t.col
                    && col < t.col.saturating_add(t.col_span.max(1))
            })
            .min_by_key(|t| (t.row, t.col, t.id))
            .map(|t| t.id)
    }

    /// Computes OLED pixel-shift drift offset (`[-4, +4] px`) for burn-in protection.
    pub const fn oled_shift_px(minute_tick: u64) -> (i8, i8) {
        let phase = (minute_tick % 9) as i8 - 4;
        (phase, -phase / 2)
    }

    /// Proves every tile has a unique ID and is reachable via D-pad traversal (`VER-SURF-50`).
    pub fn verify_dpad_reachability(&self) -> bool {
        if self.tiles.is_empty() {
            return true;
        }
        let mut unique_ids = BTreeSet::new();
        for tile in &self.tiles {
            if !unique_ids.insert(tile.id) {
                return false;
            }
        }
        let mut reachable = BTreeSet::new();
        for r in 0..self.rows {
            for c in 0..self.cols {
                if let Some(id) = self.tile_at(r, c) {
                    reachable.insert(id);
                }
            }
        }
        self.tiles.iter().all(|t| reachable.contains(&t.id))
    }
}

fn scrub_tv_text(matcher: &LinearSecretMatcher, raw: &str) -> String {
    let (redacted, _) = matcher.redact(raw);
    redacted.chars().filter(|c| !c.is_control()).collect()
}

/// Read-only sanitized view rendered on public TV wallboards (`VER-SURF-50`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TvSanitizedView {
    pub title: String,
    pub status_badge: String,
    pub overscan_margin_pct: u8,
    pub stale: bool,
    pub step_up_challenge: Option<StepUpChallenge>,
}

impl TvSanitizedView {
    /// Builds a read-only TV view enforcing `>= 5%` overscan and `> 60 s` stale escalation.
    pub fn new(
        title: impl Into<String>,
        status_badge: impl Into<String>,
        overscan_margin_pct: u8,
        disconnected_secs: u64,
        step_up_challenge: Option<StepUpChallenge>,
    ) -> Self {
        let matcher = LinearSecretMatcher::new();
        let stale = disconnected_secs > TV_STALE_THRESHOLD_SECS;
        let badge = if stale {
            "STALE".to_owned()
        } else {
            scrub_tv_text(&matcher, &status_badge.into())
        };
        Self {
            title: scrub_tv_text(&matcher, &title.into()),
            status_badge: badge,
            overscan_margin_pct: overscan_margin_pct.max(5),
            stale,
            step_up_challenge,
        }
    }

    /// Rejects every mutation initiated from a TV remote (`INV-SURF-10`).
    pub fn authorize_mutation(&self) -> Result<(), SurfaceError> {
        Err(SurfaceError::TvKioskReadOnly)
    }
}
