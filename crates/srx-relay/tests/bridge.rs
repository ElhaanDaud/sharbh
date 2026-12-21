//! Integration tests for live `srx-relay bridge` loop, airgap lock, pairing, and upstream probe.

use ed25519_dalek::{Signer, SigningKey};
use srx_proto::{EgressTier, PairingTicket, PeerRole, SurfaceKind};
use srx_relay::{
    BotBridgeEvent, BotBridgePlatform, BridgeConfig, BridgeRequest, BridgeResponse,
    MAX_BRIDGE_FRAME_BYTES, RelayError, UpstreamProxy, pairing_ticket_signing_bytes,
    parse_host_port, serve_bridge,
};
use std::process::Command;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Notify;

fn make_signed_ticket(sk: &SigningKey, nonce: [u8; 32], ttl_secs: i64) -> PairingTicket {
    let now_ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_nanos()).unwrap_or(i64::MAX))
        .unwrap_or(0);
    let mut ticket = PairingTicket {
        ticket_id: [1u8; 16],
        host_node_id: sk.verifying_key().to_bytes(),
        nonce,
        expires_ns: now_ns + ttl_secs * 1_000_000_000,
        intended_surface: SurfaceKind::Mobile,
        max_role: PeerRole::Operator,
        lan_hint: Some("127.0.0.1:7840".to_owned()),
        relay_hint: None,
        host_sig: [0u8; 64],
    };
    let msg = pairing_ticket_signing_bytes(&ticket);
    ticket.host_sig = sk.sign(&msg).to_bytes();
    ticket
}

async fn send_bridge_req(addr: std::net::SocketAddr, req: &BridgeRequest) -> BridgeResponse {
    let mut stream = TcpStream::connect(addr)
        .await
        .unwrap_or_else(|e| panic!("connect bridge: {e}"));
    let mut bytes = serde_json::to_vec(req).unwrap_or_else(|e| panic!("encode req: {e}"));
    bytes.push(b'\n');
    stream
        .write_all(&bytes)
        .await
        .unwrap_or_else(|e| panic!("write req: {e}"));
    let mut line = String::new();
    let mut reader = BufReader::new(stream);
    let _ = reader
        .read_line(&mut line)
        .await
        .unwrap_or_else(|e| panic!("read resp: {e}"));
    serde_json::from_str(&line).unwrap_or_else(|e| panic!("decode resp '{line}': {e}"))
}

#[tokio::test]
async fn live_bridge_enforces_airgap_pairs_once_and_probes_upstream() {
    assert_eq!(
        parse_host_port("relay.example.com:443"),
        Ok(("relay.example.com".to_owned(), 443))
    );
    assert!(parse_host_port("bad-no-port").is_err());

    // Airgap fails closed before accepting any sockets.
    let airgap_listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind airgap listener: {e}"));
    let err = serve_bridge(
        BridgeConfig::loopback(EgressTier::AirgapLocal),
        airgap_listener,
        Arc::new(Notify::new()),
    )
    .await;
    assert_eq!(err, Err(RelayError::AirgapBlocked));

    // Non-loopback bind requires --allow-lan.
    let mut lan_cfg = BridgeConfig::loopback(EgressTier::LanVpnMesh);
    lan_cfg.listen_addr = "0.0.0.0:7841".to_owned();
    assert!(lan_cfg.validate().is_err());

    // Spin up a mock upstream listener to verify ProbeUpstream connects cleanly.
    let upstream = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind upstream: {e}"));
    let upstream_addr = upstream
        .local_addr()
        .unwrap_or_else(|e| panic!("upstream addr: {e}"));
    let upstream_task = tokio::spawn(async move {
        let _ = upstream.accept().await;
    });

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind bridge: {e}"));
    let bridge_addr = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("bridge addr: {e}"));
    let sk = SigningKey::from_bytes(&[9u8; 32]);
    let mut cfg = BridgeConfig::loopback(EgressTier::LanVpnMesh);
    cfg.relay_upstream = Some((upstream_addr.ip().to_string(), upstream_addr.port()));
    cfg.host_node_id = Some(sk.verifying_key().to_bytes());
    let shutdown = Arc::new(Notify::new());
    let shutdown_c = Arc::clone(&shutdown);
    let server = tokio::spawn(async move { serve_bridge(cfg, listener, shutdown_c).await });

    let ping = send_bridge_req(bridge_addr, &BridgeRequest::Ping).await;
    assert!(ping.ok);
    assert_eq!(ping.egress, "lan");
    assert_eq!(ping.accepted_tickets, 0);

    let ticket = make_signed_ticket(&sk, [7u8; 32], 60);
    let ok_pair = send_bridge_req(
        bridge_addr,
        &BridgeRequest::Pair {
            ticket: Box::new(ticket.clone()),
        },
    )
    .await;
    assert!(ok_pair.ok, "expected valid pair: {:?}", ok_pair.error);
    assert_eq!(ok_pair.accepted_tickets, 1);

    // Replaying the same single-use nonce must be rejected.
    let replay_pair = send_bridge_req(
        bridge_addr,
        &BridgeRequest::Pair {
            ticket: Box::new(ticket),
        },
    )
    .await;
    assert!(!replay_pair.ok);
    assert_eq!(replay_pair.accepted_tickets, 1);

    // Upstream probe connects directly to our local listener.
    let probe = send_bridge_req(bridge_addr, &BridgeRequest::ProbeUpstream).await;
    assert!(probe.ok, "expected upstream probe ok: {:?}", probe.error);
    let _ = upstream_task.await;

    shutdown.notify_waiters();
    let res = server.await.unwrap_or_else(|e| panic!("join server: {e}"));
    assert!(res.is_ok());
}

