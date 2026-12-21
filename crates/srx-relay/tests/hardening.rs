#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Hardening tests for bounded hub/SSE/SNI state, pairing rate limiting, and blind mailbox.

use ed25519_dalek::SigningKey;
use srx_relay::{
    BlindMailbox, BlindMailboxEnvelope, BlindTlsRelayServer, InMemoryRelayHub,
    MAX_DEVICE_QUEUE_LEN, MAX_MAILBOX_CIPHERTEXT_BYTES, MAX_SNI_ROUTES, MAX_SSE_SUBSCRIBERS,
    PairingRateLimiter, PushEventKind, RelayConfig, RelayError, RelayPushTransport, SseFanoutHub,
    seal_push_box,
};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

#[tokio::test]
async fn hub_purges_expired_boxes_and_enforces_device_queue_cap()
-> Result<(), Box<dyn std::error::Error>> {
    let clock = Arc::new(AtomicI64::new(1_000));
    let clock_ref = Arc::clone(&clock);
    let hub =
        InMemoryRelayHub::with_clock(1024, Arc::new(move || clock_ref.load(Ordering::SeqCst)));
    let sk = SigningKey::from_bytes(&[7u8; 32]);
    let aead_key = [3u8; 32];
    let device_id = [9u8; 16];

    for i in 0..MAX_DEVICE_QUEUE_LEN {
        let mut box_id = [0u8; 16];
        box_id[..8].copy_from_slice(&(i as u64).to_le_bytes());
        let mut nonce = [0u8; 12];
        nonce[..8].copy_from_slice(&(i as u64).to_le_bytes());
        let pb = seal_push_box(
            box_id,
            device_id,
            &sk,
            &aead_key,
            nonce,
            2_000,
            PushEventKind::Turn,
            b"ok",
        )?;
        hub.enqueue_push_box(device_id, &pb).await?;
    }

    // Queue at capacity rejects next box.
    let overflow = seal_push_box(
        [0xFF; 16],
        device_id,
        &sk,
        &aead_key,
        [0xFF; 12],
        2_000,
        PushEventKind::Turn,
        b"overflow",
    )?;
    assert_eq!(
        hub.enqueue_push_box(device_id, &overflow).await,
        Err(RelayError::BackpressureExceeded)
    );

    // Advance clock past TTL -> purge frees all slots.
    clock.store(3_000, Ordering::SeqCst);
    assert_eq!(hub.purge_expired().await, MAX_DEVICE_QUEUE_LEN);

    let fresh = seal_push_box(
        [0xFE; 16],
        device_id,
        &sk,
        &aead_key,
        [0xFE; 12],
        5_000,
        PushEventKind::Turn,
        b"fresh",
    )?;
    hub.enqueue_push_box(device_id, &fresh).await?;
    assert_eq!(hub.queued_for_device(device_id).await.len(), 1);
    Ok(())
}

#[test]
fn sse_fanout_hub_prunes_disconnected_and_enforces_subscriber_cap()
-> Result<(), Box<dyn std::error::Error>> {
    let mut hub = SseFanoutHub::new(16);
    let mut first = 0u64;
    for i in 0..MAX_SSE_SUBSCRIBERS {
        let id = hub.try_subscribe()?;
        if i == 0 {
            first = id;
        }
    }
    assert_eq!(hub.live_subscriber_count(), MAX_SSE_SUBSCRIBERS);
    assert_eq!(hub.try_subscribe(), Err(RelayError::BackpressureExceeded));

    // Unsubscribing frees one slot.
    assert!(hub.unsubscribe(first));
    let _replacement = hub.try_subscribe()?;

    // Oversized frame disconnects all slow subscribers, allowing clean re-subscribe.
    let evicted = hub.broadcast(1, b"this payload definitely exceeds 16 bytes");
    assert_eq!(evicted.len(), MAX_SSE_SUBSCRIBERS);
    assert_eq!(hub.live_subscriber_count(), 0);
    let _after_prune = hub.try_subscribe()?;
    assert_eq!(hub.live_subscriber_count(), 1);
    Ok(())
}

