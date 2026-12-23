//! First-party `srx icons` CLI subcommands backed by `srx-icons` (`0` added deps).

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Subcommand;
use serde_json::json;
use srx_icons::{
    DefaultIconRegistry, FILE_ICON_SPECS, FileTint, IconMode, IconRegistry, IconStyle,
    NERD_V3_COMPAT_VECTORS, OpticalSize, SHARBH_PUA_END, SHARBH_PUA_START, UI_ICON_SPECS,
    is_bidi_control, lookup_file_icon, lookup_ui_icon, render_android_vector_drawable, render_svg,
    resolve_file_icon, total_file_vector_bytes, total_trinity_vector_bytes, total_ui_vector_bytes,
    unique_nerd_vector_bytes, validate_bytecode, validate_repo_icon,
};

#[derive(Debug, Subcommand)]
pub(crate) enum IconsAction {
    /// Show active icon mode, catalog totals, and packed IR footprint.
    Status {
        #[arg(long)]
        json: bool,
    },
    /// Verify bytecode, unique IDs, Apache-2.0 tags, and SVG safety.
    Check {
        #[arg(long)]
        json: bool,
    },
    /// List semantic icons by set and optional substring filter.
    List {
        #[arg(long, default_value = "all")]
        set: String,
        #[arg(long)]
        filter: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Resolve a file or directory path with BiDi-safe demotion.
    Resolve {
        path: String,
        #[arg(long)]
        dir: bool,
        #[arg(long)]
        json: bool,
    },
    /// Render one semantic icon as SVG or Android VectorDrawable XML.
    Export {
        id: String,
        #[arg(long, default_value_t = 24)]
        size: u8,
        #[arg(long, default_value = "outline")]
        style: String,
        #[arg(long, default_value = "svg")]
        format: String,
        #[arg(long)]
        out: Option<PathBuf>,
    },
}

pub(crate) fn cmd_icons(action: IconsAction, icon_mode: IconMode) -> Result<ExitCode, String> {
    match action {
        IconsAction::Status { json } => cmd_status(icon_mode, json),
        IconsAction::Check { json } => cmd_check(json),
        IconsAction::List { set, filter, json } => {
            cmd_list(&set, filter.as_deref(), icon_mode, json)
        }
        IconsAction::Resolve { path, dir, json } => cmd_resolve(&path, dir, icon_mode, json),
        IconsAction::Export {
            id,
            size,
            style,
            format,
            out,
        } => cmd_export(&id, size, &style, &format, out.as_deref()),
    }
}

fn cmd_status(icon_mode: IconMode, as_json: bool) -> Result<ExitCode, String> {
    let reg = DefaultIconRegistry::new();
    let trinity_count = reg.all_specs().len();
    let ui_count = UI_ICON_SPECS.len();
    let file_count = FILE_ICON_SPECS.len();
    let nerd_v3_count = NERD_V3_COMPAT_VECTORS.len();
    let semantic_total = trinity_count + ui_count + file_count;
    let total = semantic_total + nerd_v3_count;

    let trinity_bytes = total_trinity_vector_bytes();
    let ui_bytes = total_ui_vector_bytes();
    let file_bytes = total_file_vector_bytes();
    let nerd_v3_unique_bytes = unique_nerd_vector_bytes();
    let unique_total_bytes = trinity_bytes + ui_bytes + file_bytes + nerd_v3_unique_bytes;
    let pua_range = format!("U+{SHARBH_PUA_START:04X}..=U+{SHARBH_PUA_END:04X}");
    let mode_slug = crate::icon_mode_slug(icon_mode);

    if as_json {
        let doc = json!({
            "icon_mode": mode_slug,
            "license": "Apache-2.0",
            "pua_range": pua_range,
            "counts": {
                "trinity": trinity_count,
                "ui": ui_count,
                "file": file_count,
                "semantic_total": semantic_total,
                "nerd_v3": nerd_v3_count,
                "total": total,
            },
            "bytes": {
                "trinity": trinity_bytes,
                "ui": ui_bytes,
                "file": file_bytes,
                "nerd_v3_unique": nerd_v3_unique_bytes,
                "unique_total_bytes": unique_total_bytes,
                "embedded_svg_bytes": 0,
                "embedded_font_bytes": 0,
            },
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())?
        );
    } else {
        println!("Sharbh Icon Status (Apache-2.0, 0 B static SVG, 0 B fonts):");
        println!("  icon_mode:           {mode_slug}");
        println!("  pua_range:           {pua_range}");
        println!(
            "  semantic_icons:      {semantic_total} ({trinity_count} trinity + {ui_count} ui + {file_count} file)"
        );
        println!("  nerd_v3_icons:       {nerd_v3_count}");
        println!("  total_icons:         {total}");
        println!("  unique_ir_bytes:     {unique_total_bytes}");
    }
    Ok(ExitCode::SUCCESS)
}

struct SemanticCheckItem<'a> {
    set: &'a str,
    id: &'a str,
    vector: &'a [u8],
    license_tag: &'a str,
    tui_unicode: &'a str,
    tui_ascii: &'a str,
    a11y_label: &'a str,
}

