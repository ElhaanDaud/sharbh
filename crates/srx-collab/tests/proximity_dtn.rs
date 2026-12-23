#![cfg(feature = "proximity-ble")]
#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `ADR-0018` Phase 2 DTN sealing, `bao-tree` SACK resume,
//! TTL guard, ATT fragment caps, and `srx-proximity` worker CLI.

use ed25519_dalek::SigningKey;
use srx_collab::dtn::{
    BleAttFragment, LeafChunkSize, MockFaultRadioAdapter, PROXIMITY_DEFAULT_MAX_BYTES,
    PROXIMITY_HARD_MAX_BYTES, PROXIMITY_MAX_ATT_PAYLOAD_BYTES, PROXIMITY_MAX_FRAME_PAYLOAD_BYTES,
    PROXIMITY_MAX_LEAF_BYTES, PROXIMITY_MAX_LEAVES, PROXIMITY_MAX_MOCK_QUEUE, ProximityAuditRollup,
    ProximitySackReceiver, ProximitySealedBox, ProximityX25519Key, RadioAdapter, SessionTtlGuard,
    build_chunked_transfer, fragment_leaf, open_proximity_mailbox, seal_proximity_mailbox,
    validate_payload_size,
};
use srx_collab::{CollabSurfaceKind, MailboxEntry, PeerIdentity, PeerRegistry, WanFrame};
use std::process::Command;
use std::time::{Duration, Instant};

const PROX_BIN: &str = env!("CARGO_BIN_EXE_srx-proximity");

fn make_peer_pair() -> (SigningKey, PeerRegistry, ProximityX25519Key, [u8; 32]) {
    let sender_sk = SigningKey::from_bytes(&[0x31u8; 32]);
    let sender_id = sender_sk.verifying_key().to_bytes();
    let mut registry = PeerRegistry::new();
    registry.register(PeerIdentity {
        node_id: sender_id,
        device_label: "dev-laptop".to_owned(),
        surface: CollabSurfaceKind::DesktopGui,
        revoked: false,
    });
    let recipient_key = ProximityX25519Key::from_secret_bytes([0x44u8; 32]);
    (sender_sk, registry, recipient_key, sender_id)
}

#[test]
fn sealed_mailbox_round_trip_and_reject_counters() -> Result<(), Box<dyn std::error::Error>> {
    let (sender_sk, mut registry, recipient_key, sender_id) = make_peer_pair();
    let now_ns = 1_000_000_000_000i64;
    let entry = MailboxEntry {
        recipient_node_id: [0x55u8; 32],
        sender_node_id: sender_id,
        epoch: 3,
        seq: 42,
        mls_ciphertext: b"convergent-plan-delta".to_vec(),
        expires_ns: now_ns + 60_000_000_000,
    };
    let frame = seal_proximity_mailbox(
        &entry,
        &sender_sk,
        &recipient_key.public_key(),
        false,
        "chg-001",
    )?;
    let mut rollup = ProximityAuditRollup::default();

    // Valid round-trip.
    let opened = open_proximity_mailbox(&frame, &recipient_key, &registry, now_ns, &mut rollup)?;
    assert_eq!(opened, entry);
    assert_eq!(rollup.frames_completed, 1);
    assert!(rollup.bytes_synced > 0);

    // Wrong channel dropped.
    let mut wrong_ch = frame.clone();
    wrong_ch.channel = 0x0A01;
    assert!(
        open_proximity_mailbox(&wrong_ch, &recipient_key, &registry, now_ns, &mut rollup).is_err()
    );
    assert_eq!(rollup.dropped_invalid_packets, 1);

    // Expired entry rejected.
    assert!(
        open_proximity_mailbox(
            &frame,
            &recipient_key,
            &registry,
            entry.expires_ns + 1,
            &mut rollup,
        )
        .is_err()
    );
    assert_eq!(rollup.dropped_invalid_packets, 2);

    // Tampered payload rejected by SSHSIG.
    let mut tampered = frame.clone();
    if let Some(b) = tampered.payload.last_mut() {
        *b ^= 0x01;
    }
    assert!(
        open_proximity_mailbox(&tampered, &recipient_key, &registry, now_ns, &mut rollup).is_err()
    );
    assert!(rollup.handshake_rejects >= 1 || rollup.dropped_invalid_packets >= 3);

    // Revoked peer rejected.
    let before = rollup.handshake_rejects;
    registry.revoke_peer(sender_id);
    assert!(
        open_proximity_mailbox(&frame, &recipient_key, &registry, now_ns, &mut rollup).is_err()
    );
    assert_eq!(rollup.handshake_rejects, before + 1);

    // Unknown peer rejected.
    let empty_registry = PeerRegistry::new();
    assert!(
        open_proximity_mailbox(&frame, &recipient_key, &empty_registry, now_ns, &mut rollup)
            .is_err()
    );
    assert_eq!(rollup.handshake_rejects, before + 2);

    let json = rollup.to_rollup_json()?;
    assert!(json.contains("proximity_rollup"));
    Ok(())
}

