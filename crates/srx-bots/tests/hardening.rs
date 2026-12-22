#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Hardening integration tests for `srx-bots` webhook, room, connector, memory, and eval guards.

use ed25519_dalek::SigningKey;
use srx_bots::{
    AutomationTriggerGate, BotError, BotEvalCase, BotEvalCaseKind, BotEvalSuite, BotIdentity,
    BrokerTokenRef, MAX_EVAL_CASES, MAX_UPKEEP_ENTRY_BYTES, MAX_UPKEEP_INPUT_ENTRIES, MemoryEntry,
    MemoryUpkeepConfig, WebhookConfig, WebhookVerifier, load_eval_suite, run_memory_upkeep,
    sign_room_message, verify_room_message,
};
use srx_policy::LinearSecretMatcher;
use srx_proto::{EgressTier, TrustRank};
use srx_store::{KernelStore, LocalAutomationRecord};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

#[test]
fn webhook_blocks_dot_nonce_collision_and_refuses_evicting_unexpired_nonces() {
    let mut cfg =
        WebhookConfig::new(b"hardening-secret".to_vec()).unwrap_or_else(|e| panic!("cfg: {e}"));
    cfg.max_seen_nonces = 1;
    cfg.replay_window_secs = 300;
    let mut verifier = WebhookVerifier::new(cfg);

    for bad_nonce in ["a.b", "with space", "with\ttab"] {
        assert!(matches!(
            verifier.compute_signature_hex(1_000, bad_nonce, b"body"),
            Err(BotError::InvalidInput(_))
        ));
        assert!(matches!(
            verifier.verify(1_000, bad_nonce, &"00".repeat(32), b"body", 1_000),
            Err(BotError::InvalidInput(_))
        ));
    }

    let sig1 = verifier
        .compute_signature_hex(1_000, "n1", b"body1")
        .unwrap_or_else(|e| panic!("sig1: {e}"));
    let sig2 = verifier
        .compute_signature_hex(1_010, "n2", b"body2")
        .unwrap_or_else(|e| panic!("sig2: {e}"));
    let sig3 = verifier
        .compute_signature_hex(1_400, "n3", b"body3")
        .unwrap_or_else(|e| panic!("sig3: {e}"));

    assert!(verifier.verify(1_000, "n1", &sig1, b"body1", 1_000).is_ok());
    // Cache is full of unexpired nonce n1 -> n2 fails closed with RateLimited.
    assert!(matches!(
        verifier.verify(1_010, "n2", &sig2, b"body2", 1_010),
        Err(BotError::RateLimited(_))
    ));
    // n1 was NOT evicted, so replay still fails with WebhookReplayed.
    assert!(matches!(
        verifier.verify(1_000, "n1", &sig1, b"body1", 1_015),
        Err(BotError::WebhookReplayed(_))
    ));
    // Past n1 expiry (1300), n1 is pruned and n3 succeeds.
    assert!(verifier.verify(1_400, "n3", &sig3, b"body3", 1_400).is_ok());
}

#[test]
fn room_rejects_spoofed_mentions_negative_skew_nil_uuid_and_zero_verifying_key() {
    let sk = SigningKey::from_bytes(&[0x77; 32]);
    let id = BotIdentity {
        bot_id: "bot-a".to_owned(),
        host_id: "host-1".to_owned(),
        verifying_key: sk.verifying_key().to_bytes(),
    };

    assert!(matches!(
        sign_room_message(
            &sk,
            Uuid::nil(),
            "ops",
            "bot-a",
            "host-1",
            "hi @bot-b",
            TrustRank::OperatorSigned,
            100,
        ),
        Err(BotError::InvalidInput(_))
    ));

    let msg = sign_room_message(
        &sk,
        Uuid::from_u128(42),
        "ops",
        "bot-a",
        "host-1",
        "hi @bot-b",
        TrustRank::OperatorSigned,
        100,
    )
    .unwrap_or_else(|e| panic!("sign: {e}"));

    assert!(matches!(
        verify_room_message(&id, &msg, 100, -1),
        Err(BotError::InvalidInput(_))
    ));

    let zero_id = BotIdentity {
        verifying_key: [0u8; 32],
        ..id.clone()
    };
    assert!(matches!(
        verify_room_message(&zero_id, &msg, 100, 60),
        Err(BotError::SignatureInvalid(_))
    ));

    let mut spoofed = msg.clone();
    spoofed.mentions = vec!["spoofed".to_owned()];
    assert!(matches!(
        verify_room_message(&id, &spoofed, 100, 60),
        Err(BotError::SignatureInvalid(_))
    ));

    let mut nil_msg = msg;
    nil_msg.message_id = Uuid::nil();
    assert!(matches!(
        verify_room_message(&id, &nil_msg, 100, 60),
        Err(BotError::InvalidInput(_))
    ));
}

