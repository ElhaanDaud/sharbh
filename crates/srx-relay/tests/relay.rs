use ed25519_dalek::{Signer, SigningKey};
use srx_proto::{ActionRisk, EgressTier, PairingTicket, PeerRole, PushEventKind, SurfaceKind};
use srx_relay::{
    BlindTlsRelayServer, BridgeSession, InMemoryRelayHub, MAX_PAIRING_TTL_NS, RelayConfig,
    RelayError, RelayPushTransport, SseFanoutHub, build_test_client_hello,
    build_test_pqc_client_hello, clear_event_signing_bytes, connect_via_http_proxy,
    connect_via_socks5_domain, pairing_ticket_signing_bytes, parse_client_hello_sni, seal_push_box,
};
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

#[tokio::test]
async fn rly_01_03_04_push_box_caps_sigs_clear_and_inline_deny() {
    let now_ns = 1_000_000_000i64;
    let hub = InMemoryRelayHub::with_clock(1024, Arc::new(move || now_ns));
    let sender = SigningKey::from_bytes(&[7u8; 32]);
    let aead_key = [9u8; 32];
    let device_id = [3u8; 16];
    let box_id = [5u8; 16];

    let valid = seal_push_box(
        box_id,
        device_id,
        &sender,
        &aead_key,
        [1u8; 12],
        now_ns + 60_000_000_000,
        PushEventKind::Permission,
        b"approve write",
    )
    .unwrap_or_else(|e| panic!("seal valid: {e}"));

    // Reject forged signature.
    let mut forged = valid.clone();
    forged.ed25519_sig[0] ^= 0xff;
    assert_eq!(
        hub.enqueue_push_box(device_id, &forged).await,
        Err(RelayError::ChallengeFailed)
    );

    // Reject oversized push box (> 2,600 B).
    let oversized = seal_push_box(
        [6u8; 16],
        device_id,
        &sender,
        &aead_key,
        [2u8; 12],
        now_ns + 60_000_000_000,
        PushEventKind::Permission,
        &vec![b'x'; 2_601],
    );
    assert!(matches!(oversized, Err(RelayError::PushBoxTooLarge { .. })));

    // Enqueue valid push box and subscribe to Clear fanout.
    let sub_id = hub.subscribe_clears().await;
    assert!(hub.enqueue_push_box(device_id, &valid).await.is_ok());
    assert_eq!(hub.queued_for_device(device_id).await.len(), 1);

    // RLY-04: inline reply cannot approve Non-Reversible action.
    hub.register_box_policy(box_id, ActionRisk::DestructiveOrPrivilege, true)
        .await;
    assert_eq!(
        hub.submit_inline_reply(box_id, [11u8; 16], b"approve")
            .await,
        Err(RelayError::InlineApprovalForbidden)
    );

    // RLY-01: replay nonce rejected on reversible reply.
    let reply_box = [8u8; 16];
    hub.register_box_policy(reply_box, ActionRisk::ReadOnly, false)
        .await;
    assert!(
        hub.submit_inline_reply(reply_box, [12u8; 16], b"deny")
            .await
            .is_ok()
    );
    assert_eq!(
        hub.submit_inline_reply(reply_box, [12u8; 16], b"deny")
            .await,
        Err(RelayError::NonceReplayed)
    );

    // RLY-03: signed Clear dismisses alert across paired devices.
    let clear_sig = sender.sign(&clear_event_signing_bytes(&box_id)).to_bytes();
    assert!(hub.broadcast_clear(box_id, &clear_sig).await.is_ok());
    assert!(hub.is_cleared(box_id).await);
    assert!(hub.queued_for_device(device_id).await.is_empty());
    let clear_frame = hub
        .poll_clear(sub_id)
        .await
        .unwrap_or_else(|e| panic!("poll clear: {e}"));
    assert!(clear_frame.is_some());
}

#[test]
fn rly_02_single_encode_sse_backpressure() {
    let mut fanout = SseFanoutHub::new(64);
    let slow = fanout.subscribe();
    let fast = fanout.subscribe();

    for seq in 1..=5u64 {
        let _ = fanout.broadcast(seq, b"0123456789abcdef");
        assert!(fanout.poll(fast).ok().flatten().is_some());
    }
    assert_eq!(fanout.encode_count(), 5);
    assert_eq!(fanout.poll(slow), Err(RelayError::BackpressureExceeded));
}

