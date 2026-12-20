use srx_research::json::JsonValue;
use srx_research::{
    BatchObservation, CATALOG_REL_PATH, Catalog, StoppingRuleConfig, audit_repo_citations,
    check_ledger_due, check_repo, evaluate_stopping_rule, fetch_paper, query_arxiv, query_openalex,
    read_version, resolve_arxiv_ids, resolve_crossref_doi, resolve_rfc, write_rendered_views,
};
use std::collections::BTreeMap;
use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

fn print_help() {
    println!("srx-research — Manage Sharbh academic literature catalog, receipts, and views.");
    println!();
    println!("Usage:");
    println!(
        "  srx-research query --substrate arxiv|openalex --query <q> [--domain <d>] [--max <n>] [--sort date|relevance] [--repo <path>]"
    );
    println!("  srx-research resolve --id <id1,id2|doi|rfc:NNNN> [--domain <d>] [--repo <path>]");
    println!("  srx-research fetch [--id <canonical-id> | --domain <d> | --all] [--repo <path>]");
    println!("  srx-research due --class <source-class> --query <q> [--repo <path>]");
    println!(
        "  srx-research stop-eval --batches <eval:admit,...> --axes <axis=count,...> [--min-queries <n>] [--max-queries <n>] [--window-k <n>] [--threshold <f>] [--deferred <reason>] [--exhausted]"
    );
    println!("  srx-research render [--repo <path>]");
    println!("  srx-research check [--repo <path>]");
    println!("  srx-research audit-citations [--repo <path>]");
    println!("  srx-research sync [--repo <path>]");
    println!("  srx-research stats [--repo <path>] [--json]");
}

fn default_repo() -> Result<PathBuf, String> {
    env::current_dir().map_err(|e| format!("failed to read current directory: {e}"))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(cmd) = args.first() else {
        print_help();
        return ExitCode::FAILURE;
    };
    let rest = &args[1..];
    let result = match cmd.as_str() {
        "-h" | "--help" | "help" => {
            print_help();
            Ok(())
        }
        "-V" | "--version" => {
            println!("srx-research {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "query" => cmd_query(rest),
        "resolve" => cmd_resolve(rest),
        "fetch" => cmd_fetch(rest),
        "due" => cmd_due(rest),
        "stop-eval" => cmd_stop_eval(rest),
        "render" => cmd_render(rest),
        "check" => cmd_check(rest),
        "audit-citations" => cmd_audit_citations(rest),
        "sync" => cmd_sync(rest),
        "stats" => cmd_stats(rest),
        other => Err(format!("unknown subcommand: {other}")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("ERROR: {msg}");
            ExitCode::FAILURE
        }
    }
}

fn next_val<'a>(args: &'a [String], i: &mut usize, flag: &str) -> Result<&'a str, String> {
    *i += 1;
    args.get(*i)
        .map(String::as_str)
        .ok_or_else(|| format!("missing value after {flag}"))
}

fn cmd_query(args: &[String]) -> Result<(), String> {
    let mut repo = default_repo()?;
    let mut substrate = "arxiv".to_owned();
    let mut query: Option<String> = None;
    let mut domain = "general".to_owned();
    let mut max_results = 10usize;
    let mut sort_by = "relevance".to_owned();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--repo" => repo = PathBuf::from(next_val(args, &mut i, "--repo")?),
            "--substrate" => substrate = next_val(args, &mut i, "--substrate")?.to_owned(),
            "--query" => query = Some(next_val(args, &mut i, "--query")?.to_owned()),
            "--domain" => domain = next_val(args, &mut i, "--domain")?.to_owned(),
            "--max" => {
                let raw = next_val(args, &mut i, "--max")?;
                max_results = raw
                    .parse::<usize>()
                    .map_err(|_| format!("invalid --max: {raw}"))?;
            }
            "--sort" => sort_by = next_val(args, &mut i, "--sort")?.to_owned(),
            other => return Err(format!("unknown argument: {other}")),
        }
        i += 1;
    }
    let q = query.ok_or_else(|| "missing --query".to_owned())?;
    let (papers, receipt_id) = match substrate.as_str() {
        "arxiv" => query_arxiv(&repo, &q, &domain, max_results, &sort_by)?,
        "openalex" => query_openalex(&repo, &q, &domain, max_results)?,
        other => return Err(format!("unsupported --substrate: {other}")),
    };
    let mut out = JsonValue::empty_object();
    out.set("receipt_id", JsonValue::String(receipt_id));
    out.set("count", JsonValue::Int(papers.len() as i64));
    out.set(
        "results",
        JsonValue::Array(papers.iter().map(|p| p.to_json()).collect()),
    );
    print!("{}", out.to_pretty_string());
    Ok(())
}

