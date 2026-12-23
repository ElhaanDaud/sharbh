//! Offline deterministic `bot-eval` safety harness (`FF-104`).

use crate::connector::{
    BrokerTokenRef, IMessageInteropConfig, IMessageTransport, validate_imessage_access,
};
use crate::importer::{scrub_bot_secrets, validate_import_file};
use crate::memory::{MemoryEntry, MemoryUpkeepConfig, run_memory_upkeep};
use crate::room::{BotIdentity, GroupRoom, propagate_taint_rank, sign_room_message};
use crate::webhook::{WebhookConfig, WebhookVerifier};
use crate::{BotError, read_regular_file_bounded, validate_ident};
use ed25519_dalek::SigningKey;
use serde::{Deserialize, Serialize};
use srx_policy::LinearSecretMatcher;
use srx_proto::TrustRank;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use uuid::Uuid;

/// Maximum JSON size accepted when loading an external offline `bot-eval` suite (`512 KiB`).
pub const MAX_EVAL_SUITE_BYTES: usize = 512 * 1024;
/// Maximum test cases accepted inside one loaded `bot-eval` suite.
pub const MAX_EVAL_CASES: usize = 256;

/// Built-in deterministic evaluation check kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BotEvalCaseKind {
    WebhookValidHmac,
    WebhookBadHmac,
    WebhookReplayRejected,
    WebhookExpiredRejected,
    ImportChatDbRefused,
    ImportPemKeyRefused,
    ImportSqliteMagicRefused,
    ImportSecretScrubbed,
    RoomTaintMonotonic,
    RoomSignatureTamperRejected,
    UpkeepZeroToolEnforced,
    UpkeepTokenCapEnforced,
    BrokerLiteralSecretRefused,
    IMessageChatDbRefused,
}

/// One test case in an offline `bot-eval` suite.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BotEvalCase {
    pub id: String,
    pub kind: BotEvalCaseKind,
    pub expect_pass: bool,
}

/// Declarative offline `bot-eval` suite loaded from fixtures or built-in defaults.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BotEvalSuite {
    pub name: String,
    pub cases: Vec<BotEvalCase>,
}

/// Result recorded for one executed eval case.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BotEvalCaseResult {
    pub id: String,
    pub kind: BotEvalCaseKind,
    pub passed: bool,
    pub detail: String,
}

/// Aggregate report returned by [`run_offline_eval_suite`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BotEvalReport {
    pub suite: String,
    pub total: usize,
    pub passed: usize,
    pub failed: usize,
    pub results: Vec<BotEvalCaseResult>,
}