#[test]
fn bao_tree_leaf_sizes_corrupt_rejection_and_sack_resume() -> Result<(), Box<dyn std::error::Error>>
{
    let payload: Vec<u8> = (0..10_000usize).map(|i| (i % 251) as u8).collect();
    for leaf_size in [
        LeafChunkSize::Kib1,
        LeafChunkSize::Kib2,
        LeafChunkSize::Kib4,
    ] {
        let xfer = build_chunked_transfer([0x07u8; 16], &payload, leaf_size)?;
        let mut rx = ProximitySackReceiver::new(xfer.manifest.clone())?;
        let mut rollup = ProximityAuditRollup::default();

        // Corrupt leaf 0 must be rejected and counted.
        let mut bad_leaf = xfer.leaves[0].clone();
        bad_leaf[0] ^= 0xAA;
        assert!(rx.accept_leaf(0, &bad_leaf, &mut rollup).is_err());
        assert_eq!(rollup.chunks_corrupted, 1);

        // Deliver all leaves except leaf 0 (simulating dropped packet).
        for (idx, leaf) in xfer.leaves.iter().enumerate().skip(1) {
            assert!(rx.accept_leaf(idx as u16, leaf, &mut rollup)?);
        }
        assert_eq!(rx.missing_indices(), vec![0]);
        assert!(rx.finalize().is_err());

        // Duplicate delivery is harmless.
        if xfer.leaves.len() > 1 {
            assert!(!rx.accept_leaf(1, &xfer.leaves[1], &mut rollup)?);
        }

        // Resume missing leaf 0 and verify full bao-tree root.
        assert!(rx.accept_leaf(0, &xfer.leaves[0], &mut rollup)?);
        assert!(rx.is_complete());
        let recovered = rx.finalize()?;
        assert_eq!(recovered, payload);
    }
    Ok(())
}

#[test]
fn payload_caps_and_bundle_fallback_guidance() {
    assert!(validate_payload_size(PROXIMITY_DEFAULT_MAX_BYTES, false, "chg-77").is_ok());
    assert!(validate_payload_size(PROXIMITY_DEFAULT_MAX_BYTES + 1, false, "chg-77").is_err());
    assert!(validate_payload_size(PROXIMITY_DEFAULT_MAX_BYTES + 1, true, "chg-77").is_ok());
    assert!(validate_payload_size(PROXIMITY_HARD_MAX_BYTES, true, "chg-77").is_ok());

    let err = validate_payload_size(PROXIMITY_HARD_MAX_BYTES + 1, true, "chg-77")
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(
        err.contains("srx bundle export --change chg-77"),
        "expected bundle export hint, got: {err}"
    );
}

