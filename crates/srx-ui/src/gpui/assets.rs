//! Cached Metal vector IR icon renderer backed by `srx-icons` (`IconPathCache`, `K-INV-15`).

use crate::gpui::tokens::rgba8;
use crate::icons::{IconCacheKey, IconPathCache};
use gpui::{
    IntoElement, LineCap, LineJoin, PathBuilder, PathStyle, Rgba, StrokeOptions, Styled, canvas,
    point, px,
};
use srx_icons::theme::Rgba8;
use srx_icons::{IconId, IconStyle, OpticalSize, UiIcon};
use std::cell::RefCell;

thread_local! {
    static ICON_CACHE: RefCell<IconPathCache> = RefCell::new(IconPathCache::new());
}

/// Maps workbench icon slugs onto canonical first-party `srx-icons` [`UiIcon`] identifiers.
#[must_use]
pub fn resolve_ui_icon(name: &str) -> UiIcon {
    match name {
        "terminal" => UiIcon::Terminal,
        "code" => UiIcon::FileCode,
        "folder" => UiIcon::Folder,
        "file" => UiIcon::File,
        "git-branch" => UiIcon::GitBranch,
        "worktree" => UiIcon::Worktree,
        "search" => UiIcon::Search,
        "settings" => UiIcon::Settings,
        "split-h" => UiIcon::SplitHorizontal,
        "split-v" => UiIcon::SplitVertical,
        "panel-left" => UiIcon::SidebarLeft,
        "panel-right" => UiIcon::SidebarRight,
        "shield" => UiIcon::Shield,
        "check" => UiIcon::Check,
        "x" => UiIcon::Close,
        "plus" => UiIcon::Plus,
        "command" => UiIcon::CommandPalette,
        "layers" => UiIcon::Layers,
        "diff" => UiIcon::FileDiff,
        "trash" => UiIcon::Trash,
        "copy" => UiIcon::Copy,
        "refresh" => UiIcon::Refresh,
        "play" => UiIcon::Play,
        "alert" => UiIcon::Warning,
        "arrow-down" => UiIcon::ArrowDown,
        _ => UiIcon::Info,
    }
}

/// Selects the nearest optical stroke tier for a target pixel dimension.
#[must_use]
pub fn optical_size_for(size_px: f32) -> OpticalSize {
    if size_px <= 17.0 {
        OpticalSize::Size16
    } else if size_px <= 22.0 {
        OpticalSize::Size20
    } else if size_px <= 36.0 {
        OpticalSize::Size24
    } else {
        OpticalSize::Size48Tv
    }
}

/// Renders a crisp cached vector IR icon via Metal `PathBuilder` tinted with `color`.
pub fn icon(name: &str, size_px: f32, color: Rgba8) -> impl IntoElement {
    let key = IconCacheKey::new(
        IconId::Ui(resolve_ui_icon(name)),
        optical_size_for(size_px),
        IconStyle::Outline,
    );
    let tess = ICON_CACHE.with(|cache| cache.borrow_mut().get_or_tessellate(key));
    let target_color = rgba8(color);
    let base_size = tess.size_px.max(1.0);
    let scale = (size_px / base_size).max(0.1);
    let stroke_width = (tess.stroke_width_px * scale).max(1.0);

    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let ox = bounds.origin.x;
            let oy = bounds.origin.y;

            for fill in &tess.fills {
                if fill.points.len() < 3 {
                    continue;
                }
                let mut builder = PathBuilder::fill();
                let (x0, y0) = fill.points[0];
                builder.move_to(point(ox + px(x0 * scale), oy + px(y0 * scale)));
                for &(x, y) in &fill.points[1..] {
                    builder.line_to(point(ox + px(x * scale), oy + px(y * scale)));
                }
                builder.close();
                if let Ok(path) = builder.build() {
                    let fill_color = if fill.translucent {
                        Rgba {
                            r: target_color.r,
                            g: target_color.g,
                            b: target_color.b,
                            a: target_color.a * 0.22,
                        }
                    } else {
                        target_color
                    };
                    window.paint_path(path, fill_color);
                }
            }

            for stroke in &tess.strokes {
                if stroke.points.len() < 2 {
                    continue;
                }
                let mut builder = PathBuilder::stroke(px(stroke_width)).with_style(
                    PathStyle::Stroke(StrokeOptions {
                        line_width: stroke_width,
                        line_cap: LineCap::Round,
                        line_join: LineJoin::Round,
                        ..Default::default()
                    }),
                );
                if let Some((dash, gap)) = stroke.dashed {
                    builder = builder.dash_array(&[px(dash * scale), px(gap * scale)]);
                }
                let (x0, y0) = stroke.points[0];
                builder.move_to(point(ox + px(x0 * scale), oy + px(y0 * scale)));
                for &(x, y) in &stroke.points[1..] {
                    builder.line_to(point(ox + px(x * scale), oy + px(y * scale)));
                }
                if stroke.closed {
                    builder.close();
                }
                if let Ok(path) = builder.build() {
                    window.paint_path(path, target_color);
                }
            }
        },
    )
    .w(px(size_px))
    .h(px(size_px))
}