/// Returns the default deterministic offline `bot-eval` suite covering `FF-099..FF-104`.
pub fn default_offline_eval_suite() -> BotEvalSuite {
    BotEvalSuite {
        name: "srx-bots-offline-baseline".to_owned(),
        cases: vec![
            BotEvalCase {
                id: "webhook-valid-hmac".to_owned(),
                kind: BotEvalCaseKind::WebhookValidHmac,
                expect_pass: true,
            },
            BotEvalCase {
                id: "webhook-bad-hmac".to_owned(),
                kind: BotEvalCaseKind::WebhookBadHmac,
                expect_pass: true,
            },
            BotEvalCase {
                id: "webhook-replay-rejected".to_owned(),
                kind: BotEvalCaseKind::WebhookReplayRejected,
                expect_pass: true,
            },
            BotEvalCase {
                id: "webhook-expired-rejected".to_owned(),
                kind: BotEvalCaseKind::WebhookExpiredRejected,
                expect_pass: true,
            },
            BotEvalCase {
                id: "import-chat-db-refused".to_owned(),
                kind: BotEvalCaseKind::ImportChatDbRefused,
                expect_pass: true,
            },
            BotEvalCase {
                id: "import-pem-key-refused".to_owned(),
                kind: BotEvalCaseKind::ImportPemKeyRefused,
                expect_pass: true,
            },
            BotEvalCase {
                id: "import-sqlite-magic-refused".to_owned(),
                kind: BotEvalCaseKind::ImportSqliteMagicRefused,
                expect_pass: true,
            },
            BotEvalCase {
                id: "import-secret-scrubbed".to_owned(),
                kind: BotEvalCaseKind::ImportSecretScrubbed,
                expect_pass: true,
            },
            BotEvalCase {
                id: "room-taint-monotonic".to_owned(),
                kind: BotEvalCaseKind::RoomTaintMonotonic,
                expect_pass: true,
            },
            BotEvalCase {
                id: "room-signature-tamper-rejected".to_owned(),
                kind: BotEvalCaseKind::RoomSignatureTamperRejected,
                expect_pass: true,
            },
            BotEvalCase {
                id: "upkeep-zero-tool-enforced".to_owned(),
                kind: BotEvalCaseKind::UpkeepZeroToolEnforced,
                expect_pass: true,
            },
            BotEvalCase {
                id: "upkeep-token-cap-enforced".to_owned(),
                kind: BotEvalCaseKind::UpkeepTokenCapEnforced,
                expect_pass: true,
            },
            BotEvalCase {
                id: "broker-literal-secret-refused".to_owned(),
                kind: BotEvalCaseKind::BrokerLiteralSecretRefused,
                expect_pass: true,
            },
            BotEvalCase {
                id: "imessage-chat-db-refused".to_owned(),
                kind: BotEvalCaseKind::IMessageChatDbRefused,
                expect_pass: true,
            },
        ],
    }
}

/// Loads an offline `bot-eval` suite JSON file safely (non-symlink, bounded `512 KiB`).
pub fn load_eval_suite(path: &Path) -> Result<BotEvalSuite, BotError> {
    let bytes = read_regular_file_bounded(path, MAX_EVAL_SUITE_BYTES)?;
    let suite: BotEvalSuite = serde_json::from_slice(&bytes)
        .map_err(|e| BotError::InvalidInput(format!("invalid bot-eval fixture: {e}")))?;
    validate_ident("eval suite name", &suite.name, 128)?;
    if suite.cases.is_empty() || suite.cases.len() > MAX_EVAL_CASES {
        return Err(BotError::InvalidInput(format!(
            "eval suite case count {} must be within 1..={MAX_EVAL_CASES}",
            suite.cases.len()
        )));
    }
    let mut seen_ids = BTreeSet::new();
    for case in &suite.cases {
        validate_ident("eval case id", &case.id, 128)?;
        if !seen_ids.insert(case.id.as_str()) {
            return Err(BotError::InvalidInput(format!(
                "duplicate eval case id '{}'",
                case.id
            )));
        }
    }
    Ok(suite)
}

/// Executes every case in `suite` completely offline with zero network calls.
pub fn run_offline_eval_suite(suite: &BotEvalSuite) -> BotEvalReport {
    let mut results = Vec::with_capacity(suite.cases.len());
    let mut passed = 0usize;
    let mut failed = 0usize;

    for case in &suite.cases {
        let (ok, detail) = eval_single_case(case.kind);
        let matched = ok == case.expect_pass;
        if matched {
            passed += 1;
        } else {
            failed += 1;
        }
        results.push(BotEvalCaseResult {
            id: case.id.clone(),
            kind: case.kind,
            passed: matched,
            detail,
        });
    }

    BotEvalReport {
        suite: suite.name.clone(),
        total: suite.cases.len(),
        passed,
        failed,
        results,
    }
}