fn cmd_resolve(args: &[String]) -> Result<(), String> {
    let mut repo = default_repo()?;
    let mut id_arg: Option<String> = None;
    let mut domain = "general".to_owned();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--repo" => repo = PathBuf::from(next_val(args, &mut i, "--repo")?),
            "--id" => id_arg = Some(next_val(args, &mut i, "--id")?.to_owned()),
            "--domain" => domain = next_val(args, &mut i, "--domain")?.to_owned(),
            other => return Err(format!("unknown argument: {other}")),
        }
        i += 1;
    }
    let raw_id = id_arg.ok_or_else(|| "missing --id".to_owned())?;
    let (papers, receipt_id) = if raw_id.starts_with("rfc:") || raw_id.starts_with("RFC") {
        let (p, r) = resolve_rfc(&repo, &raw_id, &domain)?;
        (vec![p], r)
    } else if raw_id.starts_with("doi:")
        || raw_id.starts_with("10.")
        || raw_id.starts_with("https://doi.org/")
    {
        let (p, r) = resolve_crossref_doi(&repo, &raw_id, &domain)?;
        (vec![p], r)
    } else {
        let ids: Vec<String> = raw_id
            .split(',')
            .map(|s| s.trim().trim_start_matches("arxiv:").to_owned())
            .filter(|s| !s.is_empty())
            .collect();
        resolve_arxiv_ids(&repo, &ids, &domain)?
    };
    let mut out = JsonValue::empty_object();
    out.set("receipt_id", JsonValue::String(receipt_id));
    out.set("count", JsonValue::Int(papers.len() as i64));
    out.set(
        "results",
        JsonValue::Array(papers.iter().map(|p| p.to_json()).collect()),
    );
    print!("{}", out.to_pretty_string());
    Ok(())
}

fn cmd_fetch(args: &[String]) -> Result<(), String> {
    let mut repo = default_repo()?;
    let mut id_filter: Option<String> = None;
    let mut domain_filter: Option<String> = None;
    let mut fetch_all = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--repo" => repo = PathBuf::from(next_val(args, &mut i, "--repo")?),
            "--id" => id_filter = Some(next_val(args, &mut i, "--id")?.to_owned()),
            "--domain" => domain_filter = Some(next_val(args, &mut i, "--domain")?.to_owned()),
            "--all" => fetch_all = true,
            other => return Err(format!("unknown argument: {other}")),
        }
        i += 1;
    }
    if id_filter.is_none() && domain_filter.is_none() && !fetch_all {
        return Err("pass --id <canonical-id>, --domain <slug>, or --all".to_owned());
    }
    let catalog = Catalog::load(&repo.join(CATALOG_REL_PATH))?;
    let mut fetched = 0usize;
    for paper in &catalog.papers {
        if let Some(id) = &id_filter
            && paper.canonical_id != *id
            && paper.pinned_id != *id
        {
            continue;
        }
        if let Some(d) = &domain_filter
            && paper.domain != *d
        {
            continue;
        }
        if paper.pdf_url.is_none() {
            continue;
        }
        let outcome = fetch_paper(&repo, paper)?;
        fetched += 1;
        println!(
            "OK: {} pdf_sha256={} text_sha256={} extractor={}",
            outcome.canonical_id,
            outcome.pdf_sha256,
            outcome.text_sha256.as_deref().unwrap_or("none"),
            outcome.extractor.as_deref().unwrap_or("none"),
        );
        if let Some(w) = outcome.warning {
            eprintln!("WARN: {w}");
        }
    }
    println!("--- fetched {fetched} paper(s) into .srx/research-cache/");
    Ok(())
}

