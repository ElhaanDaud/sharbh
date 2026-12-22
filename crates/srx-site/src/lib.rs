pub mod cli;
pub mod diagrams;
pub mod error;
pub mod highlight;
pub mod ingest;
pub mod learn;
pub mod manifest;
pub mod markdown;
pub mod routes;
pub mod theme;
pub mod verify;

use crate::cli::{BuildOptions, CheckOptions};
use crate::error::SiteError;
use crate::ingest::{SUBTRACK_DEFS, ingest_repo};
use crate::learn::validate_tracks_and_scenarios;
use crate::manifest::{BuildManifest, resolve_git_sha};
use crate::routes::{UrlResolver, emit_site};
use crate::theme::{prune_unreferenced_brand_assets, write_theme_and_assets};
use crate::verify::verify_site;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone)]
pub struct CheckReport {
    pub manifests: Vec<BuildManifest>,
}

fn is_bidi_override(c: char) -> bool {
    matches!(
        c,
        '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200E}' | '\u{200F}' | '\u{061C}'
    )
}

pub fn validate_build_out_dir(repo: &Path, out: &Path) -> Result<(), SiteError> {
    if out.as_os_str().is_empty()
        || out
            .to_string_lossy()
            .chars()
            .any(|c| c == '\0' || c.is_control() || is_bidi_override(c))
    {
        return Err(SiteError::CliUsage(
            "Output directory must be non-empty and contain no control or BiDi characters."
                .to_owned(),
        ));
    }
    if out.parent().is_none() {
        return Err(SiteError::CliUsage(
            "Refusing to use filesystem root as output directory.".to_owned(),
        ));
    }
    if out == repo {
        return Err(SiteError::CliUsage(
            "Refusing to overwrite repository root as output directory.".to_owned(),
        ));
    }
    if let (Ok(canon_repo), Ok(canon_out)) = (fs::canonicalize(repo), fs::canonicalize(out))
        && canon_out == canon_repo
    {
        return Err(SiteError::CliUsage(
            "Refusing to overwrite canonical repository root as output directory.".to_owned(),
        ));
    }
    match fs::symlink_metadata(out) {
        Ok(m) if m.file_type().is_symlink() || !m.file_type().is_dir() => {
            Err(SiteError::CliUsage(format!(
                "Output directory '{}' must be a regular non-symlink directory.",
                out.display()
            )))
        }
        Ok(_) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(SiteError::Io(e)),
    }
}

