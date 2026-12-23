#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

use srx_onnx::{
    BGE_SMALL_DIM, EmbeddingProvider, MAX_EMBED_INPUT_BYTES, MAX_INTRA_OP_THREADS,
    MAX_ONNX_ARTIFACT_BYTES, OfflineEmbedder, OnnxError, OnnxRuntimeGuard, OnnxSessionOptions,
    compute_sha256,
};
use std::ffi::OsStr;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

fn unique_dir(label: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir =
        std::env::temp_dir().join(format!("srx-onnx-hard-{label}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    if let Err(e) = fs::create_dir_all(&dir) {
        panic!("mkdir failed: {e}");
    }
    dir
}

#[test]
fn verify_artifact_sha256_bounded_rejects_oversized_without_silent_truncation() {
    let guard = OnnxRuntimeGuard::new();
    let dir = unique_dir("bounded");
    let mut payload = vec![0x11u8; 32];
    let prefix_digest = compute_sha256(&payload);
    payload.extend_from_slice(&[0x22u8; 32]);
    let full_digest = compute_sha256(&payload);
    if let Err(e) = fs::write(dir.join("model.onnx"), &payload) {
        panic!("write model failed: {e}");
    }

    assert_eq!(
        guard.verify_artifact_sha256_bounded(&dir, "model.onnx", &prefix_digest, 32),
        Err(OnnxError::ArtifactTooLarge {
            rel_path: "model.onnx".to_owned(),
            max_bytes: 32,
        })
    );
    assert!(matches!(
        guard.verify_artifact_sha256_bounded(&dir, "model.onnx", &full_digest, 0),
        Err(OnnxError::ConfinedIo(_))
    ));
    assert!(matches!(
        guard.verify_artifact_sha256_bounded(
            &dir,
            "model.onnx",
            &full_digest,
            MAX_ONNX_ARTIFACT_BYTES + 1
        ),
        Err(OnnxError::ConfinedIo(_))
    ));
    assert_eq!(
        guard.verify_artifact_sha256_bounded(&dir, "model.onnx", &full_digest, 64),
        Ok(full_digest)
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn verify_pinned_model_enforces_all_gates_and_os_env_override() {
    let guard = OnnxRuntimeGuard::new();
    assert!(guard.validate_no_os_env_override(None).is_ok());
    assert!(
        guard
            .validate_no_os_env_override(Some(OsStr::new("")))
            .is_ok()
    );
    assert_eq!(
        guard.validate_no_os_env_override(Some(OsStr::new("/tmp/libort.so"))),
        Err(OnnxError::UntrustedEnvOverride)
    );
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        assert_eq!(
            guard.validate_no_os_env_override(Some(OsStr::from_bytes(b"\xff"))),
            Err(OnnxError::UntrustedEnvOverride)
        );
    }

    assert!(matches!(
        OnnxSessionOptions {
            enable_cpu_mem_arena: false,
            intra_op_threads: MAX_INTRA_OP_THREADS + 1,
        }
        .validate(),
        Err(OnnxError::InvalidSessionOptions(_))
    ));

    let dir = unique_dir("pinned");
    let data = b"pinned-onnx-weights";
    let digest = compute_sha256(data);
    if let Err(e) = fs::write(dir.join("model.onnx"), data) {
        panic!("write model failed: {e}");
    }
    let ok_opts = OnnxSessionOptions::default();

    assert_eq!(
        guard.verify_pinned_model(&dir, "model.onnx", &digest, &ok_opts, Some("/bad.so")),
        Err(OnnxError::UntrustedEnvOverride)
    );
    assert!(matches!(
        guard.verify_pinned_model(
            &dir,
            "model.onnx",
            &digest,
            &OnnxSessionOptions {
                enable_cpu_mem_arena: true,
                intra_op_threads: 2,
            },
            None,
        ),
        Err(OnnxError::InvalidSessionOptions(_))
    ));

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Err(e) = fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)) {
            panic!("chmod 755 failed: {e}");
        }
        assert_eq!(
            guard.verify_pinned_model(&dir, "model.onnx", &digest, &ok_opts, None),
            Err(OnnxError::InsecureCacheDir(0o755))
        );
        if let Err(e) = fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)) {
            panic!("chmod 700 failed: {e}");
        }
    }

    assert!(matches!(
        guard.verify_pinned_model(&dir, "model.onnx", &[0xAAu8; 32], &ok_opts, None),
        Err(OnnxError::DigestMismatch { .. })
    ));
    assert_eq!(
        guard.verify_pinned_model(&dir, "model.onnx", &digest, &ok_opts, None),
        Ok(digest)
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn offline_embedder_caps_input_size_and_is_deterministic() {
    let embedder = OfflineEmbedder::deterministic_hash384();
    let v1 = match embedder.embed_text("Sharbh pure Rust verification") {
        Ok(v) => v,
        Err(e) => panic!("embed 1: {e}"),
    };
    let v2 = match embedder.embed_text("Sharbh pure Rust verification") {
        Ok(v) => v,
        Err(e) => panic!("embed 2: {e}"),
    };
    assert_eq!(v1, v2);
    assert_eq!(v1.len(), BGE_SMALL_DIM);

    let punct = match embedder.embed_text("... !!! ---") {
        Ok(v) => v,
        Err(e) => panic!("embed punct: {e}"),
    };
    assert_eq!(punct[0], 1.0_f32);
    assert!(punct[1..].iter().all(|&x| x == 0.0_f32));

    let too_big = "a".repeat(MAX_EMBED_INPUT_BYTES + 1);
    assert_eq!(
        embedder.embed_text(&too_big),
        Err(OnnxError::InputTooLarge {
            bytes: MAX_EMBED_INPUT_BYTES + 1,
            max_bytes: MAX_EMBED_INPUT_BYTES,
        })
    );
}

#[test]
fn verify_artifact_rejects_zero_digest_empty_file_and_unsafe_paths() {
    let guard = OnnxRuntimeGuard::new();
    let dir = unique_dir("paths");
    if let Err(e) = fs::write(dir.join("empty.onnx"), b"") {
        panic!("write empty failed: {e}");
    }
    let valid_digest = compute_sha256(b"non-empty");
    assert!(matches!(
        guard.verify_artifact_sha256_bounded(&dir, "empty.onnx", &[0u8; 32], 64),
        Err(OnnxError::DigestMismatch { .. })
    ));
    assert!(matches!(
        guard.verify_artifact_sha256_bounded(&dir, "empty.onnx", &valid_digest, 64),
        Err(OnnxError::ConfinedIo(_))
    ));
    for bad_path in [
        "../model.onnx",
        "/etc/passwd",
        r"sub\model.onnx",
        "C:model.onnx",
    ] {
        assert!(
            matches!(
                guard.verify_artifact_sha256_bounded(&dir, bad_path, &valid_digest, 64),
                Err(OnnxError::ConfinedIo(_))
            ),
            "expected bad rel_path '{bad_path}' rejected"
        );
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn verify_artifact_and_cache_root_reject_ads_invisible_dots_and_fifo() {
    let guard = OnnxRuntimeGuard::new();
    let dir = unique_dir("strict-paths");
    let valid_digest = compute_sha256(b"weights");
    let long_rel = format!("{}.onnx", "a".repeat(252));
    for bad_rel in [
        "model.onnx:stream",
        "model.onnx.",
        "model.onnx ",
        " model.onnx",
        "mod\u{200B}el.onnx",
        "a//b.onnx",
        "./model.onnx",
        long_rel.as_str(),
    ] {
        assert!(
            matches!(
                guard.verify_artifact_sha256_bounded(&dir, bad_rel, &valid_digest, 64),
                Err(OnnxError::ConfinedIo(_))
            ),
            "expected ConfinedIo for rel_path {bad_rel:?}"
        );
    }

    let parent_dir = dir.join("..");
    let invisible_dir = dir.join("inv\u{200B}cache");
    for bad_root in [
        PathBuf::new().as_path(),
        parent_dir.as_path(),
        invisible_dir.as_path(),
    ] {
        assert!(matches!(
            guard.verify_cache_dir(bad_root),
            Err(OnnxError::ConfinedIo(_))
        ));
        assert!(matches!(
            guard.verify_artifact_sha256_bounded(bad_root, "model.onnx", &valid_digest, 64),
            Err(OnnxError::ConfinedIo(_))
        ));
    }

    #[cfg(unix)]
    {
        let fifo = dir.join("pipe.onnx");
        let status = std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap_or_else(|e| panic!("mkfifo failed: {e}"));
        assert!(status.success());
        assert!(matches!(
            guard.verify_artifact_sha256_bounded(&dir, "pipe.onnx", &valid_digest, 64),
            Err(OnnxError::ConfinedIo(_))
        ));
    }

    let _ = fs::remove_dir_all(&dir);
}
