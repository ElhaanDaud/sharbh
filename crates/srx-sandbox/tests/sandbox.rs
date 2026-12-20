use srx_policy::ScrubStatus;
use srx_proto::{EgressTier, SandboxTier, SessionId};
use srx_sandbox::{
    EgressEnforcement, HostSandboxProbe, LocalSandboxProvider, LoopbackPreviewProxy,
    PinnedAllowRule, PreviewProxy, PreviewRoute, SandboxError, SandboxProvider, SandboxSpec,
    StreamingSecretScrubber, check_ip_allowed, check_redirect, parse_and_check_host_ip,
    run_doctor_probes, strip_anti_spoof_headers,
};
use std::collections::BTreeMap;
use std::net::IpAddr;
use std::time::Duration;

fn mock_probe(can_enforce_airgap_alone: bool, has_seatbelt: bool) -> HostSandboxProbe {
    HostSandboxProbe {
        os: "macos".to_owned(),
        arch: "aarch64".to_owned(),
        kernel_version: Some("25.0.0".to_owned()),
        has_kvm: false,
        landlock_abi: None,
        has_bwrap: false,
        ptrace_scope: None,
        has_cgroup_v2: false,
        has_seatbelt,
        macos_major: Some(15),
        has_apple_container: false,
        windows_job_objects: false,
        windows_restricted_tokens: false,
        can_enforce_airgap_alone,
        same_uid_ptrace_isolated: false,
        notes: Vec::new(),
    }
}

#[test]
fn v09_strict_airgap_fails_closed_without_kernel_support() {
    let provider = LocalSandboxProvider::from_probe(mock_probe(false, true), true);
    let spec = SandboxSpec {
        session_id: SessionId([1u8; 16]),
        requested_tier: SandboxTier::Tier2OsSandbox,
        egress_tier: EgressTier::AirgapLocal,
        worktree_root: "/tmp".to_owned(),
        read_only_mounts: Vec::new(),
        command: vec!["/usr/bin/true".to_owned()],
        clean_env: BTreeMap::new(),
        wall_timeout: Duration::from_secs(5),
        memory_limit_bytes: 64 * 1024 * 1024,
        cpu_quota_percent: 100,
        max_pids: 16,
        local_ca_bundle_path: None,
        proxy_listen_addr: None,
    };
    let err = provider.spawn(&spec);
    assert!(matches!(err, Err(SandboxError::InsufficientAirgap { .. })));

    let caps = provider.probe_capabilities();
    assert_eq!(caps.egress_enforcement, EgressEnforcement::BestEffort);
}

#[test]
fn v11_v23_ssrf_blocks_all_reserved_and_transition_ranges() -> Result<(), Box<dyn std::error::Error>>
{
    let blocked = [
        "0.0.0.0",
        "127.0.0.1",
        "169.254.169.254",
        "100.64.0.1",
        "10.0.0.1",
        "172.16.0.1",
        "192.168.1.1",
        "224.0.0.1",
        "255.255.255.255",
        "::",
        "::1",
        "fe80::1",
        "fc00::1",
        "::ffff:169.254.169.254",
        "64:ff9b::1",
        "2002:7f00:1::",
        "2001::1",
    ];
    for raw in blocked {
        let ip: IpAddr = raw.parse()?;
        assert!(
            check_ip_allowed(ip, EgressTier::InternetRelay, false).is_err(),
            "expected {raw} to be blocked"
        );
    }
    assert!(parse_and_check_host_ip("fe80::1%en0", EgressTier::InternetRelay, false).is_err());

    let lan: IpAddr = "10.1.2.3".parse()?;
    assert!(check_ip_allowed(lan, EgressTier::LanVpnMesh, true).is_ok());

    let public_ip: IpAddr = "93.184.216.34".parse()?;
    assert!(check_ip_allowed(public_ip, EgressTier::InternetRelay, false).is_ok());
    Ok(())
}

