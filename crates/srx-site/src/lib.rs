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

use crate::cli::{BuildOptions, CheckOptions, SiteTarget};
use crate::error::SiteError;
use crate::ingest::{SUBTRACK_DEFS, ingest_repo};
use crate::learn::validate_tracks_and_scenarios;
use crate::manifest::{BuildManifest, resolve_git_sha};
use crate::routes::{UrlResolver, emit_site};
use crate::theme::{prune_unreferenced_brand_assets, write_theme_and_assets};
use crate::verify::verify_site;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone)]
pub struct CheckReport {
    pub manifests: Vec<BuildManifest>,
}

pub fn build_site(opts: &BuildOptions) -> Result<BuildManifest, SiteError> {
    let data = ingest_repo(&opts.repo, opts.release_manifest.as_deref())?;
    validate_tracks_and_scenarios(&opts.repo, &data.scenarios)?;

    if opts.out.exists() {
        fs::remove_dir_all(&opts.out)?;
    }
    fs::create_dir_all(&opts.out)?;

    let tokens_ref = data.facts.tokens.as_ref().and_then(|r| r.as_ref().ok());
    write_theme_and_assets(&opts.repo, &opts.out, tokens_ref)?;
    let resolver = UrlResolver::new(&opts.origin, &opts.base_path);
    let git_sha = resolve_git_sha(&opts.repo);
    let route_count = emit_site(
        &data,
        opts.target,
        opts.mode,
        &resolver,
        &git_sha,
        &opts.out,
    )?;
    if opts.target == SiteTarget::GhPages {
        prune_unreferenced_brand_assets(&opts.out)?;
    }
    let stats = verify_site(&opts.repo, &opts.out, opts.target, &resolver.base_path)?;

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
        tools_page_gzip_bytes: stats.tools_page_gzip_bytes,
        total_bytes: stats.total_bytes,
        release_manifest_sha256: data.release_manifest.map(|m| m.manifest_sha256),
        broken_link_count: stats.broken_link_count,
    };
    manifest.write_to(&opts.out)?;
    Ok(manifest)
}

pub fn check_site(opts: &CheckOptions) -> Result<CheckReport, SiteError> {
    let mut manifests = Vec::new();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    for target in &opts.verify_targets {
        let owned_temp;
        let out_dir = match &opts.out {
            Some(base) => base.join(target.as_str()),
            None => {
                owned_temp = std::env::temp_dir()
                    .join(format!("srx-site-check-{}-{nanos}", target.as_str()));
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
        };
        let manifest = build_site(&build_opts)?;
        if opts.out.is_none() {
            let _ = fs::remove_dir_all(&out_dir);
        }
        manifests.push(manifest);
    }
    Ok(CheckReport { manifests })
}
