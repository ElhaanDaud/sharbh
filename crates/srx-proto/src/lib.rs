#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Pure-Rust wire contracts, framed RPC codecs, and IPC traits for Sharbh.

extern crate alloc;

pub mod auth;
pub mod codec;
pub mod ids;
#[cfg(feature = "std")]
pub mod ipc;
pub mod offsets;
pub mod osc;
pub mod plan;
pub mod policy;
pub mod report;
pub mod surfaces;
pub mod verify;
pub mod version;

pub use auth::*;
pub use codec::{
    EXT_TLV_MUST_UNDERSTAND, ExtTlvEntry, FRAME_HEADER_LEN, FRAME_HEADER_VERSION, FrameFlags,
    FrameHeader, StreamSeqTracker, crc32c_pure, decode_ext_tlv, decode_frame, decode_frame_header,
    encode_ext_tlv, encode_frame,
};
pub use ids::*;
#[cfg(all(feature = "std", unix))]
pub use ipc::UnixUdsTransport;
#[cfg(all(feature = "std", windows))]
pub use ipc::WindowsPipeTransport;
#[cfg(feature = "std")]
pub use ipc::{LocalIpcTransport, OwnedIpcHandle};
pub use offsets::*;
pub use osc::{MAX_OSC_BYTES, Osc133Marker, Osc7501State, OscEvent, parse_osc_sequence};
pub use plan::*;
pub use policy::*;
pub use report::*;
pub use surfaces::*;
pub use verify::*;
pub use version::*;
