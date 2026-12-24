#![forbid(unsafe_code)]

//! Pure-Rust CLI for zero-RF air-gap diagnostics and `.srx-depot/` offline bundles (`ADR-0017`).

use clap::Subcommand;
use ed25519_dalek::{Signer, SigningKey};
use sha2::{Digest as _, Sha256};
use srx_policy::{
    ActionRisk, AgentMode, AirgapEvalAttrs, AutonomyMode, CedarPolicyEngine, ContentDigest,
    DeclassificationReceipt, EgressTier, ExportScanClass, HostRadioAdvisory, PolicyContext,
    PolicyRequest, PolicyVerdict, QuarantineLane, SandboxTier, ScrubStatus, SessionId, SurfaceKind,
    TrustRank, is_allowed_hub_spdx,
};
use srx_proto::{AirgapExportReceipt, HubArtifactClass};
use srx_sandbox::{
    HostRadioProbe, StreamingSecretScrubber, has_active_network_route_or_iface,
    probe_host_radio_advisory, run_doctor_probes,
};
use srx_sandbox_sys::pqc::{
    PQC_BUNDLE_DOMAIN, PQC_COMPSIG_SIGN_RAND_BYTES, PQC_COMPSIG_SK_BYTES, PQC_COMPSIG_VK_BYTES,
    PQC_FRONTIER_DOMAIN, compsig_sign, compsig_verify, is_pqc_archive_linked,
};
use srx_store::{ConsumedReceiptRecord, KernelStore, QuarantineImportRecord};
use srx_sys::{
    ConfinedDir, DEPOT_COMPSIG_BYTES, DEPOT_SIG_FILE, DepotInputSpec, DepotManifest,
    DepotSigSigner, DepotSigVerifier, NativeFs, SyncFrontierWaterline, SysError, copy_depot_dir,
    decode_frontier_optical_frames, encode_frontier_optical_frames,
    export_depot_local_with_slice_cap, import_depot_manifest_first, parse_manifest_capped,
    parse_revoked_key_fingerprints,
};
use std::collections::BTreeSet;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

const DEFAULT_EXPORT_TTL_NS: i64 = 7 * 24 * 3600 * 1_000_000_000;
const SCAN_CHUNK_BYTES: usize = 64 * 1024;
const KERNEL_DB_FILE: &str = "srx-kernel.db";
const DEFAULT_FREE_QUOTA_BYTES: u64 = 16 * 1024 * 1024 * 1024;

const AMBIENT_EGRESS_KEYS: &[&str] = &[
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "ALL_PROXY",
    "NO_PROXY",
    "http_proxy",
    "https_proxy",
    "all_proxy",
    "no_proxy",
    "SRX_RELAY_URL",
    "SRX_HUB_URL",
    "SRX_UPDATE_CHECK",
    "SRX_OTLP_ENABLED",
];

