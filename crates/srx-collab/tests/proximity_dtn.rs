#![cfg(feature = "proximity-ble")]
#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `ADR-0018` Phase 2 DTN sealing, `bao-tree` SACK resume,
//! TTL guard, ATT fragment caps, and `srx-proximity` worker CLI.

use ed25519_dalek::SigningKey;
use srx_collab::dtn::{
    LeafChunkSize, MockFaultRadioAdapter, PROXIMITY_DEFAULT_MAX_BYTES, PROXIMITY_HARD_MAX_BYTES,
    PROXIMITY_MAX_ATT_PAYLOAD_BYTES, ProximityAuditRollup, ProximitySackReceiver,
    ProximityX25519Key, RadioAdapter, SessionTtlGuard, build_chunked_transfer, fragment_leaf,
    open_proximity_mailbox, seal_proximity_mailbox, validate_payload_size,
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
