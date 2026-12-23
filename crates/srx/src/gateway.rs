//! Offline `srx gateway` subcommands for route attestation verification and header inspection.

use clap::Subcommand;
use serde::Serialize;
use srx_policy::gateway::{
    MAX_ROUTE_ATTESTATION_HEADER_BYTES, evaluate_pack_job_admission, format_attestation_ext_jcs,
    verify_route_attestation_header,
};
use srx_proto::{
    GatewayMode, GatewayResponseMeta, HDR_SRX_COST_MICROS, HDR_SRX_LIMIT_KIND,
    HDR_SRX_QUOTA_REMAINING_MICROS, HDR_SRX_QUOTA_RESET_AT, HDR_SRX_QUOTA_STATE,
    HDR_SRX_ROUTE_ATTESTATION, HDR_SRX_STICKY_HIT, HDR_SRX_UPSTREAM_PROVIDER,
    HDR_SRX_ZDR_ASSURANCE, QuotaBackpressureState, QuotaWindowKind, ZdrAssurance,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::OpenOptions;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;

const MAX_HEADER_FILE_BYTES: usize = 64 * 1024;
const MAX_HEADER_LINES: usize = 256;

#[derive(Debug, Subcommand)]
pub enum GatewayAction {
    /// Verify a Base64 x-srx-route-attestation header against a pinned Ed25519 key.
    VerifyAttestation {
        /// Raw Base64 header value (mutually exclusive with --header-file).
        #[arg(long)]
        header: Option<String>,
        /// Regular file containing the Base64 header value (<= 8 KiB).
        #[arg(long)]
        header_file: Option<PathBuf>,
        /// Key ID pinned in UserGlobal trusted_gateway_keys.
        #[arg(long)]
        key_id: String,
        /// Exact 64-character lowercase hex Ed25519 verifying key.
        #[arg(long)]
        pubkey: String,
        /// Repeatable revoked key ID.
        #[arg(long = "revoked-key")]
        revoked_keys: Vec<String>,
        /// Optional expected request ID to bind the attestation.
        #[arg(long)]
        request_id: Option<String>,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Evaluate metered or pack job admission limits offline.
    CheckAdmission {
        /// Gateway billing mode (metered or pack).
        #[arg(long)]
        mode: String,
        /// Mark the request as a bulk Refinery or DarkFactory fan-out wave.
        #[arg(long)]
        bulk_wave: bool,
        /// Number of currently active concurrent streams.
        #[arg(long, default_value_t = 0)]
        active_streams: u32,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Parse canonical x-srx-* HTTP response headers into GatewayResponseMeta.
    ParseHeaders {
        /// Repeatable "Name: Value" HTTP header line.
        #[arg(long = "header")]
        headers: Vec<String>,
        /// Optional regular file containing HTTP response headers (<= 64 KiB).
        #[arg(long)]
        file: Option<PathBuf>,
        /// Optional pinned key ID to verify x-srx-route-attestation when present.
        #[arg(long)]
        key_id: Option<String>,
        /// Optional pinned Ed25519 public key hex to verify x-srx-route-attestation.
        #[arg(long)]
        pubkey: Option<String>,
        /// Optional expected request ID when verifying x-srx-route-attestation.
        #[arg(long)]
        request_id: Option<String>,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Serialize)]
struct VerifyAttestationOutput {
    ok: bool,
    key_id: String,
    payload: srx_proto::RouteAttestationPayload,
    ext_jcs: String,
}

#[derive(Debug, Serialize)]
struct AdmissionOutput {
    allowed: bool,
    mode: String,
    bulk_wave: bool,
    active_streams: u32,
    error: Option<String>,
}

fn read_regular_bounded(path: &Path, max_bytes: usize, label: &str) -> Result<Vec<u8>, String> {
    if path.as_os_str().is_empty()
        || path
            .to_string_lossy()
            .chars()
            .any(crate::audit::is_unsafe_path_char)
        || path.components().any(|c| matches!(c, Component::ParentDir))
    {
        return Err(format!(
            "{label} path '{}' is empty, traverses '..', or contains control/BiDi characters",
            path.display()
        ));
    }
    let meta = std::fs::symlink_metadata(path)
        .map_err(|e| format!("cannot stat {label} {}: {e}", path.display()))?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(format!(
            "{label} {} must be a regular non-symlink file",
            path.display()
        ));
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
        return Err(format!(
            "{label} {} must be a regular non-symlink file",
            path.display()
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        if (opened_meta.dev(), opened_meta.ino()) != (meta.dev(), meta.ino()) {
            return Err(format!("{label} {} changed during open", path.display()));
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

fn parse_gateway_mode(raw: &str) -> Result<GatewayMode, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "metered" => Ok(GatewayMode::Metered),
        "pack" => Ok(GatewayMode::Pack),
        other => Err(format!(
            "unknown gateway mode '{other}' (expected metered or pack)"
        )),
    }
}

fn parse_zdr_assurance(raw: &str) -> Option<ZdrAssurance> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "contractual_dpa_pinned" | "contractualdpapinned" => {
            Some(ZdrAssurance::ContractualDpaPinned)
        }
        "self_reported_aggregator" | "selfreportedaggregator" => {
            Some(ZdrAssurance::SelfReportedAggregator)
        }
        "unverified" => Some(ZdrAssurance::Unverified),
        _ => None,
    }
}

fn parse_quota_state(raw: &str) -> Option<QuotaBackpressureState> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "green" => Some(QuotaBackpressureState::Green),
        "amber" => Some(QuotaBackpressureState::Amber),
        "red" => Some(QuotaBackpressureState::Red),
        _ => None,
    }
}

fn parse_limit_kind(raw: &str) -> Option<QuotaWindowKind> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "burst" => Some(QuotaWindowKind::Burst),
        "rolling_5h" | "rolling5h" | "5h" => Some(QuotaWindowKind::Rolling5h),
        "rolling_7d" | "rolling7d" | "7d" => Some(QuotaWindowKind::Rolling7d),
        "rolling_30d" | "rolling30d" | "30d" => Some(QuotaWindowKind::Rolling30d),
        _ => None,
    }
}

