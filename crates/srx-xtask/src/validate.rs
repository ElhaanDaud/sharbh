use std::fs;
use std::path::Path;

pub fn run(repo_root: &Path) -> Result<(), String> {
    let mut errors = Vec::new();
    check_no_shell_scripts(repo_root, &mut errors);
    check_toml_files(repo_root, &mut errors);
    check_wxs_manifest(repo_root, &mut errors);
    check_brand_svgs(repo_root, &mut errors);
    check_git_hooks(repo_root, &mut errors);

    if !errors.is_empty() {
        for err in &errors {
            eprintln!("ERROR: {err}");
        }
        return Err(format!("Validation failed with {} error(s).", errors.len()));
    }
    println!("OK: pure-Rust layout, TOML configs, WiX manifest, brand SVGs, and hooks validated.");
    Ok(())
}

fn check_no_shell_scripts(repo_root: &Path, errors: &mut Vec<String>) {
    let scripts_dir = repo_root.join("scripts");
    if !scripts_dir.is_dir() {
        return;
    }
    let Ok(entries) = fs::read_dir(&scripts_dir) else {
        errors.push(format!("Cannot read {}", scripts_dir.display()));
        return;
    };
    let mut forbidden = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name.ends_with(".sh") || name.ends_with(".bash") || name.ends_with(".ps1") {
            forbidden.push(format!("scripts/{name}"));
        }
    }
    forbidden.sort();
    for rel in forbidden {
        errors.push(format!(
            "Forbidden shell or PowerShell script '{rel}'. Use pure Rust in crates/srx-xtask."
        ));
    }
}

fn check_toml_files(repo_root: &Path, errors: &mut Vec<String>) {
    for rel in [
        "VERSION",
        "deny.toml",
        ".srx/ste-glossary.toml",
        "rust-toolchain.toml",
    ] {
        let path = repo_root.join(rel);
        let Ok(content) = fs::read_to_string(&path) else {
            errors.push(format!("Missing or unreadable file '{rel}'."));
            continue;
        };
        if content.trim().is_empty() {
            errors.push(format!("File '{rel}' is empty."));
            continue;
        }
        if rel.ends_with(".toml")
            && let Err(msg) = check_toml_balance(&content)
        {
            errors.push(format!("Invalid TOML structure in '{rel}': {msg}"));
        }
    }
}

fn check_toml_balance(text: &str) -> Result<(), String> {
    let mut bracket_depth: i32 = 0;
    let mut brace_depth: i32 = 0;
    for (idx, raw_line) in text.lines().enumerate() {
        let line_no = idx + 1;
        let bytes = raw_line.as_bytes();
        let mut i = 0;
        let mut in_basic = false;
        let mut in_literal = false;
        while i < bytes.len() {
            let b = bytes[i];
            if in_basic {
                if b == b'\\' {
                    i += 2;
                    continue;
                }
                if b == b'"' {
                    in_basic = false;
                }
                i += 1;
                continue;
            }
            if in_literal {
                if b == b'\'' {
                    in_literal = false;
                }
                i += 1;
                continue;
            }
            if b == b'#' {
                break;
            }
            if b == b'"' {
                if i + 2 < bytes.len() && bytes[i + 1] == b'"' && bytes[i + 2] == b'"' {
                    return Ok(());
                }
                in_basic = true;
            } else if b == b'\'' {
                if i + 2 < bytes.len() && bytes[i + 1] == b'\'' && bytes[i + 2] == b'\'' {
                    return Ok(());
                }
                in_literal = true;
            } else if b == b'[' {
                bracket_depth += 1;
            } else if b == b']' {
                bracket_depth -= 1;
                if bracket_depth < 0 {
                    return Err(format!("unmatched ']' at line {line_no}"));
                }
            } else if b == b'{' {
                brace_depth += 1;
            } else if b == b'}' {
                brace_depth -= 1;
                if brace_depth < 0 {
                    return Err(format!("unmatched '}}' at line {line_no}"));
                }
            }
            i += 1;
        }
        if in_basic || in_literal {
            return Err(format!("unclosed quote at line {line_no}"));
        }
    }
    if bracket_depth != 0 {
        return Err("unclosed '['".to_owned());
    }
    if brace_depth != 0 {
        return Err("unclosed '{'".to_owned());
    }
    Ok(())
}

fn check_wxs_manifest(repo_root: &Path, errors: &mut Vec<String>) {
    let rel = "scripts/sharbh.wxs";
    let path = repo_root.join(rel);
    let Ok(content) = fs::read_to_string(&path) else {
        errors.push(format!("Missing or unreadable WiX manifest '{rel}'."));
        return;
    };
    let trimmed = content.trim();
    if !trimmed.contains("<Wix") || !trimmed.contains("</Wix>") {
        errors.push(format!(
            "WiX manifest '{rel}' must contain <Wix> and </Wix> tags."
        ));
    }
}

fn check_brand_svgs(repo_root: &Path, errors: &mut Vec<String>) {
    let dir = repo_root.join("brand/assets");
    if !dir.is_dir() {
        errors.push("Missing brand/assets directory.".to_owned());
        return;
    }
    let Ok(entries) = fs::read_dir(&dir) else {
        errors.push("Cannot read brand/assets directory.".to_owned());
        return;
    };
    let mut svgs = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("svg") {
            svgs.push(path);
        }
    }
    svgs.sort();
    if svgs.is_empty() {
        errors.push("No SVG files found in brand/assets.".to_owned());
        return;
    }
    for path in svgs {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown.svg");
        let Ok(content) = fs::read_to_string(&path) else {
            errors.push(format!("Cannot read brand/assets/{name}."));
            continue;
        };
        let trimmed = content.trim();
        let has_open = trimmed.starts_with("<svg")
            || (trimmed.starts_with("<?xml") && trimmed.contains("<svg"));
        let has_close = trimmed.ends_with("</svg>");
        if !has_open || !has_close {
            errors.push(format!(
                "Invalid SVG wrapper in brand/assets/{name} (expected <svg ...>...</svg>)."
            ));
        }
    }
}

fn check_git_hooks(repo_root: &Path, errors: &mut Vec<String>) {
    for name in ["pre-commit", "pre-push", "reference-transaction"] {
        let rel = format!(".githooks/{name}");
        let path = repo_root.join(&rel);
        let Ok(content) = fs::read_to_string(&path) else {
            errors.push(format!("Missing Git hook '{rel}'."));
            continue;
        };
        if !content.contains("cargo xtask hook") && !content.contains("srx-xtask hook") {
            errors.push(format!(
                "Git hook '{rel}' must delegate to 'cargo xtask hook' or 'srx-xtask hook'."
            ));
        }
    }
}
