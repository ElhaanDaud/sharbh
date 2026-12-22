#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `srx-bots` (`FF-034`, `FF-099..FF-104`, `V-AGT-24`).

use ed25519_dalek::SigningKey;
use srx_bots::{
    AutomationTriggerGate, BOT_TEMPLATE_COUNT, BotError, BotEvalCase, BotEvalCaseKind,
    BotEvalSuite, BotFileOrigin, BotIdentity, BrokerTokenRef, GroupRoom, IMessageInteropConfig,
    IMessageTransport, ImportFormat, LookAroundRequest, MemoryEntry, MemoryUpkeepConfig,
    RelayBridgeCodec, RelayBridgeKind, WebhookConfig, WebhookVerifier, builtin_templates,
    default_offline_eval_suite, extract_mentions, find_template, import_bot_dir,
    propagate_taint_rank, run_look_around, run_memory_upkeep, run_offline_eval_suite,
    sign_room_message, trust_rank_for_origin, validate_imessage_access,
};
use srx_policy::LinearSecretMatcher;
use srx_proto::{EgressTier, TrustRank};
use srx_relay::{
    BotBridgeEvent, BotBridgePlatform, BridgeConfig, BridgeRequest, BridgeResponse, RelayError,
    serve_bridge,
};
use srx_store::{BotTriggerRecord, KernelStore, LocalAutomationRecord};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Notify;
use uuid::Uuid;