fn parse_header_lines(lines: &[String]) -> GatewayResponseMeta {
    let mut meta = GatewayResponseMeta::default();
    for line in lines.iter().take(MAX_HEADER_LINES) {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("HTTP/") {
            continue;
        }
        let Some((name, value)) = trimmed.split_once(':') else {
            continue;
        };
        let key = name.trim().to_ascii_lowercase();
        let val = value.trim();
        match key.as_str() {
            HDR_SRX_UPSTREAM_PROVIDER => meta.upstream_provider = Some(val.to_owned()),
            HDR_SRX_STICKY_HIT => {
                meta.sticky_hit = match val.to_ascii_lowercase().as_str() {
                    "true" | "1" => Some(true),
                    "false" | "0" => Some(false),
                    _ => None,
                };
            }
            HDR_SRX_ZDR_ASSURANCE => meta.zdr_assurance = parse_zdr_assurance(val),
            HDR_SRX_COST_MICROS => meta.cost_micros = val.parse::<u64>().ok(),
            HDR_SRX_QUOTA_REMAINING_MICROS => meta.quota_remaining_micros = val.parse::<u64>().ok(),
            HDR_SRX_QUOTA_RESET_AT => meta.quota_reset_at_secs = val.parse::<i64>().ok(),
            HDR_SRX_QUOTA_STATE => meta.quota_state = parse_quota_state(val),
            HDR_SRX_LIMIT_KIND => meta.limit_kind = parse_limit_kind(val),
            HDR_SRX_ROUTE_ATTESTATION => meta.route_attestation_raw = Some(val.to_owned()),
            _ => {}
        }
    }
    meta
}

fn load_header_value(
    header: Option<String>,
    header_file: Option<PathBuf>,
) -> Result<String, String> {
    match (header, header_file) {
        (Some(val), None) => Ok(val.trim().to_owned()),
        (None, Some(path)) => {
            let bytes = read_regular_bounded(
                &path,
                MAX_ROUTE_ATTESTATION_HEADER_BYTES,
                "attestation header",
            )?;
            let text = String::from_utf8(bytes)
                .map_err(|e| format!("attestation header is not valid UTF-8: {e}"))?;
            Ok(text.trim().to_owned())
        }
        _ => Err("set strictly one of --header or --header-file".to_owned()),
    }
}

