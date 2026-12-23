//! Offline `srx hub` subcommands for static signed snapshot verification and `UserPinned` checks.

use clap::Subcommand;
use serde::Serialize;
use srx_policy::hub::{HubVerifyOptions, authorize_user_pinned_weight, verify_static_hub_snapshot};
use srx_proto::{
    HUB_MAX_SNAPSHOT_BYTES, HubArtifactClass, TufClientState, TufRootMetadata,
    UserPinnedWeightRequest,
};
use std::collections::BTreeSet;
use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_ROOT_BYTES: usize = 256 * 1024;
const MAX_STATE_BYTES: usize = 64 * 1024;
static STATE_TMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Subcommand)]
pub enum HubAction {
    /// Verify a static signed Sharbh Hub snapshot against a pinned TUF root offline.
    Verify {
        /// Path to the serialized StaticHubSnapshot JSON file (<= 2 MiB).
        #[arg(long)]
        snapshot: PathBuf,
        /// Path to the pinned TufRootMetadata JSON file.
        #[arg(long)]
        root: PathBuf,
        /// Optional path to persist monotonic TufClientState for rollback defense.
        #[arg(long)]
        state: Option<PathBuf>,
        /// Optional Unix epoch seconds override for deterministic verification.
        #[arg(long)]
        now_utc: Option<i64>,
        /// Enable Phase 4 WASI 0.3 plugin manifests (enforces WasiCapabilityProof).
        #[arg(long)]
        allow_wasi_plugins: bool,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Verify and list manifests inside a static signed Sharbh Hub snapshot.
    List {
        /// Path to the serialized StaticHubSnapshot JSON file (<= 2 MiB).
        #[arg(long)]
        snapshot: PathBuf,
        /// Path to the pinned TufRootMetadata JSON file.
        #[arg(long)]
        root: PathBuf,
        /// Optional artifact class filter (model_weight, skill, cedar_policy_pack, theme, eval_smoke_suite, wasi_plugin).
        #[arg(long)]
        class: Option<String>,
        /// Optional Unix epoch seconds override for deterministic verification.
        #[arg(long)]
        now_utc: Option<i64>,
        /// Enable Phase 4 WASI 0.3 plugin manifests (enforces WasiCapabilityProof).
        #[arg(long)]
        allow_wasi_plugins: bool,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Validate a per-invocation UserPinned passive ModelWeight specification.
    PinCheck {
        /// Immutable HTTPS mirror URL ending in .gguf or .safetensors.
        #[arg(long)]
        url: String,
        /// Exact 40-character lowercase hex Git commit OID.
        #[arg(long)]
        commit: String,
        /// Exact 64-character lowercase hex SHA-256 digest of the weight file.
        #[arg(long)]
        sha256: String,
        /// Exact expected byte size of the weight file.
        #[arg(long)]
        bytes: u64,
        /// Closed P-13 SPDX license identifier (e.g. Apache-2.0, MIT, CC-BY-4.0).
        #[arg(long)]
        license: String,
        /// Enforce OrgMdm policy ceiling (blocks UserPinned unsigned weights).
        #[arg(long)]
        org_mdm: bool,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Serialize)]
struct VerifySummary {
    status: &'static str,
    root_version: u64,
    timestamp_version: u64,
    snapshot_version: u64,
    revocation_epoch: u64,
    manifest_count: usize,
    classes: Vec<String>,
}

#[derive(Debug, Serialize)]
struct ManifestRow {
    id: String,
    class: String,
    version: String,
    license_spdx: String,
    byte_size: u64,
    sha256: String,
    mirrors: Vec<String>,
}

#[derive(Debug, Serialize)]
struct PinCheckSummary {
    status: &'static str,
    trust_tier: &'static str,
    policy_trust_rank: &'static str,
    mirror_url: String,
    commit_oid: String,
    sha256: String,
}

fn current_utc_secs() -> i64 {
    let dur = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    i64::try_from(dur.as_secs()).unwrap_or(i64::MAX)
}

fn class_label(class: HubArtifactClass) -> &'static str {
    match class {
        HubArtifactClass::ModelWeight => "model_weight",
        HubArtifactClass::Skill => "skill",
        HubArtifactClass::CedarPolicyPack => "cedar_policy_pack",
        HubArtifactClass::Theme => "theme",
        HubArtifactClass::EvalSmokeSuite => "eval_smoke_suite",
        HubArtifactClass::WasiPlugin => "wasi_plugin",
    }
}

fn parse_artifact_class(raw: &str) -> Result<HubArtifactClass, String> {
    match raw.trim() {
        "model_weight" => Ok(HubArtifactClass::ModelWeight),
        "skill" => Ok(HubArtifactClass::Skill),
        "cedar_policy_pack" => Ok(HubArtifactClass::CedarPolicyPack),
        "theme" => Ok(HubArtifactClass::Theme),
        "eval_smoke_suite" => Ok(HubArtifactClass::EvalSmokeSuite),
        "wasi_plugin" => Ok(HubArtifactClass::WasiPlugin),
        other => Err(format!("unknown artifact class '{other}'")),
    }
}

fn validate_hub_path(path: &Path, label: &str) -> Result<(), String> {
    if path.as_os_str().is_empty()
        || path
            .to_string_lossy()
            .chars()
            .any(crate::audit::is_unsafe_path_char)
        || path.components().any(|c| matches!(c, Component::ParentDir))
    {
        return Err(format!(
            "{label} path is empty, contains control/BiDi characters, or traverses '..'"
        ));
    }
    Ok(())
}

fn read_regular_bounded(path: &Path, max_bytes: usize, label: &str) -> Result<Vec<u8>, String> {
    validate_hub_path(path, label)?;
    let meta = std::fs::symlink_metadata(path)
        .map_err(|e| format!("cannot stat {label} {}: {e}", path.display()))?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(format!("{label} must be a regular non-symlink file"));
    }
    if meta.len() > max_bytes as u64 {
        return Err(format!(
            "{label} size {} exceeds limit {max_bytes}",
            meta.len()
        ));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        opts.custom_flags(crate::audit::unix_o_nofollow() | crate::audit::unix_o_nonblock());
    }
    let file = opts
        .open(path)
        .map_err(|e| format!("cannot open {label} {}: {e}", path.display()))?;
    let opened_meta = file
        .metadata()
        .map_err(|e| format!("cannot stat opened {label} {}: {e}", path.display()))?;
    if !opened_meta.file_type().is_file() {
        return Err(format!("{label} must be a regular non-symlink file"));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        if (opened_meta.dev(), opened_meta.ino()) != (meta.dev(), meta.ino()) {
            return Err(format!("{label} changed during open"));
        }
    }
    let mut out = Vec::new();
    file.take((max_bytes as u64).saturating_add(1))
        .read_to_end(&mut out)
        .map_err(|e| format!("cannot read {label} {}: {e}", path.display()))?;
    if out.len() > max_bytes {
        return Err(format!(
            "{label} size {} exceeds limit {max_bytes}",
            out.len()
        ));
    }
    Ok(out)
}