#[test]
fn v12_v24_redirect_and_anti_spoof_guards() -> Result<(), Box<dyn std::error::Error>> {
    let rules = vec![
        PinnedAllowRule {
            scheme: "https".to_owned(),
            host: "api.example.com".to_owned(),
            path_prefix: "/v1/".to_owned(),
            credential_slot: "llm".to_owned(),
            account_handle_header: None,
            require_cedar_permit: true,
            max_redirects: 3,
        },
        PinnedAllowRule {
            scheme: "https".to_owned(),
            host: "cdn.example.com".to_owned(),
            path_prefix: "/".to_owned(),
            credential_slot: "cdn".to_owned(),
            account_handle_header: None,
            require_cedar_permit: true,
            max_redirects: 3,
        },
    ];

    assert!(
        check_redirect(
            "https",
            "api.example.com",
            "http://169.254.169.254/latest",
            &rules,
            EgressTier::InternetRelay,
            0,
            3,
        )
        .is_err()
    );

    let cross = check_redirect(
        "https",
        "api.example.com",
        "https://cdn.example.com/blob",
        &rules,
        EgressTier::InternetRelay,
        0,
        3,
    )?;
    assert!(cross.strip_auth_headers);

    let mut headers = vec![
        ("x-srx-role".to_owned(), "admin".to_owned()),
        ("srx.policy_applied".to_owned(), "true".to_owned()),
        ("content-type".to_owned(), "application/json".to_owned()),
    ];
    strip_anti_spoof_headers(&mut headers);
    assert_eq!(headers.len(), 1);
    assert_eq!(headers[0].0, "content-type");
    Ok(())
}

#[test]
fn v13_streaming_scrubber_detects_chunk_split_secret() {
    let mut scrubber = StreamingSecretScrubber::new();
    let part1 = b"prefix ghp_1234567890";
    let part2 = b"abcdefghij1234567890123456 suffix";
    let _ = scrubber.push_chunk(part1);
    let second = scrubber.push_chunk(part2);
    assert!(matches!(second, ScrubStatus::SecretFound { .. }));
}

#[test]
fn v20_v23_preview_proxy_isolates_routes_and_rejects_expired()
-> Result<(), Box<dyn std::error::Error>> {
    let proxy = LoopbackPreviewProxy::new();
    let host = LoopbackPreviewProxy::format_loopback_host("feat/login", "wt-1");
    assert!(LoopbackPreviewProxy::is_valid_flat_localhost(&host));
    assert!(!LoopbackPreviewProxy::is_valid_flat_localhost(
        "a.b.localhost"
    ));

    proxy.register_route(
        &PreviewRoute {
            branch_slug: "feat-login".to_owned(),
            worktree_id: "wt-1".to_owned(),
            leased_port: 4123,
            loopback_host: host.clone(),
            expires_ns: 2_000,
        },
        1_000,
    )?;

    let Some(token) = proxy.cookie_token_for("feat-login") else {
        panic!("expected preview cookie token");
    };
    let port = proxy.authorize_request(
        "feat-login",
        &token,
        Some(&host),
        Some("same-origin"),
        1_500,
    )?;
    assert_eq!(port, 4123);

    assert!(
        proxy
            .authorize_request("feat-login", &token, Some(&host), Some("cross-site"), 1_500)
            .is_err()
    );
    assert!(
        proxy
            .authorize_request(
                "feat-login",
                &token,
                Some(&host),
                Some("same-origin"),
                2_500
            )
            .is_err()
    );

    let removed = proxy.remove_worktree_routes("wt-1")?;
    assert_eq!(removed, 1);
    Ok(())
}

#[test]
fn doctor_report_validates_cedar_schema() {
    let report = run_doctor_probes();
    assert!(report.cedar_schema_valid);
    assert_eq!(report.kdf_min_memory_kib, 65_536);
}

#[cfg(feature = "proxy")]
#[test]
fn v14_v21_proxy_features_fail_closed_on_ca_rejection() -> Result<(), Box<dyn std::error::Error>> {
    use srx_sandbox::ProxyMode;
    use srx_sandbox::proxy_server::{
        EphemeralSessionCa, build_rustls_client_config, handle_mitm_handshake_outcome,
    };

    let ca = EphemeralSessionCa::generate("test-ca")?;
    assert!(ca.cert_pem.contains("BEGIN CERTIFICATE"));
    assert!(ca.has_key());
    assert!(matches!(
        handle_mitm_handshake_outcome(ProxyMode::OptInLocalCaMitm, true),
        Err(SandboxError::CaRejectedByClient)
    ));
    let _tls = build_rustls_client_config()?;
    Ok(())
}
