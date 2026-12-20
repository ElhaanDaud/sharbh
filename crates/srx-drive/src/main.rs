#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

use srx_drive::DriveRunner;
use srx_icons::theme::ThemeId;
use srx_ui::{DesktopShell, HeadlessDesktopBackend};
use std::process::ExitCode;

fn print_help() {
    println!("srx-drive - Sharbh dev/CI headless UI pixeldiff and swatch harness");
    println!("Usage:");
    println!("  srx-drive smoke");
    println!("  srx-drive swatches");
    println!("  srx-drive bench [--frames <N>]");
    println!("  srx-drive --version | --help");
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        print_help();
        return Ok(());
    };
    let runner = DriveRunner::new();

    match cmd {
        "--help" | "-h" => {
            print_help();
            Ok(())
        }
        "--version" | "-V" => {
            println!("srx-drive {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "smoke" => {
            let mut shell = DesktopShell::new(
                Box::new(HeadlessDesktopBackend::default()),
                false,
                ThemeId::Dark,
            );
            let report = runner
                .run_morph_stability(&mut shell, 50)
                .map_err(|e| e.to_string())?;
            println!(
                "srx-drive smoke: cycles={} mode_diff_ratio={:.4} webviews={}",
                report.cycles, report.mode_diff_ratio, report.webviews
            );
            Ok(())
        }
        "swatches" => {
            let report = runner.run_swatch_audit().map_err(|e| e.to_string())?;
            println!(
                "srx-drive swatches: themes={} distinct={} list={}",
                report.theme_count,
                report.distinct_sheets,
                report.slugs.join(",")
            );
            Ok(())
        }
        "bench" => {
            let mut frames: u64 = 1000;
            if let Some(flag) = args.get(1)
                && flag == "--frames"
            {
                let Some(raw) = args.get(2) else {
                    return Err("missing value for --frames".to_owned());
                };
                frames = raw
                    .parse::<u64>()
                    .map_err(|_| format!("invalid --frames value: {raw}"))?;
            }
            let report = runner
                .run_bench(frames, ThemeId::Dark)
                .map_err(|e| e.to_string())?;
            println!(
                "srx-drive bench: frames={} theme={} elapsed_ms={}",
                report.frames, report.theme_slug, report.elapsed_ms
            );
            Ok(())
        }
        other => Err(format!("unknown subcommand: {other}")),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::FAILURE
        }
    }
}