#[tokio::test]
async fn clb_05_blind_tls_sni_forward_and_slowloris_timeout() {
    let hello = build_test_client_hello("node1.srx.local");
    let parsed = parse_client_hello_sni(&hello).unwrap_or_else(|e| panic!("parse sni: {e}"));
    assert_eq!(parsed, "node1.srx.local");
    assert!(parse_client_hello_sni(&vec![0x16; 4097]).is_err());

    let echo_listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind echo: {e}"));
    let echo_addr = echo_listener
        .local_addr()
        .unwrap_or_else(|e| panic!("echo addr: {e}"));
    tokio::spawn(async move {
        if let Ok((mut s, _)) = echo_listener.accept().await {
            let mut buf = vec![0u8; 256];
            if let Ok(n) = s.read(&mut buf).await {
                let _ = s.write_all(&buf[..n]).await;
            }
        }
    });

    let cfg = RelayConfig {
        handshake_timeout_ms: 150,
        ..RelayConfig::default()
    };
    let relay = BlindTlsRelayServer::new(cfg).unwrap_or_else(|e| panic!("relay new: {e}"));
    relay
        .register_route("node1.srx.local", echo_addr)
        .await
        .unwrap_or_else(|e| panic!("register route: {e}"));

    let relay_listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind relay: {e}"));
    let relay_addr = relay_listener
        .local_addr()
        .unwrap_or_else(|e| panic!("relay addr: {e}"));
    let relay_bg = relay.clone();
    tokio::spawn(async move {
        let _ = relay_bg.serve(relay_listener).await;
    });

    let mut client = TcpStream::connect(relay_addr)
        .await
        .unwrap_or_else(|e| panic!("connect relay: {e}"));
    client
        .write_all(&hello)
        .await
        .unwrap_or_else(|e| panic!("write hello: {e}"));
    let mut echoed = vec![0u8; hello.len()];
    client
        .read_exact(&mut echoed)
        .await
        .unwrap_or_else(|e| panic!("read echoed: {e}"));
    assert_eq!(echoed, hello);

    // Slowloris stalled client times out cleanly.
    let mut slow = TcpStream::connect(relay_addr)
        .await
        .unwrap_or_else(|e| panic!("connect slow: {e}"));
    let _ = slow.write_all(&[0x16, 0x03]).await;
    let mut tmp = [0u8; 8];
    let n = slow.read(&mut tmp).await.unwrap_or(0);
    assert_eq!(n, 0);
}

#[tokio::test]
async fn clb_09_http_connect_and_socks5_domain_and_pairing_guard() {
    let http_listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind http: {e}"));
    let http_addr = http_listener
        .local_addr()
        .unwrap_or_else(|e| panic!("http addr: {e}"));
    tokio::spawn(async move {
        if let Ok((mut s, _)) = http_listener.accept().await {
            let mut buf = [0u8; 256];
            let _ = s.read(&mut buf).await;
            let _ = s
                .write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")
                .await;
        }
    });
    assert!(
        connect_via_http_proxy(EgressTier::InternetRelay, http_addr, "relay.example", 443)
            .await
            .is_ok()
    );
    assert_eq!(
        connect_via_http_proxy(EgressTier::AirgapLocal, http_addr, "relay.example", 443)
            .await
            .err(),
        Some(RelayError::AirgapBlocked)
    );

    let socks_listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind socks: {e}"));
    let socks_addr = socks_listener
        .local_addr()
        .unwrap_or_else(|e| panic!("socks addr: {e}"));
    tokio::spawn(async move {
        if let Ok((mut s, _)) = socks_listener.accept().await {
            let mut greet = [0u8; 3];
            let _ = s.read_exact(&mut greet).await;
            let _ = s.write_all(&[0x05, 0x00]).await;
            let mut hdr = [0u8; 5];
            let _ = s.read_exact(&mut hdr).await;
            assert_eq!(hdr[3], 0x03); // ATYP=domain name verbatim
            let mut rest = vec![0u8; usize::from(hdr[4]) + 2];
            let _ = s.read_exact(&mut rest).await;
            let _ = s
                .write_all(&[0x05, 0x00, 0x00, 0x01, 127, 0, 0, 1, 0x01, 0xbb])
                .await;
        }
    });
    assert!(
        connect_via_socks5_domain(EgressTier::InternetRelay, socks_addr, "relay.example", 443)
            .await
            .is_ok()
    );

    let mut airgap_bridge = BridgeSession::new(EgressTier::AirgapLocal);
    let mut lan_bridge = BridgeSession::new(EgressTier::LanVpnMesh);
    let now_ns = 10_000_000_000i64;
    let host = SigningKey::from_bytes(&[2u8; 32]);
    let mut ticket = PairingTicket {
        ticket_id: [1u8; 16],
        host_node_id: host.verifying_key().to_bytes(),
        intended_surface: SurfaceKind::Mobile,
        max_role: PeerRole::Operator,
        lan_hint: None,
        relay_hint: None,
        nonce: [4u8; 32],
        expires_ns: now_ns + MAX_PAIRING_TTL_NS,
        host_sig: [0u8; 64],
    };
    ticket.host_sig = host.sign(&pairing_ticket_signing_bytes(&ticket)).to_bytes();
    assert_eq!(
        airgap_bridge.accept_pairing_ticket(&ticket, now_ns),
        Err(RelayError::AirgapBlocked)
    );
    let mut forged_ticket = ticket.clone();
    forged_ticket.host_sig[0] ^= 0xff;
    assert_eq!(
        lan_bridge.accept_pairing_ticket(&forged_ticket, now_ns),
        Err(RelayError::ChallengeFailed)
    );
    let mut tampered_hint = ticket.clone();
    tampered_hint.relay_hint = Some("wss://evil.example".to_owned());
    assert_eq!(
        lan_bridge.accept_pairing_ticket(&tampered_hint, now_ns),
        Err(RelayError::ChallengeFailed)
    );
    assert!(lan_bridge.accept_pairing_ticket(&ticket, now_ns).is_ok());
    assert_eq!(
        lan_bridge.accept_pairing_ticket(&ticket, now_ns),
        Err(RelayError::NonceReplayed)
    );
}