#[test]
fn connector_enforces_strict_dns_broker_path_and_fail_closed_airgap_sources() {
    let matcher = LinearSecretMatcher::new();
    for bad_host in [
        "localhost.",
        "[::1]",
        "api.telegram.org:443",
        "api.telegram.org?x=1",
    ] {
        let token_ref = BrokerTokenRef {
            broker_socket: std::env::temp_dir().join("srx-proxy.sock"),
            keychain_ref: "keychain:srx/bot".to_owned(),
            allowed_host: bad_host.to_owned(),
        };
        assert!(
            matches!(
                token_ref.validate(&matcher),
                Err(BotError::BrokerViolation(_))
            ),
            "expected BrokerViolation for {bad_host}"
        );
    }

    for bad_sock in ["relative/proxy.sock", "/run/../etc/proxy.sock"] {
        let token_ref = BrokerTokenRef {
            broker_socket: PathBuf::from(bad_sock),
            keychain_ref: "keychain:srx/bot".to_owned(),
            allowed_host: "api.telegram.org".to_owned(),
        };
        assert!(
            matches!(
                token_ref.validate(&matcher),
                Err(BotError::BrokerViolation(_))
            ),
            "expected BrokerViolation for {bad_sock}"
        );
    }

    let store = KernelStore::open_in_memory().unwrap_or_else(|e| panic!("db: {e}"));
    let auto = LocalAutomationRecord {
        automation_id: [0x91; 16],
        repo_root: "/repo".to_owned(),
        cron_expr: "*/5 * * * *".to_owned(),
        prompt_text: "triage".to_owned(),
        autonomy_mode: 1,
        egress_tier: 1,
        enabled: true,
        last_run_ns: None,
        created_ns: 100,
    };
    store
        .upsert_local_automation(&auto)
        .unwrap_or_else(|e| panic!("upsert: {e}"));

    let mut gate = AutomationTriggerGate::new(0, 10).unwrap_or_else(|e| panic!("gate: {e}"));
    for net_source in ["discord", "telegram", "Slack"] {
        assert!(
            matches!(
                gate.evaluate_and_record(&store, &auto, EgressTier::AirgapLocal, net_source, 1_000),
                Err(BotError::AirgapBlocked(_))
            ),
            "expected AirgapBlocked for {net_source}"
        );
    }
    let local_dec = gate
        .evaluate_and_record(&store, &auto, EgressTier::AirgapLocal, "schedule", 1_000)
        .unwrap_or_else(|e| panic!("local schedule: {e}"));
    assert!(local_dec.allowed);
    assert_eq!(local_dec.trust_rank, TrustRank::ToolOutput);
}

#[test]
fn memory_and_eval_enforce_entry_size_and_suite_case_caps() {
    let matcher = LinearSecretMatcher::new();
    let big_entry = MemoryEntry {
        text: "x".repeat(MAX_UPKEEP_ENTRY_BYTES + 1),
        trust_rank: TrustRank::ToolOutput,
        updated_ns: 10,
    };
    assert!(matches!(
        run_memory_upkeep(&[big_entry], &MemoryUpkeepConfig::default(), &matcher),
        Err(BotError::PayloadTooLarge { .. })
    ));

    let bad_cfg = MemoryUpkeepConfig {
        max_entries: MAX_UPKEEP_INPUT_ENTRIES + 1,
        ..MemoryUpkeepConfig::default()
    };
    assert!(matches!(
        run_memory_upkeep(&[], &bad_cfg, &matcher),
        Err(BotError::InvalidInput(_))
    ));

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("srx-bots-eval-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));

    let empty_path = dir.join("empty.json");
    let empty_suite = BotEvalSuite {
        name: "empty".to_owned(),
        cases: Vec::new(),
    };
    let empty_json = serde_json::to_vec(&empty_suite).unwrap_or_else(|e| panic!("ser: {e}"));
    fs::write(&empty_path, empty_json).unwrap_or_else(|e| panic!("write: {e}"));
    assert!(matches!(
        load_eval_suite(&empty_path),
        Err(BotError::InvalidInput(_))
    ));

    let huge_path = dir.join("huge.json");
    let huge_suite = BotEvalSuite {
        name: "huge".to_owned(),
        cases: (0..=MAX_EVAL_CASES)
            .map(|i| BotEvalCase {
                id: format!("c-{i}"),
                kind: BotEvalCaseKind::WebhookBadHmac,
                expect_pass: true,
            })
            .collect(),
    };
    let huge_json = serde_json::to_vec(&huge_suite).unwrap_or_else(|e| panic!("ser: {e}"));
    fs::write(&huge_path, huge_json).unwrap_or_else(|e| panic!("write: {e}"));
    assert!(matches!(
        load_eval_suite(&huge_path),
        Err(BotError::InvalidInput(_))
    ));

    let _ = fs::remove_dir_all(&dir);
}
