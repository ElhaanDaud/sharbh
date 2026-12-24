#![forbid(unsafe_code)]

//! Pure-Rust CLI commands for content-verified blob and torrent distribution (`ADR-0016`).

use clap::{Subcommand, ValueEnum};
use srx_collab::bencode::validate_torrent_rel_path;
use srx_collab::sanitize_url_for_audit;
use srx_policy::{CedarPolicyEngine, PolicyContext, PolicyRequest, PolicyVerdict};
use srx_proto::{
    ActionRisk, AgentMode, AutonomyMode, BlobArtifactKind, BlobExplainRequest, BlobExplainResponse,
    BlobExportRequest, BlobExportResponse, BlobFetchRequest, BlobFetchResponse, BlobImportRequest,
    BlobPointerManifest, BlobSeedRequest, BlobSeedResponse, BlobStatusRequest, BlobStatusResponse,
    BlobStopRequest, EgressTier, ModelImportRequest, ModelImportResponse, SandboxTier, SessionId,
    SocketPlane, SurfaceKind, TrustRank, rpc_kind,
};
use srx_sys::{CowClone, NativeCowClone, SysError};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

/// Artifact classification selector for `srx blob import --kind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum BlobKindArg {
    Dataset,
    ModelGguf,
    Cache,
    Archive,
}

impl From<BlobKindArg> for BlobArtifactKind {
    fn from(v: BlobKindArg) -> Self {
        match v {
            BlobKindArg::Dataset => Self::Dataset,
            BlobKindArg::ModelGguf => Self::ModelGguf,
            BlobKindArg::Cache => Self::Cache,
            BlobKindArg::Archive => Self::Archive,
        }
    }
}