#[tokio::test]
async fn relay_hardening_replay_proxy_smuggling_config_and_sse() {
    let now_ns = 1_000_000_000i64;
    let hub = InMemoryRelayHub::with_clock(1024, Arc::new(move || now_ns));
    let sender = SigningKey::from_bytes(&[7u8; 32]);
    let attacker = SigningKey::from_bytes(&[8u8; 32]);
    let aead_key = [9u8; 32];
    let device_id = [3u8; 16];
    let box_id = [5u8; 16];

    let valid = seal_push_box(
        box_id,
        device_id,
        &sender,
        &aead_key,
        [1u8; 12],
        now_ns + 60_000_000_000,
        PushEventKind::Permission,
        b"approve",
    )
    .unwrap_or_else(|e| panic!("seal: {e}"));
    assert!(hub.enqueue_push_box(device_id, &valid).await.is_ok());
    // Duplicate box_id and attacker sender overwrite are rejected.
    assert_eq!(
        hub.enqueue_push_box(device_id, &valid).await,
        Err(RelayError::NonceReplayed)
    );
    let spoof = seal_push_box(
        box_id,
        device_id,
        &attacker,
        &aead_key,
        [2u8; 12],
        now_ns + 60_000_000_000,
        PushEventKind::Permission,
        b"spoof",
    )
    .unwrap_or_else(|e| panic!("seal spoof: {e}"));
    assert_eq!(
        hub.enqueue_push_box(device_id, &spoof).await,
        Err(RelayError::NonceReplayed)
    );

    // Unregistered box_id fails closed; oversize ciphertext rejected.
    assert_eq!(
        hub.submit_inline_reply([99u8; 16], [1u8; 16], b"x").await,
        Err(RelayError::InlineApprovalForbidden)
    );
    assert!(matches!(
        hub.submit_inline_reply(box_id, [2u8; 16], &vec![0u8; 2_601])
            .await,
        Err(RelayError::PushBoxTooLarge { .. })
    ));

    // Cleared box_id cannot be re-enqueued or replied to.
    let clear_sig = sender.sign(&clear_event_signing_bytes(&box_id)).to_bytes();
    assert!(hub.broadcast_clear(box_id, &clear_sig).await.is_ok());
    assert_eq!(
        hub.enqueue_push_box(device_id, &valid).await,
        Err(RelayError::NonceReplayed)
    );
    assert_eq!(
        hub.submit_inline_reply(box_id, [3u8; 16], b"late").await,
        Err(RelayError::NonceReplayed)
    );

    // HTTP proxy smuggling and malformed status rejection.
    let dummy_addr: std::net::SocketAddr = "127.0.0.1:9"
        .parse()
        .unwrap_or_else(|e| panic!("addr: {e}"));
    assert!(matches!(
        connect_via_http_proxy(EgressTier::InternetRelay, dummy_addr, "relay.example", 0).await,
        Err(RelayError::ConfigInvalid { .. })
    ));
    assert!(matches!(
        connect_via_http_proxy(
            EgressTier::InternetRelay,
            dummy_addr,
            "evil.com:443 HTTP/1.1",
            443
        )
        .await,
        Err(RelayError::ConfigInvalid { .. })
    ));

    let bad_status = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind bad status: {e}"));
    let bad_status_addr = bad_status
        .local_addr()
        .unwrap_or_else(|e| panic!("local addr: {e}"));
    tokio::spawn(async move {
        if let Ok((mut s, _)) = bad_status.accept().await {
            let mut buf = [0u8; 256];
            let _ = s.read(&mut buf).await;
            let _ = s.write_all(b"HTTP/1.1 2000 OK\r\n\r\n").await;
        }
    });
    assert!(
        connect_via_http_proxy(
            EgressTier::InternetRelay,
            bad_status_addr,
            "relay.example",
            443
        )
        .await
        .is_err()
    );

    let unterminated = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind unterminated: {e}"));
    let unterminated_addr = unterminated
        .local_addr()
        .unwrap_or_else(|e| panic!("local addr: {e}"));
    tokio::spawn(async move {
        if let Ok((mut s, _)) = unterminated.accept().await {
            let mut buf = [0u8; 256];
            let _ = s.read(&mut buf).await;
            let _ = s.write_all(&vec![b'A'; 4096]).await;
        }
    });
    assert!(
        connect_via_http_proxy(
            EgressTier::InternetRelay,
            unterminated_addr,
            "relay.example",
            443
        )
        .await
        .is_err()
    );

    // Config validation rejects non-SocketAddr listen_addr and zero limits.
    let bad_addr_cfg = RelayConfig {
        listen_addr: "not-a-socket".to_owned(),
        ..RelayConfig::default()
    };
    assert!(bad_addr_cfg.validate().is_err());
    let zero_bw_cfg = RelayConfig {
        max_bandwidth_mbps: 0,
        ..RelayConfig::default()
    };
    assert!(zero_bw_cfg.validate().is_err());
    let zero_ttl_cfg = RelayConfig {
        mailbox_ttl_days: 0,
        ..RelayConfig::default()
    };
    assert!(zero_ttl_cfg.validate().is_err());

    // SSE broadcast escapes embedded newlines so attackers cannot inject fake events.
    let mut fanout = SseFanoutHub::new(256);
    let sub = fanout.subscribe();
    let _ = fanout.broadcast(1, b"ok\n\nevent: spoof\ndata: evil");
    let frame = fanout
        .poll(sub)
        .unwrap_or_else(|e| panic!("poll: {e}"))
        .unwrap_or_else(|| panic!("expected frame"));
    let text = String::from_utf8_lossy(&frame);
    assert_eq!(
        text,
        "id: 1\ndata: ok\ndata: \ndata: event: spoof\ndata: data: evil\n\n"
    );
}