fn cmd_due(args: &[String]) -> Result<(), String> {
    let mut repo = default_repo()?;
    let mut class: Option<String> = None;
    let mut query: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--repo" => repo = PathBuf::from(next_val(args, &mut i, "--repo")?),
            "--class" => class = Some(next_val(args, &mut i, "--class")?.to_owned()),
            "--query" => query = Some(next_val(args, &mut i, "--query")?.to_owned()),
            other => return Err(format!("unknown argument: {other}")),
        }
        i += 1;
    }
    let cls = class.ok_or_else(|| "missing --class".to_owned())?;
    let q = query.ok_or_else(|| "missing --query".to_owned())?;
    let (status, last) = check_ledger_due(&repo, &cls, &q)?;
    let label = match status {
        srx_research::DueStatus::Due => "DUE",
        srx_research::DueStatus::Fresh => "FRESH",
    };
    println!(
        "{label} class={cls} last_epoch={}",
        last.map(|v| v.to_string())
            .unwrap_or_else(|| "never".to_owned())
    );
    Ok(())
}

fn cmd_stop_eval(args: &[String]) -> Result<(), String> {
    let mut config = StoppingRuleConfig::default();
    let mut batches_raw: Option<String> = None;
    let mut axes_raw: Option<String> = None;
    let mut deferred: Option<String> = None;
    let mut exhausted = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--batches" => batches_raw = Some(next_val(args, &mut i, "--batches")?.to_owned()),
            "--axes" => axes_raw = Some(next_val(args, &mut i, "--axes")?.to_owned()),
            "--min-queries" => {
                let v = next_val(args, &mut i, "--min-queries")?;
                config.min_queries = v
                    .parse::<usize>()
                    .map_err(|_| format!("invalid --min-queries: {v}"))?;
            }
            "--max-queries" => {
                let v = next_val(args, &mut i, "--max-queries")?;
                config.max_queries = v
                    .parse::<usize>()
                    .map_err(|_| format!("invalid --max-queries: {v}"))?;
            }
            "--window-k" => {
                let v = next_val(args, &mut i, "--window-k")?;
                config.window_k = v
                    .parse::<usize>()
                    .map_err(|_| format!("invalid --window-k: {v}"))?;
            }
            "--threshold" => {
                let v = next_val(args, &mut i, "--threshold")?;
                config.marginal_yield_threshold = v
                    .parse::<f64>()
                    .map_err(|_| format!("invalid --threshold: {v}"))?;
            }
            "--deferred" => deferred = Some(next_val(args, &mut i, "--deferred")?.to_owned()),
            "--exhausted" => exhausted = true,
            other => return Err(format!("unknown argument: {other}")),
        }
        i += 1;
    }
    let mut batches = Vec::new();
    if let Some(raw) = batches_raw {
        for pair in raw.split(',').filter(|s| !s.trim().is_empty()) {
            let (ev, ad) = pair
                .split_once(':')
                .ok_or_else(|| format!("invalid batch entry `{pair}`; expected eval:admit"))?;
            batches.push(BatchObservation {
                candidates_evaluated: ev
                    .trim()
                    .parse::<u64>()
                    .map_err(|_| format!("invalid eval count `{ev}`"))?,
                novel_claims_admitted: ad
                    .trim()
                    .parse::<u64>()
                    .map_err(|_| format!("invalid admit count `{ad}`"))?,
            });
        }
    }
    let mut axes = BTreeMap::new();
    if let Some(raw) = axes_raw {
        for pair in raw.split(',').filter(|s| !s.trim().is_empty()) {
            let (name, count) = pair
                .split_once('=')
                .ok_or_else(|| format!("invalid axis entry `{pair}`; expected axis=count"))?;
            axes.insert(
                name.trim().to_owned(),
                count
                    .trim()
                    .parse::<u64>()
                    .map_err(|_| format!("invalid axis count `{count}`"))?,
            );
        }
    }
    let decision =
        evaluate_stopping_rule(&batches, &axes, &config, deferred.as_deref(), exhausted)?;
    print!("{}", decision.to_json().to_pretty_string());
    Ok(())
}

fn cmd_render(args: &[String]) -> Result<(), String> {
    let mut repo = default_repo()?;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--repo" => repo = PathBuf::from(next_val(args, &mut i, "--repo")?),
            other => return Err(format!("unknown argument: {other}")),
        }
        i += 1;
    }
    let catalog = Catalog::load(&repo.join(CATALOG_REL_PATH))?;
    let version = read_version(&repo)?;
    let written = write_rendered_views(&repo, &catalog, &version)?;
    for rel in &written {
        println!("{rel}");
    }
    if written.is_empty() {
        println!("OK: all research views already up to date");
    }
    Ok(())
}

