use srx_xtask::package::PackageOpts;
use srx_xtask::package::web::{
    WEB_PAYLOAD_CAP_BYTES, WEB_PAYLOAD_WARN_BYTES, WebBudgetVerdict, check_web_failover_markers,
    evaluate_web_payload_budget, has_forbidden_web_deps, run as run_package_web,
    verify_web_stage_bundle,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "srx-xtask-web-{tag}-{}-{nanos}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
    dir
}

fn pseudo_random_bytes(len: usize) -> Vec<u8> {
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut out = Vec::with_capacity(len);
    for _ in 0..len {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        out.push((state & 0xff) as u8);
    }
    out
}

#[test]
fn w5_forbidden_web_deps_rejects_wgpu_naga_vello_and_tree_sitter() {
    for bad in [
        "wgpu v24.0.0\n",
        "  naga v24.0.0\n",
        "vello v0.4.0\n",
        "tree-sitter v0.25.0\n",
        "srx-web v0.0.1\n  wgpu v24.0.0\n",
    ] {
        assert!(
            has_forbidden_web_deps(bad),
            "expected forbidden dep detected in {bad:?}"
        );
    }
    assert!(!has_forbidden_web_deps(
        "srx-web v0.0.1\nsrx-proto v0.0.1\nsrx-kit v0.0.1\n"
    ));
}

#[test]
fn w5_budget_enforces_1_5_mib_warn_and_2_0_mib_hard_cap() {
    assert!(evaluate_web_payload_budget(0).is_err());
    assert_eq!(
        evaluate_web_payload_budget(1),
        Ok(WebBudgetVerdict::WithinTarget { gzip_bytes: 1 })
    );
    assert_eq!(
        evaluate_web_payload_budget(WEB_PAYLOAD_WARN_BYTES),
        Ok(WebBudgetVerdict::WithinTarget {
            gzip_bytes: WEB_PAYLOAD_WARN_BYTES
        })
    );
    assert_eq!(
        evaluate_web_payload_budget(WEB_PAYLOAD_WARN_BYTES + 1),
        Ok(WebBudgetVerdict::WarnAboveTarget {
            gzip_bytes: WEB_PAYLOAD_WARN_BYTES + 1
        })
    );
    assert_eq!(
        evaluate_web_payload_budget(WEB_PAYLOAD_CAP_BYTES),
        Ok(WebBudgetVerdict::WarnAboveTarget {
            gzip_bytes: WEB_PAYLOAD_CAP_BYTES
        })
    );
    let over = evaluate_web_payload_budget(WEB_PAYLOAD_CAP_BYTES + 1);
    assert!(over.is_err());
    assert!(over.err().unwrap_or_default().contains("2.0 MiB"));
}

#[test]
fn w5_stage_bundle_measures_payload_separately_from_static_assets_and_blocks_oversize() {
    let stage = temp_dir("stage");
    assert!(verify_web_stage_bundle(&stage).is_err());

    fs::create_dir_all(stage.join("assets")).unwrap_or_else(|e| panic!("mkdir assets: {e}"));
    fs::write(
        stage.join("index.html"),
        "<!doctype html><html><body><canvas id=\"g\"></canvas></body></html>",
    )
    .unwrap_or_else(|e| panic!("write index.html: {e}"));
    fs::write(
        stage.join("srx_web.js"),
        "export function fallback() { return 'dom'; }",
    )
    .unwrap_or_else(|e| panic!("write srx_web.js: {e}"));
    fs::write(stage.join("srx_web.wasm"), b"\x00asm\x01\x00\x00\x00")
        .unwrap_or_else(|e| panic!("write srx_web.wasm: {e}"));
    // Large static asset must NOT count toward the 2.0 MiB code payload budget.
    fs::write(
        stage.join("assets/big.svg"),
        pseudo_random_bytes(3 * 1024 * 1024),
    )
    .unwrap_or_else(|e| panic!("write big.svg: {e}"));

    assert!(matches!(
        verify_web_stage_bundle(&stage),
        Ok(WebBudgetVerdict::WithinTarget { .. })
    ));

    // Incompressible 2.5 MiB wasm payload must exceed the 2.0 MiB gzip hard cap.
    fs::write(stage.join("srx_web.wasm"), pseudo_random_bytes(2_621_440))
        .unwrap_or_else(|e| panic!("write oversized wasm: {e}"));
    let err = verify_web_stage_bundle(&stage).err().unwrap_or_default();
    assert!(err.contains("2.0 MiB"), "unexpected err: {err}");

    let _ = fs::remove_dir_all(&stage);
}

#[test]
fn w5_failover_markers_accepts_canvas2d_dom_and_rejects_banned_stacks() {
    assert!(
        check_web_failover_markers("const ctx = canvas.getContext('2d'); // DOM fallback ready")
            .is_ok()
    );
    assert!(check_web_failover_markers("").is_err());
    assert!(check_web_failover_markers("console.log('no software path');").is_err());
    for banned in ["wgpu", "naga", "vello", "tree_sitter_rust"] {
        let sample = format!("const ctx = canvas.getContext('2d'); // {banned}");
        assert!(
            check_web_failover_markers(&sample).is_err(),
            "expected banned token rejected: {banned}"
        );
    }
}

#[test]
fn w5_package_web_dry_run_and_workspace_srx_web_manifest_clean() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir
        .parent()
        .and_then(Path::parent)
        .unwrap_or_else(|| panic!("expected repo root two levels above srx-xtask"));
    let mut opts = PackageOpts::default_for_dist(repo_root.join("target/web-dry-run"));
    opts.target = "web".to_owned();
    opts.dry_run = true;
    assert!(run_package_web(repo_root, "0.0.1", &opts).is_ok());

    let web_toml = fs::read_to_string(repo_root.join("crates/srx-web/Cargo.toml"))
        .unwrap_or_else(|e| panic!("read srx-web Cargo.toml: {e}"));
    for forbidden in ["wgpu", "naga", "vello", "tree-sitter"] {
        assert!(
            !web_toml.contains(forbidden),
            "crates/srx-web/Cargo.toml must not depend on {forbidden}"
        );
    }
}