#[tokio::test]
async fn adr0010_pqc_1216b_single_and_multi_record_sni_forward() {
    let single = build_test_pqc_client_hello("pqc1.srx.local", 1216, 4096);
    assert_eq!(
        parse_client_hello_sni(&single).unwrap_or_else(|e| panic!("single pqc sni: {e}")),
        "pqc1.srx.local"
    );

    let multi = build_test_pqc_client_hello("pqc2.srx.local", 1216, 512);
    assert_eq!(
        parse_client_hello_sni(&multi).unwrap_or_else(|e| panic!("multi pqc sni: {e}")),
        "pqc2.srx.local"
    );
    // Verify 3 TLS 0x16 records were generated (1,216 B key share + framing split at 512 B).
    let mut rec_count = 0usize;
    let mut pos = 0usize;
    while pos < multi.len() {
        assert_eq!(multi[pos], 0x16);
        let len = u16::from_be_bytes([multi[pos + 3], multi[pos + 4]]) as usize;
        pos += 5 + len;
        rec_count += 1;
    }
    assert_eq!(rec_count, 3);
    assert_eq!(pos, multi.len());

    // Oversized > 4,096 B fragmented ClientHello fails closed.
    let oversized = build_test_pqc_client_hello("pqc3.srx.local", 4000, 1024);
    assert!(parse_client_hello_sni(&oversized).is_err());

    // Stream multi-record ClientHello in 64-byte TCP chunks through BlindTlsRelayServer.
    let expected_len = multi.len();
    let echo_listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind echo: {e}"));
    let echo_addr = echo_listener
        .local_addr()
        .unwrap_or_else(|e| panic!("echo addr: {e}"));
    tokio::spawn(async move {
        if let Ok((mut s, _)) = echo_listener.accept().await {
            let mut buf = vec![0u8; expected_len];
            if s.read_exact(&mut buf).await.is_ok() {
                let _ = s.write_all(&buf).await;
            }
        }
    });

    let cfg = RelayConfig {
        handshake_timeout_ms: 500,
        ..RelayConfig::default()
    };
    let relay = BlindTlsRelayServer::new(cfg).unwrap_or_else(|e| panic!("relay new: {e}"));
    relay
        .register_route("pqc2.srx.local", echo_addr)
        .await
        .unwrap_or_else(|e| panic!("register route: {e}"));
    let relay_listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind relay: {e}"));
    let relay_addr = relay_listener
        .local_addr()
        .unwrap_or_else(|e| panic!("relay addr: {e}"));
    let relay_bg = relay.clone();
    tokio::spawn(async move {
        let _ = relay_bg.serve(relay_listener).await;
    });

    let mut client = TcpStream::connect(relay_addr)
        .await
        .unwrap_or_else(|e| panic!("connect relay: {e}"));
    for chunk in multi.chunks(64) {
        client
            .write_all(chunk)
            .await
            .unwrap_or_else(|e| panic!("write chunk: {e}"));
    }
    let mut echoed = vec![0u8; multi.len()];
    client
        .read_exact(&mut echoed)
        .await
        .unwrap_or_else(|e| panic!("read echoed: {e}"));
    assert_eq!(echoed, multi);
}