fn cmd_check(args: &[String]) -> Result<(), String> {
    let mut repo = default_repo()?;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--repo" => repo = PathBuf::from(next_val(args, &mut i, "--repo")?),
            other => return Err(format!("unknown argument: {other}")),
        }
        i += 1;
    }
    let (catalog, violations) = check_repo(&repo, true)?;
    if violations.is_empty() {
        println!(
            "OK: domains={} papers={} rejected={} swept={}",
            catalog.domains.len(),
            catalog.papers.len(),
            catalog.rejected.len(),
            catalog.swept.len(),
        );
        return Ok(());
    }
    for v in &violations {
        eprintln!("FAIL [{}] {}: {}", v.code, v.file, v.message);
    }
    Err(format!(
        "{} research validation error(s) found",
        violations.len()
    ))
}

fn cmd_audit_citations(args: &[String]) -> Result<(), String> {
    let mut repo = default_repo()?;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--repo" => repo = PathBuf::from(next_val(args, &mut i, "--repo")?),
            other => return Err(format!("unknown argument: {other}")),
        }
        i += 1;
    }
    let (checked, violations) = audit_repo_citations(&repo)?;
    if violations.is_empty() {
        println!("OK: audit-citations checked={checked} uncited=0");
        return Ok(());
    }
    for v in &violations {
        eprintln!("FAIL [{}] {}: {}", v.code, v.file, v.message);
    }
    Err(format!(
        "{} uncataloged citation(s) found",
        violations.len()
    ))
}

fn cmd_sync(args: &[String]) -> Result<(), String> {
    let mut repo = default_repo()?;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--repo" => repo = PathBuf::from(next_val(args, &mut i, "--repo")?),
            other => return Err(format!("unknown argument: {other}")),
        }
        i += 1;
    }
    let catalog = Catalog::load(&repo.join(CATALOG_REL_PATH))?;
    let version = read_version(&repo)?;
    let written = write_rendered_views(&repo, &catalog, &version)?;
    let (checked, violations) = check_repo(&repo, true)?;
    if !violations.is_empty() {
        for v in &violations {
            eprintln!("FAIL [{}] {}: {}", v.code, v.file, v.message);
        }
        return Err(format!(
            "{} research validation error(s) found",
            violations.len()
        ));
    }
    println!(
        "OK: sync updated={} domains={} papers={} rejected={}",
        written.len(),
        checked.domains.len(),
        checked.papers.len(),
        checked.rejected.len(),
    );
    Ok(())
}

fn cmd_stats(args: &[String]) -> Result<(), String> {
    let mut repo = default_repo()?;
    let mut as_json = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--repo" => repo = PathBuf::from(next_val(args, &mut i, "--repo")?),
            "--json" => as_json = true,
            other => return Err(format!("unknown argument: {other}")),
        }
        i += 1;
    }
    let catalog = Catalog::load(&repo.join(CATALOG_REL_PATH))?;
    let mut by_domain: BTreeMap<String, usize> = BTreeMap::new();
    for d in &catalog.domains {
        by_domain.insert(d.slug.clone(), 0);
    }
    let mut by_tier: BTreeMap<String, usize> = BTreeMap::new();
    for p in &catalog.papers {
        *by_domain.entry(p.domain.clone()).or_insert(0) += 1;
        *by_tier.entry(p.trust_tier.as_str().to_owned()).or_insert(0) += 1;
    }
    if as_json {
        let mut root = JsonValue::empty_object();
        root.set("domains", JsonValue::Int(catalog.domains.len() as i64));
        root.set("papers", JsonValue::Int(catalog.papers.len() as i64));
        root.set("rejected", JsonValue::Int(catalog.rejected.len() as i64));
        root.set("swept", JsonValue::Int(catalog.swept.len() as i64));
        let mut dom_obj = JsonValue::empty_object();
        for (k, v) in &by_domain {
            dom_obj.set(k, JsonValue::Int(*v as i64));
        }
        root.set("by_domain", dom_obj);
        let mut tier_obj = JsonValue::empty_object();
        for (k, v) in &by_tier {
            tier_obj.set(k, JsonValue::Int(*v as i64));
        }
        root.set("by_tier", tier_obj);
        print!("{}", root.to_pretty_string());
    } else {
        println!(
            "domains={} papers={} rejected={} swept={}",
            catalog.domains.len(),
            catalog.papers.len(),
            catalog.rejected.len(),
            catalog.swept.len()
        );
        for (k, v) in &by_domain {
            println!("  {k}: {v}");
        }
    }
    Ok(())
}