#[test]
fn pairing_rate_limiter_enforces_per_client_window_and_resets_after_expiry()
-> Result<(), Box<dyn std::error::Error>> {
    assert!(PairingRateLimiter::new(0, 1_000).is_err());
    assert!(PairingRateLimiter::new(2, 0).is_err());

    let mut limiter = PairingRateLimiter::new(2, 100)?;
    assert!(limiter.check_and_record("", 0).is_err());
    limiter.check_and_record("192.0.2.1", 10)?;
    limiter.check_and_record("192.0.2.1", 20)?;
    assert_eq!(
        limiter.check_and_record("192.0.2.1", 30),
        Err(RelayError::BackpressureExceeded)
    );
    // Distinct client has independent quota.
    limiter.check_and_record("192.0.2.2", 30)?;
    // Window reset restores quota.
    limiter.check_and_record("192.0.2.1", 110)?;
    Ok(())
}

#[test]
fn blind_mailbox_enforces_ttl_dedup_size_cap_and_drain_once()
-> Result<(), Box<dyn std::error::Error>> {
    let mut mb = BlindMailbox::new();
    let rcpt = [1u8; 32];
    let sender = [2u8; 32];

    // Empty and oversized ciphertext rejected.
    assert!(matches!(
        mb.deposit(
            BlindMailboxEnvelope {
                envelope_id: [1u8; 16],
                recipient_node_id: rcpt,
                sender_node_id: sender,
                expires_ns: 500,
                mls_ciphertext: Vec::new(),
            },
            100
        ),
        Err(RelayError::ConfigInvalid { .. })
    ));
    assert!(matches!(
        mb.deposit(
            BlindMailboxEnvelope {
                envelope_id: [2u8; 16],
                recipient_node_id: rcpt,
                sender_node_id: sender,
                expires_ns: 500,
                mls_ciphertext: vec![0xAA; MAX_MAILBOX_CIPHERTEXT_BYTES + 1],
            },
            100
        ),
        Err(RelayError::PushBoxTooLarge { .. })
    ));

    // Expired deposit rejected.
    assert_eq!(
        mb.deposit(
            BlindMailboxEnvelope {
                envelope_id: [3u8; 16],
                recipient_node_id: rcpt,
                sender_node_id: sender,
                expires_ns: 100,
                mls_ciphertext: vec![1, 2, 3],
            },
            100
        ),
        Err(RelayError::NonceReplayed)
    );

    // Valid deposit, duplicate rejection, drain once.
    let env = BlindMailboxEnvelope {
        envelope_id: [4u8; 16],
        recipient_node_id: rcpt,
        sender_node_id: sender,
        expires_ns: 500,
        mls_ciphertext: vec![0xDE, 0xAD, 0xBE, 0xEF],
    };
    mb.deposit(env.clone(), 100)?;
    assert_eq!(mb.deposit(env, 100), Err(RelayError::NonceReplayed));
    assert_eq!(mb.pending_count(), 1);

    let drained = mb.fetch_and_drain(rcpt, 200);
    assert_eq!(drained.len(), 1);
    assert!(mb.fetch_and_drain(rcpt, 200).is_empty());
    assert_eq!(mb.pending_count(), 0);
    Ok(())
}

#[tokio::test]
async fn sni_router_enforces_max_routes_and_supports_route_removal()
-> Result<(), Box<dyn std::error::Error>> {
    let server = BlindTlsRelayServer::new(RelayConfig::default())?;
    let target = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 9443);

    for i in 0..MAX_SNI_ROUTES {
        let host = format!("r{i}.srx.local");
        server.register_route(&host, target).await?;
    }
    assert_eq!(server.route_count().await, MAX_SNI_ROUTES);
    assert_eq!(
        server.register_route("overflow.srx.local", target).await,
        Err(RelayError::BackpressureExceeded)
    );
    // Updating existing route succeeds at cap.
    server.register_route("r0.srx.local", target).await?;

    assert!(server.remove_route("r0.srx.local").await);
    assert!(!server.remove_route("r0.srx.local").await);
    server
        .register_route("replacement.srx.local", target)
        .await?;
    assert_eq!(server.route_count().await, MAX_SNI_ROUTES);
    Ok(())
}