#[tokio::test]
async fn relay_v2_x25519_challenges_clear_v2_sni_and_bridge_hardening()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_relay::{
        MAX_PUSH_BOX_TTL_NS, clear_event_signing_bytes_v2, seal_push_box_x25519,
        validate_sni_hostname, verify_push_box_envelope,
    };

    // SNI hostname allows legitimate *.asia domains and blocks uppercase AKIA/ASIA & new prefixes.
    assert!(validate_sni_hostname("node.asia").is_ok());
    assert!(validate_sni_hostname("relay.asia").is_ok());
    for bad in [
        "AKIA1234567890ABCDEF.example",
        "ASIA1234567890ABCDEF.example",
        "xoxp-123.example",
        "glpat-abc.example",
        "srx-pqc-secret.example",
        "eyJabc.example",
    ] {
        assert!(validate_sni_hostname(bad).is_err(), "should reject {bad}");
    }

    // TLS minor version > 0x04 rejected.
    let mut bad_ver = build_test_client_hello("ok.srx.local");
    bad_ver[2] = 0x05;
    assert!(parse_client_hello_sni(&bad_ver).is_err());

    // Semaphore cap drops excess connections without blocking or crashing.
    let cfg = RelayConfig {
        max_streams_per_tenant: 1,
        handshake_timeout_ms: 50,
        ..RelayConfig::default()
    };
    let srv = BlindTlsRelayServer::new(cfg)?;
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let srv_bg = srv.clone();
    tokio::spawn(async move {
        let _ = srv_bg.serve(listener).await;
    });
    let _c1 = TcpStream::connect(addr).await?;
    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    let mut c2 = TcpStream::connect(addr).await?;
    let mut b = [0u8; 4];
    let n = c2.read(&mut b).await.unwrap_or(0);
    assert_eq!(n, 0);

    // v2 X25519 push box sealing + envelope checks.
    let sender = SigningKey::from_bytes(&[41u8; 32]);
    let now_ns = 1_000_000_000i64;
    let device_id = [10u8; 16];
    let box_id = [11u8; 16];
    let mut recipient_pub = [0u8; 32];
    recipient_pub[0] = 9;
    let v2_box = seal_push_box_x25519(
        box_id,
        device_id,
        &sender,
        &recipient_pub,
        now_ns + 60_000_000_000,
        PushEventKind::Turn,
        b"hello v2",
    )?;
    assert_eq!(v2_box.version, 2);
    assert_ne!(v2_box.sender_ephemeral_x25519, [0u8; 32]);
    verify_push_box_envelope(&v2_box, now_ns)?;

    let mut bad_v2_zero_ephem = v2_box.clone();
    bad_v2_zero_ephem.sender_ephemeral_x25519 = [0u8; 32];
    assert_eq!(
        verify_push_box_envelope(&bad_v2_zero_ephem, now_ns),
        Err(RelayError::ChallengeFailed)
    );

    let mut bad_v1_ephem = seal_push_box(
        [12u8; 16],
        device_id,
        &sender,
        &[7u8; 32],
        [3u8; 12],
        now_ns + 60_000_000_000,
        PushEventKind::Turn,
        b"v1",
    )?;
    bad_v1_ephem.sender_ephemeral_x25519 = [1u8; 32];
    assert_eq!(
        verify_push_box_envelope(&bad_v1_ephem, now_ns),
        Err(RelayError::ChallengeFailed)
    );

    let excessive_ttl = seal_push_box_x25519(
        [13u8; 16],
        device_id,
        &sender,
        &recipient_pub,
        now_ns + MAX_PUSH_BOX_TTL_NS + 1,
        PushEventKind::Turn,
        b"too long",
    )?;
    assert_eq!(
        verify_push_box_envelope(&excessive_ttl, now_ns),
        Err(RelayError::NonceReplayed)
    );

    // Stateful single-use Ed25519 challenge + broadcast_clear_v2.
    let hub = InMemoryRelayHub::with_clock(1024, Arc::new(move || now_ns));
    let pk = sender.verifying_key().to_bytes();
    let other_pk = SigningKey::from_bytes(&[42u8; 32])
        .verifying_key()
        .to_bytes();
    let ch = hub.issue_challenge(pk).await?;
    let sig = sender.sign(&ch).to_bytes();
    assert!(
        hub.verify_and_consume_challenge(&ch, &pk, &sig)
            .await
            .is_ok()
    );
    assert_eq!(
        hub.verify_and_consume_challenge(&ch, &pk, &sig).await,
        Err(RelayError::NonceReplayed)
    );
    let ch2 = hub.issue_challenge(other_pk).await?;
    let sig2 = sender.sign(&ch2).to_bytes();
    assert_eq!(
        hub.verify_and_consume_challenge(&ch2, &pk, &sig2).await,
        Err(RelayError::ChallengeFailed)
    );

    let sub = hub.try_subscribe_clears().await?;
    hub.enqueue_push_box(device_id, &v2_box).await?;
    let clear_exp = now_ns + 60_000_000_000;
    let clear_sig = sender
        .sign(&clear_event_signing_bytes_v2(&box_id, &pk, clear_exp))
        .to_bytes();
    hub.broadcast_clear_v2(box_id, clear_exp, &clear_sig)
        .await?;
    assert!(hub.is_cleared(box_id).await);
    assert!(hub.queued_for_device(device_id).await.is_empty());
    let frame = hub.poll_clear(sub).await?.ok_or("missing clear v2 frame")?;
    let frame_str = String::from_utf8_lossy(&frame);
    assert!(frame_str.contains("data: 0502"), "frame={frame_str}");
    assert_eq!(
        hub.enqueue_push_box(device_id, &v2_box).await,
        Err(RelayError::NonceReplayed)
    );
    assert!(hub.unsubscribe_clears(sub).await);

    // BridgeSession host pinning, zero-nonce, TV role ceiling, and hint leak checks.
    let mut bridge = BridgeSession::with_host_node_id(EgressTier::LanVpnMesh, pk);
    let mut wrong_host = PairingTicket {
        ticket_id: [1u8; 16],
        host_node_id: other_pk,
        intended_surface: SurfaceKind::Mobile,
        max_role: PeerRole::Operator,
        lan_hint: None,
        relay_hint: None,
        nonce: [9u8; 32],
        expires_ns: now_ns + 60_000_000_000,
        host_sig: [0u8; 64],
    };
    wrong_host.host_sig = SigningKey::from_bytes(&[42u8; 32])
        .sign(&pairing_ticket_signing_bytes(&wrong_host))
        .to_bytes();
    assert_eq!(
        bridge.accept_pairing_ticket(&wrong_host, now_ns),
        Err(RelayError::ChallengeFailed)
    );

    let mut zero_nonce = PairingTicket {
        host_node_id: pk,
        nonce: [0u8; 32],
        ..wrong_host.clone()
    };
    zero_nonce.host_sig = sender
        .sign(&pairing_ticket_signing_bytes(&zero_nonce))
        .to_bytes();
    assert_eq!(
        bridge.accept_pairing_ticket(&zero_nonce, now_ns),
        Err(RelayError::ChallengeFailed)
    );

    let mut tv_op = PairingTicket {
        intended_surface: SurfaceKind::TvKiosk,
        max_role: PeerRole::Operator,
        nonce: [5u8; 32],
        ..zero_nonce.clone()
    };
    tv_op.host_sig = sender
        .sign(&pairing_ticket_signing_bytes(&tv_op))
        .to_bytes();
    assert_eq!(
        bridge.accept_pairing_ticket(&tv_op, now_ns),
        Err(RelayError::ChallengeFailed)
    );

    let mut leaked_hint = PairingTicket {
        intended_surface: SurfaceKind::Mobile,
        max_role: PeerRole::Operator,
        nonce: [0xAB; 32],
        relay_hint: Some(format!("wss://relay.local/{}", "ab".repeat(32))),
        ..zero_nonce
    };
    leaked_hint.host_sig = sender
        .sign(&pairing_ticket_signing_bytes(&leaked_hint))
        .to_bytes();
    assert!(matches!(
        bridge.accept_pairing_ticket(&leaked_hint, now_ns),
        Err(RelayError::ConfigInvalid { .. })
    ));

    // Wave 2 regression: broadcast_clear_v2 preserves parent box TTL over shorter clear expiry.
    let clock = Arc::new(std::sync::atomic::AtomicI64::new(now_ns));
    let clock_ref = Arc::clone(&clock);
    let ttl_hub = InMemoryRelayHub::with_clock(
        1024,
        Arc::new(move || clock_ref.load(std::sync::atomic::Ordering::SeqCst)),
    );
    let ttl_box_id = [0x77; 16];
    let ttl_box = seal_push_box_x25519(
        ttl_box_id,
        device_id,
        &sender,
        &recipient_pub,
        now_ns + 120_000_000_000,
        PushEventKind::Turn,
        b"long",
    )?;
    ttl_hub.enqueue_push_box(device_id, &ttl_box).await?;
    let short_exp = now_ns + 1_000;
    let short_sig = sender
        .sign(&clear_event_signing_bytes_v2(&ttl_box_id, &pk, short_exp))
        .to_bytes();
    ttl_hub
        .broadcast_clear_v2(ttl_box_id, short_exp, &short_sig)
        .await?;
    clock.store(short_exp + 10_000, std::sync::atomic::Ordering::SeqCst);
    assert!(ttl_hub.is_cleared(ttl_box_id).await);
    Ok(())
}