/// Subcommands under `srx bundle` (`ADR-0017`; no two-pass `verify` command).
#[derive(Debug, Subcommand)]
pub enum BundleCommand {
    /// Scan inputs, seal a local `.srx-depot/` bundle, and copy to media.
    Export {
        /// Destination `.srx-depot/` directory on target media.
        #[arg(long)]
        out: PathBuf,
        /// Input file path to pack (repeatable).
        #[arg(long = "input", required = true)]
        inputs: Vec<PathBuf>,
        /// Artifact kind for packed inputs (`text`, `diff`, `loro`, `plan`, `sn`, `crate`, `model`, `shulni`, `git`).
        #[arg(long, default_value = "text")]
        kind: String,
        /// SPDX license identifier recorded in `manifest.toml`.
        #[arg(long, default_value = "Apache-2.0")]
        license: String,
        /// Optional monotonic revocation epoch.
        #[arg(long, default_value_t = 1)]
        crl_epoch: u64,
        /// Mark export as consuming tainted input lineage.
        #[arg(long)]
        tainted: bool,
        /// Assert verified OrgMdm override policy for opaque binary export.
        #[arg(long)]
        org_mdm_override: bool,
        /// Path to single-use JSON `AirgapExportReceipt`.
        #[arg(long)]
        receipt: Option<PathBuf>,
        /// Optional explicit bundle identifier (required when matching precomputed receipts).
        #[arg(long)]
        bundle_id: Option<String>,
        /// Optional maximum byte size per split-media slice (`1..=3.5 GiB`).
        #[arg(long)]
        max_slice_bytes: Option<u64>,
        /// Path to 4,064-byte raw `G17.5` signing key file.
        #[arg(long)]
        signing_key: Option<PathBuf>,
        /// Override Sharbh state directory.
        #[arg(long)]
        state_dir: Option<PathBuf>,
        /// Emit JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Parse `manifest.toml` (`<= 256 KiB`) and check `manifest.sig` length without copying slices.
    Inspect {
        /// Source `.srx-depot/` directory.
        #[arg(long = "in")]
        src: PathBuf,
        /// Optional path to 1,984-byte raw `G17.5` verifying key file.
        #[arg(long)]
        verifying_key: Option<PathBuf>,
        /// Emit JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Run single-pass manifest-first import into `0700` quarantine.
    Import {
        /// Source `.srx-depot/` directory.
        #[arg(long = "in")]
        src: PathBuf,
        /// Path to 1,984-byte raw `G17.5` verifying key file.
        #[arg(long)]
        verifying_key: PathBuf,
        /// Minimum accepted revocation epoch.
        #[arg(long, default_value_t = 0)]
        min_crl_epoch: u64,
        /// Treat CRL epoch as fresh (`Fresh` vs `Stale`).
        #[arg(long, default_value_t = true)]
        crl_fresh: bool,
        /// Optional local pre-import `Cargo.lock` path for Lane A checks.
        #[arg(long)]
        local_cargo_lock: Option<PathBuf>,
        /// Optional path to newline-delimited revoked verifying-key SHA-256 fingerprints.
        #[arg(long)]
        revoked_keys: Option<PathBuf>,
        /// Override free disk quota check in bytes.
        #[arg(long, default_value_t = DEFAULT_FREE_QUOTA_BYTES)]
        quota_bytes: u64,
        /// Override Sharbh state directory.
        #[arg(long)]
        state_dir: Option<PathBuf>,
        /// Emit JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Promote a verified quarantine import to a destination directory.
    Promote {
        /// Quarantine import identifier.
        import_id: String,
        /// Destination directory path.
        #[arg(long)]
        to: PathBuf,
        /// Confirm explicit human approval for Lane B or Lane C promotion.
        #[arg(long)]
        human_approved: bool,
        /// Override Sharbh state directory.
        #[arg(long)]
        state_dir: Option<PathBuf>,
        /// Emit JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Delete a staged quarantine import and mark it `Discarded`.
    Discard {
        /// Quarantine import identifier.
        import_id: String,
        /// Override Sharbh state directory.
        #[arg(long)]
        state_dir: Option<PathBuf>,
        /// Emit JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Export or import optical Base45 QR `SyncFrontier` waterline frames.
    Frontier {
        #[command(subcommand)]
        cmd: FrontierCommand,
    },
}

/// Subcommands under `srx bundle frontier`.
#[derive(Debug, Subcommand)]
pub enum FrontierCommand {
    /// Encode a compact `SyncFrontier` waterline into Base45 QR frames.
    Export {
        /// Workspace identifier (`[A-Za-z0-9._-]`).
        #[arg(long)]
        workspace_id: String,
        /// Repository HEAD commit OID hex (`40` or `64` hex chars).
        #[arg(long)]
        head_oid: String,
        /// CRDT frontier BLAKE3 hex digest (`64` hex chars).
        #[arg(long)]
        crdt_digest: String,
        /// Optional path to 4,064-byte raw `G17.5` signing key file.
        #[arg(long)]
        signing_key: Option<PathBuf>,
        /// Optional path to write newline-delimited QR frame strings.
        #[arg(long)]
        out: Option<PathBuf>,
        /// Emit JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Decode and verify Base45 QR `SyncFrontier` waterline frames.
    Import {
        /// QR frame string (repeatable, order-independent).
        #[arg(long = "frame")]
        frames: Vec<String>,
        /// Optional newline-delimited file containing QR frame strings.
        #[arg(long = "in")]
        input_file: Option<PathBuf>,
        /// Optional path to 1,984-byte raw `G17.5` verifying key file.
        #[arg(long)]
        verifying_key: Option<PathBuf>,
        /// Optional path to newline-delimited revoked verifying-key SHA-256 fingerprints.
        #[arg(long)]
        revoked_keys: Option<PathBuf>,
        /// Fail closed if the waterline is unsigned.
        #[arg(long)]
        require_signature: bool,
        /// Emit JSON output.
        #[arg(long)]
        json: bool,
    },
}

/// Subcommands under `srx depot`.
#[derive(Debug, Subcommand)]
pub enum DepotCommand {
    /// Import a `.srx-depot/` bundle and auto-promote Lane A exact local-pin entries.
    Sync {
        /// Source `.srx-depot/` directory.
        #[arg(long = "in")]
        src: PathBuf,
        /// Destination directory for Lane A auto-promoted artifacts.
        #[arg(long)]
        to: PathBuf,
        /// Path to 1,984-byte raw `G17.5` verifying key file.
        #[arg(long)]
        verifying_key: PathBuf,
        /// Minimum accepted revocation epoch.
        #[arg(long, default_value_t = 0)]
        min_crl_epoch: u64,
        /// Treat CRL epoch as fresh (`Fresh` vs `Stale`).
        #[arg(long, default_value_t = true)]
        crl_fresh: bool,
        /// Local pre-import `Cargo.lock` path for Lane A checks.
        #[arg(long)]
        local_cargo_lock: Option<PathBuf>,
        /// Optional path to newline-delimited revoked verifying-key SHA-256 fingerprints.
        #[arg(long)]
        revoked_keys: Option<PathBuf>,
        /// Override Sharbh state directory.
        #[arg(long)]
        state_dir: Option<PathBuf>,
        /// Emit JSON output.
        #[arg(long)]
        json: bool,
    },
}

/// Inputs collected for deterministic `srx doctor --airgap` evaluation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AirgapDoctorInputs {
    pub active_route_or_iface: bool,
    pub can_enforce_airgap_alone: bool,
    pub advisory_mode: bool,
    pub ambient_egress_keys: Vec<String>,
    pub radio_advisory: HostRadioAdvisory,
}

/// One diagnostic finding emitted by `srx doctor --airgap`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct AirgapDoctorFinding {
    pub rule_id: &'static str,
    pub level: &'static str,
    pub message: String,
}

/// Evaluated exit code and findings for `srx doctor --airgap`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct AirgapDoctorVerdict {
    pub exit_code: u8,
    pub radio_advisory: HostRadioAdvisory,
    pub findings: Vec<AirgapDoctorFinding>,
}

/// Evaluates `srx doctor --airgap` with precedence `13 > 10 > 12 > 11 > 0`.
/// `--advisory` downgrades exit code `10` to SARIF `warning`.
pub fn evaluate_airgap_doctor(inputs: &AirgapDoctorInputs) -> AirgapDoctorVerdict {
    let mut findings = Vec::new();

    if inputs.active_route_or_iface {
        findings.push(AirgapDoctorFinding {
            rule_id: "SRX-AIRGAP-NET-ROUTE",
            level: "error",
            message: "Active non-loopback interface or default IPv4/IPv6 route detected."
                .to_owned(),
        });
    }
    if !inputs.can_enforce_airgap_alone {
        let level = if inputs.advisory_mode {
            "warning"
        } else {
            "error"
        };
        findings.push(AirgapDoctorFinding {
            rule_id: "SRX-AIRGAP-SANDBOX-TIER",
            level,
            message: "Host sandbox cannot enforce strict airgap alone without a microVM."
                .to_owned(),
        });
    }
    if !inputs.ambient_egress_keys.is_empty() {
        findings.push(AirgapDoctorFinding {
            rule_id: "SRX-AIRGAP-AMBIENT-EGRESS",
            level: "error",
            message: format!(
                "Ambient egress configuration keys active: {}.",
                inputs.ambient_egress_keys.join(", ")
            ),
        });
    }
    match inputs.radio_advisory {
        HostRadioAdvisory::Active => findings.push(AirgapDoctorFinding {
            rule_id: "SRX-AIRGAP-RADIO-ACTIVE",
            level: "error",
            message: "Active local RF radio detected.".to_owned(),
        }),
        HostRadioAdvisory::Partial => findings.push(AirgapDoctorFinding {
            rule_id: "SRX-AIRGAP-RADIO-PARTIAL",
            level: "note",
            message: "Platform RF radio visibility is partial on this host.".to_owned(),
        }),
        HostRadioAdvisory::Clear => {}
    }

    let exit_code = if inputs.active_route_or_iface {
        13
    } else if !inputs.can_enforce_airgap_alone && !inputs.advisory_mode {
        10
    } else if !inputs.ambient_egress_keys.is_empty() {
        12
    } else if inputs.radio_advisory == HostRadioAdvisory::Active {
        11
    } else {
        0
    };

    AirgapDoctorVerdict {
        exit_code,
        radio_advisory: inputs.radio_advisory,
        findings,
    }
}

/// Collects active ambient egress environment variable names without returning values.
pub fn collect_ambient_egress_keys() -> Vec<String> {
    let mut keys = Vec::new();
    for &key in AMBIENT_EGRESS_KEYS {
        let Ok(raw) = std::env::var(key) else {
            continue;
        };
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        let active = match key {
            "SRX_UPDATE_CHECK" => !matches!(lower.as_str(), "0" | "false" | "off" | "no"),
            "SRX_OTLP_ENABLED" => matches!(lower.as_str(), "1" | "true" | "on" | "yes"),
            _ => true,
        };
        if active {
            keys.push(key.to_owned());
        }
    }
    keys
}

/// Executes `srx doctor --airgap` with optional `--json`, `--sarif`, and `--advisory`.
pub fn cmd_doctor_airgap(json: bool, sarif: bool, advisory: bool) -> ExitCode {
    let report = run_doctor_probes();
    let radio_advisory = match probe_host_radio_advisory() {
        HostRadioProbe::Clear => HostRadioAdvisory::Clear,
        HostRadioProbe::Active => HostRadioAdvisory::Active,
        HostRadioProbe::Partial => HostRadioAdvisory::Partial,
    };
    let verdict = evaluate_airgap_doctor(&AirgapDoctorInputs {
        active_route_or_iface: has_active_network_route_or_iface(),
        can_enforce_airgap_alone: report.can_enforce_airgap_alone,
        advisory_mode: advisory,
        ambient_egress_keys: collect_ambient_egress_keys(),
        radio_advisory,
    });

    if sarif {
        let results: Vec<serde_json::Value> = verdict
            .findings
            .iter()
            .map(|f| {
                serde_json::json!({
                    "ruleId": f.rule_id,
                    "level": f.level,
                    "message": { "text": f.message }
                })
            })
            .collect();
        let doc = serde_json::json!({
            "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
            "version": "2.1.0",
            "runs": [{
                "tool": { "driver": { "name": "srx", "version": env!("CARGO_PKG_VERSION") } },
                "results": results
            }]
        });
        if let Ok(rendered) = serde_json::to_string_pretty(&doc) {
            println!("{rendered}");
        }
    } else if json {
        if let Ok(rendered) = serde_json::to_string_pretty(&verdict) {
            println!("{rendered}");
        }
    } else {
        println!(
            "Sharbh Air-Gap Doctor exit_code={} radio={:?} findings={}",
            verdict.exit_code,
            verdict.radio_advisory,
            verdict.findings.len()
        );
        for f in &verdict.findings {
            println!("  [{}] {}: {}", f.level, f.rule_id, f.message);
        }
    }

    ExitCode::from(verdict.exit_code)
}

/// Fail-closed `G17.5` signer adapter backed by `srx-sandbox-sys::pqc`.
pub struct PqcCompsigSigner {
    sk: Option<[u8; PQC_COMPSIG_SK_BYTES]>,
}

impl PqcCompsigSigner {
    /// Loads a raw 4,064-byte `G17.5` signing key file.
    pub fn from_file(path: &Path) -> Result<Self, String> {
        let bytes = fs::read(path).map_err(|e| format!("read signing key: {e}"))?;
        let sk: [u8; PQC_COMPSIG_SK_BYTES] = bytes
            .try_into()
            .map_err(|_| format!("signing key must be exactly {PQC_COMPSIG_SK_BYTES} bytes"))?;
        Ok(Self { sk: Some(sk) })
    }
}

impl DepotSigSigner for PqcCompsigSigner {
    fn sign_manifest(&self, manifest_bytes: &[u8]) -> Result<[u8; DEPOT_COMPSIG_BYTES], SysError> {
        let mut rand64 = [0u8; PQC_COMPSIG_SIGN_RAND_BYTES];
        let digest = blake3::hash(manifest_bytes);
        rand64[..32].copy_from_slice(digest.as_bytes());
        let nonce = Uuid::now_v7();
        rand64[32..48].copy_from_slice(nonce.as_bytes());
        match self.sk.as_ref() {
            Some(sk) => compsig_sign(sk, manifest_bytes, PQC_BUNDLE_DOMAIN, &rand64)
                .map_err(|e| SysError::Unsupported(e.to_string())),
            None if is_pqc_archive_linked() => Err(SysError::Unsupported(
                "--signing-key is required when srx-pqc-sys G17.5 archive is linked".to_owned(),
            )),
            None => compsig_sign(
                &[0u8; PQC_COMPSIG_SK_BYTES],
                manifest_bytes,
                PQC_BUNDLE_DOMAIN,
                &rand64,
            )
            .map_err(|e| SysError::Unsupported(e.to_string())),
        }
    }
}

/// Fail-closed `G17.5` verifier adapter backed by `srx-sandbox-sys::pqc`.
pub struct PqcCompsigVerifier {
    vk: [u8; PQC_COMPSIG_VK_BYTES],
}

impl PqcCompsigVerifier {
    /// Loads a raw 1,984-byte `G17.5` verifying key file.
    pub fn from_file(path: &Path) -> Result<Self, String> {
        let bytes = fs::read(path).map_err(|e| format!("read verifying key: {e}"))?;
        let vk: [u8; PQC_COMPSIG_VK_BYTES] = bytes
            .try_into()
            .map_err(|_| format!("verifying key must be exactly {PQC_COMPSIG_VK_BYTES} bytes"))?;
        Ok(Self { vk })
    }

    /// Returns lowercase hex SHA-256 fingerprint of this verifying key.
    pub fn fingerprint_sha256_hex(&self) -> String {
        lower_hex(&Sha256::digest(self.vk))
    }

    /// Fails closed if this key fingerprint appears in the offline revocation list at `path`.
    pub fn ensure_not_revoked(&self, revoked_keys_path: Option<&Path>) -> Result<(), String> {
        let Some(path) = revoked_keys_path else {
            return Ok(());
        };
        let text = fs::read_to_string(path).map_err(|e| format!("read revoked keys list: {e}"))?;
        let revoked = parse_revoked_key_fingerprints(&text).map_err(|e| e.to_string())?;
        let fp = self.fingerprint_sha256_hex();
        if revoked.contains(&fp) {
            return Err(format!(
                "verifying key fingerprint `{fp}` is revoked by offline revocation list"
            ));
        }
        Ok(())
    }
}

impl DepotSigVerifier for PqcCompsigVerifier {
    fn verify_manifest(&self, manifest_bytes: &[u8], sig_bytes: &[u8]) -> Result<(), SysError> {
        let sig: [u8; DEPOT_COMPSIG_BYTES] = sig_bytes.try_into().map_err(|_| {
            SysError::Io(format!("manifest.sig must be {DEPOT_COMPSIG_BYTES} bytes"))
        })?;
        let valid = compsig_verify(&self.vk, manifest_bytes, PQC_BUNDLE_DOMAIN, &sig)
            .map_err(|e| SysError::Unsupported(e.to_string()))?;
        if valid {
            Ok(())
        } else {
            Err(SysError::Io("invalid G17.5 manifest signature".to_owned()))
        }
    }
}

/// Scans input files via `O_NOFOLLOW` and `StreamingSecretScrubber`.
/// Never records or prints matched secret text or prefix hashes.
pub fn scan_files_for_export(files: &[PathBuf]) -> Result<ExportScanClass, String> {
    let nfs = NativeFs;
    let mut saw_opaque = false;
    let mut buf = vec![0u8; SCAN_CHUNK_BYTES];

    for path in files {
        let parent = path.parent().unwrap_or_else(|| Path::new("."));
        let parent = if parent.as_os_str().is_empty() {
            Path::new(".")
        } else {
            parent
        };
        let file_name = path
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or_else(|| format!("invalid filename: {}", path.display()))?;
        let root = ConfinedDir::open(parent).map_err(|e| e.to_string())?;
        let mut file = nfs
            .open_read_nofollow_under(&root, file_name)
            .map_err(|e| e.to_string())?;
        let mut scrubber = StreamingSecretScrubber::new();
        let mut tail_utf8: Vec<u8> = Vec::new();
        let mut file_opaque = false;

        loop {
            let n = file
                .read(&mut buf)
                .map_err(|e| format!("read `{}` failed: {e}", path.display()))?;
            if n == 0 {
                break;
            }
            let chunk = &buf[..n];
            if chunk.contains(&0u8) {
                file_opaque = true;
            } else {
                let mut check = tail_utf8;
                check.extend_from_slice(chunk);
                match std::str::from_utf8(&check) {
                    Ok(_) => tail_utf8 = Vec::new(),
                    Err(err) => {
                        if let Some(bad_len) = err.error_len() {
                            let _ = bad_len;
                            file_opaque = true;
                            tail_utf8 = Vec::new();
                        } else {
                            let valid_up_to = err.valid_up_to();
                            tail_utf8 = check[valid_up_to..].to_vec();
                        }
                    }
                }
            }
            if matches!(scrubber.push_chunk(chunk), ScrubStatus::SecretFound { .. }) {
                return Ok(ExportScanClass::MatchedSecret);
            }
        }
        if !tail_utf8.is_empty() {
            file_opaque = true;
        }
        if file_opaque {
            saw_opaque = true;
        }
    }

    if saw_opaque {
        Ok(ExportScanClass::OpaqueUnscannable)
    } else {
        Ok(ExportScanClass::Clean)
    }
}

/// Strips ANSI CSI/OSC escapes, BiDi overrides, invisible format chars, and unsafe ASCII controls.
pub fn strip_terminal_hazards(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            match chars.peek().copied() {
                Some('[') => {
                    let _ = chars.next();
                    for c in chars.by_ref() {
                        if ('\x40'..='\x7e').contains(&c) {
                            break;
                        }
                    }
                }
                Some(']') => {
                    let _ = chars.next();
                    let mut prev = '\0';
                    for c in chars.by_ref() {
                        if c == '\x07' || (prev == '\x1b' && c == '\\') {
                            break;
                        }
                        prev = c;
                    }
                }
                _ => {}
            }
            continue;
        }
        if matches!(
            ch,
            '\u{061C}'
                | '\u{200E}'
                | '\u{200F}'
                | '\u{202A}'..='\u{202E}'
                | '\u{2066}'..='\u{2069}'
                | '\u{00AD}'
                | '\u{034F}'
                | '\u{200B}'..='\u{200D}'
                | '\u{2060}'..='\u{2065}'
                | '\u{206A}'..='\u{206F}'
                | '\u{FEFF}'
                | '\u{E0000}'..='\u{E007F}'
        ) {
            continue;
        }
        if ch.is_control() && ch != '\n' && ch != '\t' {
            continue;
        }
        out.push(ch);
    }
    out
}

/// Parses 64-hex SHA-256 checksums strictly from a local pre-import `Cargo.lock`.
pub fn parse_local_cargo_lock_checksums(path: &Path) -> Result<BTreeSet<String>, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("read local Cargo.lock: {e}"))?;
    let mut set = BTreeSet::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("checksum = \"")
            && let Some(hex) = rest.strip_suffix('"')
            && hex.len() == 64
            && hex.bytes().all(|b| b.is_ascii_hexdigit())
        {
            set.insert(hex.to_ascii_lowercase());
        }
    }
    Ok(set)
}

