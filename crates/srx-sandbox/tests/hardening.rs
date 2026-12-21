//! Hardening tests for `LoopbackPreviewProxy`, `srx-jail`, and `srx-proxy` confinement.

use srx_sandbox::{
    LoopbackPreviewProxy, MAX_PREVIEW_ROUTES, PreviewProxy, PreviewRoute, SandboxError,
};

#[test]
fn preview_proxy_enforces_route_cap_and_reclaims_expired_leases() {
    let proxy = LoopbackPreviewProxy::new();
    let shared_host = LoopbackPreviewProxy::format_loopback_host("feat-a", "wt-1");
    let r1 = PreviewRoute {
        worktree_id: "wt-1".to_owned(),
        branch_slug: "feat-a".to_owned(),
        loopback_host: shared_host.clone(),
        leased_port: 4100,
        expires_ns: 100,
    };
    proxy
        .register_route(&r1, 10)
        .unwrap_or_else(|e| panic!("register r1 failed: {e}"));

    // Active lease blocks reuse by another branch at t=50.
    let conflict = PreviewRoute {
        worktree_id: "wt-2".to_owned(),
        branch_slug: "feat-b".to_owned(),
        loopback_host: shared_host.clone(),
        leased_port: 4100,
        expires_ns: 200,
    };
    assert!(matches!(
        proxy.register_route(&conflict, 50),
        Err(SandboxError::PolicyDenied(_))
    ));

    // At t=100, r1 is expired and purged automatically so feat-b can reuse host and port.
    proxy
        .register_route(&conflict, 100)
        .unwrap_or_else(|e| panic!("reuse after expiry failed: {e}"));
    assert_eq!(proxy.purge_expired(200), Ok(1));

    // Fill route table to MAX_PREVIEW_ROUTES; the next distinct slug must fail closed.
    for i in 0..MAX_PREVIEW_ROUTES {
        let slug = format!("branch-{i}");
        let route = PreviewRoute {
            worktree_id: format!("wt-{i}"),
            branch_slug: slug.clone(),
            loopback_host: LoopbackPreviewProxy::format_loopback_host(&slug, &format!("wt-{i}")),
            leased_port: 5000 + (i as u16),
            expires_ns: 1000,
        };
        proxy
            .register_route(&route, 100)
            .unwrap_or_else(|e| panic!("register {i} failed: {e}"));
    }
    let overflow = PreviewRoute {
        worktree_id: "wt-over".to_owned(),
        branch_slug: "branch-over".to_owned(),
        loopback_host: LoopbackPreviewProxy::format_loopback_host("branch-over", "wt-over"),
        leased_port: 6000,
        expires_ns: 1000,
    };
    assert!(matches!(
        proxy.register_route(&overflow, 100),
        Err(SandboxError::PolicyDenied(_))
    ));

    assert_eq!(proxy.purge_expired(1000), Ok(MAX_PREVIEW_ROUTES));
    assert!(
        proxy
            .list_routes(1000)
            .unwrap_or_else(|e| panic!("list_routes: {e}"))
            .is_empty()
    );
}