#[test]
fn cli_bridge_dry_run_preserves_srxd_contract_and_blocks_airgap_live() {
    let bin = env!("CARGO_BIN_EXE_srx-relay");
    let dry = Command::new(bin)
        .args(["bridge", "--egress", "lan", "--dry-run"])
        .output()
        .unwrap_or_else(|e| panic!("dry-run spawn: {e}"));
    assert!(dry.status.success());
    assert!(String::from_utf8_lossy(&dry.stdout).contains("srx-relay bridge ready"));

    let airgap_live = Command::new(bin)
        .args(["bridge", "--egress", "airgap"])
        .output()
        .unwrap_or_else(|e| panic!("airgap live spawn: {e}"));
    assert!(!airgap_live.status.success());
    assert!(String::from_utf8_lossy(&airgap_live.stderr).contains("airgap"));
}

#[test]
fn bridge_config_rejects_traversal_symlink_state_dir_and_port_zero_proxy() {
    use std::path::PathBuf;

    let mut trav_cfg = BridgeConfig::loopback(EgressTier::LanVpnMesh);
    trav_cfg.state_dir = Some(PathBuf::from("/tmp/../etc"));
    assert!(trav_cfg.validate().is_err());

    let zero_addr: std::net::SocketAddr = "127.0.0.1:0"
        .parse()
        .unwrap_or_else(|e| panic!("parse addr: {e}"));
    let mut http_cfg = BridgeConfig::loopback(EgressTier::LanVpnMesh);
    http_cfg.upstream_proxy = UpstreamProxy::HttpConnect(zero_addr);
    assert!(http_cfg.validate().is_err());

    let mut socks_cfg = BridgeConfig::loopback(EgressTier::LanVpnMesh);
    socks_cfg.upstream_proxy = UpstreamProxy::Socks5(zero_addr);
    assert!(socks_cfg.validate().is_err());

    #[cfg(unix)]
    {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("sx-relay-sym-{nanos}"));
        let real_dir = dir.join("real");
        let link_dir = dir.join("link");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&real_dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
        std::os::unix::fs::symlink(&real_dir, &link_dir).unwrap_or_else(|e| panic!("symlink: {e}"));

        let mut sym_cfg = BridgeConfig::loopback(EgressTier::LanVpnMesh);
        sym_cfg.state_dir = Some(link_dir);
        assert!(sym_cfg.validate().is_err());

        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[tokio::test]
async fn live_bridge_rejects_oversized_frame_and_sanitizes_control_chars_in_error() {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind bridge: {e}"));
    let bridge_addr = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("bridge addr: {e}"));
    let cfg = BridgeConfig::loopback(EgressTier::LanVpnMesh);
    let shutdown = Arc::new(Notify::new());
    let shutdown_c = Arc::clone(&shutdown);
    let server = tokio::spawn(async move { serve_bridge(cfg, listener, shutdown_c).await });

    // 1. Oversized frame rejected cleanly.
    let mut big_stream = TcpStream::connect(bridge_addr)
        .await
        .unwrap_or_else(|e| panic!("connect oversized: {e}"));
    let mut big_payload = vec![b'a'; MAX_BRIDGE_FRAME_BYTES + 64];
    big_payload.push(b'\n');
    big_stream
        .write_all(&big_payload)
        .await
        .unwrap_or_else(|e| panic!("write oversized: {e}"));
    let mut line = String::new();
    let mut reader = BufReader::new(big_stream);
    let _ = reader
        .read_line(&mut line)
        .await
        .unwrap_or_else(|e| panic!("read oversized resp: {e}"));
    let resp: BridgeResponse =
        serde_json::from_str(&line).unwrap_or_else(|e| panic!("decode resp '{line}': {e}"));
    assert!(!resp.ok);

    // 2. Malformed JSON with control characters produces sanitized bounded error.
    let mut bad_stream = TcpStream::connect(bridge_addr)
        .await
        .unwrap_or_else(|e| panic!("connect malformed: {e}"));
    let bad_payload = format!("bad\x1b[31m\x07{}\n", "z".repeat(400));
    bad_stream
        .write_all(bad_payload.as_bytes())
        .await
        .unwrap_or_else(|e| panic!("write malformed: {e}"));
    line.clear();
    let mut bad_reader = BufReader::new(bad_stream);
    let _ = bad_reader
        .read_line(&mut line)
        .await
        .unwrap_or_else(|e| panic!("read malformed resp: {e}"));
    let bad_resp: BridgeResponse =
        serde_json::from_str(&line).unwrap_or_else(|e| panic!("decode bad resp '{line}': {e}"));
    assert!(!bad_resp.ok);
    let err = bad_resp.error.unwrap_or_default();
    assert!(err.len() <= 256, "error exceeded 256 bytes: {}", err.len());
    assert!(
        !err.chars().any(char::is_control),
        "error contained control chars: {err:?}"
    );

    shutdown.notify_waiters();
    let res = server.await.unwrap_or_else(|e| panic!("join server: {e}"));
    assert!(res.is_ok());
}