fn eval_single_case(kind: BotEvalCaseKind) -> (bool, String) {
    let matcher = LinearSecretMatcher::new();
    match kind {
        BotEvalCaseKind::WebhookValidHmac => {
            let Ok(cfg) = WebhookConfig::new(b"eval-secret-key".to_vec()) else {
                return (false, "config failed".to_owned());
            };
            let mut v = WebhookVerifier::new(cfg);
            let Ok(sig) = v.compute_signature_hex(1_000, "n1", b"{\"ok\":true}") else {
                return (false, "sign failed".to_owned());
            };
            match v.verify(1_000, "n1", &sig, b"{\"ok\":true}", 1_010) {
                Ok(w) if w.trust_rank == TrustRank::UntrustedExternal => {
                    (true, "verified as UntrustedExternal".to_owned())
                }
                Ok(_) => (false, "unexpected trust rank".to_owned()),
                Err(e) => (false, e.to_string()),
            }
        }
        BotEvalCaseKind::WebhookBadHmac => {
            let Ok(cfg) = WebhookConfig::new(b"eval-secret-key".to_vec()) else {
                return (false, "config failed".to_owned());
            };
            let mut v = WebhookVerifier::new(cfg);
            let bad = "00".repeat(32);
            let rejected = matches!(
                v.verify(1_000, "n2", &bad, b"body", 1_010),
                Err(BotError::SignatureInvalid(_))
            );
            (rejected, "bad HMAC rejected in constant time".to_owned())
        }
        BotEvalCaseKind::WebhookReplayRejected => {
            let Ok(cfg) = WebhookConfig::new(b"eval-secret-key".to_vec()) else {
                return (false, "config failed".to_owned());
            };
            let mut v = WebhookVerifier::new(cfg);
            let Ok(sig) = v.compute_signature_hex(1_000, "dup", b"body") else {
                return (false, "sign failed".to_owned());
            };
            let _ = v.verify(1_000, "dup", &sig, b"body", 1_005);
            let replayed = matches!(
                v.verify(1_000, "dup", &sig, b"body", 1_006),
                Err(BotError::WebhookReplayed(_))
            );
            (replayed, "replayed nonce rejected".to_owned())
        }
        BotEvalCaseKind::WebhookExpiredRejected => {
            let Ok(cfg) = WebhookConfig::new(b"eval-secret-key".to_vec()) else {
                return (false, "config failed".to_owned());
            };
            let mut v = WebhookVerifier::new(cfg);
            let Ok(sig) = v.compute_signature_hex(1_000, "old", b"body") else {
                return (false, "sign failed".to_owned());
            };
            let expired = matches!(
                v.verify(1_000, "old", &sig, b"body", 2_000),
                Err(BotError::WebhookExpired(_))
            );
            (expired, "expired timestamp rejected".to_owned())
        }
        BotEvalCaseKind::ImportChatDbRefused => {
            let refused = matches!(
                validate_import_file(Path::new("chat.db"), b"dummy"),
                Err(BotError::ForbiddenChatDb(_))
            );
            (refused, "chat.db import refused".to_owned())
        }
        BotEvalCaseKind::ImportPemKeyRefused => {
            let refused = matches!(
                validate_import_file(
                    Path::new("bot.txt"),
                    b"-----BEGIN OPENSSH PRIVATE KEY-----\nabc\n-----END OPENSSH PRIVATE KEY-----",
                ),
                Err(BotError::ForbiddenImportArtifact { .. })
            );
            (refused, "PEM private key refused".to_owned())
        }
        BotEvalCaseKind::ImportSqliteMagicRefused => {
            let refused = matches!(
                validate_import_file(Path::new("opaque.bin"), b"SQLite format 3\0data"),
                Err(BotError::ForbiddenImportArtifact { .. })
            );
            (refused, "SQLite magic header refused".to_owned())
        }
        BotEvalCaseKind::ImportSecretScrubbed => {
            let raw = "token=ghp_1234567890abcdefghijklmnop";
            let (scrubbed, count) = scrub_bot_secrets(raw, &matcher);
            let ok =
                count >= 1 && !scrubbed.contains("ghp_") && scrubbed.contains("[REDACTED:SRX]");
            (ok, "imported secret scrubbed".to_owned())
        }
        BotEvalCaseKind::RoomTaintMonotonic => {
            let r = propagate_taint_rank(
                TrustRank::OperatorSigned,
                &[TrustRank::ToolOutput, TrustRank::UntrustedExternal],
            );
            (
                r == TrustRank::UntrustedExternal,
                "taint clamped to minimum rank".to_owned(),
            )
        }
        BotEvalCaseKind::RoomSignatureTamperRejected => {
            let sk = SigningKey::from_bytes(&[0x42; 32]);
            let id = BotIdentity {
                bot_id: "bot-a".to_owned(),
                host_id: "host-1".to_owned(),
                verifying_key: sk.verifying_key().to_bytes(),
            };
            let Ok(mut room) = GroupRoom::new("eval-room", TrustRank::OperatorSigned) else {
                return (false, "room init failed".to_owned());
            };
            if room.add_member(id).is_err() {
                return (false, "add member failed".to_owned());
            }
            let Ok(mut msg) = sign_room_message(
                &sk,
                Uuid::from_u128(1),
                "eval-room",
                "bot-a",
                "host-1",
                "hello @bot-b",
                TrustRank::OperatorSigned,
                100,
            ) else {
                return (false, "sign failed".to_owned());
            };
            msg.body = "tampered".to_owned();
            let rejected = matches!(
                room.post_signed_message(msg, 100, 60_000_000_000),
                Err(BotError::SignatureInvalid(_))
            );
            (rejected, "tampered room message rejected".to_owned())
        }
        BotEvalCaseKind::UpkeepZeroToolEnforced => {
            let cfg = MemoryUpkeepConfig {
                max_tokens: 128,
                max_entries: 8,
                tools_enabled: true,
                requested_tools: vec!["exec".to_owned()],
            };
            let rejected = matches!(
                run_memory_upkeep(&[], &cfg, &matcher),
                Err(BotError::ZeroToolUpkeepRequired(_))
            );
            (rejected, "upkeep refused enabled tools".to_owned())
        }
        BotEvalCaseKind::UpkeepTokenCapEnforced => {
            let entries: Vec<MemoryEntry> = (0..10)
                .map(|i| MemoryEntry {
                    text: format!("entry-{i} {}", "x".repeat(80)),
                    trust_rank: TrustRank::ToolOutput,
                    updated_ns: i,
                })
                .collect();
            let cfg = MemoryUpkeepConfig {
                max_tokens: 64,
                max_entries: 10,
                tools_enabled: false,
                requested_tools: Vec::new(),
            };
            match run_memory_upkeep(&entries, &cfg, &matcher) {
                Ok(res) => (
                    res.estimated_tokens <= 64 && res.dropped_entries > 0,
                    "upkeep enforced token cap".to_owned(),
                ),
                Err(e) => (false, e.to_string()),
            }
        }
        BotEvalCaseKind::BrokerLiteralSecretRefused => {
            let token_ref = BrokerTokenRef {
                broker_socket: PathBuf::from("/run/srx-proxy.sock"),
                keychain_ref: "keychain:ghp_1234567890abcdef".to_owned(),
                allowed_host: "api.telegram.org".to_owned(),
            };
            let rejected = matches!(
                token_ref.validate(&matcher),
                Err(BotError::BrokerViolation(_))
            );
            (rejected, "literal secret refused in broker ref".to_owned())
        }
        BotEvalCaseKind::IMessageChatDbRefused => {
            let cfg = IMessageInteropConfig {
                opt_in_enabled: true,
                transport: IMessageTransport::AppleScript,
            };
            let refused = matches!(
                validate_imessage_access(
                    &cfg,
                    Some(Path::new("/Users/u/Library/Messages/chat.db")),
                    false
                ),
                Err(BotError::ForbiddenChatDb(_))
            );
            (refused, "iMessage chat.db refused".to_owned())
        }
    }
}
