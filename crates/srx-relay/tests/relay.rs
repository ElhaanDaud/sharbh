use ed25519_dalek::{Signer, SigningKey};
use srx_proto::{ActionRisk, EgressTier, PairingTicket, PeerRole, PushEventKind, SurfaceKind};
use srx_relay::{
    BlindTlsRelayServer, BridgeSession, InMemoryRelayHub, MAX_PAIRING_TTL_NS, RelayConfig,
    RelayError, RelayPushTransport, SseFanoutHub, build_test_client_hello,
    clear_event_signing_bytes, connect_via_http_proxy, connect_via_socks5_domain,
    parse_client_hello_sni, seal_push_box,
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
    let ticket = PairingTicket {
        ticket_id: [1u8; 16],
        host_node_id: [2u8; 32],
        intended_surface: SurfaceKind::Mobile,
        max_role: PeerRole::Operator,
        lan_hint: None,
        relay_hint: None,
        nonce: [4u8; 32],
        expires_ns: now_ns + MAX_PAIRING_TTL_NS,
        host_sig: [0u8; 64],
    };
    assert_eq!(
        airgap_bridge.accept_pairing_ticket(&ticket, now_ns),
        Err(RelayError::AirgapBlocked)
    );
    assert!(lan_bridge.accept_pairing_ticket(&ticket, now_ns).is_ok());
    assert_eq!(
        lan_bridge.accept_pairing_ticket(&ticket, now_ns),
        Err(RelayError::NonceReplayed)
    );
}
