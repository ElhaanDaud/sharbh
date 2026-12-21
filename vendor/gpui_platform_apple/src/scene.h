#ifndef SCENE_H
#define SCENE_H

/*
 * Checked-in C/Metal scene ABI header for gpui_platform_apple 0.3.0.
 * Replaces MPL-2.0 cbindgen code generation.
 * Layout equivalence with gpui 0.3.0 is verified at compile time in src/scene_abi.rs.
 *
 * Uses built-in 32-bit scalar types (unsigned int, int, float) so this header
 * compiles both standalone in C11 and when stitched ahead of <metal_stdlib>.
 */

typedef unsigned int DrawOrder;
typedef unsigned int PaddedBool32;
typedef unsigned int SpriteAnimationId;
typedef float ScaledPixels;
typedef int DevicePixels;
typedef unsigned int TileId;

typedef unsigned int BackgroundTag;
typedef unsigned int ColorSpace;
typedef unsigned int BorderStyle;
typedef unsigned int AtlasTextureKind;

enum {
  BackgroundTag_Solid = 0u,
  BackgroundTag_LinearGradient = 1u,
  BackgroundTag_PatternSlash = 2u,
  BackgroundTag_Checkerboard = 3u,
};

enum {
  ColorSpace_Srgb = 0u,
  ColorSpace_Oklab = 1u,
};

enum {
  BorderStyle_Solid = 0u,
  BorderStyle_Dashed = 1u,
};

enum {
  AtlasTextureKind_Monochrome = 0u,
  AtlasTextureKind_Polychrome = 1u,
  AtlasTextureKind_Subpixel = 2u,
};

enum GlobalInputIndex {
  GlobalInputIndex_ViewportSize = 0,
  GlobalInputIndex_DepthScale = 1,
};

enum ShadowInputIndex {
  ShadowInputIndex_Shadows = 2,
};

enum QuadInputIndex {
  QuadInputIndex_Quads = 2,
  QuadInputIndex_QuadCount = 3,
};

enum UnderlineInputIndex {
  UnderlineInputIndex_Underlines = 2,
};

enum SpriteInputIndex {
  SpriteInputIndex_Sprites = 2,
  SpriteInputIndex_AtlasTextureSize = 3,
  SpriteInputIndex_AtlasTexture = 4,
};

enum SurfaceInputIndex {
  SurfaceInputIndex_Surfaces = 2,
  SurfaceInputIndex_TextureSize = 3,
  SurfaceInputIndex_YTexture = 4,
  SurfaceInputIndex_CbCrTexture = 5,
};

enum PathTileInputIndex {
  PathTileInputIndex_Tiles = 2,
  PathTileInputIndex_Curves = 3,
  PathTileInputIndex_Paints = 4,
};

typedef struct Point_f32 {
  float x;
  float y;
} Point_f32;

typedef struct Point_ScaledPixels {
  ScaledPixels x;
  ScaledPixels y;
} Point_ScaledPixels;

typedef struct Point_DevicePixels {
  DevicePixels x;
  DevicePixels y;
} Point_DevicePixels;

typedef struct Size_ScaledPixels {
  ScaledPixels width;
  ScaledPixels height;
} Size_ScaledPixels;

typedef struct Size_DevicePixels {
  DevicePixels width;
  DevicePixels height;
} Size_DevicePixels;

typedef struct Bounds_ScaledPixels {
  Point_ScaledPixels origin;
  Size_ScaledPixels size;
} Bounds_ScaledPixels;

typedef struct Bounds_DevicePixels {
  Point_DevicePixels origin;
  Size_DevicePixels size;
} Bounds_DevicePixels;

typedef struct Corners_ScaledPixels {
  ScaledPixels top_left;
  ScaledPixels top_right;
  ScaledPixels bottom_right;
  ScaledPixels bottom_left;
} Corners_ScaledPixels;

typedef struct Edges_ScaledPixels {
  ScaledPixels top;
  ScaledPixels right;
  ScaledPixels bottom;
  ScaledPixels left;
} Edges_ScaledPixels;

