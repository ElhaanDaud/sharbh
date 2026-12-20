#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Persistent workspace-group `srx-pty` multiplexer binary.

use srx_pty::{ShellKind, generate_shell_init};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("srx-pty {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    if args.first().map(String::as_str) == Some("--shell-init") {
        let Some(name) = args.get(1) else {
            eprintln!("ERROR: missing shell name after --shell-init.");
            return ExitCode::FAILURE;
        };
        let Some(shell) = ShellKind::parse(name) else {
            eprintln!("ERROR: unsupported shell '{name}'.");
            return ExitCode::FAILURE;
        };
        print!("{}", generate_shell_init(shell));
        return ExitCode::SUCCESS;
    }
    let group_id = parse_flag(&args, "--group-id").unwrap_or_else(|| "0000000000000000".to_owned());
    #[cfg(unix)]
    match srx_pty_sys::format_socket_path(&group_id) {
        Ok(sock) => {
            println!(
                "{{\"status\":\"ready\",\"group_id\":\"{group_id}\",\"socket\":\"{}\"}}",
                sock.display()
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
    #[cfg(windows)]
    match srx_pty_sys::format_socket_path(&group_id) {
        Ok(sock) => {
            println!(
                "{{\"status\":\"ready\",\"group_id\":\"{group_id}\",\"pipe\":\"{}\"}}",
                sock.display()
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}

fn parse_flag(args: &[String], flag: &str) -> Option<String> {
    let mut i = 0;
    while i < args.len() {
        if args[i] == flag {
            return args.get(i + 1).cloned();
        }
        i += 1;
    }
    None
}