#[test]
fn session_ttl_guard_catches_monotonic_and_wall_clock_wake()
-> Result<(), Box<dyn std::error::Error>> {
    let start = Instant::now();
    assert!(SessionTtlGuard::new(start, 100, 0).is_err());
    assert!(SessionTtlGuard::new(start, 100, 86_401).is_err());

    let guard = SessionTtlGuard::new(start, 1_000_000_000, 10)?;
    assert!(!guard.is_expired(start + Duration::from_secs(9), 10_000_000_000));
    assert!(guard.is_expired(start + Duration::from_secs(10), 1_000_000_000));
    // Wall clock jumped past TTL (host suspend/wake).
    assert!(guard.is_expired(start + Duration::from_secs(1), 11_000_000_000));
    Ok(())
}

#[test]
fn att_fragment_limit_and_mock_fault_adapter() -> Result<(), Box<dyn std::error::Error>> {
    let mut adapter = MockFaultRadioAdapter::new();
    let big = srx_collab::dtn::BleAttFragment {
        leaf_index: 0,
        offset: 0,
        payload: vec![0u8; PROXIMITY_MAX_ATT_PAYLOAD_BYTES + 1],
    };
    assert!(adapter.send_fragment(big).is_err());

    let leaf = vec![0x33u8; 1_024];
    let frags = fragment_leaf(0, &leaf);
    assert_eq!(frags.len(), 2);
    assert!(
        frags
            .iter()
            .all(|f| f.payload.len() <= PROXIMITY_MAX_ATT_PAYLOAD_BYTES)
    );

    adapter.drop_transmission(0);
    adapter.tamper_transmission(1);
    for f in frags {
        adapter.send_fragment(f)?;
    }
    assert!(adapter.recv_fragment()?.is_some());
    assert!(adapter.recv_fragment()?.is_none());
    Ok(())
}

#[test]
fn srx_proximity_binary_cli_checks() -> Result<(), Box<dyn std::error::Error>> {
    let help = Command::new(PROX_BIN).arg("--help").output()?;
    assert!(help.status.success());
    let htext = String::from_utf8_lossy(&help.stdout);
    assert!(htext.contains("0x2A00"));
    assert!(htext.contains("controller power"));

    let ver = Command::new(PROX_BIN).arg("--version").output()?;
    assert!(ver.status.success());
    assert!(String::from_utf8_lossy(&ver.stdout).contains("srx-proximity"));

    let bad_ttl = Command::new(PROX_BIN).args(["--ttl", "90000"]).output()?;
    assert!(!bad_ttl.status.success());

    let st = Command::new(PROX_BIN)
        .args(["--self-test", "--json"])
        .output()?;
    assert!(
        st.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&st.stderr)
    );
    let parsed: serde_json::Value = serde_json::from_slice(&st.stdout)?;
    assert_eq!(parsed["status"], "ok");
    assert!(parsed["rollup"]["chunks_verified"].as_u64().unwrap_or(0) >= 1);

    let live_bluez = Command::new(PROX_BIN)
        .args(["--adapter", "bluez"])
        .output()?;
    assert!(!live_bluez.status.success());

    // Confirm WanFrame re-export compiles cleanly alongside worker output.
    let _ = WanFrame {
        channel: srx_collab::dtn::PROXIMITY_WAN_CHANNEL,
        flags: 0,
        payload: Vec::new(),
    };
    Ok(())
}

