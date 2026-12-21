//! Deterministic seed-corpus and property-based fuzzing for `Oid`, `ContentDigest`,
//! root-confined CAS reads, and `cas_pins` lifecycle (`t-v10-fuzz-miri-suite`).

use proptest::prelude::*;
use srx_proto::{ContentDigest, Oid, RepoHashAlgo};
use srx_store::KernelStore;
use srx_sys::{ConfinedDir, NativeFs, OsFs};
use std::fs;
use std::path::PathBuf;
use uuid::Uuid;

fn make_temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("srx-fuzz-cas-{label}-{}", Uuid::now_v7()));
    let _ = fs::create_dir_all(&dir);
    dir
}

#[test]
fn corpus_cas_ref_confinement_and_oid_canon() {
    // 1. Non-canonical SHA-1 padding bytes rejected over JSON and postcard.
    let mut bad_bytes = [0u8; 32];
    bad_bytes[0] = 0xaa;
    bad_bytes[25] = 0x01; // non-zero byte past 20-byte SHA-1 length
    let non_canon = Oid {
        algo: RepoHashAlgo::Sha1,
        bytes: bad_bytes,
    };
    assert!(!non_canon.is_canonical());
    assert!(serde_json::to_string(&non_canon).is_err());
    assert!(postcard::to_allocvec(&non_canon).is_err());

    let bad_json = serde_json::json!({
        "algo": RepoHashAlgo::Sha1,
        "bytes": bad_bytes,
    })
    .to_string();
    assert!(serde_json::from_str::<Oid>(&bad_json).is_err());

    // 2. Confined directory reads block traversal, absolute paths, and NUL bytes.
    let root = make_temp_dir("corpus");
    let Ok(confined) = ConfinedDir::open(&root) else {
        panic!("confined dir open failed");
    };
    let fs = NativeFs;
    for bad_path in ["../escape", "/etc/passwd", "a\0b", "dir/../../secret"] {
        assert!(fs.read_capped_under(&confined, bad_path, 64).is_err());
    }
    let _ = fs::remove_dir_all(&root);

    // 3. cas_pins lifecycle in in-memory KernelStore.
    let Ok(store) = KernelStore::open_in_memory() else {
        panic!("KernelStore::open_in_memory failed");
    };
    let digest = ContentDigest::compute(b"artifact-bytes");
    let owner = Uuid::now_v7();
    assert!(
        store
            .pin_cas_owner(digest, "hyperplan_run", owner, 100)
            .is_ok()
    );
    assert!(
        store
            .sweep_expired_cas_pins("hyperplan_run", 50)
            .is_ok_and(|n| n == 0)
    );
    assert!(
        store
            .sweep_expired_cas_pins("hyperplan_run", 100)
            .is_ok_and(|n| n == 1)
    );
    assert!(
        store
            .unpin_cas_owner("hyperplan_run", owner)
            .is_ok_and(|n| n == 0)
    );
}

proptest! {
    #[test]
    fn fuzz_oid_postcard_and_json_canonical(buf in prop::collection::vec(any::<u8>(), 0..160)) {
        if let Ok(oid) = postcard::from_bytes::<Oid>(&buf) {
            prop_assert!(oid.is_canonical());
        }
        if let Ok(oid) = serde_json::from_slice::<Oid>(&buf) {
            prop_assert!(oid.is_canonical());
        }
    }

    #[test]
    fn fuzz_cas_relative_path_never_escapes_confined_dir(
        rel in "[a-zA-Z0-9._/\\\\:-]{0,96}",
        inject_dotdot in any::<bool>(),
    ) {
        let root = make_temp_dir("prop");
        let Ok(confined) = ConfinedDir::open(&root) else {
            return Err(TestCaseError::fail("ConfinedDir::open failed"));
        };
        let path = if inject_dotdot {
            format!("../{rel}")
        } else {
            rel
        };
        let fs = NativeFs;
        let res = fs.read_capped_under(&confined, &path, 64);
        if inject_dotdot {
            prop_assert!(res.is_err());
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn fuzz_cas_pin_unpin_sweep_sequences(
        ops in prop::collection::vec((0u8..3u8, any::<[u8; 8]>(), 0i64..1000i64), 0..24),
    ) {
        let Ok(store) = KernelStore::open_in_memory() else {
            return Err(TestCaseError::fail("KernelStore::open_in_memory failed"));
        };
        let owner = Uuid::now_v7();
        for (op, payload, ts) in ops {
            let digest = ContentDigest::compute(&payload);
            match op {
                0 => {
                    prop_assert!(store.pin_cas_owner(digest, "fuzz_owner", owner, ts).is_ok());
                }
                1 => {
                    prop_assert!(store.unpin_cas_owner("fuzz_owner", owner).is_ok());
                }
                _ => {
                    prop_assert!(store.sweep_expired_cas_pins("fuzz_owner", ts).is_ok());
                }
            }
        }
    }
}
