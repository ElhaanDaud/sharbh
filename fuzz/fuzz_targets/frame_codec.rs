#![no_main]
#![forbid(unsafe_code)]

use libfuzzer_sys::fuzz_target;
use srx_proto::{
    StreamSeqTracker, decode_ext_tlv, decode_frame, decode_frame_header, decode_worker_frame,
    decode_worker_frame_header,
};

const MAX_INPUT_BYTES: usize = 4_096;

fuzz_target!(|data: &[u8]| {
    if data.len() > MAX_INPUT_BYTES {
        return;
    }
    let _ = decode_frame_header(data, false);
    let _ = decode_frame_header(data, true);
    let _ = decode_worker_frame_header(data);

    let mut t1 = StreamSeqTracker::new();
    let _ = decode_frame(data, false, &mut t1);
    let mut t2 = StreamSeqTracker::new();
    let _ = decode_frame(data, true, &mut t2);
    let mut t3 = StreamSeqTracker::new();
    let _ = decode_worker_frame(data, &mut t3);

    let _ = decode_ext_tlv(data, &[1, 2, 3, 0x0010]);
});
