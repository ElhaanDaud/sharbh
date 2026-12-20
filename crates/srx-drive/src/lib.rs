#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Dev and CI headless UI pixeldiff, swatch audit, and `0x0E00..=0x0EFF` driver for Sharbh.

pub mod pixeldiff;
pub mod protocol;

pub use pixeldiff::{
    ALL_THEME_IDS, PixelDiffConfig, PixelDiffReport, RgbaImage, SWATCH_CELL_WIDTH,
    SWATCH_SHEET_HEIGHT, diff_images, render_swatch_sheet,
};
pub use protocol::{
    BenchReport, DRIVE_OPCODE_MAX, DRIVE_OPCODE_MIN, DriveError, DriveOpcode, DriveRequest,
    DriveRunner, DriveTransportGuard, MAX_DRIVE_FRAMES, MAX_DRIVE_MORPH_CYCLES,
    MAX_DRIVE_REQUEST_BYTES, MorphStabilityReport, REQUIRED_UNIX_SOCKET_MODE, SwatchAuditReport,
};
