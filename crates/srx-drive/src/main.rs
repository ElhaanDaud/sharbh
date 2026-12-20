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
    println!("  srx-drive workloads [--workload w1|w2|w3|w4|all] [--json]");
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
            let frames: u64 = match args.len() {
                1 => 1000,
                3 if args[1] == "--frames" => args[2]
                    .parse::<u64>()
                    .map_err(|_| format!("invalid --frames value: {}", args[2]))?,
                _ => return Err("usage: srx-drive bench [--frames <N>]".to_owned()),
            };
            let report = runner
                .run_bench(frames, ThemeId::Dark)
                .map_err(|e| e.to_string())?;
            println!(
                "srx-drive bench: frames={} theme={} elapsed_ms={}",
                report.frames, report.theme_slug, report.elapsed_ms
            );
            Ok(())
        }
        "workloads" => {
            let mut target = "all";
            let mut json = false;
            let mut i = 1usize;
            while i < args.len() {
                match args[i].as_str() {
                    "--json" => json = true,
                    "--workload" => {
                        let Some(val) = args.get(i + 1) else {
                            return Err("missing value for --workload".to_owned());
                        };
                        target = val.as_str();
                        i += 1;
                    }
                    other => {
                        return Err(format!("unknown workloads option: {other}"));
                    }
                }
                i += 1;
            }
            match target {
                "w1" => {
                    let r = runner.run_w1().map_err(|e| e.to_string())?;
                    if json {
                        println!("{}", serde_json::to_string(&r).map_err(|e| e.to_string())?);
                    } else {
                        println!(
                            "srx-drive w1: cold_us={} warm_us={} idle_hz={} passed={}",
                            r.cold_first_frame_us, r.warm_frame_us, r.idle_tick_hz, r.passed
                        );
                    }
                    if r.passed {
                        Ok(())
                    } else {
                        Err("workload w1 failed".to_owned())
                    }
                }
                "w2" => {
                    let r = runner.run_w2().map_err(|e| e.to_string())?;
                    if json {
                        println!("{}", serde_json::to_string(&r).map_err(|e| e.to_string())?);
                    } else {
                        println!(
                            "srx-drive w2: keystrokes={} focused={} untouched={} violations={} passed={}",
                            r.keystrokes,
                            r.focused_paints,
                            r.untouched_paints,
                            r.budget_violations,
                            r.passed
                        );
                    }
                    if r.passed {
                        Ok(())
                    } else {
                        Err("workload w2 failed".to_owned())
                    }
                }
                "w3" => {
                    let r = runner.run_w3().map_err(|e| e.to_string())?;
                    if json {
                        println!("{}", serde_json::to_string(&r).map_err(|e| e.to_string())?);
                    } else {
                        println!(
                            "srx-drive w3: pty_lines={} diff_files={} a11y_batches={} focus_flushes={} passed={}",
                            r.pty_lines,
                            r.diff_files,
                            r.a11y_batches,
                            r.immediate_focus_flushes,
                            r.passed
                        );
                    }
                    if r.passed {
                        Ok(())
                    } else {
                        Err("workload w3 failed".to_owned())
                    }
                }
                "w4" => {
                    let r = runner.run_w4().map_err(|e| e.to_string())?;
                    if json {
                        println!("{}", serde_json::to_string(&r).map_err(|e| e.to_string())?);
                    } else {
                        println!(
                            "srx-drive w4: glyph_frames={} morph_cycles={} diff_ratio={:.4} webviews={} passed={}",
                            r.glyph_frames, r.morph_cycles, r.mode_diff_ratio, r.webviews, r.passed
                        );
                    }
                    if r.passed {
                        Ok(())
                    } else {
                        Err("workload w4 failed".to_owned())
                    }
                }
                "all" => {
                    let r = runner.run_workloads_all().map_err(|e| e.to_string())?;
                    if json {
                        println!("{}", serde_json::to_string(&r).map_err(|e| e.to_string())?);
                    } else {
                        println!(
                            "srx-drive workloads: w1={} w2={} w3={} w4={} all_passed={}",
                            r.w1.passed, r.w2.passed, r.w3.passed, r.w4.passed, r.all_passed
                        );
                    }
                    if r.all_passed {
                        Ok(())
                    } else {
                        Err("one or more workloads failed".to_owned())
                    }
                }
                other => Err(format!(
                    "unknown workload: {other} (expected w1|w2|w3|w4|all)"
                )),
            }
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