fn count_tls_handshake_records(wire: &[u8]) -> usize {
    let mut rec_count = 0usize;
    let mut pos = 0usize;
    while pos + 5 <= wire.len() {
        assert_eq!(wire[pos], 0x16);
        let len = usize::from(u16::from_be_bytes([wire[pos + 3], wire[pos + 4]]));
        pos += 5 + len;
        rec_count += 1;
    }
    assert_eq!(pos, wire.len());
    rec_count
}

#[tokio::test]
async fn g17_7_mtu_1280_and_1500_multi_segment_and_multi_record_pqc_relay()
-> Result<(), Box<dyn std::error::Error>> {
    let single = build_test_pqc_client_hello("pqc-mtu.srx.local", 1216, 4096);
    assert!(single.len() > 1280 && single.len() <= 4096);
    assert_eq!(count_tls_handshake_records(&single), 1);

    let multi = build_test_pqc_client_hello("pqc-mtu.srx.local", 1216, 512);
    assert!(multi.len() > 1280 && multi.len() <= 4096);
    assert!(count_tls_handshake_records(&multi) >= 3);

    let post_hs: Vec<u8> = (0..2800usize).map(|i| ((i * 5 + 3) % 251) as u8).collect();
    let cases = [
        (&single, 1220usize, false, "ipv6-1280-single-record"),
        (&single, 1448usize, false, "eth-1500-single-record"),
        (&multi, 1220usize, true, "ipv6-1280-multi-record-512"),
        (&multi, 1448usize, true, "eth-1500-multi-record-512"),
    ];

    for (hello, mss, send_app, label) in cases {
        let mut expected = hello.clone();
        if send_app {
            expected.extend_from_slice(&post_hs);
        }
        let expected_len = expected.len();

        let echo_listener = TcpListener::bind("127.0.0.1:0").await?;
        let echo_addr = echo_listener.local_addr()?;
        let echo_task = tokio::spawn(async move {
            if let Ok((mut s, _)) = echo_listener.accept().await {
                let mut buf = vec![0u8; expected_len];
                if s.read_exact(&mut buf).await.is_ok() {
                    let _ = s.write_all(&buf).await;
                }
            }
        });

        let cfg = RelayConfig {
            handshake_timeout_ms: 500,
            ..RelayConfig::default()
        };
        let relay = BlindTlsRelayServer::new(cfg)?;
        relay.register_route("pqc-mtu.srx.local", echo_addr).await?;

        let relay_listener = TcpListener::bind("127.0.0.1:0").await?;
        let relay_addr = relay_listener.local_addr()?;
        let relay_srv = relay.clone();
        let relay_task = tokio::spawn(async move {
            let (inbound, _) = relay_listener
                .accept()
                .await
                .map_err(|e| RelayError::Io(e.to_string()))?;
            relay_srv.handle_stream(inbound).await
        });

        let mut client = TcpStream::connect(relay_addr).await?;
        let mut segs = 0usize;
        for seg in expected.chunks(mss) {
            client.write_all(seg).await?;
            client.flush().await?;
            tokio::task::yield_now().await;
            segs += 1;
        }
        if send_app {
            assert!(
                segs >= 3,
                "{label}: expected >= 3 TCP segments at MSS {mss}, got {segs}"
            );
        }

        let mut echoed = vec![0u8; expected_len];
        client.read_exact(&mut echoed).await?;
        assert_eq!(echoed, expected, "{label}: relayed bytes mismatch");
        drop(client);

        let relay_res = relay_task.await?;
        assert!(relay_res.is_ok(), "{label}: relay error: {relay_res:?}");
        echo_task.await?;
    }

    // Fail-closed over live TCP: oversized > 4,096 B multi-record ClientHello never forwards.
    let oversized = build_test_pqc_client_hello("pqc-mtu.srx.local", 4000, 1024);
    assert!(oversized.len() > 4096);
    let backend_hit = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let backend_hit_srv = Arc::clone(&backend_hit);
    let never_listener = TcpListener::bind("127.0.0.1:0").await?;
    let never_addr = never_listener.local_addr()?;
    let never_task = tokio::spawn(async move {
        if never_listener.accept().await.is_ok() {
            backend_hit_srv.store(true, std::sync::atomic::Ordering::SeqCst);
        }
    });

    let cfg = RelayConfig {
        handshake_timeout_ms: 500,
        ..RelayConfig::default()
    };
    let relay = BlindTlsRelayServer::new(cfg)?;
    relay
        .register_route("pqc-mtu.srx.local", never_addr)
        .await?;
    let relay_listener = TcpListener::bind("127.0.0.1:0").await?;
    let relay_addr = relay_listener.local_addr()?;
    let relay_srv = relay.clone();
    let relay_task = tokio::spawn(async move {
        let (inbound, _) = relay_listener
            .accept()
            .await
            .map_err(|e| RelayError::Io(e.to_string()))?;
        relay_srv.handle_stream(inbound).await
    });

    let mut client = TcpStream::connect(relay_addr).await?;
    for seg in oversized.chunks(1220) {
        if client.write_all(seg).await.is_err() {
            break;
        }
        let _ = client.flush().await;
        tokio::task::yield_now().await;
    }
    let res = relay_task.await?;
    assert!(
        matches!(res, Err(RelayError::ConfigInvalid { .. })),
        "expected ConfigInvalid for oversized ClientHello, got {res:?}"
    );
    assert!(
        !backend_hit.load(std::sync::atomic::Ordering::SeqCst),
        "oversized ClientHello must never be forwarded to backend"
    );
    never_task.abort();
    Ok(())
}

