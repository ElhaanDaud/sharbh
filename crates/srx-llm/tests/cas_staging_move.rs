#![forbid(unsafe_code)]

use srx_llm::cas::{WeightCasStore, verify_model};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn move_from_staging_preserves_inode_and_sets_0400_sidecar() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let root =
        std::env::temp_dir().join(format!("srx-llm-stage-move-{}-{nanos}", std::process::id()));
    let staging = root.join("staging");
    let weights = root.join("weights");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&staging).unwrap_or_else(|e| panic!("mkdir staging: {e}"));
    let staged_file = staging.join("0.part");
    let mut payload = b"GGUF".to_vec();
    payload.extend_from_slice(&[3u8, 0, 0, 0]);
    payload.extend_from_slice(&vec![0x55u8; 4096]);
    fs::write(&staged_file, &payload).unwrap_or_else(|e| panic!("write staged: {e}"));

    #[cfg(unix)]
    let orig_ino = {
        use std::os::unix::fs::MetadataExt;
        fs::metadata(&staged_file)
            .unwrap_or_else(|e| panic!("stat staged: {e}"))
            .ino()
    };

    let cas = WeightCasStore::new(weights.clone(), 4);
    let resp = cas
        .import_from_staging(&staged_file)
        .unwrap_or_else(|e| panic!("import_from_staging: {e}"));
    assert_eq!(resp.bytes, payload.len() as u64);
    assert!(!staged_file.exists());

    let model_dest = cas.model_path(&resp.sha256);
    assert!(model_dest.is_file());
    #[cfg(unix)]
    {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let meta = fs::metadata(&model_dest).unwrap_or_else(|e| panic!("stat dest: {e}"));
        assert_eq!(meta.ino(), orig_ino);
        assert_eq!(meta.permissions().mode() & 0o777, 0o400);
    }
    let sc = verify_model(&model_dest).unwrap_or_else(|e| panic!("verify_model: {e}"));
    assert_eq!(sc.sha256, resp.sha256);

    let _ = fs::remove_dir_all(&root);
}