/// Subcommands under `srx blob`.
#[derive(Debug, Subcommand)]
pub enum BlobCommand {
    /// Import a local regular file into the Sharbh content-addressed blob store.
    Import {
        /// Path to the local regular file to import.
        source: PathBuf,
        /// Logical artifact name for the pointer manifest.
        #[arg(long)]
        name: String,
        /// Artifact kind classification.
        #[arg(long, value_enum, default_value_t = BlobKindArg::Dataset)]
        kind: BlobKindArg,
        /// Mark the manifest as public instead of private.
        #[arg(long)]
        public: bool,
        /// Request an SSHSIG signature on the generated pointer manifest.
        #[arg(long)]
        sign: bool,
        /// Override srxd state directory.
        #[arg(long)]
        state_dir: Option<PathBuf>,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Export a deterministic BEP 52 `.torrent` file from a persisted manifest root.
    Export {
        /// 64-hex BEP 52 manifest root digest.
        name: String,
        /// Destination path for the `.torrent` file.
        #[arg(long)]
        out: PathBuf,
        /// Override srxd state directory.
        #[arg(long)]
        state_dir: Option<PathBuf>,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Fetch a content-verified blob pointer, manifest, or magnet target via srxd.
    Fetch {
        /// Target manifest path, digest, or magnet URI.
        target: String,
        /// Route imported GGUF artifact into `WeightCasStore`.
        #[arg(long)]
        to_model: bool,
        /// Seed verified content after fetch completes.
        #[arg(long)]
        seed_after: bool,
        /// Check out verified CAS files into a local directory via NativeCowClone.
        #[arg(long)]
        out: Option<PathBuf>,
        /// Serialized `iroh::EndpointAddr` JSON for direct peer fetch.
        #[arg(long)]
        peer_addr_json: Option<String>,
        /// Override srxd state directory.
        #[arg(long)]
        state_dir: Option<PathBuf>,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Seed a verified blob manifest via srxd.
    Seed {
        /// Logical artifact name or root digest.
        name: String,
        /// Exit after serving one complete transfer.
        #[arg(long)]
        oneshot: bool,
        /// Idle timeout in seconds before auto-stop.
        #[arg(long, default_value_t = 300)]
        idle_timeout_s: u32,
        /// Override srxd state directory.
        #[arg(long)]
        state_dir: Option<PathBuf>,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// List active blob transfers tracked by srxd.
    Status {
        /// Optional artifact name filter.
        #[arg(long)]
        name: Option<String>,
        /// Override srxd state directory.
        #[arg(long)]
        state_dir: Option<PathBuf>,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Stop an active blob transfer by name or root digest.
    Stop {
        /// Transfer name or root digest.
        id: String,
        /// Override srxd state directory.
        #[arg(long)]
        state_dir: Option<PathBuf>,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Explain Cedar policy evaluation and hint stripping for a blob target.
    Explain {
        /// Target manifest path, digest, or magnet URI.
        target: String,
        /// Override srxd state directory.
        #[arg(long)]
        state_dir: Option<PathBuf>,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
}

fn resolve_state_dir(explicit: Option<PathBuf>) -> PathBuf {
    explicit.unwrap_or_else(crate::default_state_dir)
}

fn now_ns() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_nanos()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

fn print_json_or_text<T: serde::Serialize>(
    value: &T,
    json: bool,
    text_fallback: impl FnOnce() -> String,
) -> ExitCode {
    if json {
        match serde_json::to_string_pretty(value) {
            Ok(rendered) => {
                println!("{rendered}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: failed to serialize output JSON: {e}");
                ExitCode::FAILURE
            }
        }
    } else {
        println!("{}", text_fallback());
        ExitCode::SUCCESS
    }
}

/// Offline fallback for `srx blob explain` when `srxd` is not running.
pub fn explain_offline(target: &str) -> Result<BlobExplainResponse, String> {
    let policy =
        CedarPolicyEngine::new([0u8; 32]).map_err(|e| format!("load baseline policy: {e}"))?;
    let is_public = target.starts_with("magnet:") || target.starts_with("https://");
    let egress_tier = EgressTier::AirgapLocal;
    let ctx = PolicyContext {
        session_id: SessionId([0u8; 16]),
        autonomy_mode: AutonomyMode::PairXp,
        sandbox_tier: SandboxTier::Tier2OsSandbox,
        egress_tier,
        agent_mode: AgentMode::Build,
        tainted_by_untrusted_read: false,
        action_consumes_tainted_input: false,
        target_is_pinned_llm_provider: false,
        source_trust_rank: TrustRank::RepoUnverified,
        action_risk: ActionRisk::ExternalMutation,
        human_approved: false,
        hardware_biometric_verified: false,
        voice_confirmed: false,
        has_verified_tier3_override: false,
        pinned_allowlist_match: false,
        room_shared: false,
        scrubbed_clean: true,
        surface_kind: SurfaceKind::Cli,
        peer_role: "operator".to_owned(),
        peer_verified: false,
        peer_revoked: false,
        target_url_scheme: None,
        target_url_host: None,
        target_url_path: None,
        expected_source_digest: None,
        declassification: None,
    };
    let decision = policy
        .evaluate_with_blob_attrs(
            &PolicyRequest {
                principal_type: "User".to_owned(),
                principal_id: "operator".to_owned(),
                action: "FetchBlob".to_owned(),
                resource_type: "Repo".to_owned(),
                resource_id: sanitize_url_for_audit(target),
                context: ctx,
            },
            is_public,
            now_ns(),
        )
        .map_err(|e| format!("offline policy explain failed: {e}"))?;
    let (allowed, reason) = match decision.verdict {
        PolicyVerdict::Permit => (true, "permitted".to_owned()),
        PolicyVerdict::RequireApproval { advice_reason } => (false, advice_reason),
        PolicyVerdict::RequireDeclassification { rule_id, .. } => (false, rule_id),
        PolicyVerdict::Forbid { rule_id } => (false, rule_id),
    };
    let stripped_hints = if target.starts_with("magnet:") {
        match srx_collab::parse_magnet_v2_uri(target) {
            Ok(parsed) => {
                u32::try_from(parsed.trackers.len().saturating_add(parsed.webseeds.len()))
                    .unwrap_or(u32::MAX)
            }
            Err(e) => {
                return Ok(BlobExplainResponse {
                    target: sanitize_url_for_audit(target),
                    egress_tier,
                    allowed: false,
                    reason: format!("invalid_magnet_v2: {e}"),
                    stripped_hints: 0,
                });
            }
        }
    } else {
        u32::from(target.contains("tr="))
    };
    Ok(BlobExplainResponse {
        target: sanitize_url_for_audit(target),
        egress_tier,
        allowed,
        reason,
        stripped_hints,
    })
}

/// Checks out CAS-stored blob files into `dst_dir` via a symlink-rejecting `NativeCowClone::clone_tree`
/// pass from a temporary materialization directory (`ADR-0016`).
pub fn checkout_cas_files_cow(
    cas_dir: &Path,
    files: &[(String, String)],
    dst_dir: &Path,
) -> Result<usize, SysError> {
    if files.is_empty() {
        return Ok(0);
    }
    let parent = dst_dir.parent().unwrap_or_else(|| Path::new("."));
    let stage_name = format!(
        ".srx-blob-checkout-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    );
    let stage_dir = parent.join(stage_name);
    if stage_dir.exists() {
        fs::remove_dir_all(&stage_dir)
            .map_err(|e| SysError::Io(format!("clear stale checkout stage: {e}")))?;
    }
    fs::create_dir_all(&stage_dir)
        .map_err(|e| SysError::Io(format!("create checkout stage: {e}")))?;

    let result = (|| -> Result<usize, SysError> {
        for (rel_path, digest_hex) in files {
            let clean_rel = validate_torrent_rel_path(rel_path)
                .map_err(|e| SysError::PathTraversal(e.to_string()))?;
            if digest_hex.len() != 64 || !digest_hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(SysError::PathTraversal(
                    "CAS digest must be 64 lowercase hex chars".to_owned(),
                ));
            }
            let src_file = cas_dir.join(digest_hex);
            let meta = fs::symlink_metadata(&src_file)
                .map_err(|e| SysError::Io(format!("stat CAS blob {digest_hex}: {e}")))?;
            if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                return Err(SysError::PathTraversal(
                    "CAS blob must be a regular non-symlink file".to_owned(),
                ));
            }
            let staged_dest = stage_dir.join(&clean_rel);
            if let Some(p) = staged_dest.parent() {
                fs::create_dir_all(p)
                    .map_err(|e| SysError::Io(format!("create stage subdir: {e}")))?;
            }
            fs::copy(&src_file, &staged_dest)
                .map_err(|e| SysError::Io(format!("stage CAS blob {digest_hex}: {e}")))?;
        }
        let stage_str = stage_dir
            .to_str()
            .ok_or_else(|| SysError::PathTraversal("non-UTF-8 stage path".to_owned()))?;
        let dst_str = dst_dir
            .to_str()
            .ok_or_else(|| SysError::PathTraversal("non-UTF-8 destination path".to_owned()))?;
        NativeCowClone.clone_tree(stage_str, dst_str)?;
        Ok(files.len())
    })();

    let _ = fs::remove_dir_all(&stage_dir);
    result
}

/// Dispatches `srx blob <subcommand>`.
pub fn cmd_blob(cmd: BlobCommand) -> ExitCode {
    #[cfg(not(unix))]
    {
        if let BlobCommand::Explain { target, json, .. } = cmd {
            return match explain_offline(&target) {
                Ok(resp) => print_json_or_text(&resp, json, || {
                    format!(
                        "target={} egress={:?} allowed={} reason={} stripped_hints={}",
                        resp.target,
                        resp.egress_tier,
                        resp.allowed,
                        resp.reason,
                        resp.stripped_hints
                    )
                }),
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            };
        }
        eprintln!("error: srxd blob RPC is currently supported on Unix hosts only");
        ExitCode::FAILURE
    }

    #[cfg(unix)]
    match cmd {
        BlobCommand::Import {
            source,
            name,
            kind,
            public,
            sign,
            state_dir,
            json,
        } => {
            let req = BlobImportRequest {
                source_path: source.to_string_lossy().into_owned(),
                name,
                private: !public,
                artifact_kind: kind.into(),
                sign_sshsig: sign,
            };
            let sdir = resolve_state_dir(state_dir);
            match crate::client::rpc_call_structured::<_, BlobPointerManifest>(
                &sdir,
                SocketPlane::Client,
                rpc_kind::CMD_BLOB_IMPORT,
                &req,
            ) {
                Ok(manifest) => print_json_or_text(&manifest, json, || {
                    format!(
                        "imported {} bytes={} btmh_sha256={} iroh_blake3={}",
                        manifest.name,
                        manifest.total_bytes,
                        manifest.digests.btmh_sha256,
                        manifest.digests.iroh_blake3
                    )
                }),
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        BlobCommand::Export {
            name,
            out,
            state_dir,
            json,
        } => {
            let req = BlobExportRequest {
                name,
                out_path: out.to_string_lossy().into_owned(),
            };
            let sdir = resolve_state_dir(state_dir);
            match crate::client::rpc_call_structured::<_, BlobExportResponse>(
                &sdir,
                SocketPlane::Client,
                rpc_kind::CMD_BLOB_EXPORT,
                &req,
            ) {
                Ok(resp) => print_json_or_text(&resp, json, || {
                    format!(
                        "exported {} ({} bytes, btmh_sha256={})",
                        resp.out_path, resp.bytes, resp.btmh_sha256
                    )
                }),
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        BlobCommand::Fetch {
            target,
            to_model,
            seed_after,
            out,
            peer_addr_json,
            state_dir,
            json,
        } => {
            let req = BlobFetchRequest {
                target,
                to_model,
                seed_after,
                approval_receipt_id: None,
                peer_addr_json,
                manifest: None,
            };
            let sdir = resolve_state_dir(state_dir);
            let resp = match crate::client::rpc_call_structured::<_, BlobFetchResponse>(
                &sdir,
                SocketPlane::Client,
                rpc_kind::CMD_BLOB_FETCH,
                &req,
            ) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            if to_model && let Some(staged_path) = resp.staged_model_path.clone() {
                let model_req = ModelImportRequest {
                    source_path: staged_path.clone(),
                    move_from_staging: Some(staged_path),
                };
                if let Err(e) = crate::client::rpc_call_structured::<_, ModelImportResponse>(
                    &sdir,
                    SocketPlane::Client,
                    rpc_kind::CMD_LLM_MODEL_IMPORT,
                    &model_req,
                ) {
                    eprintln!("error: failed to promote staged GGUF into WeightCasStore: {e}");
                    return ExitCode::FAILURE;
                }
            }
            if let Some(dst_dir) = out {
                let pairs: Vec<(String, String)> = resp
                    .files
                    .iter()
                    .map(|f| (f.rel_path.clone(), f.cas_digest.clone()))
                    .collect();
                if let Err(e) = checkout_cas_files_cow(Path::new(&resp.cas_dir), &pairs, &dst_dir) {
                    eprintln!("error: CoW checkout failed: {e}");
                    return ExitCode::FAILURE;
                }
            }
            print_json_or_text(&resp, json, || {
                format!(
                    "fetched {} ({} files, btmh_sha256={})",
                    resp.manifest.name,
                    resp.files.len(),
                    resp.manifest.digests.btmh_sha256
                )
            })
        }
        BlobCommand::Seed {
            name,
            oneshot,
            idle_timeout_s,
            state_dir,
            json,
        } => {
            let req = BlobSeedRequest {
                name,
                oneshot,
                idle_timeout_s,
            };
            let sdir = resolve_state_dir(state_dir);
            match crate::client::rpc_call_structured::<_, BlobSeedResponse>(
                &sdir,
                SocketPlane::Client,
                rpc_kind::CMD_BLOB_SEED,
                &req,
            ) {
                Ok(resp) => print_json_or_text(&resp, json, || {
                    format!(
                        "seeding {} pid={} addr={}",
                        resp.root_digest, resp.pid, resp.endpoint_addr_json
                    )
                }),
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        BlobCommand::Status {
            name,
            state_dir,
            json,
        } => {
            let req = BlobStatusRequest { name };
            let sdir = resolve_state_dir(state_dir);
            match crate::client::rpc_call_structured::<_, BlobStatusResponse>(
                &sdir,
                SocketPlane::Client,
                rpc_kind::CMD_BLOB_STATUS,
                &req,
            ) {
                Ok(resp) => print_json_or_text(&resp, json, || {
                    if resp.active.is_empty() {
                        "no active blob transfers".to_owned()
                    } else {
                        resp.active
                            .iter()
                            .map(|s| {
                                format!(
                                    "{} state={:?} {}/{} bytes peers={}",
                                    s.name, s.state, s.bytes_done, s.total_bytes, s.peers
                                )
                            })
                            .collect::<Vec<_>>()
                            .join("\n")
                    }
                }),
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        BlobCommand::Stop {
            id,
            state_dir,
            json,
        } => {
            let req = BlobStopRequest { id };
            let sdir = resolve_state_dir(state_dir);
            match crate::client::rpc_call_structured::<_, serde_json::Value>(
                &sdir,
                SocketPlane::Client,
                rpc_kind::CMD_BLOB_STOP,
                &req,
            ) {
                Ok(val) => print_json_or_text(&val, json, || "stopped".to_owned()),
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        BlobCommand::Explain {
            target,
            state_dir,
            json,
        } => {
            let req = BlobExplainRequest {
                target: target.clone(),
            };
            let sdir = resolve_state_dir(state_dir);
            let resp = match crate::client::rpc_call_structured::<_, BlobExplainResponse>(
                &sdir,
                SocketPlane::Client,
                rpc_kind::CMD_BLOB_EXPLAIN,
                &req,
            ) {
                Ok(r) => r,
                Err(rpc_err) if rpc_err.code.is_none() => match explain_offline(&target) {
                    Ok(r) => r,
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                },
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            print_json_or_text(&resp, json, || {
                format!(
                    "target={} egress={:?} allowed={} reason={} stripped_hints={}",
                    resp.target, resp.egress_tier, resp.allowed, resp.reason, resp.stripped_hints
                )
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Cli;
    use clap::Parser;

    #[test]
    fn blob_cli_parses_all_subcommands() {
        let import = Cli::try_parse_from([
            "srx",
            "blob",
            "import",
            "data.bin",
            "--name",
            "eval-set",
            "--kind",
            "model-gguf",
            "--json",
        ]);
        assert!(import.is_ok());

        let export = Cli::try_parse_from([
            "srx",
            "blob",
            "export",
            &"aa".repeat(32),
            "--out",
            "out.torrent",
        ]);
        assert!(export.is_ok());

        let fetch = Cli::try_parse_from([
            "srx",
            "blob",
            "fetch",
            "eval-set",
            "--to-model",
            "--seed-after",
            "--out",
            "checkout-dir",
            "--peer-addr-json",
            "{}",
        ]);
        assert!(fetch.is_ok());

        let seed = Cli::try_parse_from([
            "srx",
            "blob",
            "seed",
            "eval-set",
            "--oneshot",
            "--idle-timeout-s",
            "60",
        ]);
        assert!(seed.is_ok());

        assert!(Cli::try_parse_from(["srx", "blob", "status"]).is_ok());
        assert!(Cli::try_parse_from(["srx", "blob", "stop", "eval-set"]).is_ok());
        assert!(
            Cli::try_parse_from([
                "srx",
                "blob",
                "explain",
                "magnet:?xt=urn:btmh:1220aa&tr=https://t.example/a?tok=secret"
            ])
            .is_ok()
        );
    }

    #[test]
    fn checkout_cas_files_cow_clones_and_rejects_traversal() {
        let root = std::env::temp_dir().join(format!(
            "srx-blob-cow-test-{}-{}",
            std::process::id(),
            now_ns()
        ));
        let cas_dir = root.join("cas");
        let dst_dir = root.join("out");
        assert!(fs::create_dir_all(&cas_dir).is_ok());

        let payload = b"sharbh-cow-blob-payload";
        let digest = blake3::hash(payload).to_hex().to_string();
        assert!(fs::write(cas_dir.join(&digest), payload).is_ok());

        let count = checkout_cas_files_cow(
            &cas_dir,
            &[("sub/data.bin".to_owned(), digest.clone())],
            &dst_dir,
        );
        assert!(matches!(count, Ok(1)));
        let read_back = fs::read(dst_dir.join("sub/data.bin"));
        assert!(matches!(read_back, Ok(b) if b == payload));

        let bad =
            checkout_cas_files_cow(&cas_dir, &[("../escape.bin".to_owned(), digest)], &dst_dir);
        assert!(bad.is_err());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn explain_offline_denies_public_magnet_and_strips_tracker_hint() {
        let valid_v2 = format!(
            "magnet:?xt=urn:btmh:1220{}&tr=https://trk.example/announce?token=secret",
            "ab".repeat(32)
        );
        let resp = match explain_offline(&valid_v2) {
            Ok(r) => r,
            Err(e) => panic!("explain_offline failed: {e}"),
        };
        assert_eq!(resp.egress_tier, EgressTier::AirgapLocal);
        assert!(!resp.allowed);
        assert_eq!(resp.stripped_hints, 1);
        assert!(!resp.target.contains("secret"));

        let v1_only = format!("magnet:?xt=urn:btih:{}", "cd".repeat(20));
        let v1_resp = match explain_offline(&v1_only) {
            Ok(r) => r,
            Err(e) => panic!("explain_offline v1 failed: {e}"),
        };
        assert!(!v1_resp.allowed);
        assert!(v1_resp.reason.starts_with("invalid_magnet_v2:"));
    }
}
