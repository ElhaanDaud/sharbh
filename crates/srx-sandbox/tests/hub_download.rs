#![cfg(feature = "proxy")]

use rcgen::{BasicConstraints, CertificateParams, DnType, IsCa, KeyPair, PKCS_ECDSA_P256_SHA256};
use rustls::pki_types::PrivateKeyDer;
use sha2::{Digest, Sha256};
use srx_proto::EgressTier;
use srx_sandbox::proxy_server::{
    AggregatorGuardPolicy, parse_upstream_target, validate_aggregator_request_body,
};
use srx_sandbox::{
    HubDownloadPolicy, HubDownloadTarget, PinnedAllowRule, SandboxError, download_verified_weight,
};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use zeroize::Zeroizing;

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn make_tls_pair(hosts: Vec<String>) -> (tokio_rustls::TlsAcceptor, Arc<rustls::ClientConfig>) {
    let mut ca_params =
        CertificateParams::new(Vec::<String>::new()).unwrap_or_else(|e| panic!("ca params: {e}"));
    ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    ca_params
        .distinguished_name
        .push(DnType::CommonName, "srx-hub-test-ca");
    let ca_key =
        KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).unwrap_or_else(|e| panic!("ca key: {e}"));
    let ca_cert = ca_params
        .self_signed(&ca_key)
        .unwrap_or_else(|e| panic!("ca self_signed: {e}"));

    let srv_params = CertificateParams::new(hosts).unwrap_or_else(|e| panic!("srv params: {e}"));
    let srv_key =
        KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).unwrap_or_else(|e| panic!("srv key: {e}"));
    let srv_cert = srv_params
        .signed_by(&srv_key, &ca_cert, &ca_key)
        .unwrap_or_else(|e| panic!("srv sign: {e}"));

    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let server_cfg = rustls::ServerConfig::builder_with_provider(Arc::clone(&provider))
        .with_safe_default_protocol_versions()
        .unwrap_or_else(|e| panic!("srv versions: {e}"))
        .with_no_client_auth()
        .with_single_cert(
            vec![srv_cert.der().clone()],
            PrivateKeyDer::try_from(srv_key.serialize_der())
                .unwrap_or_else(|e| panic!("srv der: {e}")),
        )
        .unwrap_or_else(|e| panic!("srv cfg: {e}"));

    let mut roots = rustls::RootCertStore::empty();
    roots
        .add(ca_cert.der().clone())
        .unwrap_or_else(|e| panic!("add root: {e}"));
    let client_cfg = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap_or_else(|e| panic!("cli versions: {e}"))
        .with_root_certificates(roots)
        .with_no_client_auth();

    (
        tokio_rustls::TlsAcceptor::from(Arc::new(server_cfg)),
        Arc::new(client_cfg),
    )
}

fn parse_range_header(req: &str) -> Option<(usize, usize)> {
    for line in req.lines() {
        let lower = line.to_ascii_lowercase();
        if let Some(val) = lower.strip_prefix("range:") {
            let spec = val.trim().strip_prefix("bytes=")?;
            let (s, e) = spec.split_once('-')?;
            return Some((s.parse().ok()?, e.parse().ok()?));
        }
    }
    None
}

async fn spawn_range_server(
    acceptor: tokio_rustls::TlsAcceptor,
    payload: Vec<u8>,
    max_conns: usize,
    redirect_first_to: Option<String>,
    seen: Arc<Mutex<Vec<String>>>,
) -> (SocketAddr, tokio::task::JoinHandle<()>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind: {e}"));
    let addr = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("addr: {e}"));
    let handle = tokio::spawn(async move {
        for idx in 0..max_conns {
            let Ok((tcp, _)) = listener.accept().await else {
                break;
            };
            let Ok(mut tls) = acceptor.accept(tcp).await else {
                continue;
            };
            let mut buf = vec![0u8; 8192];
            let n = tls.read(&mut buf).await.unwrap_or(0);
            let raw = String::from_utf8_lossy(&buf[..n]).to_string();
            seen.lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(raw.clone());

            if idx == 0
                && let Some(ref target) = redirect_first_to
            {
                let resp = format!(
                    "HTTP/1.1 302 Found\r\nLocation: {target}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                );
                let _ = tls.write_all(resp.as_bytes()).await;
                continue;
            }

            if let Some((start, end)) = parse_range_header(&raw)
                && start < payload.len()
                && end < payload.len()
                && start <= end
            {
                let slice = &payload[start..=end];
                let head = format!(
                    "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {start}-{end}/{}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    payload.len(),
                    slice.len()
                );
                let _ = tls.write_all(head.as_bytes()).await;
                let _ = tls.write_all(slice).await;
            } else {
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    payload.len()
                );
                let _ = tls.write_all(head.as_bytes()).await;
                let _ = tls.write_all(&payload).await;
            }
        }
    });
    (addr, handle)
}