fn check_semantic_entry(
    item: SemanticCheckItem<'_>,
    seen_ids: &mut HashSet<String>,
    issues: &mut Vec<String>,
) -> usize {
    let SemanticCheckItem {
        set,
        id,
        vector,
        license_tag,
        tui_unicode,
        tui_ascii,
        a11y_label,
    } = item;
    if !seen_ids.insert(id.to_owned()) {
        issues.push(format!("{set}:{id}: duplicate semantic icon ID"));
    }
    if license_tag != "Apache-2.0" {
        issues.push(format!(
            "{set}:{id}: unexpected license tag '{license_tag}'"
        ));
    }
    if tui_unicode.is_empty() || !tui_unicode.chars().all(|c| (c as u32) <= 0xFFFF) {
        issues.push(format!("{set}:{id}: invalid BMP Unicode fallback"));
    }
    if tui_ascii.is_empty() || !tui_ascii.chars().all(|c| c.is_ascii_graphic()) {
        issues.push(format!("{set}:{id}: invalid ASCII fallback"));
    }
    if a11y_label.trim().is_empty() {
        issues.push(format!("{set}:{id}: empty AccessKit label"));
    }

    let cmds = match validate_bytecode(vector) {
        Ok(count) => count,
        Err(err) => {
            issues.push(format!("{set}:{id}: invalid vector bytecode ({err:?})"));
            return 0;
        }
    };

    let svg = render_svg(vector, OpticalSize::Size24, IconStyle::Outline);
    let svg_name = format!("{id}.svg");
    if let Err(err) = validate_repo_icon(&svg_name, svg.as_bytes()) {
        issues.push(format!("{set}:{id}: SVG failed validator ({err:?})"));
    }
    cmds
}

