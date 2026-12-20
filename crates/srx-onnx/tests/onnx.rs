use srx_onnx::{
    BGE_SMALL_DIM, EmbeddingProvider, OfflineEmbedder, OnnxError, OnnxModelKind, OnnxRuntimeGuard,
    OnnxSessionOptions, compute_sha256,
};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(name: &str) -> std::path::PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let path = std::env::temp_dir().join(format!("srx-onnx-{name}-{stamp}"));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap_or_else(|e| panic!("mkdir: {e}"));
    path
}

#[test]
fn guard_blocks_env_override_bad_mode_tamper_and_symlink() {
    let guard = OnnxRuntimeGuard::new();
    let opts = OnnxSessionOptions::default();
    assert!(!opts.enable_cpu_mem_arena);
    assert_eq!(OnnxModelKind::BgeSmallEnV15.max_rss_mb(), 120);
    assert_eq!(OnnxModelKind::BgeSmallEnV15.license(), "MIT");
    assert_eq!(OnnxModelKind::ParakeetTdt06bInt8.license(), "CC-BY-4.0");
    assert_eq!(OnnxModelKind::Kokoro82mInt8.license(), "Apache-2.0");

    assert_eq!(
        guard.validate_no_env_override(Some("/tmp/evil.so")),
        Err(OnnxError::UntrustedEnvOverride)
    );
    assert!(guard.validate_no_env_override(None).is_ok());

    assert!(guard.validate_cache_dir_mode(0o755).is_err());
    assert!(guard.validate_cache_dir_mode(0o700).is_ok());

    let dir = temp_dir("verify");
    let model_bytes = b"fake-onnx-model-bytes";
    let digest = compute_sha256(model_bytes);
    fs::write(dir.join("model.onnx"), model_bytes).unwrap_or_else(|e| panic!("write: {e}"));

    assert!(
        guard
            .verify_artifact_sha256(&dir, "model.onnx", &digest)
            .is_ok()
    );
    let bad_digest = [0xAAu8; 32];
    assert!(matches!(
        guard.verify_artifact_sha256(&dir, "model.onnx", &bad_digest),
        Err(OnnxError::DigestMismatch { .. })
    ));

    #[cfg(unix)]
    {
        let link_path = dir.join("evil.onnx");
        std::os::unix::fs::symlink(dir.join("model.onnx"), &link_path)
            .unwrap_or_else(|e| panic!("symlink: {e}"));
        assert!(matches!(
            guard.verify_artifact_sha256(&dir, "evil.onnx", &digest),
            Err(OnnxError::ConfinedIo(_))
        ));
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn offline_embedder_unavailable_and_hash384_unit_norm() {
    let missing = OfflineEmbedder::unavailable();
    assert!(!missing.is_available());
    assert!(matches!(
        missing.embed_text("hello"),
        Err(OnnxError::WeightsMissing { .. })
    ));

    let hash = OfflineEmbedder::deterministic_hash384();
    assert!(hash.is_available());
    let vec = hash
        .embed_text("Rust hybrid FTS5 search")
        .unwrap_or_else(|e| panic!("embed: {e}"));
    assert_eq!(vec.len(), BGE_SMALL_DIM);
    let norm_sq: f32 = vec.iter().map(|v| v * v).sum();
    assert!((norm_sq - 1.0).abs() < 1e-5);
}

#[test]
fn special_bits_cache_dir_options_and_rel_path_hardening() {
    let guard = OnnxRuntimeGuard::new();
    for bad_mode in [0o4700, 0o2700, 0o1700] {
        assert_eq!(
            guard.validate_cache_dir_mode(bad_mode),
            Err(OnnxError::InsecureCacheDir(bad_mode))
        );
    }

    assert!(OnnxSessionOptions::default().validate().is_ok());
    assert!(matches!(
        OnnxSessionOptions {
            enable_cpu_mem_arena: true,
            intra_op_threads: 2,
        }
        .validate(),
        Err(OnnxError::InvalidSessionOptions(_))
    ));
    assert!(matches!(
        OnnxSessionOptions {
            enable_cpu_mem_arena: false,
            intra_op_threads: 0,
        }
        .validate(),
        Err(OnnxError::InvalidSessionOptions(_))
    ));

    let dir = temp_dir("cache-dir");
    let digest = [0u8; 32];
    assert!(matches!(
        guard.verify_artifact_sha256(&dir, "", &digest),
        Err(OnnxError::ConfinedIo(_))
    ));
    assert!(matches!(
        guard.verify_artifact_sha256(&dir, "bad\nmodel.onnx", &digest),
        Err(OnnxError::ConfinedIo(_))
    ));

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o755))
            .unwrap_or_else(|e| panic!("chmod 755: {e}"));
        assert!(matches!(
            guard.verify_cache_dir(&dir),
            Err(OnnxError::InsecureCacheDir(0o755))
        ));

        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700))
            .unwrap_or_else(|e| panic!("chmod 700: {e}"));
        assert!(guard.verify_cache_dir(&dir).is_ok());

        let link = temp_dir("cache-link-parent").join("link");
        std::os::unix::fs::symlink(&dir, &link).unwrap_or_else(|e| panic!("symlink: {e}"));
        assert!(matches!(
            guard.verify_cache_dir(&link),
            Err(OnnxError::ConfinedIo(_))
        ));
        if let Some(parent) = link.parent() {
            let _ = fs::remove_dir_all(parent);
        }
    }

    let _ = fs::remove_dir_all(&dir);
}