#[tokio::test]
async fn relay_enqueues_plugin_push_approval_box_under_2600_bytes() {
    let now_ns = 2_000_000_000i64;
    let hub = InMemoryRelayHub::with_clock(1024, Arc::new(move || now_ns));
    let sender = SigningKey::from_bytes(&[11u8; 32]);
    let device_id = [4u8; 16];
    let card = srx_proto::PluginPushApprovalCard {
        request_id: [0x24; 16],
        plugin_id: "acme/relay-plugin".to_owned(),
        bundle_cas_digest: format!("blake3:{}", "cd".repeat(32)),
        license_spdx: "MIT".to_owned(),
        trust_rank: srx_proto::TrustRank::VerifiedArtifact,
        crl_state: srx_proto::PluginCrlState::Fresh,
        bucket_summary: vec!["Tools: 1 read-only MCP tool".to_owned()],
        expires_ns: now_ns + 60_000_000_000,
    };
    let payload = srx_proto::encode_plugin_push_payload(&card)
        .unwrap_or_else(|e| panic!("encode plugin push payload: {e}"));
    let device_pk = [7u8; 32];
    let push_box = srx_relay::seal_push_box_x25519(
        [0x55; 16],
        device_id,
        &sender,
        &device_pk,
        now_ns + 60_000_000_000,
        PushEventKind::Plugin,
        &payload,
    )
    .unwrap_or_else(|e| panic!("seal plugin push box v2: {e}"));
    let encoded_len = postcard::to_allocvec(&push_box)
        .unwrap_or_else(|e| panic!("encode box: {e}"))
        .len();
    assert!(encoded_len <= srx_proto::MAX_PUSH_BOX_BYTES);
    assert!(hub.enqueue_push_box(device_id, &push_box).await.is_ok());
    assert_eq!(hub.queued_for_device(device_id).await.len(), 1);
}
