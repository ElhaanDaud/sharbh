//! Track A `cargo xtask pqc` runner (`adr/0010-pqc.md` §§2–3, `G17.3`).
//!
//! `srx-pqc-sys` stays outside root `Cargo.toml` members, `dispatch::TOOL_CRATES`, and Track B `sn`.

use crate::sha256::sha256_file;
use std::path::Path;
use std::process::Command;

const PQC_MANIFEST: &str = "crates/srx-pqc-sys/Cargo.toml";
const REQUIRED_SYMBOLS: [&str; 11] = [
    "srx_pqc_abi_version",
    "srx_pqc_zeroize",
    "srx_pqc_ct_eq",
    "srx_pqc_suite_metadata",
    "srx_pqc_mlkem768_keypair",
    "srx_pqc_mlkem768_encapsulate",
    "srx_pqc_mlkem768_decapsulate",
    "srx_pqc_mldsa65_keypair",
    "srx_pqc_mldsa65_sign",
    "srx_pqc_mldsa65_verify",
    "srx_pqc_xwing_combine",
];

fn print_usage() {
    println!("Usage: cargo xtask pqc <check|test|kat|deny|verify-archive>");
    println!("  check           Run cargo check on excluded crates/srx-pqc-sys");
    println!("  test            Run cargo test on excluded crates/srx-pqc-sys");
    println!(
        "  kat             Run release G17.1 NIST ACVP KAT vectors and 10,000-round PQC stress suite"
    );
    println!("  deny            Run cargo deny --config deny.toml on crates/srx-pqc-sys");
    println!("  verify-archive  Build non-LTO staticlib (.a/.lib) and verify G17.3 symbols");
}

pub fn run(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let Some(sub) = args.first().map(String::as_str) else {
        print_usage();
        return Err("Missing pqc subcommand.".to_owned());
    };
    match sub {
        "check" => {
            run_cargo(repo_root, &["check", "--manifest-path", PQC_MANIFEST], None)?;
            run_cargo(
                repo_root,
                &[
                    "check",
                    "--manifest-path",
                    PQC_MANIFEST,
                    "--features",
                    "rustls-provider",
                ],
                None,
            )
        }
        "test" => {
            run_cargo(repo_root, &["test", "--manifest-path", PQC_MANIFEST], None)?;
            run_cargo(
                repo_root,
                &[
                    "test",
                    "--manifest-path",
                    PQC_MANIFEST,
                    "--features",
                    "rustls-provider",
                ],
                None,
            )
        }
        "kat" => run_cargo(
            repo_root,
            &[
                "test",
                "--release",
                "--manifest-path",
                PQC_MANIFEST,
                "--test",
                "kat_g17_1",
                "--",
                "--include-ignored",
            ],
            None,
        ),
        "deny" => run_deny(repo_root),
        "verify-archive" => verify_archive(repo_root),
        "-h" | "--help" | "help" => {
            print_usage();
            Ok(())
        }
        other => {
            print_usage();
            Err(format!("Unknown pqc subcommand '{other}'."))
        }
    }
}