#[cfg(feature = "jail")]
#[test]
fn srx_jail_cli_help_probe_and_symlink_guards() {
    use std::fs;
    use std::process::Command;
    use std::time::{SystemTime, UNIX_EPOCH};

    let bin = env!("CARGO_BIN_EXE_srx-jail");
    let help = Command::new(bin)
        .arg("--help")
        .output()
        .unwrap_or_else(|e| panic!("srx-jail --help failed: {e}"));
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("--probe"));

    let ver = Command::new(bin)
        .arg("--version")
        .output()
        .unwrap_or_else(|e| panic!("srx-jail --version failed: {e}"));
    assert!(ver.status.success());

    let probe = Command::new(bin)
        .arg("--probe")
        .output()
        .unwrap_or_else(|e| panic!("srx-jail --probe failed: {e}"));
    assert!(probe.status.success());
    let _: serde_json::Value =
        serde_json::from_slice(&probe.stdout).unwrap_or_else(|e| panic!("probe JSON invalid: {e}"));

    let unknown = Command::new(bin)
        .args(["--evil-flag", "--", "/usr/bin/true"])
        .output()
        .unwrap_or_else(|e| panic!("srx-jail unknown flag failed: {e}"));
    assert!(!unknown.status.success());

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("sx-sb-j-{nanos}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir failed: {e}"));

    let miss_wt = Command::new(bin)
        .args(["--worktree"])
        .arg(dir.join("missing"))
        .args(["--", "/usr/bin/true"])
        .output()
        .unwrap_or_else(|e| panic!("srx-jail missing wt failed: {e}"));
    assert!(!miss_wt.status.success());

    #[cfg(unix)]
    {
        let real_wt = dir.join("real-wt");
        let real_file = dir.join("real-file");
        let sym_wt = dir.join("sym-wt");
        let sym_file = dir.join("sym-file");
        fs::create_dir_all(&real_wt).unwrap_or_else(|e| panic!("mkdir real-wt: {e}"));
        fs::write(&real_file, b"ok").unwrap_or_else(|e| panic!("write real-file: {e}"));
        std::os::unix::fs::symlink(&real_wt, &sym_wt).unwrap_or_else(|e| panic!("sym wt: {e}"));
        std::os::unix::fs::symlink(&real_file, &sym_file)
            .unwrap_or_else(|e| panic!("sym file: {e}"));

        let sym_wt_out = Command::new(bin)
            .arg("--worktree")
            .arg(&sym_wt)
            .args(["--", "/usr/bin/true"])
            .output()
            .unwrap_or_else(|e| panic!("srx-jail sym wt failed: {e}"));
        assert!(!sym_wt_out.status.success());

        let sym_ro_out = Command::new(bin)
            .arg("--worktree")
            .arg(&real_wt)
            .arg("--read-only-mount")
            .arg(&sym_file)
            .args(["--", "/usr/bin/true"])
            .output()
            .unwrap_or_else(|e| panic!("srx-jail sym ro failed: {e}"));
        assert!(!sym_ro_out.status.success());
    }

    let _ = fs::remove_dir_all(&dir);
}

#[cfg(feature = "proxy")]
#[test]
fn srx_proxy_cli_help_and_config_confinement_guards() {
    use std::fs;
    use std::process::Command;
    use std::time::{SystemTime, UNIX_EPOCH};

    let bin = env!("CARGO_BIN_EXE_srx-proxy");
    let help = Command::new(bin)
        .arg("--help")
        .output()
        .unwrap_or_else(|e| panic!("srx-proxy --help failed: {e}"));
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("--kdf-helper"));

    let ver = Command::new(bin)
        .arg("--version")
        .output()
        .unwrap_or_else(|e| panic!("srx-proxy --version failed: {e}"));
    assert!(ver.status.success());

    let unknown = Command::new(bin)
        .arg("--evil-flag")
        .output()
        .unwrap_or_else(|e| panic!("srx-proxy unknown flag failed: {e}"));
    assert!(!unknown.status.success());

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("sx-sb-p-{nanos}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir failed: {e}"));

    let fake_key = "0".repeat(64);
    let big_cfg = dir.join("big.json");
    fs::write(&big_cfg, vec![b'a'; 300 * 1024]).unwrap_or_else(|e| panic!("write big cfg: {e}"));
    let big_out = Command::new(bin)
        .args(["--receipt-pubkey-hex", &fake_key, "--config-json"])
        .arg(&big_cfg)
        .output()
        .unwrap_or_else(|e| panic!("srx-proxy big cfg failed: {e}"));
    assert!(!big_out.status.success());

    #[cfg(unix)]
    {
        let small_cfg = dir.join("small.json");
        let sym_cfg = dir.join("sym.json");
        fs::write(&small_cfg, b"{}").unwrap_or_else(|e| panic!("write small cfg: {e}"));
        std::os::unix::fs::symlink(&small_cfg, &sym_cfg).unwrap_or_else(|e| panic!("sym cfg: {e}"));
        let sym_out = Command::new(bin)
            .args(["--receipt-pubkey-hex", &fake_key, "--config-json"])
            .arg(&sym_cfg)
            .output()
            .unwrap_or_else(|e| panic!("srx-proxy sym cfg failed: {e}"));
        assert!(!sym_out.status.success());
    }

    let _ = fs::remove_dir_all(&dir);
}