pub fn build_site(opts: &BuildOptions) -> Result<BuildManifest, SiteError> {
    crate::cli::validate_origin(&opts.origin)?;
    crate::cli::validate_base_path(&opts.base_path)?;
    validate_build_out_dir(&opts.repo, &opts.out)?;

    let data = ingest_repo(&opts.repo, opts.release_manifest.as_deref())?;
    validate_tracks_and_scenarios(&opts.repo, &data.scenarios)?;

    if opts.out.exists() {
        fs::remove_dir_all(&opts.out)?;
    }
    fs::create_dir_all(&opts.out)?;

    let tokens_ref = data.facts.tokens.as_ref().and_then(|r| r.as_ref().ok());
    let arcade_integrity = write_theme_and_assets(
        &opts.repo,
        &opts.out,
        tokens_ref,
        opts.target,
        opts.arcade_dir.as_deref(),
    )?;
    let asset_versions = compute_asset_versions(&opts.out.join("assets"))?;
    let resolver = UrlResolver::new(&opts.origin, &opts.base_path)
        .with_asset_versions(asset_versions)
        .with_arcade_integrity(arcade_integrity.clone());
    let git_sha = resolve_git_sha(&opts.repo);
    let route_count = emit_site(
        &data,
        opts.target,
        opts.mode,
        &resolver,
        &git_sha,
        &opts.out,
    )?;
    prune_unreferenced_brand_assets(&opts.out)?;
    let stats = verify_site(
        &opts.repo,
        &opts.out,
        opts.target,
        opts.mode,
        &resolver.base_path,
        arcade_integrity.is_some(),
    )?;

    let scenario_round_count: usize = data.scenarios.iter().map(|s| s.rounds.len()).sum();
    let manifest = BuildManifest {
        target: opts.target.as_str().to_owned(),
        git_sha,
        version: data.facts.version,
        mode: opts.mode.as_str().to_owned(),
        origin: resolver.origin,
        base_path: if resolver.base_path.is_empty() {
            "/".to_owned()
        } else {
            resolver.base_path
        },
        route_count,
        dossier_count: data.facts.dossiers.total,
        ledger_source_count: data.ledger.sources.len(),
        paper_count: data.catalog.papers.len(),
        subtrack_count: SUBTRACK_DEFS.len(),
        scenario_round_count,
        js_file_count: stats.js_file_count,
        wasm_file_count: stats.wasm_file_count,
        non_arcade_js_file_count: stats.non_arcade_js_file_count,
        non_arcade_wasm_file_count: stats.non_arcade_wasm_file_count,
        arcade_js_file_count: stats.arcade_js_file_count,
        arcade_wasm_file_count: stats.arcade_wasm_file_count,
        arcade_wasm_gzip_bytes: stats.arcade_wasm_gzip_bytes,
        arcade_boot_js_gzip_bytes: stats.arcade_boot_js_gzip_bytes,
        tools_page_gzip_bytes: stats.tools_page_gzip_bytes,
        total_bytes: stats.total_bytes,
        release_manifest_sha256: data.release_manifest.map(|m| m.manifest_sha256),
        broken_link_count: stats.broken_link_count,
    };
    manifest.write_to(&opts.out)?;
    Ok(manifest)
}

fn compute_asset_versions(assets_dir: &Path) -> Result<BTreeMap<String, String>, SiteError> {
    let mut out = BTreeMap::new();
    collect_asset_hashes(assets_dir, assets_dir, &mut out)?;
    Ok(out)
}

fn collect_asset_hashes(
    root: &Path,
    dir: &Path,
    out: &mut BTreeMap<String, String>,
) -> Result<(), SiteError> {
    if !dir.is_dir() {
        return Ok(());
    }
    let mut entries: Vec<_> = fs::read_dir(dir)?.filter_map(Result::ok).collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_symlink() {
            continue;
        }
        let path = entry.path();
        if ft.is_dir() {
            collect_asset_hashes(root, &path, out)?;
        } else if ft.is_file()
            && let Ok(rel) = path.strip_prefix(root)
        {
            let key = rel.to_string_lossy().replace('\\', "/");
            let bytes = fs::read(&path)?;
            let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
            for byte in bytes {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x0100_0000_01b3);
            }
            out.insert(key, format!("{hash:016x}")[..12].to_owned());
        }
    }
    Ok(())
}

pub fn check_site(opts: &CheckOptions) -> Result<CheckReport, SiteError> {
    static TEMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let mut manifests = Vec::new();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    for target in &opts.verify_targets {
        let seq = TEMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let owned_temp;
        let out_dir = match &opts.out {
            Some(base) => base.join(target.as_str()),
            None => {
                owned_temp = std::env::temp_dir().join(format!(
                    "srx-site-check-{}-{}-{nanos}-{seq}",
                    target.as_str(),
                    std::process::id()
                ));
                owned_temp
            }
        };
        let build_opts = BuildOptions {
            target: *target,
            repo: opts.repo.clone(),
            out: out_dir.clone(),
            origin: target.default_origin().to_owned(),
            base_path: target.default_base_path().to_owned(),
            mode: opts.mode,
            release_manifest: opts.release_manifest.clone(),
            arcade_dir: opts.arcade_dir.clone(),
        };
        let manifest = build_site(&build_opts)?;
        if opts.out.is_none() {
            let _ = fs::remove_dir_all(&out_dir);
        }
        manifests.push(manifest);
    }
    Ok(CheckReport { manifests })
}