#[tokio::test]
async fn live_bridge_delivers_dedups_and_polls_bot_events() {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind bridge: {e}"));
    let bridge_addr = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("bridge addr: {e}"));
    let cfg = BridgeConfig::loopback(EgressTier::LanVpnMesh);
    let shutdown = Arc::new(Notify::new());
    let shutdown_c = Arc::clone(&shutdown);
    let server = tokio::spawn(async move { serve_bridge(cfg, listener, shutdown_c).await });

    let ev1 = BotBridgeEvent {
        event_id: "ev-001".to_owned(),
        platform: BotBridgePlatform::Slack,
        bot_id: "triage".to_owned(),
        channel_id: "C123".to_owned(),
        sender_id: "U456".to_owned(),
        timestamp_secs: 1_700_000_000,
        payload_json: "{\"text\":\"hello\"}".to_owned(),
        hmac_hex: "aa11bb22".to_owned(),
    };
    let ev2 = BotBridgeEvent {
        event_id: "ev-002".to_owned(),
        bot_id: "other".to_owned(),
        ..ev1.clone()
    };

    let d1 = send_bridge_req(
        bridge_addr,
        &BridgeRequest::BotDeliver {
            event: Box::new(ev1.clone()),
        },
    )
    .await;
    assert!(d1.ok, "expected deliver ok: {:?}", d1.error);

    let replay = send_bridge_req(
        bridge_addr,
        &BridgeRequest::BotDeliver {
            event: Box::new(ev1),
        },
    )
    .await;
    assert!(!replay.ok);

    let d2 = send_bridge_req(
        bridge_addr,
        &BridgeRequest::BotDeliver {
            event: Box::new(ev2),
        },
    )
    .await;
    assert!(d2.ok);

    let poll_triage = send_bridge_req(
        bridge_addr,
        &BridgeRequest::BotPoll {
            bot_id: "triage".to_owned(),
            max_items: 8,
        },
    )
    .await;
    assert!(poll_triage.ok);
    assert_eq!(poll_triage.bot_events.len(), 1);
    assert_eq!(poll_triage.bot_events[0].event_id, "ev-001");

    // Second poll for triage is empty; other bot's event remains queued.
    let poll_empty = send_bridge_req(
        bridge_addr,
        &BridgeRequest::BotPoll {
            bot_id: "triage".to_owned(),
            max_items: 8,
        },
    )
    .await;
    assert!(poll_empty.ok);
    assert!(poll_empty.bot_events.is_empty());

    let poll_other = send_bridge_req(
        bridge_addr,
        &BridgeRequest::BotPoll {
            bot_id: "other".to_owned(),
            max_items: 8,
        },
    )
    .await;
    assert!(poll_other.ok);
    assert_eq!(poll_other.bot_events.len(), 1);
    assert_eq!(poll_other.bot_events[0].event_id, "ev-002");

    shutdown.notify_waiters();
    let res = server.await.unwrap_or_else(|e| panic!("join server: {e}"));
    assert!(res.is_ok());
}