fn load_client_state(path: Option<&Path>) -> Result<TufClientState, String> {
    let Some(state_path) = path else {
        return Ok(TufClientState::default());
    };
    match std::fs::symlink_metadata(state_path) {
        Ok(_) => {
            let bytes = read_regular_bounded(state_path, MAX_STATE_BYTES, "client state")?;
            serde_json::from_slice(&bytes).map_err(|e| format!("invalid client state JSON: {e}"))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(TufClientState::default()),
        Err(e) => Err(format!("cannot stat client state: {e}")),
    }
}

fn write_client_state_atomic(path: &Path, state: &TufClientState) -> Result<(), String> {
    validate_hub_path(path, "client state")?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let pmeta = std::fs::symlink_metadata(parent)
        .map_err(|e| format!("cannot stat state parent directory: {e}"))?;
    if pmeta.file_type().is_symlink() || !pmeta.file_type().is_dir() {
        return Err("client state parent must be a regular non-symlink directory".to_owned());
    }
    if let Ok(meta) = std::fs::symlink_metadata(path)
        && (meta.file_type().is_symlink() || !meta.file_type().is_file())
    {
        return Err("client state target must not be a symlink or non-regular file".to_owned());
    }
    let seq = STATE_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = parent.join(format!(".srx-hub-state.tmp.{}.{seq}", std::process::id()));
    let bytes =
        serde_json::to_vec_pretty(state).map_err(|e| format!("serialize client state: {e}"))?;
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600)
            .custom_flags(crate::audit::unix_o_nofollow() | crate::audit::unix_o_nonblock());
    }
    let write_res: Result<(), String> = (|| {
        let mut f = opts
            .open(&tmp)
            .map_err(|e| format!("create temp state file: {e}"))?;
        f.write_all(&bytes)
            .map_err(|e| format!("write temp state file: {e}"))?;
        f.sync_all()
            .map_err(|e| format!("fsync temp state file: {e}"))?;
        Ok(())
    })();
    if let Err(err) = write_res {
        let _ = std::fs::remove_file(&tmp);
        return Err(err);
    }
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("rename client state: {e}"));
    }
    Ok(())
}