fn run_cargo(repo_root: &Path, args: &[&str], rustflags: Option<&str>) -> Result<(), String> {
    let mut cmd = Command::new("cargo");
    cmd.current_dir(repo_root).args(args);
    if let Some(flags) = rustflags {
        cmd.env("RUSTFLAGS", flags);
    }
    let status = cmd
        .status()
        .map_err(|e| format!("Failed invoking cargo: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("cargo {:?} exited with {status}.", args))
    }
}

fn run_deny(repo_root: &Path) -> Result<(), String> {
    let probe = Command::new("cargo")
        .args(["deny", "--version"])
        .output()
        .map_err(|e| format!("Failed probing cargo-deny: {e}"))?;
    if !probe.status.success() {
        return Err(
            "cargo-deny is not installed. Install it (`cargo install cargo-deny --locked`) and re-run `cargo xtask pqc deny`."
                .to_owned(),
        );
    }
    run_cargo(
        repo_root,
        &[
            "deny",
            "--config",
            "deny.toml",
            "--manifest-path",
            PQC_MANIFEST,
            "check",
            "licenses",
            "bans",
            "sources",
        ],
        None,
    )
}

fn verify_archive(repo_root: &Path) -> Result<(), String> {
    run_cargo(
        repo_root,
        &["build", "--release", "--manifest-path", PQC_MANIFEST],
        Some("-C lto=no -C embed-bitcode=no"),
    )?;
    let archive_name = if cfg!(windows) {
        "srx_pqc_sys.lib"
    } else {
        "libsrx_pqc_sys.a"
    };
    let archive_path = repo_root
        .join("crates/srx-pqc-sys/target/release")
        .join(archive_name);
    if !archive_path.is_file() {
        return Err(format!(
            "Expected non-LTO static archive at '{}'.",
            archive_path.display()
        ));
    }

    let sym_output = dump_archive_symbols(&archive_path)?;
    verify_required_symbols(&sym_output)?;
    let digest = sha256_file(&archive_path)
        .map_err(|e| format!("Failed hashing '{}': {e}", archive_path.display()))?;
    println!(
        "OK: G17.3 verified non-LTO archive {} (symbols={} sha256={digest}).",
        archive_path.display(),
        REQUIRED_SYMBOLS.len()
    );
    #[cfg(unix)]
    verify_linked_c_harness(repo_root, &archive_path)?;
    Ok(())
}

#[cfg(unix)]
fn verify_linked_c_harness(repo_root: &Path, archive_path: &Path) -> Result<(), String> {
    use std::fs;
    let cc = ["clang", "cc"]
        .into_iter()
        .find(|bin| {
            Command::new(bin)
                .arg("--version")
                .output()
                .is_ok_and(|o| o.status.success())
        })
        .ok_or_else(|| "No host ISO C11 compiler (clang or cc) found on PATH.".to_owned())?;

    let tmp_dir = repo_root.join("target/pqc-harness-tmp");
    let _ = fs::remove_dir_all(&tmp_dir);
    fs::create_dir_all(&tmp_dir)
        .map_err(|e| format!("Failed creating '{}': {e}", tmp_dir.display()))?;

    let result = (|| -> Result<(), String> {
        let bin_path = tmp_dir.join("c_abi_harness");
        let abi_dir = repo_root.join("crates/srx-pqc-sys/abi");
        let harness_c = repo_root.join("crates/srx-pqc-sys/tests/c_abi_harness.c");
        let link_status = Command::new(cc)
            .args([
                "-std=c11",
                "-pedantic-errors",
                "-Werror",
                "-ffp-contract=off",
                "-I",
            ])
            .arg(&abi_dir)
            .arg(&harness_c)
            .arg(archive_path)
            .args(["-lpthread", "-lm", "-o"])
            .arg(&bin_path)
            .status()
            .map_err(|e| format!("Failed spawning {cc}: {e}"))?;
        if !link_status.success() {
            return Err(format!(
                "{cc} failed linking c_abi_harness ({link_status})."
            ));
        }

        let run_status = Command::new(&bin_path)
            .status()
            .map_err(|e| format!("Failed running c_abi_harness: {e}"))?;
        if !run_status.success() {
            return Err(format!("c_abi_harness exited with {run_status}."));
        }

        let exe_syms = dump_archive_symbols(&bin_path)?;
        verify_required_symbols(&exe_syms)?;
        println!(
            "OK: G17.3 linked C11 harness executed and retained non-inlined srx_pqc_zeroize symbol."
        );
        Ok(())
    })();

    let _ = fs::remove_dir_all(&tmp_dir);
    result
}

fn dump_archive_symbols(archive_path: &Path) -> Result<String, String> {
    let candidates: [(&str, &[&str]); 3] = [
        ("nm", &["-g"]),
        ("llvm-objdump", &["-t"]),
        ("objdump", &["-t"]),
    ];
    for (tool, flags) in candidates {
        let Ok(out) = Command::new(tool).args(flags).arg(archive_path).output() else {
            continue;
        };
        if out.status.success() {
            return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
        }
    }
    Err("No symbol inspection tool (nm, llvm-objdump, objdump) succeeded on archive.".to_owned())
}

fn verify_required_symbols(output: &str) -> Result<(), String> {
    let tokens: Vec<&str> = output
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .filter(|tok| !tok.is_empty())
        .collect();
    for sym in REQUIRED_SYMBOLS {
        let prefixed = format!("_{sym}");
        let found = tokens.iter().any(|tok| *tok == sym || *tok == prefixed);
        if !found {
            return Err(format!(
                "G17.3 archive missing required exported symbol '{sym}'."
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifies_required_pqc_symbols_with_or_without_underscore() -> Result<(), String> {
        let elf = "\
0000000000000000 T srx_pqc_abi_version
0000000000000010 T srx_pqc_zeroize
0000000000000020 T srx_pqc_ct_eq
0000000000000030 T srx_pqc_suite_metadata
0000000000000040 T srx_pqc_mlkem768_keypair
0000000000000050 T srx_pqc_mlkem768_encapsulate
0000000000000060 T srx_pqc_mlkem768_decapsulate
0000000000000070 T srx_pqc_mldsa65_keypair
0000000000000080 T srx_pqc_mldsa65_sign
0000000000000090 T srx_pqc_mldsa65_verify
00000000000000a0 T srx_pqc_xwing_combine
";
        verify_required_symbols(elf)?;

        let macho = "\
0000000000000000 T _srx_pqc_abi_version
0000000000000010 T _srx_pqc_zeroize
0000000000000020 T _srx_pqc_ct_eq
0000000000000030 T _srx_pqc_suite_metadata
0000000000000040 T _srx_pqc_mlkem768_keypair
0000000000000050 T _srx_pqc_mlkem768_encapsulate
0000000000000060 T _srx_pqc_mlkem768_decapsulate
0000000000000070 T _srx_pqc_mldsa65_keypair
0000000000000080 T _srx_pqc_mldsa65_sign
0000000000000090 T _srx_pqc_mldsa65_verify
00000000000000a0 T _srx_pqc_xwing_combine
";
        verify_required_symbols(macho)?;

        let missing = macho.replace("_srx_pqc_zeroize", "_other_sym");
        assert!(verify_required_symbols(&missing).is_err());
        Ok(())
    }
}