pub fn cmd_gateway(action: GatewayAction) -> ExitCode {
    match action {
        GatewayAction::VerifyAttestation {
            header,
            header_file,
            key_id,
            pubkey,
            revoked_keys,
            request_id,
            json,
        } => {
            let hdr_val = match load_header_value(header, header_file) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let mut trusted = BTreeMap::new();
            trusted.insert(key_id, pubkey);
            let revoked: BTreeSet<String> = revoked_keys.into_iter().collect();
            match verify_route_attestation_header(
                &hdr_val,
                &trusted,
                &revoked,
                request_id.as_deref(),
            ) {
                Ok(att) => {
                    let ext_jcs = format_attestation_ext_jcs(&att);
                    if json {
                        let out = VerifyAttestationOutput {
                            ok: true,
                            key_id: att.key_id,
                            payload: att.payload,
                            ext_jcs,
                        };
                        match serde_json::to_string_pretty(&out) {
                            Ok(s) => println!("{s}"),
                            Err(e) => {
                                eprintln!("error: serialize output: {e}");
                                return ExitCode::FAILURE;
                            }
                        }
                    } else {
                        println!(
                            "gateway attestation verified: key_id={} provider={} model={} request_id={} cost_micros={}",
                            crate::audit::sanitize_terminal_text(&att.key_id),
                            crate::audit::sanitize_terminal_text(&att.payload.upstream_provider),
                            crate::audit::sanitize_terminal_text(&att.payload.model_id),
                            crate::audit::sanitize_terminal_text(&att.payload.request_id),
                            att.payload.cost_micros
                        );
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        GatewayAction::CheckAdmission {
            mode,
            bulk_wave,
            active_streams,
            json,
        } => {
            let parsed_mode = match parse_gateway_mode(&mode) {
                Ok(m) => m,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let mode_label = match parsed_mode {
                GatewayMode::Metered => "metered",
                GatewayMode::Pack => "pack",
            };
            let res = evaluate_pack_job_admission(parsed_mode, bulk_wave, active_streams);
            let allowed = res.is_ok();
            let err_msg = res.err().map(|e| e.to_string());
            if json {
                let out = AdmissionOutput {
                    allowed,
                    mode: mode_label.to_owned(),
                    bulk_wave,
                    active_streams,
                    error: err_msg,
                };
                match serde_json::to_string_pretty(&out) {
                    Ok(s) => println!("{s}"),
                    Err(e) => {
                        eprintln!("error: serialize output: {e}");
                        return ExitCode::FAILURE;
                    }
                }
            } else if allowed {
                println!(
                    "gateway admission allowed: mode={mode_label} bulk_wave={bulk_wave} active_streams={active_streams}"
                );
            } else if let Some(msg) = err_msg {
                eprintln!("denied: {msg}");
            }
            if allowed {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        GatewayAction::ParseHeaders {
            mut headers,
            file,
            key_id,
            pubkey,
            request_id,
            json,
        } => {
            if let Some(path) = file {
                let bytes = match read_regular_bounded(&path, MAX_HEADER_FILE_BYTES, "headers file")
                {
                    Ok(b) => b,
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                };
                let text = match String::from_utf8(bytes) {
                    Ok(t) => t,
                    Err(e) => {
                        eprintln!("error: headers file is not valid UTF-8: {e}");
                        return ExitCode::FAILURE;
                    }
                };
                headers.extend(text.lines().map(str::to_owned));
            }
            let meta = parse_header_lines(&headers);
            match (key_id, pubkey) {
                (Some(kid), Some(pk)) => {
                    let Some(raw_att) = meta.route_attestation_raw.as_deref() else {
                        eprintln!("error: missing x-srx-route-attestation header");
                        return ExitCode::FAILURE;
                    };
                    let mut trusted = BTreeMap::new();
                    trusted.insert(kid, pk);
                    if let Err(e) = verify_route_attestation_header(
                        raw_att,
                        &trusted,
                        &BTreeSet::new(),
                        request_id.as_deref(),
                    ) {
                        eprintln!("error: attestation verification failed: {e}");
                        return ExitCode::FAILURE;
                    }
                }
                (None, None) => {}
                _ => {
                    eprintln!("error: pass both --key-id and --pubkey together");
                    return ExitCode::FAILURE;
                }
            }
            if json {
                match serde_json::to_string_pretty(&meta) {
                    Ok(s) => println!("{s}"),
                    Err(e) => {
                        eprintln!("error: serialize output: {e}");
                        return ExitCode::FAILURE;
                    }
                }
            } else {
                let provider_clean = meta
                    .upstream_provider
                    .as_deref()
                    .map(crate::audit::sanitize_terminal_text);
                println!(
                    "gateway headers: provider={:?} sticky_hit={:?} zdr={:?} cost_micros={:?} quota_remaining={:?} quota_state={:?} limit_kind={:?} attestation_present={}",
                    provider_clean,
                    meta.sticky_hit,
                    meta.zdr_assurance,
                    meta.cost_micros,
                    meta.quota_remaining_micros,
                    meta.quota_state,
                    meta.limit_kind,
                    meta.route_attestation_raw.is_some()
                );
            }
            ExitCode::SUCCESS
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOLDEN_PUBKEY: &str = "d04ab232742bb4ab3a1368bd4615e4e6d0224ab71a016baf8520a332c9778737";
    const GOLDEN_HEADER: &str = "eyJrZXlfaWQiOiJndy0xIiwicGF5bG9hZCI6eyJyZXF1ZXN0X2lkIjoicmVxXzAxOTQiLCJ1cHN0cmVhbV9wcm92aWRlciI6InRvZ2V0aGVyIiwibW9kZWxfaWQiOiJkZWVwc2Vlay1haS9EZWVwU2Vlay1WMyIsInpkcl9jb250cmFjdF9pZCI6ImRwYS0yMDI2LTAxIiwiY2FjaGVfaGl0X3Rva2VucyI6NDA5NiwiY29zdF9taWNyb3MiOjE4NTB9LCJzaWduYXR1cmVfYjY0IjoiTkhMZVRtVDJKbVlMWEJNdTZZeUZKcnZYdGV6T1l4cnZrRk9wQVZjWWs2Q0RjK2VBYzV4ek1oMVhXUFZWdk1wOGNFNVUxNHhxNldPMlRQemVhcGlEQnc9PSJ9";

    #[test]
    fn gateway_cli_parses_modes_and_enforces_pack_admission() {
        assert_eq!(parse_gateway_mode("metered"), Ok(GatewayMode::Metered));
        assert_eq!(parse_gateway_mode("PACK"), Ok(GatewayMode::Pack));
        assert!(parse_gateway_mode("zen").is_err());
        assert!(evaluate_pack_job_admission(GatewayMode::Metered, true, 10).is_ok());
        assert!(evaluate_pack_job_admission(GatewayMode::Pack, false, 0).is_ok());
        assert!(evaluate_pack_job_admission(GatewayMode::Pack, false, 1).is_ok());
        assert!(evaluate_pack_job_admission(GatewayMode::Pack, true, 0).is_err());
        assert!(evaluate_pack_job_admission(GatewayMode::Pack, false, 2).is_err());
    }

    #[test]
    fn gateway_cli_parses_canonical_headers_and_bounded_reads() {
        let lines = vec![
            "HTTP/1.1 200 OK".to_owned(),
            String::new(),
            "X-Srx-Upstream-Provider: together".to_owned(),
            "x-srx-sticky-hit: true".to_owned(),
            "x-srx-zdr-assurance: contractual_dpa_pinned".to_owned(),
            "x-srx-cost-micros: 1850".to_owned(),
            "x-srx-quota-remaining-micros: 998150".to_owned(),
            "x-srx-quota-reset-at: 1800003600".to_owned(),
            "x-srx-quota-state: amber".to_owned(),
            "x-srx-limit-kind: rolling_5h".to_owned(),
            format!("x-srx-route-attestation: {GOLDEN_HEADER}"),
        ];
        let meta = parse_header_lines(&lines);
        assert_eq!(meta.upstream_provider.as_deref(), Some("together"));
        assert_eq!(meta.sticky_hit, Some(true));
        assert_eq!(meta.zdr_assurance, Some(ZdrAssurance::ContractualDpaPinned));
        assert_eq!(meta.cost_micros, Some(1850));
        assert_eq!(meta.quota_remaining_micros, Some(998_150));
        assert_eq!(meta.quota_reset_at_secs, Some(1_800_003_600));
        assert_eq!(meta.quota_state, Some(QuotaBackpressureState::Amber));
        assert_eq!(meta.limit_kind, Some(QuotaWindowKind::Rolling5h));
        assert_eq!(meta.route_attestation_raw.as_deref(), Some(GOLDEN_HEADER));

        let dir = std::env::temp_dir().join(format!("srx_gw_cli_read_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        let big = dir.join("big.txt");
        let _ = std::fs::write(&big, vec![b'a'; MAX_HEADER_FILE_BYTES + 1]);
        assert!(read_regular_bounded(&big, MAX_HEADER_FILE_BYTES, "headers file").is_err());

        #[cfg(unix)]
        {
            let target = dir.join("real.txt");
            let link = dir.join("link.txt");
            let _ = std::fs::write(&target, b"ok");
            let _ = std::os::unix::fs::symlink(&target, &link);
            assert!(read_regular_bounded(&link, MAX_HEADER_FILE_BYTES, "headers file").is_err());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn gateway_cli_verify_attestation_rejects_bad_and_verifies_valid_wire_header() {
        let mut trusted = BTreeMap::new();
        trusted.insert("gw-1".to_owned(), GOLDEN_PUBKEY.to_owned());

        let att = verify_route_attestation_header(
            GOLDEN_HEADER,
            &trusted,
            &BTreeSet::new(),
            Some("req_0194"),
        )
        .unwrap_or_else(|e| panic!("golden header failed: {e}"));
        assert_eq!(att.key_id, "gw-1");
        assert_eq!(att.payload.upstream_provider, "together");
        assert_eq!(att.payload.cost_micros, 1850);
        let ext = format_attestation_ext_jcs(&att);
        assert!(ext.contains("route_attestation_key_id"));
        assert!(ext.contains("dpa-2026-01"));

        // Tampered header rejected.
        let mut flipped = GOLDEN_HEADER.to_owned();
        if let Some(last) = flipped.pop() {
            flipped.push(if last == '9' { '8' } else { '9' });
        }
        assert!(
            verify_route_attestation_header(&flipped, &trusted, &BTreeSet::new(), None).is_err()
        );

        // Unknown key rejected.
        assert!(
            verify_route_attestation_header(
                GOLDEN_HEADER,
                &BTreeMap::new(),
                &BTreeSet::new(),
                None
            )
            .is_err()
        );

        // Oversized header rejected.
        let big = "A".repeat(MAX_ROUTE_ATTESTATION_HEADER_BYTES + 4);
        assert!(verify_route_attestation_header(&big, &trusted, &BTreeSet::new(), None).is_err());

        // Mismatched --key-id without --pubkey fails closed.
        let code_mismatch = cmd_gateway(GatewayAction::ParseHeaders {
            headers: vec!["x-srx-upstream-provider: together".to_owned()],
            file: None,
            key_id: Some("gw-1".to_owned()),
            pubkey: None,
            request_id: None,
            json: false,
        });
        assert_eq!(code_mismatch, ExitCode::FAILURE);

        // Missing attestation header when keys are supplied fails closed.
        let code_missing = cmd_gateway(GatewayAction::ParseHeaders {
            headers: vec!["x-srx-upstream-provider: together".to_owned()],
            file: None,
            key_id: Some("gw-1".to_owned()),
            pubkey: Some(GOLDEN_PUBKEY.to_owned()),
            request_id: None,
            json: false,
        });
        assert_eq!(code_missing, ExitCode::FAILURE);

        // Traversal path rejected.
        assert!(read_regular_bounded(Path::new("../secret"), 64, "headers file").is_err());
    }
}
