use srx_site::cli::{Command, parse_args, usage_text};
use srx_site::{build_site_with_replay, check_site_with_replay, deploy_site};
use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let cmd = match parse_args(&args) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("ERROR: {err}");
            return ExitCode::from(err.exit_code());
        }
    };

    match cmd {
        Command::Help => {
            println!("{}", usage_text());
            ExitCode::SUCCESS
        }
        Command::Version => {
            println!("srx-site {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Command::Build {
            opts,
            enable_replay,
        } => match build_site_with_replay(&opts, enable_replay) {
            Ok(m) => {
                println!(
                    "OK: built target={} routes={} dossiers={} papers={} js={} wasm={} tools_gz={}B total={}B",
                    m.target,
                    m.route_count,
                    m.dossier_count,
                    m.paper_count,
                    m.js_file_count,
                    m.wasm_file_count,
                    m.tools_page_gzip_bytes,
                    m.total_bytes
                );
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("ERROR: {err}");
                ExitCode::from(err.exit_code())
            }
        },
        Command::Check {
            opts,
            enable_replay,
        } => match check_site_with_replay(&opts, enable_replay) {
            Ok(report) => {
                for m in &report.manifests {
                    println!(
                        "OK: verified target={} routes={} dossiers={} papers={} subtracks={} rounds={} js={} wasm={} tools_gz={}B",
                        m.target,
                        m.route_count,
                        m.dossier_count,
                        m.paper_count,
                        m.subtrack_count,
                        m.scenario_round_count,
                        m.js_file_count,
                        m.wasm_file_count,
                        m.tools_page_gzip_bytes
                    );
                }
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("ERROR: {err}");
                ExitCode::from(err.exit_code())
            }
        },
        Command::Deploy(opts) => match deploy_site(&opts) {
            Ok(r) => {
                println!(
                    "OK deploy project={} branch={} dry_run={} files={} unique_assets={} uploaded={} batches={} headers={} redirects={} id={} url={}",
                    r.project,
                    r.branch,
                    r.dry_run,
                    r.total_files,
                    r.unique_assets,
                    r.uploaded_assets,
                    r.batch_count,
                    r.has_headers,
                    r.has_redirects,
                    r.deployment_id.as_deref().unwrap_or("-"),
                    r.deployment_url.as_deref().unwrap_or("-")
                );
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("ERROR: {err}");
                ExitCode::from(err.exit_code())
            }
        },
    }
}