fn cmd_check(as_json: bool) -> Result<ExitCode, String> {
    let reg = DefaultIconRegistry::new();
    let trinity = reg.all_specs();
    let semantic_icons = trinity.len() + UI_ICON_SPECS.len() + FILE_ICON_SPECS.len();
    let total_icons = semantic_icons + NERD_V3_COMPAT_VECTORS.len();
    let unique_bytes = total_trinity_vector_bytes()
        + total_ui_vector_bytes()
        + total_file_vector_bytes()
        + unique_nerd_vector_bytes();

    let mut seen_ids = HashSet::with_capacity(semantic_icons);
    let mut issues = Vec::new();
    let mut ir_commands = 0usize;

    for spec in trinity {
        ir_commands += check_semantic_entry(
            SemanticCheckItem {
                set: "trinity",
                id: spec.id,
                vector: spec.vector,
                license_tag: spec.license_tag,
                tui_unicode: spec.tui_unicode,
                tui_ascii: spec.tui_ascii,
                a11y_label: spec.a11y_label,
            },
            &mut seen_ids,
            &mut issues,
        );
    }
    for spec in UI_ICON_SPECS {
        ir_commands += check_semantic_entry(
            SemanticCheckItem {
                set: "ui",
                id: spec.id,
                vector: spec.vector,
                license_tag: spec.license_tag,
                tui_unicode: spec.tui_unicode,
                tui_ascii: spec.tui_ascii,
                a11y_label: spec.a11y_label,
            },
            &mut seen_ids,
            &mut issues,
        );
    }
    for spec in FILE_ICON_SPECS {
        ir_commands += check_semantic_entry(
            SemanticCheckItem {
                set: "file",
                id: spec.id,
                vector: spec.vector,
                license_tag: spec.license_tag,
                tui_unicode: spec.tui_unicode,
                tui_ascii: spec.tui_ascii,
                a11y_label: spec.a11y_label,
            },
            &mut seen_ids,
            &mut issues,
        );
    }
    for &(cp, name, vector) in NERD_V3_COMPAT_VECTORS {
        match validate_bytecode(vector) {
            Ok(cmds) => ir_commands += cmds,
            Err(err) => {
                issues.push(format!(
                    "nerd_v3:U+{cp:04X}:{name}: invalid vector bytecode ({err:?})"
                ));
            }
        }
    }

    let ok = issues.is_empty();
    if as_json {
        let doc = json!({
            "ok": ok,
            "total_icons": total_icons,
            "semantic_icons": semantic_icons,
            "ir_commands": ir_commands,
            "unique_bytes": unique_bytes,
            "issues": issues,
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())?
        );
    } else if ok {
        println!(
            "OK: verified {total_icons} icons ({semantic_icons} semantic, {ir_commands} IR cmds, {unique_bytes} unique B)."
        );
    } else {
        eprintln!(
            "FAIL: icon verification found {} issue(s):",
            issues.len()
        );
        for issue in &issues {
            eprintln!("  - {issue}");
        }
    }

    Ok(if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn cmd_list(
    set: &str,
    filter: Option<&str>,
    icon_mode: IconMode,
    as_json: bool,
) -> Result<ExitCode, String> {
    let set_norm = set.trim().to_ascii_lowercase();
    let include_trinity = matches!(set_norm.as_str(), "all" | "trinity");
    let include_ui = matches!(set_norm.as_str(), "all" | "ui");
    let include_file = matches!(set_norm.as_str(), "all" | "file");
    if !include_trinity && !include_ui && !include_file {
        return Err(format!(
            "Unknown icon set '{set}'. Use all, trinity, ui, or file."
        ));
    }

    let filter_lc = filter.map(|f| f.trim().to_ascii_lowercase());
    let matches_filter = |id: &str, label: &str| match filter_lc.as_deref() {
        None | Some("") => true,
        Some(needle) => {
            id.to_ascii_lowercase().contains(needle) || label.to_ascii_lowercase().contains(needle)
        }
    };

    let reg = DefaultIconRegistry::new();
    let mut rows = Vec::new();

    if include_trinity {
        for spec in reg.all_specs() {
            if !matches_filter(spec.id, spec.a11y_label) {
                continue;
            }
            let pua = spec
                .tui_nerd_font
                .chars()
                .next()
                .map(|c| format!("U+{:04X}", c as u32));
            rows.push(json!({
                "set": "trinity",
                "id": spec.id,
                "symbol": reg.text_symbol(spec.id, icon_mode),
                "a11y_label": spec.a11y_label,
                "vector_bytes": spec.vector.len(),
                "pua": pua,
            }));
        }
    }
    if include_ui {
        for spec in UI_ICON_SPECS {
            if !matches_filter(spec.id, spec.a11y_label) {
                continue;
            }
            let symbol = if icon_mode == IconMode::AsciiOnly {
                spec.tui_ascii
            } else {
                spec.tui_unicode
            };
            let pua = spec.pua_codepoint.map(|cp| format!("U+{cp:04X}"));
            rows.push(json!({
                "set": "ui",
                "id": spec.id,
                "symbol": symbol,
                "a11y_label": spec.a11y_label,
                "vector_bytes": spec.vector.len(),
                "pua": pua,
            }));
        }
    }
    if include_file {
        for spec in FILE_ICON_SPECS {
            if !matches_filter(spec.id, spec.a11y_label) {
                continue;
            }
            let symbol = if icon_mode == IconMode::AsciiOnly {
                spec.tui_ascii
            } else {
                spec.tui_unicode
            };
            rows.push(json!({
                "set": "file",
                "id": spec.id,
                "symbol": symbol,
                "a11y_label": spec.a11y_label,
                "vector_bytes": spec.vector.len(),
                "pua": serde_json::Value::Null,
            }));
        }
    }

    if as_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&rows).map_err(|e| e.to_string())?
        );
    } else {
        for row in &rows {
            let set_name = row["set"].as_str().unwrap_or("");
            let id = row["id"].as_str().unwrap_or("");
            let symbol = row["symbol"].as_str().unwrap_or("");
            let label = row["a11y_label"].as_str().unwrap_or("");
            let bytes = row["vector_bytes"].as_u64().unwrap_or(0);
            println!("{set_name:<8} {symbol:<4} {id:<32} {bytes:>3} B  {label}");
        }
    }
    Ok(ExitCode::SUCCESS)
}

const fn file_tint_slug(tint: FileTint) -> &'static str {
    match tint {
        FileTint::Keyword => "keyword",
        FileTint::KeywordControl => "keyword-control",
        FileTint::Function => "function",
        FileTint::TypeName => "type-name",
        FileTint::String => "string",
        FileTint::Number => "number",
        FileTint::Constant => "constant",
        FileTint::Comment => "comment",
        FileTint::Operator => "operator",
        FileTint::Property => "property",
        FileTint::Attribute => "attribute",
        FileTint::MacroCall => "macro-call",
        FileTint::Tag => "tag",
    }
}

fn sanitize_terminal_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for c in input.chars() {
        if c.is_control() || is_bidi_control(c) {
            out.push('?');
        } else {
            out.push(c);
        }
    }
    out
}