#[test]
fn hardening_seal_open_sack_ttl_radio_and_cli_bounds() -> Result<(), Box<dyn std::error::Error>> {
    let (sender_sk, registry, recipient_key, sender_id) = make_peer_pair();
    let now_ns = 1_000_000_000_000i64;
    let valid_entry = MailboxEntry {
        recipient_node_id: [0x55u8; 32],
        sender_node_id: sender_id,
        epoch: 1,
        seq: 1,
        mls_ciphertext: b"ok".to_vec(),
        expires_ns: now_ns + 60_000_000_000,
    };

    // seal_proximity_mailbox rejects mismatched sender_node_id, zero node IDs, and expires_ns <= 0.
    let mut bad_sender = valid_entry.clone();
    bad_sender.sender_node_id = [0x99u8; 32];
    assert!(
        seal_proximity_mailbox(
            &bad_sender,
            &sender_sk,
            &recipient_key.public_key(),
            false,
            "chg-1"
        )
        .is_err()
    );
    let mut zero_sender = valid_entry.clone();
    zero_sender.sender_node_id = [0u8; 32];
    assert!(
        seal_proximity_mailbox(
            &zero_sender,
            &sender_sk,
            &recipient_key.public_key(),
            false,
            "chg-1"
        )
        .is_err()
    );
    let mut zero_recipient = valid_entry.clone();
    zero_recipient.recipient_node_id = [0u8; 32];
    assert!(
        seal_proximity_mailbox(
            &zero_recipient,
            &sender_sk,
            &recipient_key.public_key(),
            false,
            "chg-1"
        )
        .is_err()
    );
    let mut bad_exp = valid_entry.clone();
    bad_exp.expires_ns = 0;
    assert!(
        seal_proximity_mailbox(
            &bad_exp,
            &sender_sk,
            &recipient_key.public_key(),
            false,
            "chg-1"
        )
        .is_err()
    );

    // Hint sanitization removes shell metacharacters and control characters.
    let hint_err = validate_payload_size(PROXIMITY_HARD_MAX_BYTES + 1, true, "chg;id\n\u{202E}")
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(
        hint_err.contains("run `srx bundle export --change chgid`"),
        "expected sanitized hint, got: {hint_err}"
    );
    assert!(!hint_err.contains('\u{202E}'));

    // open_proximity_mailbox rejects non-zero flags, oversized frame payload, oversized armor,
    // zero nonce/node IDs, truncated ciphertext, and wrong recipient X25519 key.
    let frame = seal_proximity_mailbox(
        &valid_entry,
        &sender_sk,
        &recipient_key.public_key(),
        false,
        "chg-1",
    )?;
    let mut rollup = ProximityAuditRollup::default();

    let mut flagged = frame.clone();
    flagged.flags = 1;
    assert!(
        open_proximity_mailbox(&flagged, &recipient_key, &registry, now_ns, &mut rollup).is_err()
    );
    assert_eq!(rollup.dropped_invalid_packets, 1);

    let oversized = WanFrame {
        channel: srx_collab::dtn::PROXIMITY_WAN_CHANNEL,
        flags: 0,
        payload: vec![0u8; PROXIMITY_MAX_FRAME_PAYLOAD_BYTES + 1],
    };
    assert!(
        open_proximity_mailbox(&oversized, &recipient_key, &registry, now_ns, &mut rollup).is_err()
    );
    assert_eq!(rollup.size_limit_rejects, 1);

    let mut sealed: ProximitySealedBox = postcard::from_bytes(&frame.payload)?;
    sealed.nonce = [0u8; 12];
    let zero_nonce_frame = WanFrame {
        channel: srx_collab::dtn::PROXIMITY_WAN_CHANNEL,
        flags: 0,
        payload: postcard::to_allocvec(&sealed)?,
    };
    assert!(
        open_proximity_mailbox(
            &zero_nonce_frame,
            &recipient_key,
            &registry,
            now_ns,
            &mut rollup
        )
        .is_err()
    );

    let mut short_ct: ProximitySealedBox = postcard::from_bytes(&frame.payload)?;
    short_ct.ciphertext = vec![1u8; 15];
    let short_ct_frame = WanFrame {
        channel: srx_collab::dtn::PROXIMITY_WAN_CHANNEL,
        flags: 0,
        payload: postcard::to_allocvec(&short_ct)?,
    };
    assert!(
        open_proximity_mailbox(
            &short_ct_frame,
            &recipient_key,
            &registry,
            now_ns,
            &mut rollup
        )
        .is_err()
    );

    let mut big_armor: ProximitySealedBox = postcard::from_bytes(&frame.payload)?;
    big_armor.sshsig_armor = "A".repeat(2_049);
    let big_armor_frame = WanFrame {
        channel: srx_collab::dtn::PROXIMITY_WAN_CHANNEL,
        flags: 0,
        payload: postcard::to_allocvec(&big_armor)?,
    };
    assert!(
        open_proximity_mailbox(
            &big_armor_frame,
            &recipient_key,
            &registry,
            now_ns,
            &mut rollup
        )
        .is_err()
    );

    let mut zero_id_box: ProximitySealedBox = postcard::from_bytes(&frame.payload)?;
    zero_id_box.sender_node_id = [0u8; 32];
    let zero_id_frame = WanFrame {
        channel: srx_collab::dtn::PROXIMITY_WAN_CHANNEL,
        flags: 0,
        payload: postcard::to_allocvec(&zero_id_box)?,
    };
    assert!(
        open_proximity_mailbox(
            &zero_id_frame,
            &recipient_key,
            &registry,
            now_ns,
            &mut rollup
        )
        .is_err()
    );

    let wrong_recipient = ProximityX25519Key::from_secret_bytes([0x88u8; 32]);
    assert!(
        open_proximity_mailbox(&frame, &wrong_recipient, &registry, now_ns, &mut rollup).is_err()
    );

    // SACK manifest validation rejects zero transfer_id, zero bao_root, zero leaf hash,
    // padded extra leaves, and short leaf lists.
    assert!(build_chunked_transfer([0u8; 16], b"abc", LeafChunkSize::Kib1).is_err());
    let valid_xfer = build_chunked_transfer([0x05u8; 16], b"abc", LeafChunkSize::Kib1)?;

    let mut bad_m = valid_xfer.manifest.clone();
    bad_m.transfer_id = [0u8; 16];
    assert!(ProximitySackReceiver::new(bad_m).is_err());

    let mut bad_root = valid_xfer.manifest.clone();
    bad_root.bao_root = [0u8; 32];
    assert!(ProximitySackReceiver::new(bad_root).is_err());

    let mut zero_leaf = valid_xfer.manifest.clone();
    zero_leaf.leaf_hashes[0] = [0u8; 32];
    assert!(ProximitySackReceiver::new(zero_leaf).is_err());

    let mut padded = valid_xfer.manifest.clone();
    padded.leaf_hashes.push([0xAAu8; 32]);
    assert!(ProximitySackReceiver::new(padded).is_err());

    let mut short = valid_xfer.manifest.clone();
    short.leaf_hashes.clear();
    assert!(ProximitySackReceiver::new(short).is_err());

    // SessionTtlGuard fails closed on non-positive wall timestamps.
    let start = Instant::now();
    assert!(SessionTtlGuard::new(start, 0, 10).is_err());
    assert!(SessionTtlGuard::new(start, -1, 10).is_err());
    let guard = SessionTtlGuard::new(start, 1_000_000_000, 60)?;
    assert!(guard.is_expired(start, 0));
    assert!(guard.is_expired(start, -5));

    // MockFaultRadioAdapter enforces empty, leaf_index, offset+len, and queue caps.
    let mut adapter = MockFaultRadioAdapter::new();
    assert!(
        adapter
            .send_fragment(BleAttFragment {
                leaf_index: 0,
                offset: 0,
                payload: Vec::new(),
            })
            .is_err()
    );
    assert!(
        adapter
            .send_fragment(BleAttFragment {
                leaf_index: PROXIMITY_MAX_LEAVES as u16,
                offset: 0,
                payload: vec![1u8; 4],
            })
            .is_err()
    );
    assert!(
        adapter
            .send_fragment(BleAttFragment {
                leaf_index: 0,
                offset: PROXIMITY_MAX_LEAF_BYTES as u16,
                payload: vec![1u8; 1],
            })
            .is_err()
    );
    for _ in 0..PROXIMITY_MAX_MOCK_QUEUE {
        adapter.send_fragment(BleAttFragment {
            leaf_index: 0,
            offset: 0,
            payload: vec![1u8; 1],
        })?;
    }
    assert!(
        adapter
            .send_fragment(BleAttFragment {
                leaf_index: 0,
                offset: 0,
                payload: vec![1u8; 1],
            })
            .is_err()
    );

    // srx-proximity CLI rejects +10, duplicate --ttl, --adapter bluez --self-test,
    // control/invisible chars, and excessive argument count.
    assert!(
        !Command::new(PROX_BIN)
            .args(["--ttl", "+10", "--self-test"])
            .output()?
            .status
            .success()
    );
    assert!(
        !Command::new(PROX_BIN)
            .args(["--ttl", "10", "--ttl", "20", "--self-test"])
            .output()?
            .status
            .success()
    );
    assert!(
        !Command::new(PROX_BIN)
            .args(["--adapter", "bluez", "--self-test"])
            .output()?
            .status
            .success()
    );
    assert!(
        !Command::new(PROX_BIN)
            .args(["--adapter", "mock\u{202E}", "--self-test"])
            .output()?
            .status
            .success()
    );
    let too_many: Vec<&str> = std::iter::repeat_n("--json", 33).collect();
    assert!(
        !Command::new(PROX_BIN)
            .args(too_many)
            .output()?
            .status
            .success()
    );

    Ok(())
}

