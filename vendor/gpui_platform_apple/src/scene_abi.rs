//! Compile-time ABI assertions that verify `src/scene.h` matches `gpui 0.3.0`.
//!
//! This module replaces `MPL-2.0` `cbindgen` code generation with static
//! `size_of`, `align_of`, and `offset_of!` checks against the checked-in header.

use core::mem::{align_of, offset_of, size_of};

use crate::metal_renderer::SurfaceBounds;
use gpui::{
    AtlasTextureId, AtlasTextureKind, AtlasTile, Background, BorderStyle, Bounds, ContentMask,
    Corners, DevicePixels, DrawOrder, Edges, Hsla, LinearColorStop, MonochromeSprite, PaddedBool32,
    PathCurve, PathPaint, PathTile, Point, PolychromeSprite, Quad, ScaledPixels, Shadow, Size,
    SpriteAnimationId, SubpixelSprite, TileId, TransformationMatrix, Underline,
};

const _: () = {
    // Scalar types: 4 bytes each, 4-byte aligned.
    assert!(size_of::<DrawOrder>() == 4 && align_of::<DrawOrder>() == 4);
    assert!(size_of::<PaddedBool32>() == 4 && align_of::<PaddedBool32>() == 4);
    assert!(size_of::<SpriteAnimationId>() == 4 && align_of::<SpriteAnimationId>() == 4);
    assert!(size_of::<ScaledPixels>() == 4 && align_of::<ScaledPixels>() == 4);
    assert!(size_of::<DevicePixels>() == 4 && align_of::<DevicePixels>() == 4);
    assert!(size_of::<TileId>() == 4 && align_of::<TileId>() == 4);
    assert!(size_of::<BorderStyle>() == 4 && align_of::<BorderStyle>() == 4);
    assert!(size_of::<AtlasTextureKind>() == 4 && align_of::<AtlasTextureKind>() == 4);

    // Point / Size / Bounds / Corners / Edges / ContentMask.
    assert!(size_of::<Point<f32>>() == 8 && align_of::<Point<f32>>() == 4);
    assert!(offset_of!(Point<f32>, x) == 0);
    assert!(offset_of!(Point<f32>, y) == 4);

    assert!(size_of::<Size<DevicePixels>>() == 8 && align_of::<Size<DevicePixels>>() == 4);
    assert!(offset_of!(Size<DevicePixels>, width) == 0);
    assert!(offset_of!(Size<DevicePixels>, height) == 4);

    assert!(size_of::<Bounds<ScaledPixels>>() == 16 && align_of::<Bounds<ScaledPixels>>() == 4);
    assert!(offset_of!(Bounds<ScaledPixels>, origin) == 0);
    assert!(offset_of!(Bounds<ScaledPixels>, size) == 8);

    assert!(size_of::<Bounds<DevicePixels>>() == 16 && align_of::<Bounds<DevicePixels>>() == 4);
    assert!(offset_of!(Bounds<DevicePixels>, origin) == 0);
    assert!(offset_of!(Bounds<DevicePixels>, size) == 8);

    assert!(size_of::<Corners<ScaledPixels>>() == 16 && align_of::<Corners<ScaledPixels>>() == 4);
    assert!(offset_of!(Corners<ScaledPixels>, top_left) == 0);
    assert!(offset_of!(Corners<ScaledPixels>, top_right) == 4);
    assert!(offset_of!(Corners<ScaledPixels>, bottom_right) == 8);
    assert!(offset_of!(Corners<ScaledPixels>, bottom_left) == 12);

    assert!(size_of::<Edges<ScaledPixels>>() == 16 && align_of::<Edges<ScaledPixels>>() == 4);
    assert!(offset_of!(Edges<ScaledPixels>, top) == 0);
    assert!(offset_of!(Edges<ScaledPixels>, right) == 4);
    assert!(offset_of!(Edges<ScaledPixels>, bottom) == 8);
    assert!(offset_of!(Edges<ScaledPixels>, left) == 12);

    assert!(
        size_of::<ContentMask<ScaledPixels>>() == 16
            && align_of::<ContentMask<ScaledPixels>>() == 4
    );
    assert!(offset_of!(ContentMask<ScaledPixels>, bounds) == 0);

    // Color types.
    assert!(size_of::<Hsla>() == 16 && align_of::<Hsla>() == 4);
    assert!(offset_of!(Hsla, h) == 0);
    assert!(offset_of!(Hsla, s) == 4);
    assert!(offset_of!(Hsla, l) == 8);
    assert!(offset_of!(Hsla, a) == 12);

    assert!(size_of::<LinearColorStop>() == 20 && align_of::<LinearColorStop>() == 4);
    assert!(offset_of!(LinearColorStop, color) == 0);
    assert!(offset_of!(LinearColorStop, percentage) == 16);

    // Background: tag(4) + color_space(4) + solid(16) + angle(4) + colors[2](40) + pad(4) = 72.
    assert!(size_of::<Background>() == 72 && align_of::<Background>() == 4);

    // TransformationMatrix: [[f32; 2]; 2] (16) + [f32; 2] (8) = 24.
    assert!(size_of::<TransformationMatrix>() == 24 && align_of::<TransformationMatrix>() == 4);
    assert!(offset_of!(TransformationMatrix, rotation_scale) == 0);
    assert!(offset_of!(TransformationMatrix, translation) == 16);

    // AtlasTextureId / AtlasTile.
    assert!(size_of::<AtlasTextureId>() == 8 && align_of::<AtlasTextureId>() == 4);
    assert!(offset_of!(AtlasTextureId, index) == 0);
    assert!(offset_of!(AtlasTextureId, kind) == 4);

    assert!(size_of::<AtlasTile>() == 32 && align_of::<AtlasTile>() == 4);
    assert!(offset_of!(AtlasTile, texture_id) == 0);
    assert!(offset_of!(AtlasTile, tile_id) == 8);
    assert!(offset_of!(AtlasTile, padding) == 12);
    assert!(offset_of!(AtlasTile, bounds) == 16);

    // Quad: 4+4+16+16+72+16+16+16 = 160.
    assert!(size_of::<Quad>() == 160 && align_of::<Quad>() == 4);
    assert!(offset_of!(Quad, order) == 0);
    assert!(offset_of!(Quad, border_style) == 4);
    assert!(offset_of!(Quad, bounds) == 8);
    assert!(offset_of!(Quad, content_mask) == 24);
    assert!(offset_of!(Quad, background) == 40);
    assert!(offset_of!(Quad, border_color) == 112);
    assert!(offset_of!(Quad, corner_radii) == 128);
    assert!(offset_of!(Quad, border_widths) == 144);

    // Underline: 4+4+16+16+16+4+4 = 64.
    assert!(size_of::<Underline>() == 64 && align_of::<Underline>() == 4);
    assert!(offset_of!(Underline, order) == 0);
    assert!(offset_of!(Underline, pad) == 4);
    assert!(offset_of!(Underline, bounds) == 8);
    assert!(offset_of!(Underline, content_mask) == 24);
    assert!(offset_of!(Underline, color) == 40);
    assert!(offset_of!(Underline, thickness) == 56);
    assert!(offset_of!(Underline, wavy) == 60);

    // Shadow: 4+4+16+16+16+16+16+16+4+4 = 112.
    assert!(size_of::<Shadow>() == 112 && align_of::<Shadow>() == 4);
    assert!(offset_of!(Shadow, order) == 0);
    assert!(offset_of!(Shadow, blur_radius) == 4);
    assert!(offset_of!(Shadow, bounds) == 8);
    assert!(offset_of!(Shadow, corner_radii) == 24);
    assert!(offset_of!(Shadow, content_mask) == 40);
    assert!(offset_of!(Shadow, color) == 56);
    assert!(offset_of!(Shadow, shape_bounds) == 72);
    assert!(offset_of!(Shadow, shape_corner_radii) == 88);
    assert!(offset_of!(Shadow, inset) == 104);
    assert!(offset_of!(Shadow, pad) == 108);

    // MonochromeSprite: 4+4+32+16+16+16+24 = 112.
    assert!(size_of::<MonochromeSprite>() == 112 && align_of::<MonochromeSprite>() == 4);
    assert!(offset_of!(MonochromeSprite, order) == 0);
    assert!(offset_of!(MonochromeSprite, animation) == 4);
    assert!(offset_of!(MonochromeSprite, tile) == 8);
    assert!(offset_of!(MonochromeSprite, bounds) == 40);
    assert!(offset_of!(MonochromeSprite, content_mask) == 56);
    assert!(offset_of!(MonochromeSprite, color) == 72);
    assert!(offset_of!(MonochromeSprite, transformation) == 88);

    // SubpixelSprite: 4+4+32+16+16+16+24 = 112.
    assert!(size_of::<SubpixelSprite>() == 112 && align_of::<SubpixelSprite>() == 4);
    assert!(offset_of!(SubpixelSprite, order) == 0);
    assert!(offset_of!(SubpixelSprite, pad) == 4);
    assert!(offset_of!(SubpixelSprite, tile) == 8);
    assert!(offset_of!(SubpixelSprite, bounds) == 40);
    assert!(offset_of!(SubpixelSprite, content_mask) == 56);
    assert!(offset_of!(SubpixelSprite, color) == 72);
    assert!(offset_of!(SubpixelSprite, transformation) == 88);

    // PolychromeSprite: 4+4+32+4+4+16+16+16 = 96.
    assert!(size_of::<PolychromeSprite>() == 96 && align_of::<PolychromeSprite>() == 4);
    assert!(offset_of!(PolychromeSprite, order) == 0);
    assert!(offset_of!(PolychromeSprite, pad) == 4);
    assert!(offset_of!(PolychromeSprite, tile) == 8);
    assert!(offset_of!(PolychromeSprite, grayscale) == 40);
    assert!(offset_of!(PolychromeSprite, opacity) == 44);
    assert!(offset_of!(PolychromeSprite, bounds) == 48);
    assert!(offset_of!(PolychromeSprite, content_mask) == 64);
    assert!(offset_of!(PolychromeSprite, corner_radii) == 80);

    // PathCurve: 8+8+8+8+4+4 = 40.
    assert!(size_of::<PathCurve>() == 40 && align_of::<PathCurve>() == 4);
    assert!(offset_of!(PathCurve, p0) == 0);
    assert!(offset_of!(PathCurve, p1) == 8);
    assert!(offset_of!(PathCurve, a) == 16);
    assert!(offset_of!(PathCurve, b) == 24);
    assert!(offset_of!(PathCurve, sign) == 32);
    assert!(offset_of!(PathCurve, pad) == 36);

    // PathPaint: 16+16+72+4+4 = 112.
    assert!(size_of::<PathPaint>() == 112 && align_of::<PathPaint>() == 4);
    assert!(offset_of!(PathPaint, bounds) == 0);
    assert!(offset_of!(PathPaint, content_mask) == 16);
    assert!(offset_of!(PathPaint, color) == 32);
    assert!(offset_of!(PathPaint, even_odd) == 104);
    assert!(offset_of!(PathPaint, pad) == 108);

    // PathTile: 4+4+4+4+8+8+8+8+8 = 56.
    assert!(size_of::<PathTile>() == 56 && align_of::<PathTile>() == 4);
    assert!(offset_of!(PathTile, paint) == 0);
    assert!(offset_of!(PathTile, curve_start) == 4);
    assert!(offset_of!(PathTile, curve_count) == 8);
    assert!(offset_of!(PathTile, backdrop) == 12);
    assert!(offset_of!(PathTile, top_left) == 16);
    assert!(offset_of!(PathTile, bottom_right) == 24);
    assert!(offset_of!(PathTile, reference) == 32);
    assert!(offset_of!(PathTile, curves_top_left) == 40);
    assert!(offset_of!(PathTile, curves_bottom_right) == 48);

    // SurfaceBounds: 16+16 = 32.
    assert!(size_of::<SurfaceBounds>() == 32 && align_of::<SurfaceBounds>() == 4);
    assert!(offset_of!(SurfaceBounds, bounds) == 0);
    assert!(offset_of!(SurfaceBounds, content_mask) == 16);
};

#[cfg(all(test, target_os = "macos", feature = "runtime_shaders"))]
mod tests {
    use objc2_foundation::NSString;
    use objc2_metal::{MTLCompileOptions, MTLCreateSystemDefaultDevice, MTLDevice};

    const STITCHED_SHADERS: &str = include_str!(concat!(env!("OUT_DIR"), "/stitched_shaders.metal"));

    #[test]
    fn metal_runtime_shaders_compile_cleanly() {
        let Some(device) = MTLCreateSystemDefaultDevice() else {
            return;
        };
        let source = NSString::from_str(STITCHED_SHADERS);
        let options = MTLCompileOptions::new();
        let result = device.newLibraryWithSource_options_error(&source, Some(&options));
        assert!(
            result.is_ok(),
            "Metal runtime shader compilation failed: {:?}",
            result.err()
        );
    }
}