fn rule(host: &str, prefix: &str) -> PinnedAllowRule {
    PinnedAllowRule {
        scheme: "https".to_owned(),
        host: host.to_owned(),
        path_prefix: prefix.to_owned(),
        credential_slot: String::new(),
        account_handle_header: None,
        require_cedar_permit: false,
        max_redirects: 5,
    }
}

#[tokio::test]
async fn hub_download_multichunk_resume_and_cross_origin_auth_strip() {
    let tmp = std::env::temp_dir().join(format!("srx-hub-dl-ok-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap_or_else(|e| panic!("mkdir: {e}"));

    let chunk0 = b"GGUF000011112222".to_vec();
    let chunk1 = b"AAAAbbbbCCCCdddd".to_vec();
    let chunk2 = b"tail99".to_vec();
    let mut full = Vec::new();
    full.extend_from_slice(&chunk0);
    full.extend_from_slice(&chunk1);
    full.extend_from_slice(&chunk2);
    let target = HubDownloadTarget {
        url: "https://mirror-a.example/org/model.gguf".to_owned(),
        expected_sha256: sha256_hex(&full),
        expected_bytes: full.len() as u64,
        chunk_size: 16,
        chunk_sha256s: vec![
            sha256_hex(&chunk0),
            sha256_hex(&chunk1),
            sha256_hex(&chunk2),
        ],
    };

    let (acceptor, client_cfg) = make_tls_pair(vec![
        "mirror-a.example".to_owned(),
        "cdn-b.example".to_owned(),
    ]);

    // 1. Cross-origin redirect strips Authorization header; 3 chunks verify + 0400 perms.
    let seen = Arc::new(Mutex::new(Vec::new()));
    let (addr, srv) = spawn_range_server(
        acceptor.clone(),
        full.clone(),
        4,
        Some("https://cdn-b.example/blobs/model.gguf".to_owned()),
        Arc::clone(&seen),
    )
    .await;
    let policy = HubDownloadPolicy {
        egress_tier: EgressTier::InternetRelay,
        allow_lan_rfc1918: false,
        allowlist: vec![rule("mirror-a.example", "/"), rule("cdn-b.example", "/")],
        max_redirects: 5,
        auth_bearer: Some(Zeroizing::new("hf_test_weights_token".to_owned())),
        tls_config: Some(Arc::clone(&client_cfg)),
        tls_addr_override: Some(addr),
    };
    let dest = tmp.join("model.gguf");
    let res = download_verified_weight(&target, &dest, &policy)
        .await
        .unwrap_or_else(|e| panic!("download failed: {e}"));
    let _ = srv.await;
    assert_eq!(res.bytes_written, full.len() as u64);
    assert_eq!(res.chunks_verified, 3);
    assert_eq!(res.chunks_resumed, 0);
    assert_eq!(res.redirects_followed, 1);
    assert_eq!(res.final_origin, "https://cdn-b.example");
    assert_eq!(std::fs::read(&dest).unwrap_or_default(), full);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::symlink_metadata(&dest)
            .unwrap_or_else(|e| panic!("stat: {e}"))
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o400);
    }
    {
        let reqs = seen.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(reqs.len(), 4);
        assert!(
            reqs[0]
                .to_ascii_lowercase()
                .contains("authorization: bearer hf_test_weights_token")
        );
        assert!(
            reqs[0]
                .to_ascii_lowercase()
                .contains("user-agent: sharbh-srx/")
        );
        for r in &reqs[1..] {
            assert!(!r.to_ascii_lowercase().contains("authorization:"));
            assert!(!r.to_ascii_lowercase().contains("hf_test_weights_token"));
        }
    }

    // 2. Resumable prefix skips already-verified chunk 0.
    let dest_resume = tmp.join("resume.gguf");
    std::fs::write(tmp.join("resume.gguf.part"), &chunk0)
        .unwrap_or_else(|e| panic!("seed part: {e}"));
    let seen_res = Arc::new(Mutex::new(Vec::new()));
    let (addr_res, srv_res) = spawn_range_server(
        acceptor.clone(),
        full.clone(),
        2,
        None,
        Arc::clone(&seen_res),
    )
    .await;
    let policy_res = HubDownloadPolicy {
        tls_addr_override: Some(addr_res),
        auth_bearer: None,
        ..policy.clone()
    };
    let ok_res = download_verified_weight(&target, &dest_resume, &policy_res)
        .await
        .unwrap_or_else(|e| panic!("resume failed: {e}"));
    let _ = srv_res.await;
    assert_eq!(ok_res.chunks_resumed, 1);
    assert_eq!(ok_res.chunks_verified, 3);
    assert_eq!(std::fs::read(&dest_resume).unwrap_or_default(), full);
    {
        let res_reqs = seen_res.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(res_reqs.len(), 2);
        assert!(
            res_reqs[0]
                .to_ascii_lowercase()
                .contains("range: bytes=16-31")
        );
    }

    // 3. Corrupt partial prefix resets cleanly and finishes verified.
    let dest_corrupt = tmp.join("corrupt.gguf");
    std::fs::write(tmp.join("corrupt.gguf.part"), b"XXXXYYYYZZZZWWWW")
        .unwrap_or_else(|e| panic!("seed corrupt part: {e}"));
    let seen_cor = Arc::new(Mutex::new(Vec::new()));
    let (addr_cor, srv_cor) =
        spawn_range_server(acceptor, full.clone(), 3, None, Arc::clone(&seen_cor)).await;
    let policy_cor = HubDownloadPolicy {
        tls_addr_override: Some(addr_cor),
        auth_bearer: None,
        ..policy
    };
    let ok_cor = download_verified_weight(&target, &dest_corrupt, &policy_cor)
        .await
        .unwrap_or_else(|e| panic!("corrupt reset failed: {e}"));
    let _ = srv_cor.await;
    assert_eq!(ok_cor.chunks_resumed, 0);
    assert_eq!(std::fs::read(&dest_corrupt).unwrap_or_default(), full);

    let _ = std::fs::remove_dir_all(&tmp);
}