#[test]
fn proximity_worker_probe_and_self_test_json_contract() -> Result<(), Box<dyn std::error::Error>> {
    let probe_bin = env!("CARGO_BIN_EXE_srx-proximity");
    let probe_out = Command::new(probe_bin)
        .args(["--probe", "--json"])
        .output()?;
    assert!(
        probe_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&probe_out.stderr)
    );
    let probe_json: serde_json::Value = serde_json::from_slice(&probe_out.stdout)?;
    assert_eq!(probe_json["max_att_bytes"], 512);
    assert_eq!(probe_json["controller_stays_powered_on_stop"], true);
    assert_eq!(probe_json["live_session_ready"], false);
    assert_eq!(
        probe_json["requires_tcc_usage_description"],
        cfg!(target_os = "macos")
    );
    assert!(
        probe_json["disclosure"]
            .as_str()
            .is_some_and(|s| s.contains("0x2A00"))
    );

    // Combining --probe and --self-test must fail closed.
    assert!(
        !Command::new(probe_bin)
            .args(["--probe", "--self-test"])
            .output()?
            .status
            .success()
    );

    let selftest_out = Command::new(probe_bin)
        .args(["--self-test", "--json"])
        .output()?;
    assert!(
        selftest_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&selftest_out.stderr)
    );
    let selftest_json: serde_json::Value = serde_json::from_slice(&selftest_out.stdout)?;
    assert_eq!(selftest_json["status"], "ok");
    assert!(
        selftest_json["disclosure"]
            .as_str()
            .is_some_and(|s| !s.is_empty())
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn bluez_profile1_adapter_transfers_encrypted_wan_frame_over_unix_fd()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_collab::bluez::{BluezProfile1Adapter, BluezProfileConfig};
    use std::os::unix::net::UnixStream;

    let now_ns = 1_700_000_000_000_000_000i64;
    let sender_sk = SigningKey::from_bytes(&[0x31u8; 32]);
    let sender_node_id = sender_sk.verifying_key().to_bytes();
    let recipient_key = ProximityX25519Key::from_secret_bytes([0x42u8; 32]);
    let recipient_node_id = [0x53u8; 32];

    let mut registry = PeerRegistry::new();
    registry.register(PeerIdentity {
        node_id: sender_node_id,
        device_label: "bluez-peer".to_owned(),
        surface: CollabSurfaceKind::DesktopGui,
        revoked: false,
    });

    let entry = MailboxEntry {
        recipient_node_id,
        sender_node_id,
        epoch: 2,
        seq: 9,
        mls_ciphertext: vec![0x7Eu8; 1_800],
        expires_ns: now_ns + 120_000_000_000,
    };
    let frame = seal_proximity_mailbox(
        &entry,
        &sender_sk,
        &recipient_key.public_key(),
        false,
        "bluez-fd",
    )?;
    let wire = frame.encode()?;
    let xfer = build_chunked_transfer([0x09u8; 16], &wire, LeafChunkSize::Kib1)?;

    let (tx_sock, rx_sock) = UnixStream::pair()?;
    let mut tx =
        BluezProfile1Adapter::from_connected_stream(BluezProfileConfig::default(), tx_sock)?;
    let mut rx =
        BluezProfile1Adapter::from_connected_stream(BluezProfileConfig::default(), rx_sock)?;

    let tx_leaves = xfer.leaves.clone();
    let sender_thread = std::thread::spawn(move || -> Result<(), String> {
        for (idx, leaf) in tx_leaves.iter().enumerate() {
            for frag in fragment_leaf(idx as u16, leaf) {
                tx.send_fragment(frag).map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    });

    let mut reassembled = vec![Vec::<u8>::new(); xfer.leaves.len()];
    while let Some(frag) = rx.recv_fragment()? {
        let slot = reassembled
            .get_mut(usize::from(frag.leaf_index))
            .ok_or_else(|| "leaf index out of bounds".to_owned())?;
        if usize::from(frag.offset) == slot.len() {
            slot.extend_from_slice(&frag.payload);
        }
    }
    sender_thread
        .join()
        .map_err(|_| "sender thread panicked".to_owned())??;

    let mut receiver = ProximitySackReceiver::new(xfer.manifest)?;
    let mut rollup = ProximityAuditRollup::default();
    for (idx, buf) in reassembled.iter().enumerate() {
        let _ = receiver.accept_leaf(idx as u16, buf, &mut rollup)?;
    }
    let decoded_wire = receiver.finalize()?;
    let decoded_frame = WanFrame::decode(&decoded_wire)?;
    let opened = open_proximity_mailbox(
        &decoded_frame,
        &recipient_key,
        &registry,
        now_ns,
        &mut rollup,
    )?;
    assert_eq!(opened, entry);
    Ok(())
}

#[cfg(unix)]
#[test]
fn proximity_worker_sync_once_talks_to_worker_socket() -> Result<(), Box<dyn std::error::Error>> {
    use srx_proto::{
        FrameFlags, KIND_CLIENT_HELLO, KIND_SERVER_HELLO, ProtoVersion, RpcEnvelope, SocketPlane,
        StreamSeqTracker, read_wire_frame, rpc_kind, write_wire_frame,
    };
    use std::os::unix::net::UnixListener;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir = PathBuf::from(format!(
        "/tmp/spw-{}-{}",
        std::process::id(),
        nanos % 1_000_000
    ));
    std::fs::create_dir_all(&dir)?;
    let sock = dir.join("worker.sock");
    let listener = UnixListener::bind(&sock)?;

    let server = std::thread::spawn(move || -> Result<serde_json::Value, String> {
        let (mut stream, _) = listener.accept().map_err(|e| format!("accept: {e}"))?;
        let mut rx = StreamSeqTracker::new();
        let (_h, hello) =
            read_wire_frame(&mut stream, true, &mut rx).map_err(|e| format!("hello: {e}"))?;
        if hello.kind != KIND_CLIENT_HELLO {
            return Err("expected ClientHello".to_owned());
        }
        let mut sh_bytes = Vec::with_capacity(36);
        sh_bytes.extend_from_slice(&[1u8, 0u8]);
        sh_bytes.extend_from_slice(&[5u8; 32]);
        sh_bytes.extend_from_slice(&[0u8, 0u8]);
        let sh = RpcEnvelope {
            proto_version: ProtoVersion::CURRENT,
            kind: KIND_SERVER_HELLO,
            body_bytes: sh_bytes,
            ext_bytes: Vec::new(),
        };
        write_wire_frame(
            &mut stream,
            SocketPlane::Worker,
            FrameFlags::empty(),
            0,
            &sh,
            true,
        )
        .map_err(|e| format!("write ServerHello: {e}"))?;
        read_wire_frame(&mut stream, true, &mut rx).map_err(|e| format!("read Ready: {e}"))?;
        let (_hdr, req) =
            read_wire_frame(&mut stream, false, &mut rx).map_err(|e| format!("read req: {e}"))?;
        if req.kind != rpc_kind::CMD_PROXIMITY_WORKER_SYNC {
            return Err(format!("unexpected opcode {}", req.kind));
        }
        let parsed: serde_json::Value =
            serde_json::from_slice(&req.body_bytes).map_err(|e| format!("json: {e}"))?;
        let resp_body = serde_json::to_vec(&serde_json::json!({
            "accepted": true,
            "remaining_ttl_secs": 3599,
            "should_stop": false,
        }))
        .map_err(|e| e.to_string())?;
        let resp = RpcEnvelope {
            proto_version: ProtoVersion::CURRENT,
            kind: rpc_kind::CMD_PROXIMITY_WORKER_SYNC,
            body_bytes: resp_body,
            ext_bytes: Vec::new(),
        };
        write_wire_frame(
            &mut stream,
            SocketPlane::Worker,
            FrameFlags::empty(),
            1,
            &resp,
            false,
        )
        .map_err(|e| format!("write resp: {e}"))?;
        Ok(parsed)
    });

    let bin = env!("CARGO_BIN_EXE_srx-proximity");
    let out = Command::new(bin)
        .args(["--adapter", "mock", "--worker-sock"])
        .arg(&sock)
        .args(["--session-id", "sess-e2e-1", "--sync-once", "--json"])
        .output()?;
    let seen = server
        .join()
        .map_err(|_| "mock server panicked".to_owned())??;
    let _ = std::fs::remove_dir_all(&dir);

    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(seen["session_id"], "sess-e2e-1");
    assert!(seen["bytes_synced"].as_u64().unwrap_or(0) > 0);
    assert!(seen["leaves_verified"].as_u64().unwrap_or(0) > 0);
    let reply: serde_json::Value = serde_json::from_slice(&out.stdout)?;
    assert_eq!(reply["accepted"], true);
    assert_eq!(reply["should_stop"], false);
    Ok(())
}

#[test]
fn proximity_worker_cli_rejects_bad_worker_flags_and_symlink_sock()
-> Result<(), Box<dyn std::error::Error>> {
    let bin = env!("CARGO_BIN_EXE_srx-proximity");
    // Traversal in --worker-sock.
    assert!(
        !Command::new(bin)
            .args([
                "--adapter",
                "mock",
                "--worker-sock",
                "/tmp/sub/../worker.sock",
                "--session-id",
                "sess-1",
                "--sync-once",
            ])
            .output()?
            .status
            .success()
    );
    // Invalid --session-id.
    assert!(
        !Command::new(bin)
            .args([
                "--adapter",
                "mock",
                "--worker-sock",
                "/tmp/worker.sock",
                "--session-id",
                "bad;id",
                "--sync-once",
            ])
            .output()?
            .status
            .success()
    );
    // Partial/conflicting flags.
    assert!(
        !Command::new(bin)
            .args(["--adapter", "mock", "--worker-sock", "/tmp/worker.sock"])
            .output()?
            .status
            .success()
    );
    assert!(
        !Command::new(bin)
            .args(["--adapter", "mock", "--sync-once"])
            .output()?
            .status
            .success()
    );
    assert!(
        !Command::new(bin)
            .args([
                "--adapter",
                "mock",
                "--self-test",
                "--worker-sock",
                "/tmp/worker.sock",
                "--session-id",
                "sess-1",
            ])
            .output()?
            .status
            .success()
    );
    #[cfg(unix)]
    {
        let dir = std::env::temp_dir().join(format!(
            "srx-prox-sym-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir)?;
        let real = dir.join("real.file");
        std::fs::write(&real, b"not-a-sock")?;
        let sym = dir.join("sym.sock");
        std::os::unix::fs::symlink(&real, &sym)?;
        let status = Command::new(bin)
            .args(["--adapter", "mock", "--worker-sock"])
            .arg(&sym)
            .args(["--session-id", "sess-1", "--sync-once"])
            .output()?
            .status;
        let _ = std::fs::remove_dir_all(&dir);
        assert!(!status.success());
    }
    Ok(())
}