fn is_onnx_external_data_path(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with(".onnx.data") || lower.ends_with(".onnx_data") || lower.contains(".onnx.data.")
}

/// Classifies an imported manifest into Lane A, Lane B, or Lane C after checking SPDX allowlist.
pub fn classify_import_lane(
    manifest: &DepotManifest,
    local_lock_checksums: &BTreeSet<String>,
    local_model_pins: &BTreeSet<String>,
    crl_fresh: bool,
) -> Result<QuarantineLane, String> {
    let mut slice_sha_map = std::collections::BTreeMap::new();
    for s in &manifest.slices {
        slice_sha_map.insert(s.name.as_str(), s.sha256_hex.to_ascii_lowercase());
    }

    let mut all_lane_a = crl_fresh && !manifest.entries.is_empty();
    let mut all_lane_b = !manifest.entries.is_empty();

    for entry in &manifest.entries {
        let artifact_class = if entry.kind == "model" {
            HubArtifactClass::ModelWeight
        } else {
            HubArtifactClass::Skill
        };
        if !is_allowed_hub_spdx(&entry.license_spdx, artifact_class) {
            return Err(format!(
                "disallowed SPDX license `{}` for entry `{}`",
                entry.license_spdx, entry.path
            ));
        }

        let Some(slice_sha) = slice_sha_map.get(entry.slice_ref.as_str()) else {
            return Err(format!(
                "entry `{}` references missing slice `{}`",
                entry.path, entry.slice_ref
            ));
        };

        let entry_pinned = match entry.kind.as_str() {
            "crate" => local_lock_checksums.contains(slice_sha),
            "model" => {
                !is_onnx_external_data_path(&entry.path) && local_model_pins.contains(slice_sha)
            }
            "shulni" => local_model_pins.contains(slice_sha),
            _ => false,
        };
        if !entry_pinned {
            all_lane_a = false;
        }
        if !matches!(
            entry.kind.as_str(),
            "text" | "diff" | "loro" | "plan" | "sn"
        ) {
            all_lane_b = false;
        }
    }

    if all_lane_a {
        Ok(QuarantineLane::AutoPinned)
    } else if all_lane_b {
        Ok(QuarantineLane::HumanReview)
    } else {
        Ok(QuarantineLane::Hardened)
    }
}

fn now_ns() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_nanos()).unwrap_or(i64::MAX))
        .unwrap_or(1)
}

fn open_kernel_store(state_dir: &Path) -> Result<KernelStore, String> {
    fs::create_dir_all(state_dir).map_err(|e| format!("create state dir: {e}"))?;
    KernelStore::open(&state_dir.join(KERNEL_DB_FILE)).map_err(|e| format!("open kernel db: {e}"))
}