fn verify_from_files(
    snapshot_path: &Path,
    root_path: &Path,
    state_path: Option<&Path>,
    now_utc: Option<i64>,
    allow_wasi_plugins: bool,
) -> Result<srx_policy::hub::VerifiedHubSnapshot, String> {
    let snap_bytes = read_regular_bounded(snapshot_path, HUB_MAX_SNAPSHOT_BYTES, "snapshot")?;
    let root_bytes = read_regular_bounded(root_path, MAX_ROOT_BYTES, "root")?;
    let root: TufRootMetadata =
        serde_json::from_slice(&root_bytes).map_err(|e| format!("invalid TUF root JSON: {e}"))?;
    let state = load_client_state(state_path)?;
    let now = now_utc.unwrap_or_else(current_utc_secs);
    verify_static_hub_snapshot(
        &snap_bytes,
        &root,
        &state,
        now,
        HubVerifyOptions { allow_wasi_plugins },
    )
    .map_err(|e| e.to_string())
}

fn print_json<T: Serialize>(value: &T) -> ExitCode {
    match serde_json::to_string_pretty(value) {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: failed to format JSON: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Dispatches offline `srx hub` subcommands.
pub fn cmd_hub(action: HubAction) -> ExitCode {
    match action {
        HubAction::Verify {
            snapshot,
            root,
            state,
            now_utc,
            allow_wasi_plugins,
            json,
        } => {
            let verified = match verify_from_files(
                &snapshot,
                &root,
                state.as_deref(),
                now_utc,
                allow_wasi_plugins,
            ) {
                Ok(v) => v,
                Err(err) => {
                    eprintln!("error: hub snapshot rejected: {err}");
                    return ExitCode::FAILURE;
                }
            };
            if let Some(ref state_path) = state
                && let Err(err) = write_client_state_atomic(state_path, &verified.next_client_state)
            {
                eprintln!("error: cannot persist hub client state: {err}");
                return ExitCode::FAILURE;
            }
            let classes_set: BTreeSet<&'static str> = verified
                .manifests
                .values()
                .map(|m| class_label(m.manifest.class))
                .collect();
            let summary = VerifySummary {
                status: "verified",
                root_version: verified.root.version,
                timestamp_version: verified.timestamp.version,
                snapshot_version: verified.snapshot.version,
                revocation_epoch: verified.revocation.epoch,
                manifest_count: verified.manifests.len(),
                classes: classes_set.into_iter().map(str::to_owned).collect(),
            };
            if json {
                return print_json(&summary);
            }
            println!(
                "hub snapshot verified: root=v{} timestamp=v{} snapshot=v{} revocation=e{} manifests={}",
                summary.root_version,
                summary.timestamp_version,
                summary.snapshot_version,
                summary.revocation_epoch,
                summary.manifest_count
            );
            ExitCode::SUCCESS
        }
        HubAction::List {
            snapshot,
            root,
            class,
            now_utc,
            allow_wasi_plugins,
            json,
        } => {
            let filter = match class.as_deref() {
                Some(raw) => match parse_artifact_class(raw) {
                    Ok(c) => Some(c),
                    Err(err) => {
                        eprintln!("error: {err}");
                        return ExitCode::FAILURE;
                    }
                },
                None => None,
            };
            let verified =
                match verify_from_files(&snapshot, &root, None, now_utc, allow_wasi_plugins) {
                    Ok(v) => v,
                    Err(err) => {
                        eprintln!("error: hub snapshot rejected: {err}");
                        return ExitCode::FAILURE;
                    }
                };
            let rows: Vec<ManifestRow> = verified
                .manifests
                .values()
                .filter(|m| filter.is_none_or(|c| m.manifest.class == c))
                .map(|m| ManifestRow {
                    id: m.manifest.id.clone(),
                    class: class_label(m.manifest.class).to_owned(),
                    version: m.manifest.version.clone(),
                    license_spdx: m.manifest.license_spdx.clone(),
                    byte_size: m.manifest.byte_size,
                    sha256: m.manifest.sha256.clone(),
                    mirrors: m.manifest.mirrors.iter().map(|l| l.url.clone()).collect(),
                })
                .collect();
            if json {
                return print_json(&rows);
            }
            for row in &rows {
                println!(
                    "{} [{}] v{} {} {}B {}",
                    crate::audit::sanitize_terminal_text(&row.id),
                    row.class,
                    crate::audit::sanitize_terminal_text(&row.version),
                    crate::audit::sanitize_terminal_text(&row.license_spdx),
                    row.byte_size,
                    row.sha256
                );
            }
            ExitCode::SUCCESS
        }
        HubAction::PinCheck {
            url,
            commit,
            sha256,
            bytes,
            license,
            org_mdm,
            json,
        } => {
            let req = UserPinnedWeightRequest {
                mirror_url: url,
                commit_oid: commit,
                expected_sha256: sha256,
                expected_bytes: bytes,
                license_spdx: license,
            };
            match authorize_user_pinned_weight(HubArtifactClass::ModelWeight, &req, org_mdm) {
                Ok(_tier) => {
                    let summary = PinCheckSummary {
                        status: "allowed",
                        trust_tier: "user_pinned",
                        policy_trust_rank: "RepoUnverified",
                        mirror_url: req.mirror_url,
                        commit_oid: req.commit_oid,
                        sha256: req.expected_sha256,
                    };
                    if json {
                        return print_json(&summary);
                    }
                    println!(
                        "user_pinned allowed (policy_trust_rank=RepoUnverified): {}@{}",
                        summary.mirror_url, summary.commit_oid
                    );
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("error: user_pinned rejected: {err}");
                    ExitCode::FAILURE
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hub_cli_parses_classes_and_enforces_pin_check_guards() {
        assert_eq!(
            parse_artifact_class("model_weight").ok(),
            Some(HubArtifactClass::ModelWeight)
        );
        assert_eq!(
            parse_artifact_class("cedar_policy_pack").ok(),
            Some(HubArtifactClass::CedarPolicyPack)
        );
        assert!(parse_artifact_class("unknown").is_err());

        let ok = cmd_hub(HubAction::PinCheck {
            url: "https://huggingface.co/org/repo/resolve/aaaa/model.gguf".to_owned(),
            commit: "a".repeat(40),
            sha256: "b".repeat(64),
            bytes: 4096,
            license: "Apache-2.0".to_owned(),
            org_mdm: false,
            json: true,
        });
        assert_eq!(ok, ExitCode::SUCCESS);

        let mdm = cmd_hub(HubAction::PinCheck {
            url: "https://huggingface.co/org/repo/resolve/aaaa/model.gguf".to_owned(),
            commit: "a".repeat(40),
            sha256: "b".repeat(64),
            bytes: 4096,
            license: "Apache-2.0".to_owned(),
            org_mdm: true,
            json: false,
        });
        assert_eq!(mdm, ExitCode::FAILURE);

        let floating = cmd_hub(HubAction::PinCheck {
            url: "https://huggingface.co/org/repo/resolve/main/model.gguf".to_owned(),
            commit: "main".to_owned(),
            sha256: "b".repeat(64),
            bytes: 4096,
            license: "MIT".to_owned(),
            org_mdm: false,
            json: false,
        });
        assert_eq!(floating, ExitCode::FAILURE);
    }

    #[test]
    fn hub_cli_state_roundtrip_and_bounded_reads() {
        let tmp = std::env::temp_dir().join(format!("srx-hub-cli-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap_or_else(|e| panic!("mkdir: {e}"));

        let state_path = tmp.join("state.json");
        assert_eq!(
            load_client_state(Some(&state_path)).unwrap_or_else(|e| panic!("default state: {e}")),
            TufClientState::default()
        );
        let mut st = TufClientState {
            root_version: 2,
            timestamp_version: 9,
            snapshot_version: 5,
            revocation_epoch: 3,
            targets_versions: Default::default(),
        };
        st.targets_versions.insert(HubArtifactClass::ModelWeight, 4);
        write_client_state_atomic(&state_path, &st).unwrap_or_else(|e| panic!("write state: {e}"));
        assert_eq!(
            load_client_state(Some(&state_path)).unwrap_or_else(|e| panic!("reload state: {e}")),
            st
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::symlink_metadata(&state_path)
                .unwrap_or_else(|e| panic!("stat: {e}"))
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o600);
        }

        let big = tmp.join("big.json");
        std::fs::write(&big, vec![b'x'; 1024]).unwrap_or_else(|e| panic!("write big: {e}"));
        assert!(read_regular_bounded(&big, 512, "big").is_err());

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