fn cmd_resolve(
    path: &str,
    is_dir: bool,
    icon_mode: IconMode,
    as_json: bool,
) -> Result<ExitCode, String> {
    let resolved = resolve_file_icon(path, is_dir);
    let spec = resolved.icon.spec();
    let symbol = if icon_mode == IconMode::AsciiOnly {
        spec.tui_ascii
    } else {
        spec.tui_unicode
    };
    let tint = file_tint_slug(spec.tint);

    if as_json {
        let doc = json!({
            "path": path,
            "is_dir": is_dir,
            "icon_id": spec.id,
            "tint": tint,
            "symbol": symbol,
            "a11y_label": spec.a11y_label,
            "suspicious_name": resolved.suspicious_name,
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())?
        );
    } else {
        let safe_path = sanitize_terminal_text(path);
        println!(
            "{symbol} {}  (path={}, is_dir={is_dir}, tint={tint}, suspicious_name={}, label={})",
            spec.id, safe_path, resolved.suspicious_name, spec.a11y_label
        );
    }
    Ok(ExitCode::SUCCESS)
}

fn parse_optical_size(size: u8) -> Result<OpticalSize, String> {
    match size {
        16 => Ok(OpticalSize::Size16),
        20 => Ok(OpticalSize::Size20),
        24 => Ok(OpticalSize::Size24),
        48 => Ok(OpticalSize::Size48Tv),
        _ => Err(format!(
            "Unsupported optical size '{size}'. Use 16, 20, 24, or 48."
        )),
    }
}

fn parse_icon_style(style: &str) -> Result<IconStyle, String> {
    match style.trim().to_ascii_lowercase().as_str() {
        "outline" => Ok(IconStyle::Outline),
        "filled" => Ok(IconStyle::Filled),
        _ => Err(format!(
            "Unsupported icon style '{style}'. Use outline or filled."
        )),
    }
}

fn lookup_semantic_vector(id: &str) -> Option<(&'static str, &'static [u8])> {
    let reg = DefaultIconRegistry::new();
    reg.lookup(id)
        .map(|s| (s.id, s.vector))
        .or_else(|| lookup_ui_icon(id).map(|s| (s.id, s.vector)))
        .or_else(|| lookup_file_icon(id).map(|s| (s.id, s.vector)))
}

fn ensure_safe_output_path(path: &Path) -> Result<(), String> {
    if path.as_os_str().is_empty() {
        return Err("Output path cannot be empty.".to_owned());
    }

    if let Ok(meta) = fs::symlink_metadata(path) {
        if meta.file_type().is_symlink() {
            return Err(format!(
                "Refusing to write through symlink '{}'.",
                path.display()
            ));
        }
        if meta.file_type().is_dir() {
            return Err(format!(
                "Output path '{}' is a directory.",
                path.display()
            ));
        }
    }

    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        match fs::symlink_metadata(parent) {
            Ok(meta) => {
                if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
                    return Err(format!(
                        "Parent path '{}' must be a regular non-symlink directory.",
                        parent.display()
                    ));
                }
            }
            Err(_) => {
                fs::create_dir_all(parent).map_err(|e| {
                    format!(
                        "Failed to create output directory '{}': {e}",
                        parent.display()
                    )
                })?;
            }
        }
    }

    Ok(())
}

fn cmd_export(
    id: &str,
    size: u8,
    style: &str,
    format: &str,
    out: Option<&Path>,
) -> Result<ExitCode, String> {
    let optical = parse_optical_size(size)?;
    let icon_style = parse_icon_style(style)?;
    let format_norm = format.trim().to_ascii_lowercase();
    let (canonical_id, vector) =
        lookup_semantic_vector(id).ok_or_else(|| format!("Unknown icon ID '{id}'."))?;

    let payload = match format_norm.as_str() {
        "svg" => {
            let svg = render_svg(vector, optical, icon_style);
            let name = format!("{canonical_id}.svg");
            validate_repo_icon(&name, svg.as_bytes())
                .map_err(|err| format!("Rendered SVG failed validation ({err:?})."))?;
            svg
        }
        "android" => render_android_vector_drawable(vector, optical, icon_style),
        _ => {
            return Err(format!(
                "Unsupported export format '{format}'. Use svg or android."
            ));
        }
    };

    if let Some(dest) = out {
        ensure_safe_output_path(dest)?;
        fs::write(dest, payload.as_bytes())
            .map_err(|e| format!("Failed to write '{}': {e}", dest.display()))?;
        println!(
            "Wrote {canonical_id} ({} B) to {}",
            payload.len(),
            dest.display()
        );
    } else {
        println!("{payload}");
    }

    Ok(ExitCode::SUCCESS)
}