fn base_policy_ctx(
    egress_tier: EgressTier,
    tainted: bool,
    human_approved: bool,
    scrubbed_clean: bool,
) -> PolicyContext {
    PolicyContext {
        session_id: SessionId([0u8; 16]),
        autonomy_mode: AutonomyMode::PairXp,
        sandbox_tier: SandboxTier::Tier2OsSandbox,
        egress_tier,
        agent_mode: AgentMode::Build,
        tainted_by_untrusted_read: tainted,
        action_consumes_tainted_input: tainted,
        target_is_pinned_llm_provider: false,
        source_trust_rank: TrustRank::VerifiedArtifact,
        action_risk: ActionRisk::ExternalMutation,
        human_approved,
        hardware_biometric_verified: false,
        voice_confirmed: false,
        has_verified_tier3_override: false,
        pinned_allowlist_match: false,
        room_shared: false,
        scrubbed_clean,
        surface_kind: SurfaceKind::Cli,
        peer_role: "operator".to_owned(),
        peer_verified: true,
        peer_revoked: false,
        target_url_scheme: None,
        target_url_host: None,
        target_url_path: None,
        expected_source_digest: None,
        declassification: None,
    }
}

fn build_scoped_declass_receipt(
    sk: &SigningKey,
    digest: ContentDigest,
    scope: &str,
    now: i64,
) -> DeclassificationReceipt {
    let mut receipt = DeclassificationReceipt {
        receipt_id: *Uuid::now_v7().as_bytes(),
        source_digest: digest,
        destination_scope: scope.to_owned(),
        action_risk: ActionRisk::ExternalMutation,
        approved_by: "airgap-export-receipt".to_owned(),
        expires_ns: now.saturating_add(60_000_000_000),
        signature: [0u8; 64],
    };
    let mut hasher = Sha256::new();
    hasher.update(b"srx.declass.v1");
    hasher.update(receipt.receipt_id);
    hasher.update(receipt.source_digest.0);
    hasher.update((receipt.destination_scope.len() as u64).to_le_bytes());
    hasher.update(receipt.destination_scope.as_bytes());
    hasher.update([receipt.action_risk as u8]);
    hasher.update((receipt.approved_by.len() as u64).to_le_bytes());
    hasher.update(receipt.approved_by.as_bytes());
    hasher.update(receipt.expires_ns.to_le_bytes());
    receipt.signature = sk.sign(&hasher.finalize()).to_bytes();
    receipt
}

fn lower_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

/// Export options passed to [`run_bundle_export_with_signer`].
pub struct ExportRequest<'a> {
    pub inputs: &'a [PathBuf],
    pub kind: &'a str,
    pub license_spdx: &'a str,
    pub out_dir: &'a Path,
    pub state_dir: &'a Path,
    pub crl_epoch: u64,
    pub tainted: bool,
    pub org_mdm_override: bool,
    pub receipt_path: Option<&'a Path>,
    pub bundle_id: Option<&'a str>,
    pub max_slice_bytes: Option<u64>,
    pub now_ns: i64,
}

/// Result returned by [`run_bundle_export_with_signer`].
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ExportReport {
    pub bundle_id: String,
    pub scan_class: String,
    pub manifest_commitment_xof48: String,
    pub slices: usize,
    pub receipt_consumed: bool,
}

/// Runs secret scan, Cedar `inv-13a`/`inv-13b` gate, local seal, media copy, and receipt commit.
/// On media copy failure, the single-use receipt is NOT committed to `consumed_receipts`.
pub fn run_bundle_export_with_signer(
    req: &ExportRequest<'_>,
    signer: &dyn DepotSigSigner,
) -> Result<ExportReport, String> {
    let scan_class = scan_files_for_export(req.inputs)?;
    let store = open_kernel_store(req.state_dir)?;

    let receipt = if let Some(rpath) = req.receipt_path {
        let raw = fs::read_to_string(rpath).map_err(|e| format!("read receipt: {e}"))?;
        let parsed: AirgapExportReceipt =
            serde_json::from_str(&raw).map_err(|e| format!("invalid receipt JSON: {e}"))?;
        if !parsed.validate_timing(req.now_ns) {
            return Err("export receipt timing invalid or expired".to_owned());
        }
        if store
            .is_export_receipt_consumed(&parsed.receipt_id)
            .map_err(|e| e.to_string())?
        {
            return Err(format!(
                "export receipt `{}` already consumed",
                parsed.receipt_id
            ));
        }
        Some(parsed)
    } else {
        None
    };

    let bundle_id = match (req.bundle_id, receipt.as_ref()) {
        (Some(id), _) => id.to_owned(),
        (None, Some(r)) => r.receipt_id.clone(),
        (None, None) => Uuid::now_v7().to_string(),
    };
    let (export_created_ns, export_ttl_ns) = match receipt.as_ref() {
        Some(r) => (r.created_unix_ns, r.export_ttl_ns),
        None => (req.now_ns, DEFAULT_EXPORT_TTL_NS),
    };
    let effective_org_mdm =
        req.org_mdm_override && receipt.as_ref().is_some_and(|r| r.org_mdm_authorized);
    let receipt_sk = SigningKey::from_bytes(&[0x51u8; 32]);
    let policy =
        CedarPolicyEngine::new(receipt_sk.verifying_key().to_bytes()).map_err(|e| e.to_string())?;
    let mut ctx = base_policy_ctx(
        EgressTier::AirgapLocal,
        req.tainted,
        receipt.is_some(),
        scan_class == ExportScanClass::Clean,
    );
    if let Some(ref r) = receipt {
        let digest = ContentDigest(Sha256::digest(r.manifest_commitment_xof48).into());
        ctx.expected_source_digest = Some(digest);
        ctx.declassification = Some(build_scoped_declass_receipt(
            &receipt_sk,
            digest,
            &bundle_id,
            req.now_ns,
        ));
    }

    let decision = policy
        .evaluate_with_airgap_attrs(
            &PolicyRequest {
                principal_type: "User".to_owned(),
                principal_id: "operator".to_owned(),
                action: "BundleExport".to_owned(),
                resource_type: "Repo".to_owned(),
                resource_id: bundle_id.clone(),
                context: ctx,
            },
            AirgapEvalAttrs {
                export_scan_class: scan_class,
                lane_a_pinned_match: false,
                org_mdm_override: effective_org_mdm,
                ..AirgapEvalAttrs::default()
            },
            req.now_ns,
        )
        .map_err(|e| e.to_string())?;
    if !matches!(decision.verdict, PolicyVerdict::Permit) {
        return Err(format!(
            "bundle export denied by policy: {:?}",
            decision.verdict
        ));
    }

    let staging_dir = req.state_dir.join("depot-staging").join(&bundle_id);
    let mut specs = Vec::with_capacity(req.inputs.len());
    for input in req.inputs {
        let logical = input
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or_else(|| "input path must have valid UTF-8 filename".to_owned())?;
        specs.push(DepotInputSpec {
            source_path: input.as_path(),
            kind: req.kind,
            logical_path: logical,
            license_spdx: req.license_spdx,
        });
    }
    let receipt_id_ref = receipt.as_ref().map(|r| r.receipt_id.as_str());
    let slice_cap = req
        .max_slice_bytes
        .unwrap_or(srx_sys::DEPOT_MAX_SLICE_BYTES);
    let (manifest, _sig) = export_depot_local_with_slice_cap(
        &specs,
        &staging_dir,
        &bundle_id,
        scan_class.as_cedar_str(),
        req.crl_epoch,
        export_created_ns,
        export_ttl_ns,
        receipt_id_ref,
        slice_cap,
        signer,
    )
    .map_err(|e| e.to_string())?;

    if let Some(ref r) = receipt
        && lower_hex(&r.manifest_commitment_xof48) != manifest.manifest_commitment_xof48
    {
        let _ = fs::remove_dir_all(&staging_dir);
        return Err("receipt manifest_commitment_xof48 does not match sealed bundle".to_owned());
    }

    if let Err(err) = copy_depot_dir(&staging_dir, req.out_dir) {
        let _ = fs::remove_dir_all(&staging_dir);
        return Err(format!("copy sealed bundle to media failed: {err}"));
    }

    let receipt_consumed = if let Some(ref r) = receipt {
        store
            .consume_export_receipt(&ConsumedReceiptRecord {
                receipt_id: r.receipt_id.clone(),
                manifest_commitment_hex: manifest.manifest_commitment_xof48.clone(),
                issuer_key_id: r.issuer_key_id.clone(),
                consumed_unix_ns: req.now_ns,
            })
            .map_err(|e| e.to_string())?;
        true
    } else {
        false
    };

    let _ = fs::remove_dir_all(&staging_dir);
    Ok(ExportReport {
        bundle_id,
        scan_class: scan_class.as_cedar_str().to_owned(),
        manifest_commitment_xof48: manifest.manifest_commitment_xof48,
        slices: manifest.slices.len(),
        receipt_consumed,
    })
}