typedef struct ContentMask_ScaledPixels {
  Bounds_ScaledPixels bounds;
} ContentMask_ScaledPixels;

typedef struct Hsla {
  float h;
  float s;
  float l;
  float a;
} Hsla;

typedef struct LinearColorStop {
  Hsla color;
  float percentage;
} LinearColorStop;

typedef struct Background {
  BackgroundTag tag;
  ColorSpace color_space;
  Hsla solid;
  float gradient_angle_or_pattern_height;
  LinearColorStop colors[2];
  unsigned int pad;
} Background;

typedef struct TransformationMatrix {
  float rotation_scale[2][2];
  float translation[2];
} TransformationMatrix;

typedef struct AtlasTextureId {
  unsigned int index;
  AtlasTextureKind kind;
} AtlasTextureId;

typedef struct AtlasTile {
  AtlasTextureId texture_id;
  TileId tile_id;
  unsigned int padding;
  Bounds_DevicePixels bounds;
} AtlasTile;

typedef struct Quad {
  DrawOrder order;
  BorderStyle border_style;
  Bounds_ScaledPixels bounds;
  ContentMask_ScaledPixels content_mask;
  Background background;
  Hsla border_color;
  Corners_ScaledPixels corner_radii;
  Edges_ScaledPixels border_widths;
} Quad;

typedef struct Underline {
  DrawOrder order;
  unsigned int pad;
  Bounds_ScaledPixels bounds;
  ContentMask_ScaledPixels content_mask;
  Hsla color;
  ScaledPixels thickness;
  PaddedBool32 wavy;
} Underline;

typedef struct Shadow {
  DrawOrder order;
  ScaledPixels blur_radius;
  Bounds_ScaledPixels bounds;
  Corners_ScaledPixels corner_radii;
  ContentMask_ScaledPixels content_mask;
  Hsla color;
  Bounds_ScaledPixels shape_bounds;
  Corners_ScaledPixels shape_corner_radii;
  PaddedBool32 inset;
  unsigned int pad;
} Shadow;

typedef struct MonochromeSprite {
  DrawOrder order;
  SpriteAnimationId animation;
  AtlasTile tile;
  Bounds_ScaledPixels bounds;
  ContentMask_ScaledPixels content_mask;
  Hsla color;
  TransformationMatrix transformation;
} MonochromeSprite;

typedef struct SubpixelSprite {
  DrawOrder order;
  unsigned int pad;
  AtlasTile tile;
  Bounds_ScaledPixels bounds;
  ContentMask_ScaledPixels content_mask;
  Hsla color;
  TransformationMatrix transformation;
} SubpixelSprite;

typedef struct PolychromeSprite {
  DrawOrder order;
  unsigned int pad;
  AtlasTile tile;
  PaddedBool32 grayscale;
  float opacity;
  Bounds_ScaledPixels bounds;
  ContentMask_ScaledPixels content_mask;
  Corners_ScaledPixels corner_radii;
} PolychromeSprite;

typedef struct PathCurve {
  Point_f32 p0;
  Point_f32 p1;
  Point_f32 a;
  Point_f32 b;
  float sign;
  unsigned int pad;
} PathCurve;

typedef struct PathPaint {
  Bounds_ScaledPixels bounds;
  ContentMask_ScaledPixels content_mask;
  Background color;
  PaddedBool32 even_odd;
  unsigned int pad;
} PathPaint;

typedef struct PathTile {
  unsigned int paint;
  unsigned int curve_start;
  unsigned int curve_count;
  int backdrop;
  Point_f32 top_left;
  Point_f32 bottom_right;
  Point_f32 reference;
  Point_f32 curves_top_left;
  Point_f32 curves_bottom_right;
} PathTile;

typedef struct SurfaceBounds {
  Bounds_ScaledPixels bounds;
  ContentMask_ScaledPixels content_mask;
} SurfaceBounds;

#endif /* SCENE_H */
