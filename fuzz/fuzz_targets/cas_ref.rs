#![no_main]
#![forbid(unsafe_code)]

use libfuzzer_sys::fuzz_target;
use srx_proto::{ContentDigest, Oid};
use srx_sys::{ConfinedDir, NativeFs, OsFs};

const MAX_INPUT_BYTES: usize = 4_096;

fuzz_target!(|data: &[u8]| {
    if data.len() > MAX_INPUT_BYTES {
        return;
    }
    let _ = ContentDigest::compute(data);

    if let Ok(oid) = postcard::from_bytes::<Oid>(data) {
        assert!(oid.is_canonical());
    }
    if let Ok(oid) = serde_json::from_slice::<Oid>(data) {
        assert!(oid.is_canonical());
    }

    let rel = String::from_utf8_lossy(data);
    let root = std::env::temp_dir().join("srx-fuzz-cas-root");
    let _ = std::fs::create_dir_all(&root);
    if let Ok(confined) = ConfinedDir::open(&root) {
        let fs = NativeFs;
        let _ = fs.read_capped_under(&confined, &rel, 64);
    }
});