/// Summary returned by `srx bundle inspect`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct InspectReport {
    pub bundle_id: String,
    pub format_version: u32,
    pub export_scan_class: String,
    pub crl_epoch: u64,
    pub slices: usize,
    pub entries: usize,
    pub sig_bytes: usize,
    pub sig_verified: bool,
}

/// Parses `manifest.toml` (`<= 256 KiB`) and checks `manifest.sig` without copying slices.
pub fn run_bundle_inspect(
    src_dir: &Path,
    verifier: Option<&dyn DepotSigVerifier>,
    now_ns: i64,
) -> Result<InspectReport, String> {
    let root = ConfinedDir::open(src_dir).map_err(|e| e.to_string())?;
    let (manifest_raw, manifest) = parse_manifest_capped(&root).map_err(|e| e.to_string())?;
    let _ = manifest.validate(now_ns).map_err(|e| e.to_string())?;
    let nfs = NativeFs;
    let sig_raw = srx_sys::OsFs::read_capped_under(
        &nfs,
        &root,
        DEPOT_SIG_FILE,
        (DEPOT_COMPSIG_BYTES + 1) as u64,
    )
    .map_err(|e| e.to_string())?;
    if sig_raw.len() != DEPOT_COMPSIG_BYTES {
        return Err(format!(
            "{DEPOT_SIG_FILE} must be exactly {DEPOT_COMPSIG_BYTES} bytes, got {}",
            sig_raw.len()
        ));
    }
    let sig_verified = if let Some(v) = verifier {
        v.verify_manifest(&manifest_raw, &sig_raw)
            .map_err(|e| e.to_string())?;
        true
    } else {
        false
    };
    Ok(InspectReport {
        bundle_id: manifest.bundle_id,
        format_version: manifest.format_version,
        export_scan_class: manifest.export_scan_class,
        crl_epoch: manifest.crl_epoch,
        slices: manifest.slices.len(),
        entries: manifest.entries.len(),
        sig_bytes: sig_raw.len(),
        sig_verified,
    })
}

/// Result returned by [`run_bundle_import_with_verifier`].
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ImportReport {
    pub import_id: String,
    pub bundle_id: String,
    pub lane: u8,
    pub total_bytes: u64,
    pub state: String,
}

/// Runs single-pass manifest-first import into `0700` quarantine and records it in `srx-kernel.db`.
#[allow(clippy::too_many_arguments)]
pub fn run_bundle_import_with_verifier(
    src_dir: &Path,
    state_dir: &Path,
    verifier: &dyn DepotSigVerifier,
    min_crl_epoch: u64,
    crl_fresh: bool,
    local_cargo_lock: Option<&Path>,
    local_model_pins: &BTreeSet<String>,
    quota_bytes: u64,
    now_ns: i64,
) -> Result<ImportReport, String> {
    let store = open_kernel_store(state_dir)?;
    let import_id = Uuid::now_v7().to_string();
    let quarantine_dir = state_dir.join("quarantine").join(&import_id);

    let report = import_depot_manifest_first(
        src_dir,
        &quarantine_dir,
        verifier,
        min_crl_epoch,
        quota_bytes,
        now_ns,
    )
    .map_err(|e| e.to_string())?;

    let q_root = ConfinedDir::open(&quarantine_dir).map_err(|e| e.to_string())?;
    let (_raw, manifest) = parse_manifest_capped(&q_root).map_err(|e| e.to_string())?;
    let lock_pins = match local_cargo_lock {
        Some(p) => parse_local_cargo_lock_checksums(p)?,
        None => BTreeSet::new(),
    };
    let lane = match classify_import_lane(&manifest, &lock_pins, local_model_pins, crl_fresh) {
        Ok(l) => l,
        Err(err) => {
            let _ = fs::remove_dir_all(&quarantine_dir);
            return Err(err);
        }
    };

    store
        .upsert_quarantine_import(&QuarantineImportRecord {
            import_id: import_id.clone(),
            bundle_id: report.bundle_id.clone(),
            lane: lane as u8,
            state: "Verified".to_owned(),
            crl_epoch: report.crl_epoch,
            byte_size: report.total_bytes,
            created_unix_ns: now_ns,
            updated_unix_ns: now_ns,
        })
        .map_err(|e| e.to_string())?;

    Ok(ImportReport {
        import_id,
        bundle_id: report.bundle_id,
        lane: lane as u8,
        total_bytes: report.total_bytes,
        state: "Verified".to_owned(),
    })
}

