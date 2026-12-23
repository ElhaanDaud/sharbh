//! Bounded tessellated icon cache and native GPUI vector icon element builder (`K-INV-15`).

use srx_icons::{IconId, IconStyle, OpticalSize, TessellatedIcon};
use std::collections::HashMap;
use std::sync::Arc;

/// Hard upper bound on cached `(IconId, OpticalSize, IconStyle)` tessellations.
pub const MAX_CACHED_ICONS: usize = 512;

/// Cache key identifying one tessellated icon variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IconCacheKey {
    pub id: IconId,
    pub size: OpticalSize,
    pub style: IconStyle,
}

impl IconCacheKey {
    /// Creates a cache key for one icon, optical size, and visual style.
    #[must_use]
    pub const fn new(id: IconId, size: OpticalSize, style: IconStyle) -> Self {
        Self { id, size, style }
    }
}

/// Bounded in-memory cache of pre-tessellated icons keeping `<8 ms` scroll frames.
#[derive(Debug, Default)]
pub struct IconPathCache {
    entries: HashMap<IconCacheKey, Arc<TessellatedIcon>>,
    hits: u64,
    misses: u64,
}

impl IconPathCache {
    /// Creates an empty bounded icon tessellation cache.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns a cached tessellation or computes and stores it on miss.
    ///
    /// Clears the map once `MAX_CACHED_ICONS` is reached so memory stays bounded.
    pub fn get_or_tessellate(&mut self, key: IconCacheKey) -> Arc<TessellatedIcon> {
        if let Some(existing) = self.entries.get(&key) {
            self.hits = self.hits.saturating_add(1);
            return Arc::clone(existing);
        }
        self.misses = self.misses.saturating_add(1);
        if self.entries.len() >= MAX_CACHED_ICONS {
            self.entries.clear();
        }
        let icon = Arc::new(key.id.tessellate(key.size, key.style));
        self.entries.insert(key, Arc::clone(&icon));
        icon
    }

    /// Number of currently cached icon entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` when the cache holds zero entries.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Cumulative cache hits.
    #[must_use]
    pub const fn hits(&self) -> u64 {
        self.hits
    }

    /// Cumulative cache misses.
    #[must_use]
    pub const fn misses(&self) -> u64 {
        self.misses
    }

    /// Clears all cached tessellations without resetting hit/miss counters.
    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

/// Builds a native GPUI vector element backed by cached tessellated paths.
#[cfg(any(feature = "gpui-native", feature = "gpui-headless"))]
pub fn build_gpui_icon_element(
    cache: &mut IconPathCache,
    key: IconCacheKey,
    color: gpui::Rgba,
) -> impl gpui::IntoElement {
    use gpui::{LineCap, LineJoin, PathBuilder, PathStyle, Rgba, StrokeOptions, Styled, point, px};

    let icon = cache.get_or_tessellate(key);
    let size_px = icon.size_px;
    gpui::canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let ox = bounds.origin.x;
            let oy = bounds.origin.y;

            for fill in &icon.fills {
                if fill.points.len() < 3 {
                    continue;
                }
                let mut builder = PathBuilder::fill();
                let (x0, y0) = fill.points[0];
                builder.move_to(point(ox + px(x0), oy + px(y0)));
                for &(x, y) in &fill.points[1..] {
                    builder.line_to(point(ox + px(x), oy + px(y)));
                }
                builder.close();
                if let Ok(path) = builder.build() {
                    let fill_color = if fill.translucent {
                        Rgba {
                            r: color.r,
                            g: color.g,
                            b: color.b,
                            a: color.a * 0.22,
                        }
                    } else {
                        color
                    };
                    window.paint_path(path, fill_color);
                }
            }

            for stroke in &icon.strokes {
                if stroke.points.len() < 2 {
                    continue;
                }
                let mut builder = PathBuilder::stroke(px(icon.stroke_width_px)).with_style(
                    PathStyle::Stroke(StrokeOptions {
                        line_width: icon.stroke_width_px,
                        line_cap: LineCap::Round,
                        line_join: LineJoin::Round,
                        ..Default::default()
                    }),
                );
                if let Some((dash, gap)) = stroke.dashed {
                    builder = builder.dash_array(&[px(dash), px(gap)]);
                }
                let (x0, y0) = stroke.points[0];
                builder.move_to(point(ox + px(x0), oy + px(y0)));
                for &(x, y) in &stroke.points[1..] {
                    builder.line_to(point(ox + px(x), oy + px(y)));
                }
                if stroke.closed {
                    builder.close();
                }
                if let Ok(path) = builder.build() {
                    window.paint_path(path, color);
                }
            }
        },
    )
    .w(px(size_px))
    .h(px(size_px))
}