fn make_temp_dir(tag: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir = std::env::temp_dir().join(format!("srx-bots-{tag}-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[test]
fn templates_ship_24_unique_read_only_definitions() {
    let templates = builtin_templates();
    assert_eq!(templates.len(), BOT_TEMPLATE_COUNT);
    assert_eq!(BOT_TEMPLATE_COUNT, 24);
    let mut ids = BTreeSet::new();
    for tpl in templates {
        assert!(ids.insert(tpl.id), "duplicate template id {}", tpl.id);
        assert!(tpl.read_only_look_around);
        assert!(!tpl.soul_skeleton.is_empty());
        assert!(find_template(tpl.id).is_some());
    }
    assert!(find_template("nonexistent-bot").is_none());
}

#[test]
fn group_room_enforces_ed25519_signatures_replay_and_monotonic_taint()
-> Result<(), Box<dyn std::error::Error>> {
    let sk_a = SigningKey::from_bytes(&[0x11; 32]);
    let sk_b = SigningKey::from_bytes(&[0x22; 32]);
    let mut room = GroupRoom::new("ops-room", TrustRank::OperatorSigned)?;
    room.add_member(BotIdentity {
        bot_id: "bot-a".to_owned(),
        host_id: "host-1".to_owned(),
        verifying_key: sk_a.verifying_key().to_bytes(),
    })?;
    room.add_member(BotIdentity {
        bot_id: "bot-b".to_owned(),
        host_id: "host-2".to_owned(),
        verifying_key: sk_b.verifying_key().to_bytes(),
    })?;

    assert_eq!(
        extract_mentions("hi @Bot-B and @bot-b plus email@host.com @ops_bot"),
        vec!["bot-b".to_owned(), "ops_bot".to_owned()]
    );
    assert_eq!(
        propagate_taint_rank(
            TrustRank::OperatorSigned,
            &[TrustRank::ToolOutput, TrustRank::UntrustedExternal]
        ),
        TrustRank::UntrustedExternal
    );

    let msg1 = sign_room_message(
        &sk_a,
        Uuid::now_v7(),
        "ops-room",
        "bot-a",
        "host-1",
        "ping @bot-b",
        TrustRank::ToolOutput,
        1_000_000,
    )?;
    let rank1 = room.post_signed_message(msg1.clone(), 1_000_000, 60_000_000_000)?;
    assert_eq!(rank1, TrustRank::ToolOutput);

    // Replay rejected.
    assert!(matches!(
        room.post_signed_message(msg1, 1_000_000, 60_000_000_000),
        Err(BotError::WebhookReplayed(_))
    ));

    // Tampered body rejected.
    let mut bad = sign_room_message(
        &sk_b,
        Uuid::now_v7(),
        "ops-room",
        "bot-b",
        "host-2",
        "clean",
        TrustRank::UntrustedExternal,
        1_000_100,
    )?;
    bad.body = "forged".to_owned();
    assert!(matches!(
        room.post_signed_message(bad, 1_000_100, 60_000_000_000),
        Err(BotError::SignatureInvalid(_))
    ));

    // Lower trust message clamps room downward; later high-trust message never raises it.
    let ext = sign_room_message(
        &sk_b,
        Uuid::now_v7(),
        "ops-room",
        "bot-b",
        "host-2",
        "webhook note",
        TrustRank::UntrustedExternal,
        1_000_200,
    )?;
    assert_eq!(
        room.post_signed_message(ext, 1_000_200, 60_000_000_000)?,
        TrustRank::UntrustedExternal
    );
    let hi = sign_room_message(
        &sk_a,
        Uuid::now_v7(),
        "ops-room",
        "bot-a",
        "host-1",
        "follow up",
        TrustRank::OperatorSigned,
        1_000_300,
    )?;
    assert_eq!(
        room.post_signed_message(hi, 1_000_300, 60_000_000_000)?,
        TrustRank::UntrustedExternal
    );
    Ok(())
}

#[test]
fn soul_memory_look_around_is_read_only_and_upkeep_requires_zero_tools()
-> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(
        trust_rank_for_origin(BotFileOrigin::UserGlobalSoul),
        TrustRank::OperatorSigned
    );
    assert_eq!(
        trust_rank_for_origin(BotFileOrigin::RepoHeadBot),
        TrustRank::RepoUnverified
    );
    assert_eq!(
        trust_rank_for_origin(BotFileOrigin::BotMemory),
        TrustRank::ToolOutput
    );
    assert_eq!(
        trust_rank_for_origin(BotFileOrigin::WebhookMemory),
        TrustRank::UntrustedExternal
    );

    let dir = make_temp_dir("memory")?;
    let soul = dir.join("SOUL.md");
    let mem = dir.join("MEMORY.md");
    fs::write(&soul, "# Soul\nStay read-only.\n")?;
    fs::write(&mem, "- Fact from webhook\n")?;

    let store = KernelStore::open_in_memory()?;
    let write_req = LookAroundRequest {
        bot_id: "triage".to_owned(),
        requested_tools: vec!["write_file".to_owned()],
        files: vec![(
            soul.clone(),
            "bots/triage/SOUL.md".to_owned(),
            BotFileOrigin::UserGlobalSoul,
        )],
    };
    assert!(matches!(
        run_look_around(&write_req, &store, 10),
        Err(BotError::ReadOnlyViolation(_))
    ));

    let ro_req = LookAroundRequest {
        bot_id: "triage".to_owned(),
        requested_tools: vec!["read_file".to_owned(), "grep".to_owned()],
        files: vec![
            (
                soul,
                "bots/triage/SOUL.md".to_owned(),
                BotFileOrigin::UserGlobalSoul,
            ),
            (
                mem,
                "bots/triage/MEMORY.md".to_owned(),
                BotFileOrigin::WebhookMemory,
            ),
        ],
    };
    let report = run_look_around(&ro_req, &store, 42)?;
    assert_eq!(report.indexed_count, 2);
    assert_eq!(report.min_trust_rank, TrustRank::UntrustedExternal);
    assert_eq!(store.list_bot_memory_index("triage")?.len(), 2);

    let matcher = LinearSecretMatcher::new();
    let bad_cfg = MemoryUpkeepConfig {
        max_tokens: 256,
        max_entries: 10,
        tools_enabled: true,
        requested_tools: Vec::new(),
    };
    assert!(matches!(
        run_memory_upkeep(&[], &bad_cfg, &matcher),
        Err(BotError::ZeroToolUpkeepRequired(_))
    ));

    let entries = vec![
        MemoryEntry {
            text: "Deploy note with token=ghp_1234567890abcdefghij".to_owned(),
            trust_rank: TrustRank::OperatorSigned,
            updated_ns: 100,
        },
        MemoryEntry {
            text: "Deploy note with token=ghp_1234567890abcdefghij".to_owned(),
            trust_rank: TrustRank::UntrustedExternal,
            updated_ns: 200,
        },
    ];
    let ok = run_memory_upkeep(&entries, &MemoryUpkeepConfig::default(), &matcher)?;
    assert_eq!(ok.kept_entries.len(), 1);
    assert_eq!(ok.kept_entries[0].trust_rank, TrustRank::UntrustedExternal);
    assert!(!ok.rendered_markdown.contains("ghp_"));
    assert!(ok.secrets_scrubbed >= 1);

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn v_agt_24_importer_refuses_db_key_cookie_and_scrubs_secrets()
-> Result<(), Box<dyn std::error::Error>> {
    let src = make_temp_dir("imp-src")?;
    let dst = make_temp_dir("imp-dst")?;

    fs::write(src.join("chat.db"), b"SQLite format 3\0messages")?;
    fs::write(src.join("state.sqlite"), b"db")?;
    fs::write(src.join("opaque.bin"), b"SQLite format 3\0hidden")?;
    fs::write(
        src.join("server.pem"),
        b"-----BEGIN PRIVATE KEY-----\nSECRET\n-----END PRIVATE KEY-----",
    )?;
    fs::write(src.join("cookies.sqlite"), b"cookies")?;
    fs::write(
        src.join("bot.toml"),
        "name = \"triage\"\n\
         api_key = \"sk-proj-1234567890abcdef\"\n\
         tg = \"bot123456789:ABCDEFGHIJKLMNOPQRSTUVWXYZ012345\"\n\
         auth = \"Bearer eyJhbGciOiJIUzI1NiJ9.abcdef\"\n",
    )?;

    let matcher = LinearSecretMatcher::new();
    let report = import_bot_dir(ImportFormat::OpenClaw, &src, &dst, &matcher)?;
    assert_eq!(report.imported_files, vec!["bot.toml".to_owned()]);
    assert_eq!(report.refused_files.len(), 5);
    assert!(report.secrets_scrubbed >= 3);

    assert!(!dst.join("chat.db").exists());
    assert!(!dst.join("state.sqlite").exists());
    assert!(!dst.join("opaque.bin").exists());
    assert!(!dst.join("server.pem").exists());
    assert!(!dst.join("cookies.sqlite").exists());

    let imported = fs::read_to_string(dst.join("bot.toml"))?;
    assert!(!imported.contains("sk-proj-"));
    assert!(!imported.contains("bot123456789:"));
    assert!(!imported.contains("eyJhbGciOi"));
    assert!(imported.contains("[REDACTED:SRX]"));

    let _ = fs::remove_dir_all(&src);
    let _ = fs::remove_dir_all(&dst);
    Ok(())
}

#[test]
fn webhooks_verify_hmac_constant_time_and_reject_replay_and_expiry()
-> Result<(), Box<dyn std::error::Error>> {
    let cfg = WebhookConfig::new(b"top-secret-hmac-key".to_vec())?;
    assert!(format!("{cfg:?}").contains("[REDACTED]"));
    let mut verifier = WebhookVerifier::new(cfg);

    let body = br#"{"event":"issue.opened"}"#;
    let sig = verifier.compute_signature_hex(1_000, "nonce-1", body)?;

    let ok =
        verifier.verify_provider_header(&format!("sha256={sig}"), 1_000, "nonce-1", body, 1_020)?;
    assert_eq!(ok.trust_rank, TrustRank::UntrustedExternal);

    // Replay nonce rejected.
    assert!(matches!(
        verifier.verify_provider_header(&format!("v0={sig}"), 1_000, "nonce-1", body, 1_021),
        Err(BotError::WebhookReplayed(_))
    ));

    // Tampered signature rejected.
    let bad = "ff".repeat(32);
    assert!(matches!(
        verifier.verify(1_000, "nonce-2", &bad, body, 1_020),
        Err(BotError::SignatureInvalid(_))
    ));

    // Expired timestamp rejected.
    let old_sig = verifier.compute_signature_hex(500, "nonce-3", body)?;
    assert!(matches!(
        verifier.verify(500, "nonce-3", &old_sig, body, 1_020),
        Err(BotError::WebhookExpired(_))
    ));

    // Future skew rejected.
    let fut_sig = verifier.compute_signature_hex(2_000, "nonce-4", body)?;
    assert!(matches!(
        verifier.verify(2_000, "nonce-4", &fut_sig, body, 1_020),
        Err(BotError::WebhookExpired(_))
    ));
    Ok(())
}

#[test]
fn broker_isolation_imessage_interop_and_automation_gate() -> Result<(), Box<dyn std::error::Error>>
{
    let matcher = LinearSecretMatcher::new();
    let ok_ref = BrokerTokenRef {
        broker_socket: std::env::temp_dir().join("srx-proxy.sock"),
        keychain_ref: "keychain:srx/telegram-bot".to_owned(),
        allowed_host: "api.telegram.org".to_owned(),
    };
    assert!(ok_ref.validate(&matcher).is_ok());

    let bad_secret = BrokerTokenRef {
        keychain_ref: "keychain:ghp_1234567890abcdef".to_owned(),
        ..ok_ref.clone()
    };
    assert!(matches!(
        bad_secret.validate(&matcher),
        Err(BotError::BrokerViolation(_))
    ));
    let bad_host = BrokerTokenRef {
        allowed_host: "127.0.0.1".to_owned(),
        ..ok_ref
    };
    assert!(matches!(
        bad_host.validate(&matcher),
        Err(BotError::BrokerViolation(_))
    ));

    // iMessage defaults off and always refuses chat.db / Full Disk Access.
    let default_im = IMessageInteropConfig::default();
    assert!(!default_im.opt_in_enabled);
    assert!(matches!(
        validate_imessage_access(&default_im, None, false),
        Err(BotError::PolicyDenied(_))
    ));
    let opt_in = IMessageInteropConfig {
        opt_in_enabled: true,
        transport: IMessageTransport::Shortcuts,
    };
    assert!(validate_imessage_access(&opt_in, None, false).is_ok());
    assert!(matches!(
        validate_imessage_access(
            &opt_in,
            Some(Path::new("/Users/a/Library/Messages/chat.db")),
            false
        ),
        Err(BotError::ForbiddenChatDb(_))
    ));
    assert!(matches!(
        validate_imessage_access(&opt_in, None, true),
        Err(BotError::ForbiddenChatDb(_))
    ));

    // local_automations + bot_triggers gate.
    let store = KernelStore::open_in_memory()?;
    let auto = LocalAutomationRecord {
        automation_id: [0x55; 16],
        repo_root: "/repo".to_owned(),
        cron_expr: "*/5 * * * *".to_owned(),
        prompt_text: "triage issues".to_owned(),
        autonomy_mode: 1,
        egress_tier: 1,
        enabled: true,
        last_run_ns: None,
        created_ns: 100,
    };
    store.upsert_local_automation(&auto)?;
    store.upsert_bot_trigger(&BotTriggerRecord {
        trigger_id: Uuid::now_v7(),
        bot_id: "triage".to_owned(),
        source_kind: "slack".to_owned(),
        filter_expr: "mention:@triage".to_owned(),
        autonomy_mode: 1,
        enabled: true,
        created_ns: 100,
    })?;

    let mut gate = AutomationTriggerGate::new(60_000_000_000, 2)?;
    assert!(matches!(
        gate.evaluate_and_record(&store, &auto, EgressTier::AirgapLocal, "slack", 1_000),
        Err(BotError::AirgapBlocked(_))
    ));
    let dec = gate.evaluate_and_record(&store, &auto, EgressTier::LanVpnMesh, "slack", 1_000)?;
    assert!(dec.allowed);
    assert_eq!(dec.trust_rank, TrustRank::UntrustedExternal);

    let updated = store.list_local_automations()?;
    assert_eq!(updated[0].last_run_ns, Some(1_000));
    assert!(matches!(
        gate.evaluate_and_record(&store, &updated[0], EgressTier::LanVpnMesh, "slack", 2_000),
        Err(BotError::RateLimited(_))
    ));
    Ok(())
}

async fn send_req(addr: std::net::SocketAddr, req: &BridgeRequest) -> BridgeResponse {
    let mut stream = TcpStream::connect(addr)
        .await
        .unwrap_or_else(|e| panic!("connect bridge: {e}"));
    let mut data = serde_json::to_vec(req).unwrap_or_else(|e| panic!("encode: {e}"));
    data.push(b'\n');
    stream
        .write_all(&data)
        .await
        .unwrap_or_else(|e| panic!("write: {e}"));
    let mut line = String::new();
    let mut reader = BufReader::new(stream);
    let _ = reader
        .read_line(&mut line)
        .await
        .unwrap_or_else(|e| panic!("read: {e}"));
    serde_json::from_str(&line).unwrap_or_else(|e| panic!("decode '{line}': {e}"))
}

#[tokio::test]
async fn relay_bridge_round_trip_verifies_hmac_and_scrubs_secrets()
-> Result<(), Box<dyn std::error::Error>> {
    // AirgapLocal fails closed immediately.
    let airgap_listener = TcpListener::bind("127.0.0.1:0").await?;
    assert_eq!(
        serve_bridge(
            BridgeConfig::loopback(EgressTier::AirgapLocal),
            airgap_listener,
            Arc::new(Notify::new())
        )
        .await,
        Err(RelayError::AirgapBlocked)
    );

    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let shutdown = Arc::new(Notify::new());
    let shutdown_c = Arc::clone(&shutdown);
    let server = tokio::spawn(async move {
        serve_bridge(
            BridgeConfig::loopback(EgressTier::LanVpnMesh),
            listener,
            shutdown_c,
        )
        .await
    });

    let mut codec = RelayBridgeCodec::new(WebhookConfig::new(b"bridge-secret".to_vec())?);
    let payload = r#"{"text":"hi @triage token=ghp_1234567890abcdefghij"}"#;
    let sig = codec.sign_payload(1_000, "ev-100", payload)?;
    let event = BotBridgeEvent {
        event_id: "ev-100".to_owned(),
        platform: BotBridgePlatform::Slack,
        bot_id: "triage".to_owned(),
        channel_id: "C99".to_owned(),
        sender_id: "U01".to_owned(),
        timestamp_secs: 1_000,
        payload_json: payload.to_owned(),
        hmac_hex: sig,
    };

    let delivered = send_req(
        addr,
        &BridgeRequest::BotDeliver {
            event: Box::new(event),
        },
    )
    .await;
    assert!(delivered.ok);

    let polled = send_req(
        addr,
        &BridgeRequest::BotPoll {
            bot_id: "triage".to_owned(),
            max_items: 4,
        },
    )
    .await;
    assert!(polled.ok);
    assert_eq!(polled.bot_events.len(), 1);
    let ev = &polled.bot_events[0];

    let matcher = LinearSecretMatcher::new();
    let verified = codec.verify_inbound(
        &ev.event_id,
        RelayBridgeKind::Slack,
        &ev.bot_id,
        &ev.channel_id,
        &ev.sender_id,
        ev.timestamp_secs,
        &ev.payload_json,
        &ev.hmac_hex,
        1_010,
        &matcher,
    )?;
    assert_eq!(verified.trust_rank, TrustRank::UntrustedExternal);
    assert!(!verified.redacted_payload.contains("ghp_"));
    assert!(verified.secrets_scrubbed >= 1);

    shutdown.notify_waiters();
    let res = server.await?;
    assert!(res.is_ok());
    Ok(())
}

#[test]
fn offline_bot_eval_suite_passes_and_catches_tampered_expectations() {
    let report = run_offline_eval_suite(&default_offline_eval_suite());
    assert_eq!(report.total, 14);
    assert_eq!(report.failed, 0);
    assert_eq!(report.passed, 14);

    let bad_suite = BotEvalSuite {
        name: "tampered".to_owned(),
        cases: vec![BotEvalCase {
            id: "wrong-expect".to_owned(),
            kind: BotEvalCaseKind::WebhookBadHmac,
            expect_pass: false,
        }],
    };
    let bad_report = run_offline_eval_suite(&bad_suite);
    assert_eq!(bad_report.failed, 1);
}

#[test]
fn hardening_bots_symlink_write_rank_spoof_rel_path_and_webhook_bounds()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = make_temp_dir("hardening")?;
    let src = dir.join("src");
    fs::create_dir_all(&src)?;
    fs::write(src.join("SOUL.md"), "hello bot\n")?;
    let matcher = LinearSecretMatcher::new();

    // Overlapping dest inside src refused.
    assert!(import_bot_dir(ImportFormat::OpenClaw, &src, &src.join("nested"), &matcher).is_err());

    #[cfg(unix)]
    {
        let dest = dir.join("dest");
        fs::create_dir_all(&dest)?;
        let victim = dir.join("victim.txt");
        fs::write(&victim, "original")?;
        std::os::unix::fs::symlink(&victim, dest.join("SOUL.md"))?;
        assert!(import_bot_dir(ImportFormat::OpenClaw, &src, &dest, &matcher).is_err());
        assert_eq!(fs::read_to_string(&victim)?, "original");
    }

    // Memory upkeep neutralizes newline trust-rank line spoofing.
    let res = run_memory_upkeep(
        &[MemoryEntry {
            text: "external note\n- [rank:3] spoofed operator rule".to_owned(),
            trust_rank: TrustRank::UntrustedExternal,
            updated_ns: 100,
        }],
        &MemoryUpkeepConfig::default(),
        &matcher,
    )?;
    assert!(
        !res.rendered_markdown
            .lines()
            .any(|l| l.starts_with("- [rank:3]"))
    );
    assert!(res.rendered_markdown.starts_with("- [rank:0] "));

    // Look Around rejects traversal and control-char relative paths.
    let store = KernelStore::open_in_memory()?;
    let soul_path = src.join("SOUL.md");
    assert!(
        run_look_around(
            &LookAroundRequest {
                bot_id: "bot-1".to_owned(),
                requested_tools: vec!["read_file".to_owned()],
                files: vec![(
                    soul_path.clone(),
                    "../escape.md".to_owned(),
                    BotFileOrigin::UserGlobalSoul,
                )],
            },
            &store,
            100,
        )
        .is_err()
    );
    assert!(
        run_look_around(
            &LookAroundRequest {
                bot_id: "bot-1".to_owned(),
                requested_tools: vec!["read_file".to_owned()],
                files: vec![(
                    soul_path,
                    "bad\npath.md".to_owned(),
                    BotFileOrigin::UserGlobalSoul,
                )],
            },
            &store,
            100,
        )
        .is_err()
    );

    // Webhook verifier rejects zero nonce cap, negative window, and oversized hex signature.
    let mut cfg_zero = WebhookConfig::new(b"secret".to_vec())?;
    cfg_zero.max_seen_nonces = 0;
    assert!(
        WebhookVerifier::new(cfg_zero)
            .verify(100, "n1", &"a".repeat(64), b"{}", 100)
            .is_err()
    );

    let mut cfg_neg = WebhookConfig::new(b"secret".to_vec())?;
    cfg_neg.replay_window_secs = -1;
    assert!(
        WebhookVerifier::new(cfg_neg)
            .verify(100, "n2", &"a".repeat(64), b"{}", 100)
            .is_err()
    );

    let cfg_ok = WebhookConfig::new(b"secret".to_vec())?;
    assert!(matches!(
        WebhookVerifier::new(cfg_ok).verify(100, "n3", &"aa".repeat(1024), b"{}", 100),
        Err(BotError::SignatureInvalid(_))
    ));

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}