/// Promotes a verified quarantine import to `dst_dir` after enforcing Cedar `inv-13c`.
pub fn run_bundle_promote(
    import_id: &str,
    dst_dir: &Path,
    state_dir: &Path,
    human_approved: bool,
    now_ns: i64,
) -> Result<(), String> {
    let store = open_kernel_store(state_dir)?;
    let rec = store
        .get_quarantine_import(import_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("unknown quarantine import `{import_id}`"))?;
    if rec.state != "Verified" {
        return Err(format!(
            "cannot promote import `{import_id}` in state `{}`",
            rec.state
        ));
    }

    let lane_a = rec.lane == QuarantineLane::AutoPinned as u8;
    let principal_type = if human_approved { "User" } else { "Agent" };
    let policy = CedarPolicyEngine::new([0u8; 32]).map_err(|e| e.to_string())?;
    let decision = policy
        .evaluate_with_airgap_attrs(
            &PolicyRequest {
                principal_type: principal_type.to_owned(),
                principal_id: "operator".to_owned(),
                action: "BundlePromote".to_owned(),
                resource_type: "Repo".to_owned(),
                resource_id: import_id.to_owned(),
                context: base_policy_ctx(EgressTier::AirgapLocal, false, human_approved, true),
            },
            AirgapEvalAttrs {
                export_scan_class: ExportScanClass::Clean,
                lane_a_pinned_match: lane_a,
                org_mdm_override: false,
                ..AirgapEvalAttrs::default()
            },
            now_ns,
        )
        .map_err(|e| e.to_string())?;
    if !matches!(decision.verdict, PolicyVerdict::Permit) {
        return Err(format!(
            "bundle promote denied by policy: {:?}",
            decision.verdict
        ));
    }

    let q_dir = state_dir.join("quarantine").join(import_id);
    fs::create_dir_all(dst_dir).map_err(|e| format!("create destination dir: {e}"))?;
    let q_slices = q_dir.join("slices");
    if q_slices.is_dir() {
        let q_root = ConfinedDir::open(&q_dir).map_err(|e| e.to_string())?;
        let manifest_opt = parse_manifest_capped(&q_root).ok().map(|(_, m)| m);
        if let Some(manifest) = manifest_opt
            && !manifest.entries.is_empty()
        {
            for entry in &manifest.entries {
                let safe_name = Path::new(&entry.path)
                    .file_name()
                    .and_then(|s| s.to_str())
                    .filter(|s| !s.is_empty() && *s != "." && *s != "..")
                    .ok_or_else(|| format!("unsafe entry destination `{}`", entry.path))?;
                let dst_file = dst_dir.join(safe_name);
                let mut combined = Vec::new();
                let mut slice_names = vec![entry.slice_ref.as_str()];
                slice_names.extend(entry.extra_slices.iter().map(String::as_str));
                for sname in slice_names {
                    let s_path = q_slices.join(sname);
                    let chunk = fs::read(&s_path)
                        .map_err(|e| format!("read quarantine slice `{sname}`: {e}"))?;
                    combined.extend_from_slice(&chunk);
                }
                if rec.lane == QuarantineLane::HumanReview as u8
                    && let Ok(text) = std::str::from_utf8(&combined)
                {
                    let sanitized = strip_terminal_hazards(text);
                    fs::write(&dst_file, sanitized)
                        .map_err(|e| format!("write sanitized file: {e}"))?;
                } else {
                    fs::write(&dst_file, &combined)
                        .map_err(|e| format!("write promoted file: {e}"))?;
                }
            }
        } else {
            for entry in
                fs::read_dir(&q_slices).map_err(|e| format!("read quarantine slices: {e}"))?
            {
                let entry = entry.map_err(|e| format!("read slice entry: {e}"))?;
                let dst_file = dst_dir.join(entry.file_name());
                if rec.lane == QuarantineLane::HumanReview as u8
                    && let Ok(text) = fs::read_to_string(entry.path())
                {
                    let sanitized = strip_terminal_hazards(&text);
                    fs::write(&dst_file, sanitized)
                        .map_err(|e| format!("write sanitized file: {e}"))?;
                } else {
                    fs::copy(entry.path(), &dst_file)
                        .map_err(|e| format!("copy promoted file: {e}"))?;
                }
            }
        }
    }

    store
        .upsert_quarantine_import(&QuarantineImportRecord {
            state: "Promoted".to_owned(),
            updated_unix_ns: now_ns,
            ..rec
        })
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// Removes a staged quarantine import directory and marks the ledger row `Discarded`.
pub fn run_bundle_discard(import_id: &str, state_dir: &Path, now_ns: i64) -> Result<(), String> {
    let store = open_kernel_store(state_dir)?;
    let rec = store
        .get_quarantine_import(import_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("unknown quarantine import `{import_id}`"))?;
    let q_dir = state_dir.join("quarantine").join(import_id);
    if q_dir.exists() {
        fs::remove_dir_all(&q_dir).map_err(|e| format!("remove quarantine dir: {e}"))?;
    }
    store
        .upsert_quarantine_import(&QuarantineImportRecord {
            state: "Discarded".to_owned(),
            updated_unix_ns: now_ns,
            ..rec
        })
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// Imports a `.srx-depot/` bundle and auto-promotes only Lane A exact local-pin imports.
#[allow(clippy::too_many_arguments)]
pub fn run_depot_sync_with_verifier(
    src_dir: &Path,
    dst_dir: &Path,
    state_dir: &Path,
    verifier: &dyn DepotSigVerifier,
    min_crl_epoch: u64,
    crl_fresh: bool,
    local_cargo_lock: Option<&Path>,
    local_model_pins: &BTreeSet<String>,
    now_ns: i64,
) -> Result<ImportReport, String> {
    let mut imported = run_bundle_import_with_verifier(
        src_dir,
        state_dir,
        verifier,
        min_crl_epoch,
        crl_fresh,
        local_cargo_lock,
        local_model_pins,
        DEFAULT_FREE_QUOTA_BYTES,
        now_ns,
    )?;
    if imported.lane == QuarantineLane::AutoPinned as u8 {
        run_bundle_promote(&imported.import_id, dst_dir, state_dir, false, now_ns)?;
        imported.state = "Promoted".to_owned();
    }
    Ok(imported)
}

fn print_output<T: serde::Serialize>(val: &T, json: bool, text: String) -> ExitCode {
    if json {
        match serde_json::to_string_pretty(val) {
            Ok(rendered) => {
                println!("{rendered}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: failed to serialize JSON: {e}");
                ExitCode::FAILURE
            }
        }
    } else {
        println!("{text}");
        ExitCode::SUCCESS
    }
}

/// Dispatches `srx bundle` subcommands.
pub fn cmd_bundle(cmd: BundleCommand) -> ExitCode {
    let now = now_ns();
    match cmd {
        BundleCommand::Export {
            out,
            inputs,
            kind,
            license,
            crl_epoch,
            tainted,
            org_mdm_override,
            receipt,
            bundle_id,
            max_slice_bytes,
            signing_key,
            state_dir,
            json,
        } => {
            let state = state_dir.unwrap_or_else(crate::default_state_dir);
            let signer = match signing_key {
                Some(path) => match PqcCompsigSigner::from_file(&path) {
                    Ok(s) => s,
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                },
                None => PqcCompsigSigner { sk: None },
            };
            match run_bundle_export_with_signer(
                &ExportRequest {
                    inputs: &inputs,
                    kind: &kind,
                    license_spdx: &license,
                    out_dir: &out,
                    state_dir: &state,
                    crl_epoch,
                    tainted,
                    org_mdm_override,
                    receipt_path: receipt.as_deref(),
                    bundle_id: bundle_id.as_deref(),
                    max_slice_bytes,
                    now_ns: now,
                },
                &signer,
            ) {
                Ok(report) => print_output(
                    &report,
                    json,
                    format!(
                        "OK: exported bundle {} ({} slice(s), scan={})",
                        report.bundle_id, report.slices, report.scan_class
                    ),
                ),
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        BundleCommand::Inspect {
            src,
            verifying_key,
            json,
        } => {
            let verifier = match verifying_key {
                Some(path) => match PqcCompsigVerifier::from_file(&path) {
                    Ok(v) => Some(v),
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                },
                None => None,
            };
            let v_ref = verifier.as_ref().map(|v| v as &dyn DepotSigVerifier);
            match run_bundle_inspect(&src, v_ref, now) {
                Ok(report) => print_output(
                    &report,
                    json,
                    format!(
                        "OK: bundle {} v{} slices={} entries={} sig_bytes={} verified={}",
                        report.bundle_id,
                        report.format_version,
                        report.slices,
                        report.entries,
                        report.sig_bytes,
                        report.sig_verified
                    ),
                ),
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        BundleCommand::Import {
            src,
            verifying_key,
            min_crl_epoch,
            crl_fresh,
            local_cargo_lock,
            revoked_keys,
            quota_bytes,
            state_dir,
            json,
        } => {
            let state = state_dir.unwrap_or_else(crate::default_state_dir);
            let verifier = match PqcCompsigVerifier::from_file(&verifying_key) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            if let Err(e) = verifier.ensure_not_revoked(revoked_keys.as_deref()) {
                eprintln!("error: {e}");
                return ExitCode::FAILURE;
            }
            match run_bundle_import_with_verifier(
                &src,
                &state,
                &verifier,
                min_crl_epoch,
                crl_fresh,
                local_cargo_lock.as_deref(),
                &BTreeSet::new(),
                quota_bytes,
                now,
            ) {
                Ok(report) => print_output(
                    &report,
                    json,
                    format!(
                        "OK: imported {} (bundle={}, lane={}, state={})",
                        report.import_id, report.bundle_id, report.lane, report.state
                    ),
                ),
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        BundleCommand::Promote {
            import_id,
            to,
            human_approved,
            state_dir,
            json,
        } => {
            let state = state_dir.unwrap_or_else(crate::default_state_dir);
            match run_bundle_promote(&import_id, &to, &state, human_approved, now) {
                Ok(()) => print_output(
                    &serde_json::json!({ "import_id": import_id, "state": "Promoted" }),
                    json,
                    format!("OK: promoted {import_id} to {}", to.display()),
                ),
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        BundleCommand::Discard {
            import_id,
            state_dir,
            json,
        } => {
            let state = state_dir.unwrap_or_else(crate::default_state_dir);
            match run_bundle_discard(&import_id, &state, now) {
                Ok(()) => print_output(
                    &serde_json::json!({ "import_id": import_id, "state": "Discarded" }),
                    json,
                    format!("OK: discarded {import_id}"),
                ),
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        BundleCommand::Frontier { cmd } => cmd_frontier(cmd),
    }
}

fn decode_hex_fixed<const N: usize>(hex: &str) -> Result<[u8; N], String> {
    if hex.len() != N * 2 {
        return Err(format!("expected {} hex chars, got {}", N * 2, hex.len()));
    }
    let bytes = hex.as_bytes();
    let mut out = [0u8; N];
    for (i, slot) in out.iter_mut().enumerate() {
        let hi = (bytes[i * 2] as char)
            .to_digit(16)
            .ok_or_else(|| "invalid hex digit".to_owned())?;
        let lo = (bytes[i * 2 + 1] as char)
            .to_digit(16)
            .ok_or_else(|| "invalid hex digit".to_owned())?;
        *slot = ((hi << 4) | lo) as u8;
    }
    Ok(out)
}

fn cmd_frontier(cmd: FrontierCommand) -> ExitCode {
    match cmd {
        FrontierCommand::Export {
            workspace_id,
            head_oid,
            crdt_digest,
            signing_key,
            out,
            json,
        } => {
            let created_unix_secs = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let mut waterline = SyncFrontierWaterline {
                version: 1,
                workspace_id,
                repo_head_oid_hex: head_oid.to_ascii_lowercase(),
                crdt_frontier_blake3_hex: crdt_digest.to_ascii_lowercase(),
                created_unix_secs,
                signature_hex: None,
            };
            let canonical = match waterline.canonical_unsigned_bytes() {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            if let Some(sk_path) = signing_key {
                let signer = match PqcCompsigSigner::from_file(&sk_path) {
                    Ok(s) => s,
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                };
                let Some(sk) = signer.sk.as_ref() else {
                    eprintln!("error: missing signing key bytes");
                    return ExitCode::FAILURE;
                };
                let mut rand64 = [0u8; PQC_COMPSIG_SIGN_RAND_BYTES];
                let d = blake3::hash(&canonical);
                rand64[..32].copy_from_slice(d.as_bytes());
                rand64[32..48].copy_from_slice(Uuid::now_v7().as_bytes());
                let sig = match compsig_sign(sk, &canonical, PQC_FRONTIER_DOMAIN, &rand64) {
                    Ok(s) => s,
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                };
                waterline.signature_hex = Some(lower_hex(&sig));
            }
            let frames = match encode_frontier_optical_frames(&waterline) {
                Ok(f) => f,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            if let Some(out_path) = out {
                let joined = format!("{}\n", frames.join("\n"));
                if let Err(e) = fs::write(&out_path, joined) {
                    eprintln!("error: write frontier frames: {e}");
                    return ExitCode::FAILURE;
                }
            }
            let text = frames.join("\n");
            print_output(
                &serde_json::json!({
                    "workspace_id": waterline.workspace_id,
                    "signed": waterline.signature_hex.is_some(),
                    "frame_count": frames.len(),
                    "frames": frames,
                }),
                json,
                text,
            )
        }
        FrontierCommand::Import {
            mut frames,
            input_file,
            verifying_key,
            revoked_keys,
            require_signature,
            json,
        } => {
            if let Some(path) = input_file {
                let content = match fs::read_to_string(&path) {
                    Ok(c) => c,
                    Err(e) => {
                        eprintln!("error: read frontier file: {e}");
                        return ExitCode::FAILURE;
                    }
                };
                for line in content.lines() {
                    let trimmed = line.trim();
                    if !trimmed.is_empty() {
                        frames.push(trimmed.to_owned());
                    }
                }
            }
            let waterline = match decode_frontier_optical_frames(&frames) {
                Ok(w) => w,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let canonical = match waterline.canonical_unsigned_bytes() {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let verified = match (&waterline.signature_hex, verifying_key) {
                (None, None) if !require_signature => false,
                (None, _) => {
                    eprintln!("error: SyncFrontier waterline is unsigned");
                    return ExitCode::FAILURE;
                }
                (Some(_), None) => {
                    eprintln!(
                        "error: --verifying-key is required to verify signed SyncFrontier waterline"
                    );
                    return ExitCode::FAILURE;
                }
                (Some(sig_hex), Some(vk_path)) => {
                    let verifier = match PqcCompsigVerifier::from_file(&vk_path) {
                        Ok(v) => v,
                        Err(e) => {
                            eprintln!("error: {e}");
                            return ExitCode::FAILURE;
                        }
                    };
                    if let Err(e) = verifier.ensure_not_revoked(revoked_keys.as_deref()) {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                    let sig = match decode_hex_fixed::<DEPOT_COMPSIG_BYTES>(sig_hex) {
                        Ok(s) => s,
                        Err(e) => {
                            eprintln!("error: invalid signature hex: {e}");
                            return ExitCode::FAILURE;
                        }
                    };
                    match compsig_verify(&verifier.vk, &canonical, PQC_FRONTIER_DOMAIN, &sig) {
                        Ok(true) => true,
                        Ok(false) => {
                            eprintln!("error: SyncFrontier G17.5 signature verification failed");
                            return ExitCode::FAILURE;
                        }
                        Err(e) => {
                            eprintln!("error: {e}");
                            return ExitCode::FAILURE;
                        }
                    }
                }
            };
            print_output(
                &serde_json::json!({
                    "workspace_id": waterline.workspace_id,
                    "repo_head_oid_hex": waterline.repo_head_oid_hex,
                    "crdt_frontier_blake3_hex": waterline.crdt_frontier_blake3_hex,
                    "created_unix_secs": waterline.created_unix_secs,
                    "signature_verified": verified,
                }),
                json,
                format!(
                    "OK: frontier {} head={} verified={verified}",
                    waterline.workspace_id, waterline.repo_head_oid_hex
                ),
            )
        }
    }
}

/// Dispatches `srx depot` subcommands.
pub fn cmd_depot(cmd: DepotCommand) -> ExitCode {
    let now = now_ns();
    match cmd {
        DepotCommand::Sync {
            src,
            to,
            verifying_key,
            min_crl_epoch,
            crl_fresh,
            local_cargo_lock,
            revoked_keys,
            state_dir,
            json,
        } => {
            let state = state_dir.unwrap_or_else(crate::default_state_dir);
            let verifier = match PqcCompsigVerifier::from_file(&verifying_key) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            if let Err(e) = verifier.ensure_not_revoked(revoked_keys.as_deref()) {
                eprintln!("error: {e}");
                return ExitCode::FAILURE;
            }
            match run_depot_sync_with_verifier(
                &src,
                &to,
                &state,
                &verifier,
                min_crl_epoch,
                crl_fresh,
                local_cargo_lock.as_deref(),
                &BTreeSet::new(),
                now,
            ) {
                Ok(report) => print_output(
                    &report,
                    json,
                    format!(
                        "OK: depot sync {} (lane={}, state={})",
                        report.import_id, report.lane, report.state
                    ),
                ),
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_sys::{
        DEPOT_MANIFEST_FILE, DEPOT_MAX_MANIFEST_BYTES, compute_manifest_commitment_xof48,
    };

    struct TestSigner;
    impl DepotSigSigner for TestSigner {
        fn sign_manifest(
            &self,
            _manifest_bytes: &[u8],
        ) -> Result<[u8; DEPOT_COMPSIG_BYTES], SysError> {
            Ok([0x77u8; DEPOT_COMPSIG_BYTES])
        }
    }

    struct TestVerifier;
    impl DepotSigVerifier for TestVerifier {
        fn verify_manifest(
            &self,
            _manifest_bytes: &[u8],
            sig_bytes: &[u8],
        ) -> Result<(), SysError> {
            if sig_bytes.len() == DEPOT_COMPSIG_BYTES {
                Ok(())
            } else {
                Err(SysError::Io("bad sig".to_owned()))
            }
        }
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!(
            "srx-airgap-unit-{tag}-{}-{}",
            std::process::id(),
            Uuid::now_v7()
        ));
        let _ = fs::create_dir_all(&p);
        p
    }

    #[test]
    fn doctor_airgap_exit_code_precedence_and_advisory() {
        let clean = evaluate_airgap_doctor(&AirgapDoctorInputs {
            active_route_or_iface: false,
            can_enforce_airgap_alone: true,
            advisory_mode: false,
            ambient_egress_keys: vec![],
            radio_advisory: HostRadioAdvisory::Clear,
        });
        assert_eq!(clean.exit_code, 0);

        let radio = evaluate_airgap_doctor(&AirgapDoctorInputs {
            active_route_or_iface: false,
            can_enforce_airgap_alone: true,
            advisory_mode: false,
            ambient_egress_keys: vec![],
            radio_advisory: HostRadioAdvisory::Active,
        });
        assert_eq!(radio.exit_code, 11);

        let egress = evaluate_airgap_doctor(&AirgapDoctorInputs {
            active_route_or_iface: false,
            can_enforce_airgap_alone: true,
            advisory_mode: false,
            ambient_egress_keys: vec!["HTTP_PROXY".to_owned()],
            radio_advisory: HostRadioAdvisory::Active,
        });
        assert_eq!(egress.exit_code, 12);

        let tier = evaluate_airgap_doctor(&AirgapDoctorInputs {
            active_route_or_iface: false,
            can_enforce_airgap_alone: false,
            advisory_mode: false,
            ambient_egress_keys: vec!["HTTP_PROXY".to_owned()],
            radio_advisory: HostRadioAdvisory::Active,
        });
        assert_eq!(tier.exit_code, 10);

        let tier_adv = evaluate_airgap_doctor(&AirgapDoctorInputs {
            active_route_or_iface: false,
            can_enforce_airgap_alone: false,
            advisory_mode: true,
            ambient_egress_keys: vec![],
            radio_advisory: HostRadioAdvisory::Clear,
        });
        assert_eq!(tier_adv.exit_code, 0);
        assert!(
            tier_adv
                .findings
                .iter()
                .any(|f| f.rule_id == "SRX-AIRGAP-SANDBOX-TIER" && f.level == "warning")
        );

        let route = evaluate_airgap_doctor(&AirgapDoctorInputs {
            active_route_or_iface: true,
            can_enforce_airgap_alone: false,
            advisory_mode: false,
            ambient_egress_keys: vec!["HTTP_PROXY".to_owned()],
            radio_advisory: HostRadioAdvisory::Active,
        });
        assert_eq!(route.exit_code, 13);
    }

    #[test]
    fn scanner_catches_encoded_secrets_and_opaque_bytes() -> Result<(), String> {
        let base = temp_dir("scan");
        let cases = [
            ("pct.txt", "key=ghp%5fabcdef1234567890"),
            ("uni.txt", "key=\\u0067hp_abcdef1234567890"),
            ("hex.txt", "6768705f616263646566313233343536"),
            ("b64.txt", "Z2hwX2FiY2RlZjEyMzQ1Njc4OTA="),
        ];
        for (name, body) in cases {
            let p = base.join(name);
            fs::write(&p, body).map_err(|e| e.to_string())?;
            assert_eq!(
                scan_files_for_export(&[p])?,
                ExportScanClass::MatchedSecret,
                "expected secret match for {name}"
            );
        }

        let bin = base.join("model.bin");
        fs::write(&bin, [0u8, 1, 2, 3]).map_err(|e| e.to_string())?;
        assert_eq!(
            scan_files_for_export(&[bin])?,
            ExportScanClass::OpaqueUnscannable
        );

        let clean = base.join("clean.txt");
        fs::write(&clean, "hello sharbh offline mode").map_err(|e| e.to_string())?;
        assert_eq!(scan_files_for_export(&[clean])?, ExportScanClass::Clean);

        let _ = fs::remove_dir_all(&base);
        Ok(())
    }

    #[test]
    fn strip_terminal_hazards_removes_ansi_bidi_and_controls() {
        let dirty = "\x1b[31mred\x1b[0m\x1b]0;title\x07\u{202E}rtl\x08\n\tok";
        let clean = strip_terminal_hazards(dirty);
        assert_eq!(clean, "redrtl\n\tok");
    }

    #[test]
    fn classify_lane_checks_local_lock_spdx_and_external_data() -> Result<(), String> {
        let base = temp_dir("lane");
        let sha_crate = "aa".repeat(32);
        let sha_model = "bb".repeat(32);
        let lock = base.join("Cargo.lock");
        fs::write(&lock, format!("checksum = \"{sha_crate}\"\n")).map_err(|e| e.to_string())?;
        let local_locks = parse_local_cargo_lock_checksums(&lock)?;

        let crate_manifest = DepotManifest {
            format_version: 1,
            bundle_id: "b1".to_owned(),
            created_unix_ns: 1,
            export_ttl_ns: 10,
            export_scan_class: "Clean".to_owned(),
            manifest_commitment_xof48: "cc".repeat(48),
            crl_epoch: 1,
            slices: vec![srx_sys::DepotSlice {
                name: "part-0001.bin".to_owned(),
                byte_len: 10,
                blake3_hex: "dd".repeat(32),
                sha256_hex: sha_crate.clone(),
            }],
            entries: vec![srx_sys::DepotEntry {
                kind: "crate".to_owned(),
                path: "foo.crate".to_owned(),
                license_spdx: "MIT".to_owned(),
                slice_ref: "part-0001.bin".to_owned(),
                extra_slices: Vec::new(),
            }],
        };
        assert_eq!(
            classify_import_lane(&crate_manifest, &local_locks, &BTreeSet::new(), true)?,
            QuarantineLane::AutoPinned
        );
        // Stale CRL blocks Lane A auto-promote.
        assert_eq!(
            classify_import_lane(&crate_manifest, &local_locks, &BTreeSet::new(), false)?,
            QuarantineLane::Hardened
        );
        // Disallowed GPL SPDX rejected.
        let mut bad_spdx = crate_manifest.clone();
        bad_spdx.entries[0].license_spdx = "GPL-3.0-only".to_owned();
        assert!(classify_import_lane(&bad_spdx, &local_locks, &BTreeSet::new(), true).is_err());

        // Multi-file ONNX external data blocked from Lane A.
        let mut ext_pins = BTreeSet::new();
        ext_pins.insert(sha_model.clone());
        let mut ext_manifest = crate_manifest;
        ext_manifest.slices[0].sha256_hex = sha_model;
        ext_manifest.entries[0].kind = "model".to_owned();
        ext_manifest.entries[0].path = "weights.onnx.data".to_owned();
        assert_eq!(
            classify_import_lane(&ext_manifest, &local_locks, &ext_pins, true)?,
            QuarantineLane::Hardened
        );

        let _ = fs::remove_dir_all(&base);
        Ok(())
    }

    #[test]
    fn usb_failure_preserves_receipt_and_sync_lifecycle_works() -> Result<(), String> {
        let base = temp_dir("lifecycle");
        let state = base.join("state");
        let input = base.join("note.txt");
        fs::write(&input, "clean text payload").map_err(|e| e.to_string())?;
        let now = 2_000_000_000_000i64;

        // First test clean export -> inspect -> import -> promote -> discard lifecycle.
        let media = base.join("media");
        let rep = run_bundle_export_with_signer(
            &ExportRequest {
                inputs: std::slice::from_ref(&input),
                kind: "text",
                license_spdx: "Apache-2.0",
                out_dir: &media,
                state_dir: &state,
                crl_epoch: 2,
                tainted: false,
                org_mdm_override: false,
                receipt_path: None,
                bundle_id: None,
                max_slice_bytes: None,
                now_ns: now,
            },
            &TestSigner,
        )?;
        assert_eq!(rep.scan_class, "Clean");
        assert!(!rep.receipt_consumed);

        let ins = run_bundle_inspect(&media, Some(&TestVerifier), now)?;
        assert_eq!(ins.bundle_id, rep.bundle_id);
        assert!(ins.sig_verified);

        let imp = run_bundle_import_with_verifier(
            &media,
            &state,
            &TestVerifier,
            2,
            true,
            None,
            &BTreeSet::new(),
            10_000_000,
            now,
        )?;
        assert_eq!(imp.lane, QuarantineLane::HumanReview as u8);
        assert!(
            run_bundle_promote(&imp.import_id, &base.join("out_bad"), &state, false, now).is_err()
        );
        run_bundle_promote(&imp.import_id, &base.join("out_ok"), &state, true, now)?;

        let imp2 = run_bundle_import_with_verifier(
            &media,
            &state,
            &TestVerifier,
            2,
            true,
            None,
            &BTreeSet::new(),
            10_000_000,
            now,
        )?;
        run_bundle_discard(&imp2.import_id, &state, now)?;

        // Opaque export failing on USB copy target must NOT consume the receipt.
        let bin = base.join("blob.bin");
        let bin_bytes = [0u8, 1, 2, 3];
        fs::write(&bin, bin_bytes).map_err(|e| e.to_string())?;
        let bad_media = base.join("file-not-dir");
        fs::write(&bad_media, b"obstacle").map_err(|e| e.to_string())?;
        let rcpt_path = base.join("rcpt.json");
        let bin_slice = srx_sys::DepotSlice {
            name: "part-0001.bin".to_owned(),
            byte_len: bin_bytes.len() as u64,
            blake3_hex: blake3::hash(&bin_bytes).to_hex().to_string(),
            sha256_hex: lower_hex(&Sha256::digest(bin_bytes)),
        };
        let bin_entry = srx_sys::DepotEntry {
            kind: "model".to_owned(),
            path: "blob.bin".to_owned(),
            license_spdx: "Apache-2.0".to_owned(),
            slice_ref: "part-0001.bin".to_owned(),
            extra_slices: Vec::new(),
        };
        let commit_dummy = compute_manifest_commitment_xof48(
            "rcpt-preserve-1",
            now - 1000,
            DEFAULT_EXPORT_TTL_NS,
            "OpaqueUnscannable",
            1,
            &[bin_slice],
            &[bin_entry],
            Some("rcpt-preserve-1"),
        );
        let rcpt = AirgapExportReceipt {
            receipt_id: "rcpt-preserve-1".to_owned(),
            manifest_commitment_xof48: commit_dummy,
            issuer_key_id: "org-mdm-key-1".to_owned(),
            org_mdm_authorized: true,
            created_unix_ns: now - 1000,
            export_ttl_ns: DEFAULT_EXPORT_TTL_NS,
        };
        fs::write(
            &rcpt_path,
            serde_json::to_string(&rcpt).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        let fail_err = run_bundle_export_with_signer(
            &ExportRequest {
                inputs: &[bin],
                kind: "model",
                license_spdx: "Apache-2.0",
                out_dir: &bad_media,
                state_dir: &state,
                crl_epoch: 1,
                tainted: false,
                org_mdm_override: true,
                receipt_path: Some(&rcpt_path),
                bundle_id: Some("rcpt-preserve-1"),
                max_slice_bytes: None,
                now_ns: now,
            },
            &TestSigner,
        )
        .err()
        .ok_or_else(|| "expected media copy failure".to_owned())?;
        assert!(
            fail_err.contains("copy sealed bundle to media failed"),
            "expected media copy error, got: {fail_err}"
        );
        let store = open_kernel_store(&state)?;
        assert!(
            !store
                .is_export_receipt_consumed("rcpt-preserve-1")
                .map_err(|e| e.to_string())?
        );

        // Oversized manifest rejected by inspect.
        let big = base.join("big");
        fs::create_dir_all(&big).map_err(|e| e.to_string())?;
        fs::write(
            big.join(DEPOT_MANIFEST_FILE),
            vec![b'a'; (DEPOT_MAX_MANIFEST_BYTES + 1) as usize],
        )
        .map_err(|e| e.to_string())?;
        assert!(run_bundle_inspect(&big, None, now).is_err());

        // depot sync auto-promotes Lane A exact local pin.
        let crate_file = base.join("dep.crate");
        let crate_bytes = b"fake-crate-payload";
        fs::write(&crate_file, crate_bytes).map_err(|e| e.to_string())?;
        let crate_sha = lower_hex(&Sha256::digest(crate_bytes));
        let lock = base.join("Cargo.lock");
        fs::write(&lock, format!("checksum = \"{crate_sha}\"\n")).map_err(|e| e.to_string())?;
        let crate_media = base.join("crate_media");
        let _ = run_bundle_export_with_signer(
            &ExportRequest {
                inputs: &[crate_file],
                kind: "crate",
                license_spdx: "MIT",
                out_dir: &crate_media,
                state_dir: &state,
                crl_epoch: 2,
                tainted: false,
                org_mdm_override: false,
                receipt_path: None,
                bundle_id: None,
                max_slice_bytes: None,
                now_ns: now,
            },
            &TestSigner,
        )?;
        let synced = run_depot_sync_with_verifier(
            &crate_media,
            &base.join("synced_out"),
            &state,
            &TestVerifier,
            2,
            true,
            Some(&lock),
            &BTreeSet::new(),
            now,
        )?;
        assert_eq!(synced.lane, QuarantineLane::AutoPinned as u8);
        assert_eq!(synced.state, "Promoted");

        let _ = fs::remove_dir_all(&base);
        Ok(())
    }
}
