#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Dev and CI headless UI pixeldiff, swatch audit, and `0x0E00..=0x0EFF` driver for Sharbh.

pub mod pixeldiff;
pub mod protocol;
pub mod workloads;

pub use pixeldiff::{
    ALL_THEME_IDS, DiffBoundingBox, MAX_DIFF_IMAGE_BYTES, MAX_DIFF_IMAGE_DIM, PixelDiffConfig,
    PixelDiffReport, PixelDiffVisual, RgbaImage, SWATCH_CELL_WIDTH, SWATCH_SHEET_HEIGHT,
    diff_images, diff_images_visual, render_swatch_sheet,
};
pub use protocol::{
    BenchReport, DRIVE_OPCODE_MAX, DRIVE_OPCODE_MIN, DriveError, DriveOpcode, DriveRequest,
    DriveResponse, DriveRunner, DriveTransportGuard, MAX_DRIVE_FRAMES, MAX_DRIVE_MORPH_CYCLES,
    MAX_DRIVE_REQUEST_BYTES, MorphStabilityReport, REQUIRED_UNIX_SOCKET_MODE, SwatchAuditReport,
};
#[cfg(unix)]
pub use protocol::{DriveUdsClient, DriveUdsServer};
pub use workloads::{
    VerSurf01Report, VerSurf02Report, VerSurf03Report, VerSurf04Report, VerSurf07Report,
    VerSurf08Report, VerSurf09Report, VerSurf16Report, VerSurf19Report, VerSurf20Report,
    VerSurf21Report, VerSurf22Report, VerSurf23Report, VerSurf26Report, VerSurf27Report,
    VerSurf28Report, VerSurf29Report, VerSurf30Report, VerSurf31Report, VerSurf32Report,
    VerSurf33Report, VerSurf34Report, VerSurf36Report, VerSurf37Report, VerSurf38Report,
    VerSurf39Report, VerSurf40Report, VerSurf41Report, VerSurf44Report, VerSurf49Report,
    VerSurf50Report, VerSurf55Report, VerSurf58Report, VerSurf59Report, VerSurf60Report,
    VerSurf62Report, VerSurf65Report, VerSurf66Report, W1Report, W2Report, W3Report, W4Report,
    WorkloadsSuiteReport,
};
