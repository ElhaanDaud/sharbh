#![no_main]
#![forbid(unsafe_code)]

use libfuzzer_sys::fuzz_target;
use srx_proto::{OscEvent, parse_osc_sequence};

const MAX_INPUT_BYTES: usize = 8_192;

fuzz_target!(|data: &[u8]| {
    if data.len() > MAX_INPUT_BYTES {
        return;
    }
    if let Ok(OscEvent::Hyperlink8 {
        uri,
        has_bidi_controls,
        ..
    }) = parse_osc_sequence(data)
    {
        assert!(!has_bidi_controls);
        let lower = uri.to_ascii_lowercase();
        assert!(!lower.starts_with("javascript:"));
        assert!(!lower.starts_with("data:"));
        assert!(!lower.starts_with("smb:"));
    }
});