#[tokio::test]
async fn hub_download_rejects_airgap_hop_cap_tamper_and_oversized_body() {
    let tmp = std::env::temp_dir().join(format!("srx-hub-dl-err-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap_or_else(|e| panic!("mkdir: {e}"));

    let payload = b"GGUF0123456789ab".to_vec();
    let target = HubDownloadTarget {
        url: "https://mirror-a.example/model.gguf".to_owned(),
        expected_sha256: sha256_hex(&payload),
        expected_bytes: payload.len() as u64,
        chunk_size: 16,
        chunk_sha256s: vec![sha256_hex(&payload)],
    };

    // 1. AirgapLocal fails closed before opening any socket.
    let err_airgap = download_verified_weight(
        &target,
        &tmp.join("airgap.gguf"),
        &HubDownloadPolicy::default(),
    )
    .await;
    assert!(matches!(err_airgap, Err(SandboxError::SsrfBlocked { .. })));

    let (acceptor, client_cfg) = make_tls_pair(vec!["mirror-a.example".to_owned()]);

    // 2. Redirect loop > 5 hops aborts with RedirectBlocked.
    let loop_listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind loop: {e}"));
    let loop_addr = loop_listener
        .local_addr()
        .unwrap_or_else(|e| panic!("addr: {e}"));
    let acc_loop = acceptor.clone();
    let loop_srv = tokio::spawn(async move {
        for _ in 0..8 {
            let Ok((tcp, _)) = loop_listener.accept().await else {
                break;
            };
            let Ok(mut tls) = acc_loop.accept(tcp).await else {
                continue;
            };
            let mut buf = [0u8; 2048];
            let _ = tls.read(&mut buf).await;
            let resp = "HTTP/1.1 302 Found\r\nLocation: https://mirror-a.example/model.gguf\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
            let _ = tls.write_all(resp.as_bytes()).await;
        }
    });
    let loop_policy = HubDownloadPolicy {
        egress_tier: EgressTier::InternetRelay,
        allow_lan_rfc1918: false,
        allowlist: vec![rule("mirror-a.example", "/")],
        max_redirects: 5,
        auth_bearer: None,
        tls_config: Some(Arc::clone(&client_cfg)),
        tls_addr_override: Some(loop_addr),
    };
    let err_hops = download_verified_weight(&target, &tmp.join("hops.gguf"), &loop_policy).await;
    loop_srv.abort();
    assert!(matches!(
        err_hops,
        Err(SandboxError::RedirectBlocked { .. })
    ));

    // 3. Tampered chunk digest aborts and leaves no dest file.
    let mut bad_target = target.clone();
    bad_target.chunk_sha256s = vec!["0".repeat(64)];
    let seen_t = Arc::new(Mutex::new(Vec::new()));
    let (addr_t, srv_t) =
        spawn_range_server(acceptor.clone(), payload.clone(), 1, None, seen_t).await;
    let dest_t = tmp.join("tamper.gguf");
    let pol_t = HubDownloadPolicy {
        tls_addr_override: Some(addr_t),
        ..loop_policy.clone()
    };
    let err_tamper = download_verified_weight(&bad_target, &dest_t, &pol_t).await;
    let _ = srv_t.await;
    assert!(matches!(err_tamper, Err(SandboxError::PolicyDenied(_))));
    assert!(!dest_t.exists());

    // 4. Oversized body (> expected_bytes) aborts immediately.
    let big_listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind big: {e}"));
    let big_addr = big_listener
        .local_addr()
        .unwrap_or_else(|e| panic!("addr: {e}"));
    let big_srv = tokio::spawn(async move {
        if let Ok((tcp, _)) = big_listener.accept().await
            && let Ok(mut tls) = acceptor.accept(tcp).await
        {
            let mut buf = [0u8; 2048];
            let _ = tls.read(&mut buf).await;
            let body = vec![b'Z'; 64];
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = tls.write_all(head.as_bytes()).await;
            let _ = tls.write_all(&body).await;
        }
    });
    let dest_big = tmp.join("big.gguf");
    let pol_big = HubDownloadPolicy {
        tls_addr_override: Some(big_addr),
        ..loop_policy
    };
    let err_big = download_verified_weight(&target, &dest_big, &pol_big).await;
    let _ = big_srv.await;
    assert!(matches!(err_big, Err(SandboxError::PolicyDenied(_))));
    assert!(!dest_big.exists());

    let _ = std::fs::remove_dir_all(&tmp);
}

#[tokio::test]
async fn hub_download_hardening_bounds_headers_paths_and_aggregator_checks() {
    let tmp = std::env::temp_dir().join(format!("srx-hub-dl-hard-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap_or_else(|e| panic!("mkdir: {e}"));

    let payload = b"0123456789abcdef".to_vec();
    let base_target = HubDownloadTarget {
        url: "https://mirror-a.example/model.gguf".to_owned(),
        expected_sha256: sha256_hex(&payload),
        expected_bytes: payload.len() as u64,
        chunk_size: 16,
        chunk_sha256s: vec![sha256_hex(&payload)],
    };
    let (acceptor, client_cfg) = make_tls_pair(vec!["mirror-a.example".to_owned()]);
    let base_policy = HubDownloadPolicy {
        egress_tier: EgressTier::InternetRelay,
        allow_lan_rfc1918: false,
        allowlist: vec![rule("mirror-a.example", "/")],
        max_redirects: 5,
        auth_bearer: None,
        tls_config: Some(Arc::clone(&client_cfg)),
        tls_addr_override: None,
    };

    // 1. Chunk count exceeding MAX_MIRROR_CHUNKS rejected before dialing.
    let too_many_chunks = HubDownloadTarget {
        expected_bytes: 32_769,
        chunk_size: 1,
        chunk_sha256s: Vec::new(),
        ..base_target.clone()
    };
    assert!(matches!(
        download_verified_weight(&too_many_chunks, &tmp.join("many.gguf"), &base_policy).await,
        Err(SandboxError::PolicyDenied(_))
    ));

    // 2. Control characters or backslash in mirror URL rejected.
    for bad_url in [
        "https://mirror-a.example/model\x00.gguf",
        "https://mirror-a.example/model\x1b.gguf",
        "https://mirror-a.example/a\\b.gguf",
    ] {
        let mut t = base_target.clone();
        t.url = bad_url.to_owned();
        assert!(matches!(
            download_verified_weight(&t, &tmp.join("badurl.gguf"), &base_policy).await,
            Err(SandboxError::PolicyDenied(_))
        ));
    }

    // 3. CRLF in auth_bearer rejected.
    let bad_auth = HubDownloadPolicy {
        auth_bearer: Some(Zeroizing::new("tok\r\nX-Evil: 1".to_owned())),
        ..base_policy.clone()
    };
    assert!(matches!(
        download_verified_weight(&base_target, &tmp.join("auth.gguf"), &bad_auth).await,
        Err(SandboxError::PolicyDenied(_))
    ));

    // 4. Existing directory at dest_path rejected.
    let dir_dest = tmp.join("existing_dir");
    std::fs::create_dir_all(&dir_dest).unwrap_or_else(|e| panic!("mkdir dest: {e}"));
    assert!(matches!(
        download_verified_weight(&base_target, &dir_dest, &base_policy).await,
        Err(SandboxError::PolicyDenied(_))
    ));

    // 5. Symlink at dest_path / .part path rejected on Unix.
    #[cfg(unix)]
    {
        let link_dest = tmp.join("link.gguf");
        let target_file = tmp.join("outside.txt");
        std::fs::write(&target_file, b"keep").unwrap_or_else(|e| panic!("write target: {e}"));
        std::os::unix::fs::symlink(&target_file, &link_dest)
            .unwrap_or_else(|e| panic!("symlink dest: {e}"));
        assert!(matches!(
            download_verified_weight(&base_target, &link_dest, &base_policy).await,
            Err(SandboxError::PolicyDenied(_))
        ));

        let part_link_dest = tmp.join("partlink.gguf");
        std::os::unix::fs::symlink(&target_file, tmp.join("partlink.gguf.part"))
            .unwrap_or_else(|e| panic!("symlink part: {e}"));
        assert!(matches!(
            download_verified_weight(&base_target, &part_link_dest, &base_policy).await,
            Err(SandboxError::PolicyDenied(_))
        ));
    }

    // 6. Duplicate Content-Length headers and leading '+' in Content-Range rejected.
    for raw_resp in [
        "HTTP/1.1 200 OK\r\nContent-Length: 16\r\nContent-Length: 16\r\nConnection: close\r\n\r\n0123456789abcdef",
        "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes +0-15/16\r\nContent-Length: 16\r\nConnection: close\r\n\r\n0123456789abcdef",
    ] {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .unwrap_or_else(|e| panic!("bind hdr: {e}"));
        let addr = listener
            .local_addr()
            .unwrap_or_else(|e| panic!("addr hdr: {e}"));
        let acc = acceptor.clone();
        let resp_owned = raw_resp.to_owned();
        let srv = tokio::spawn(async move {
            if let Ok((tcp, _)) = listener.accept().await
                && let Ok(mut tls) = acc.accept(tcp).await
            {
                let mut buf = [0u8; 2048];
                let _ = tls.read(&mut buf).await;
                let _ = tls.write_all(resp_owned.as_bytes()).await;
            }
        });
        let pol = HubDownloadPolicy {
            tls_addr_override: Some(addr),
            ..base_policy.clone()
        };
        let res = download_verified_weight(&base_target, &tmp.join("hdr.gguf"), &pol).await;
        let _ = srv.await;
        assert!(matches!(res, Err(SandboxError::PolicyDenied(_))));
    }

    // 7. Verify final file permissions are 0o400 on Unix via FD-based fchmod.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let seen = Arc::new(Mutex::new(Vec::new()));
        let (addr_ok, srv_ok) = spawn_range_server(acceptor, payload.clone(), 1, None, seen).await;
        let ok_dest = tmp.join("ok_mode.gguf");
        let pol_ok = HubDownloadPolicy {
            tls_addr_override: Some(addr_ok),
            ..base_policy
        };
        let _res = download_verified_weight(&base_target, &ok_dest, &pol_ok)
            .await
            .unwrap_or_else(|e| panic!("download ok: {e}"));
        let _ = srv_ok.await;
        let mode = std::fs::metadata(&ok_dest)
            .unwrap_or_else(|e| panic!("stat ok: {e}"))
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o400);
    }

    // 8. Aggregator request body & upstream target hardening.
    let agg_policy = AggregatorGuardPolicy::default();
    for bad_body in [
        r#"{"model":"meta/llama:fastest "}"#,
        r#"{"model":"meta/llama\u0000"}"#,
        r#"{"model":"meta/llama","provider":"deny"}"#,
        r#"{"model":"meta/llama","provider":{"data_collection":" allow "}}"#,
        r#"{"model":"meta/llama","provider":{"data_collection":true}}"#,
        r#"{"model":"meta/llama","provider":{"allow_fallbacks":"no"}}"#,
    ] {
        assert!(
            matches!(
                validate_aggregator_request_body("openrouter.ai", bad_body.as_bytes(), &agg_policy),
                Err(SandboxError::PolicyDenied(_))
            ),
            "expected PolicyDenied for {bad_body}"
        );
    }
    assert!(matches!(
        parse_upstream_target(
            "https://api.example.com\\evil",
            EgressTier::InternetRelay,
            false
        ),
        Err(SandboxError::PolicyDenied(_))
    ));
    assert!(matches!(
        parse_upstream_target(
            "https://api.example.com\x00",
            EgressTier::InternetRelay,
            false
        ),
        Err(SandboxError::PolicyDenied(_))
    ));

    let _ = std::fs::remove_dir_all(&tmp);
}
