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

#[test]
fn deep_scrubber_importer_broker_imessage_memory_and_bidi_hardening() {
    use srx_bots::{
        IMessageInteropConfig, IMessageTransport, LookAroundRequest, MAX_LOOK_AROUND_TOOLS,
        run_look_around, scrub_bot_secrets, validate_imessage_access, validate_import_file,
    };
    use std::path::Path;

    let matcher = LinearSecretMatcher::new();

    // 1. Zero-width/BiDi-split tokens, uppercase BOT token, and expanded assignment keys.
    let (s1, c1) = scrub_bot_secrets("ghp_\u{200B}abcdefghijklmnopqrstuvwxyz1234567890", &matcher);
    assert!(c1 >= 1 && !s1.contains("abcdefghijklmnopqrstuvwxyz"));
    let (s2, c2) = scrub_bot_secrets("BOT123456:ABCDEF1234567890xyz", &matcher);
    assert!(c2 >= 1 && !s2.contains("ABCDEF1234567890"));
    let (s3, c3) = scrub_bot_secrets(
        "password=superSecretPass\nprivate_key=abc12345678",
        &matcher,
    );
    assert!(c3 >= 2 && !s3.contains("superSecretPass") && !s3.contains("abc12345678"));

    // 2. Lowercase PEM header, credential files, and .ssh directory refusal.
    assert!(validate_import_file(Path::new("x.txt"), b"-----begin rsa private key-----").is_err());
    assert!(validate_import_file(Path::new(".git-credentials"), b"https://u:p@h").is_err());
    assert!(validate_import_file(Path::new(".pgpass"), b"h:5432:d:u:p").is_err());
    assert!(validate_import_file(Path::new(".ssh/config"), b"Host *").is_err());

    // 3. BrokerTokenRef rejects non-canonical numeric IPv4, BiDi socket, and Telegram token ref.
    for bad_host in ["2130706433", "0x7f000001", "0177.0.0.1", "127.1"] {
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
    let bidi_sock_ref = BrokerTokenRef {
        broker_socket: PathBuf::from("/run/srx\u{202E}.sock"),
        keychain_ref: "keychain:srx/bot".to_owned(),
        allowed_host: "api.telegram.org".to_owned(),
    };
    assert!(matches!(
        bidi_sock_ref.validate(&matcher),
        Err(BotError::BrokerViolation(_))
    ));
    let tg_ref = BrokerTokenRef {
        broker_socket: PathBuf::from("/run/srx-proxy.sock"),
        keychain_ref: "keychain:bot123456:ABCDEF1234567890xyz".to_owned(),
        allowed_host: "api.telegram.org".to_owned(),
    };
    assert!(matches!(
        tg_ref.validate(&matcher),
        Err(BotError::BrokerViolation(_))
    ));

    // 4. iMessage blocks sms.db, messages.db, traversal, and BiDi paths.
    let im_cfg = IMessageInteropConfig {
        opt_in_enabled: true,
        transport: IMessageTransport::AppleScript,
    };
    for bad_path in [
        "/tmp/sms.db",
        "/tmp/messages.db",
        "/tmp/../etc/passwd",
        "/tmp/a\u{202E}b",
    ] {
        assert!(matches!(
            validate_imessage_access(&im_cfg, Some(Path::new(bad_path)), false),
            Err(BotError::ForbiddenChatDb(_))
        ));
    }

    // 5. AutomationTriggerGate fails closed on invalid egress_tier.
    let store = KernelStore::open_in_memory().unwrap_or_else(|e| panic!("db: {e}"));
    let bad_auto = LocalAutomationRecord {
        automation_id: [0x92; 16],
        repo_root: "/repo".to_owned(),
        cron_expr: "*/5 * * * *".to_owned(),
        prompt_text: "triage".to_owned(),
        autonomy_mode: 1,
        egress_tier: 99,
        enabled: true,
        last_run_ns: None,
        created_ns: 100,
    };
    let mut gate = AutomationTriggerGate::new(0, 10).unwrap_or_else(|e| panic!("gate: {e}"));
    assert!(matches!(
        gate.evaluate_and_record(
            &store,
            &bad_auto,
            EgressTier::InternetRelay,
            "schedule",
            1_000
        ),
        Err(BotError::InvalidInput(_))
    ));

    // 6. Look Around tool cap, sensitive paths, BiDi bot_id, and memory upkeep BiDi redaction.
    let req_tools = LookAroundRequest {
        bot_id: "bot-ok".to_owned(),
        requested_tools: (0..=MAX_LOOK_AROUND_TOOLS)
            .map(|_| "read_file".to_owned())
            .collect(),
        files: Vec::new(),
    };
    assert!(run_look_around(&req_tools, &store, 100).is_err());

    let req_bidi = LookAroundRequest {
        bot_id: "bot\u{202E}id".to_owned(),
        requested_tools: Vec::new(),
        files: Vec::new(),
    };
    assert!(run_look_around(&req_bidi, &store, 100).is_err());

    let req_env = LookAroundRequest {
        bot_id: "bot-ok".to_owned(),
        requested_tools: Vec::new(),
        files: vec![(
            PathBuf::from("/tmp/nonexistent"),
            ".env".to_owned(),
            srx_bots::BotFileOrigin::BotMemory,
        )],
    };
    assert!(run_look_around(&req_env, &store, 100).is_err());

    let mem_res = run_memory_upkeep(
        &[MemoryEntry {
            text: "ghp_\u{200B}abcdefghijklmnopqrstuvwxyz1234567890".to_owned(),
            trust_rank: TrustRank::ToolOutput,
            updated_ns: 10,
        }],
        &MemoryUpkeepConfig::default(),
        &matcher,
    )
    .unwrap_or_else(|e| panic!("upkeep: {e}"));
    assert!(
        !mem_res
            .rendered_markdown
            .contains("abcdefghijklmnopqrstuvwxyz")
    );

    // 7. Webhook nonce and room_id reject BiDi overrides.
    let cfg = WebhookConfig::new(b"secret".to_vec()).unwrap_or_else(|e| panic!("cfg: {e}"));
    let verifier = WebhookVerifier::new(cfg);
    assert!(matches!(
        verifier.compute_signature_hex(1_000, "n\u{202E}1", b"b"),
        Err(BotError::InvalidInput(_))
    ));
    let sk = SigningKey::from_bytes(&[0x78; 32]);
    assert!(matches!(
        sign_room_message(
            &sk,
            Uuid::from_u128(99),
            "room\u{202E}1",
            "bot-a",
            "host-1",
            "hi",
            TrustRank::OperatorSigned,
            100,
        ),
        Err(BotError::InvalidInput(_))
    ));
}
