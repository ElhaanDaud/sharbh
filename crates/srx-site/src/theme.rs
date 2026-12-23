use crate::cli::SiteTarget;
use crate::error::SiteError;
use crate::{MAX_SITE_BINARY_FILE_BYTES, read_regular_bytes_capped};
use srx_docgen::tokens::{BrandTokens, Rgb8, ThemeResolved};
use srx_research::sha256::sha256_bytes;
use std::collections::HashSet;
use std::fs;
use std::path::Path;

pub const SITE_CSS: &str = include_str!("../assets/tokens.css");
pub const ARCADE_CSS: &str = include_str!("../assets/arcade.css");

#[derive(Debug, Clone, Default)]
pub struct ArcadeIntegrity {
    pub boot_js_sri: String,
    pub wasm_sri: String,
}

pub fn sha256_sri(bytes: &[u8]) -> String {
    let digest = sha256_bytes(bytes);
    format!("sha256-{}", base64_encode(&digest))
}

pub fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    let mut i = 0;
    while i < input.len() {
        let b0 = input[i];
        let b1 = if i + 1 < input.len() { input[i + 1] } else { 0 };
        let b2 = if i + 2 < input.len() { input[i + 2] } else { 0 };
        out.push(TABLE[(b0 >> 2) as usize] as char);
        out.push(TABLE[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
        if i + 1 < input.len() {
            out.push(TABLE[(((b1 & 0x0f) << 2) | (b2 >> 6)) as usize] as char);
        } else {
            out.push('=');
        }
        if i + 2 < input.len() {
            out.push(TABLE[(b2 & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
        i += 3;
    }
    out
}

/// Canonical 11-family Sharbh Trinity registry:
/// `(radio_id, family_slug, display_name, subtitle, dark_slug, light_slug)`.
pub const THEME_FAMILIES: &[(&str, &str, &str, &str, &str, &str)] = &[
    (
        "fam-sharbh",
        "sharbh",
        "Sharbh",
        "Sovereign Forge",
        "sharbh-dark",
        "sharbh-light",
    ),
    (
        "theme-parchment",
        "patra",
        "Patra",
        "Archival Folio",
        "patra-dark",
        "patra-light",
    ),
    (
        "theme-twilight",
        "sandhya",
        "Sandhya",
        "Astral Twilight",
        "sandhya-dark",
        "sandhya-light",
    ),
    (
        "theme-oled",
        "shunya",
        "Shunya",
        "Zero Emission (OLED / E-Ink)",
        "shunya-dark",
        "shunya-light",
    ),
    (
        "fam-sutra",
        "sutra",
        "Sutra",
        "Monastic Olive-Stone",
        "sutra-dark",
        "sutra-light",
    ),
    (
        "fam-aranya",
        "aranya",
        "Aranya",
        "Botanical Canopy",
        "aranya-dark",
        "aranya-light",
    ),
    (
        "fam-nalanda",
        "nalanda",
        "Nalanda",
        "Fired Terracotta",
        "nalanda-dark",
        "nalanda-light",
    ),
    (
        "fam-yantra",
        "yantra",
        "Yantra",
        "Verdigris Blueprint",
        "yantra-dark",
        "yantra-light",
    ),
    (
        "fam-shulni",
        "shulni",
        "Shulni",
        "Emerald Obsidian & Mint",
        "shulni-dark",
        "shulni-light",
    ),
    (
        "fam-prangri",
        "prangri",
        "Prangri",
        "Sovereign Crest",
        "prangri-dark",
        "prangri-light",
    ),
    (
        "fam-hc",
        "hc",
        "High Contrast",
        "WCAG AAA Baselines",
        "hc-dark",
        "hc-light",
    ),
];

pub fn write_theme_and_assets(
    repo_root: &Path,
    out_dir: &Path,
    tokens: Option<&BrandTokens>,
    target: SiteTarget,
    arcade_dir: Option<&Path>,
) -> Result<Option<ArcadeIntegrity>, SiteError> {
    let assets_dir = out_dir.join("assets");
    fs::create_dir_all(&assets_dir)?;
    let mut core_css = String::from(SITE_CSS);
    let mut studio_css = String::from(
        "/* --- /brand/ 10-Family Trinity Studio + High Contrast + 44 CVD States --- */\n",
    );
    if let Some(bt) = tokens {
        core_css.push('\n');
        core_css.push_str(&emit_core_token_css(bt));
        studio_css.push_str(&emit_studio_token_css(bt));
    }
    fs::write(assets_dir.join("site.css"), core_css)?;
    fs::write(assets_dir.join("studio.css"), studio_css)?;

    let mut arcade_integrity = None;
    if target == SiteTarget::Website
        && let Some(src_dir) = arcade_dir
    {
        let wasm_src = src_dir.join("srx_arcade.wasm");
        let boot_src = src_dir.join("boot.js");
        if !wasm_src.is_file() || !boot_src.is_file() {
            return Err(SiteError::InvalidManifest(format!(
                "Arcade dir '{}' must contain srx_arcade.wasm and boot.js.",
                src_dir.display()
            )));
        }
        let wasm_bytes = read_regular_bytes_capped(&wasm_src, MAX_SITE_BINARY_FILE_BYTES)?;
        let boot_bytes = read_regular_bytes_capped(&boot_src, MAX_SITE_BINARY_FILE_BYTES)?;
        let arcade_dst = assets_dir.join("arcade");
        fs::create_dir_all(&arcade_dst)?;
        fs::write(arcade_dst.join("srx_arcade.wasm"), &wasm_bytes)?;
        fs::write(arcade_dst.join("boot.js"), &boot_bytes)?;
        fs::write(assets_dir.join("arcade.css"), ARCADE_CSS)?;
        arcade_integrity = Some(ArcadeIntegrity {
            boot_js_sri: sha256_sri(&boot_bytes),
            wasm_sri: sha256_sri(&wasm_bytes),
        });
    }

    let brand_src = repo_root.join("brand/assets");
    let brand_dst = assets_dir.join("brand");
    fs::create_dir_all(&brand_dst)?;
    if brand_src.is_dir() {
        let mut entries: Vec<_> = fs::read_dir(&brand_src)?.filter_map(Result::ok).collect();
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            if ft.is_symlink() || !ft.is_file() {
                continue;
            }
            let path = entry.path();
            let name = entry.file_name();
            let ext_ok = path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
                matches!(
                    e.to_ascii_lowercase().as_str(),
                    "svg" | "png" | "jpg" | "jpeg" | "webp" | "gif"
                )
            });
            if ext_ok {
                let bytes = read_regular_bytes_capped(&path, MAX_SITE_BINARY_FILE_BYTES)?;
                fs::write(brand_dst.join(name), bytes)?;
            }
        }
    }
    Ok(arcade_integrity)
}

/// Removes files in `out_dir/assets/brand` not referenced by any HTML or `assets/site.css`.
pub fn prune_unreferenced_brand_assets(out_dir: &Path) -> Result<(), SiteError> {
    let brand_dir = out_dir.join("assets/brand");
    if !brand_dir.is_dir() {
        return Ok(());
    }
    let mut candidates = Vec::new();
    for entry in fs::read_dir(&brand_dir)? {
        let entry = entry?;
        let ft = entry.file_type()?;
        if ft.is_symlink() || !ft.is_file() {
            continue;
        }
        let path = entry.path();
        if let Some(name) = entry.file_name().to_str() {
            candidates.push((name.to_owned(), path));
        }
    }
    if candidates.is_empty() {
        return Ok(());
    }

    let mut scan_files = Vec::new();
    collect_html_files(out_dir, &mut scan_files)?;
    for css_name in ["assets/site.css", "assets/studio.css", "assets/arcade.css"] {
        let css_path = out_dir.join(css_name);
        if css_path.is_file() {
            scan_files.push(css_path);
        }
    }

    let mut referenced = HashSet::new();
    let mut remaining: Vec<(&str, String)> = candidates
        .iter()
        .map(|(name, _)| (name.as_str(), format!("assets/brand/{name}")))
        .collect();

    for path in scan_files {
        if remaining.is_empty() {
            break;
        }
        let Ok(content) = fs::read_to_string(&path) else {
            continue;
        };
        remaining.retain(|(name, needle)| {
            if content.contains(needle.as_str()) {
                referenced.insert((*name).to_owned());
                false
            } else {
                true
            }
        });
    }

    for (name, path) in candidates {
        if !referenced.contains(&name) {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

fn collect_html_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) -> Result<(), SiteError> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let ft = entry.file_type()?;
        if ft.is_symlink() {
            continue;
        }
        let path = entry.path();
        if ft.is_dir() {
            collect_html_files(&path, out)?;
        } else if ft.is_file() && path.extension().and_then(|e| e.to_str()) == Some("html") {
            out.push(path);
        }
    }
    Ok(())
}

fn rgba(rgb: Rgb8, alpha: &str) -> String {
    format!("rgba({}, {}, {}, {alpha})", rgb.r, rgb.g, rgb.b)
}

fn emit_core_token_css(bt: &BrandTokens) -> String {
    let mut out = String::from(
        "/* --- Default Sharbh Precision Foundry syntax, diff & CVD tokens from brand/tokens.toml --- */\n",
    );
    let mut auto_light_body = String::new();

    if let Some(theme) = bt.themes.get("sharbh-dark") {
        emit_syntax_block(&mut out, ":root", theme);
        emit_cvd_block(&mut out, ":root:has(#cvd-safe:checked)", theme);
    }
    if let Some(theme) = bt.themes.get("sharbh-light") {
        emit_syntax_block(&mut out, ":root:has(#theme-light:checked)", theme);
        emit_syntax_block(
            &mut auto_light_body,
            "  :root:has(#theme-auto:checked), :root:not(:has(.theme-radio))",
            theme,
        );
        emit_cvd_block(
            &mut out,
            ":root:has(#theme-light:checked):has(#cvd-safe:checked)",
            theme,
        );
        emit_cvd_block(
            &mut auto_light_body,
            "  :root:has(#theme-auto:checked):has(#cvd-safe:checked)",
            theme,
        );
    }

    if !auto_light_body.is_empty() {
        out.push_str("@media (prefers-color-scheme: light) {\n");
        out.push_str(&auto_light_body);
        out.push_str("}\n");
    }
    out
}

fn emit_studio_token_css(bt: &BrandTokens) -> String {
    let mut out = String::new();
    let mut auto_light_body = String::new();
    let mut swatch_dots = String::new();

    for &(radio_id, family_slug, _, _, dark_slug, light_slug) in &THEME_FAMILIES[1..] {
        let is_hc = family_slug == "hc";
        let is_flat = family_slug == "shunya";
        if let Some(dark) = bt.themes.get(dark_slug) {
            let sel = format!(":root:has(#{radio_id}:checked)");
            emit_chrome_block(&mut out, &sel, dark, is_hc, is_flat);
            if let (Some(canvas), Some(accent)) = (
                dark.chrome.get("bg_canvas"),
                dark.chrome.get("accent_primary"),
            ) {
                swatch_dots.push_str(&format!(
                    ".theme-dot--{family_slug} {{ background: linear-gradient(135deg, {} 50%, {} 50%); }}\n",
                    canvas.rgb.to_hex(),
                    accent.rgb.to_hex()
                ));
            }
        }
        if let Some(light) = bt.themes.get(light_slug) {
            let explicit_sel = format!(":root:has(#{radio_id}:checked):has(#theme-light:checked)");
            emit_chrome_block(&mut out, &explicit_sel, light, is_hc, is_flat);
            let auto_sel = format!("  :root:has(#{radio_id}:checked):has(#theme-auto:checked)");
            emit_chrome_block(&mut auto_light_body, &auto_sel, light, is_hc, is_flat);
        }
    }

    for &(radio_id, _, _, _, dark_slug, light_slug) in &THEME_FAMILIES[1..] {
        if let Some(dark) = bt.themes.get(dark_slug) {
            let sel = format!(":root:has(#{radio_id}:checked):has(#cvd-safe:checked)");
            emit_cvd_block(&mut out, &sel, dark);
        }
        if let Some(light) = bt.themes.get(light_slug) {
            let explicit_sel = format!(
                ":root:has(#{radio_id}:checked):has(#theme-light:checked):has(#cvd-safe:checked)"
            );
            emit_cvd_block(&mut out, &explicit_sel, light);
            let auto_sel = format!(
                "  :root:has(#{radio_id}:checked):has(#theme-auto:checked):has(#cvd-safe:checked)"
            );
            emit_cvd_block(&mut auto_light_body, &auto_sel, light);
        }
    }

    if !auto_light_body.is_empty() {
        out.push_str("@media (prefers-color-scheme: light) {\n");
        out.push_str(&auto_light_body);
        out.push_str("}\n");
    }
    if !swatch_dots.is_empty() {
        out.push_str(&swatch_dots);
    }
    out
}

fn emit_chrome_block(
    out: &mut String,
    selector: &str,
    theme: &ThemeResolved,
    is_hc: bool,
    is_flat: bool,
) {
    let c = &theme.chrome;
    let is_light = theme.polarity == "light";
    let mut body = String::new();
    body.push_str(if is_light {
        "  color-scheme: light;\n"
    } else {
        "  color-scheme: dark;\n"
    });
    if let Some(v) = c.get("bg_canvas") {
        body.push_str(&format!("  --srx-bg: {};\n", v.rgb.to_hex()));
        body.push_str(&format!("  --srx-header-bg: {};\n", v.rgb.to_hex()));
    }
    if is_light {
        if let Some(v) = c.get("bg_recessed") {
            let h = v.rgb.to_hex();
            body.push_str(&format!("  --srx-band: {h};\n  --srx-panel: {h};\n"));
        }
        if let Some(v) = c.get("bg_elevated") {
            body.push_str(&format!("  --srx-elevated: {};\n", v.rgb.to_hex()));
        }
        if let Some(v) = c.get("bg_overlay") {
            body.push_str(&format!("  --srx-overlay: {};\n", v.rgb.to_hex()));
        }
    } else {
        if let Some(v) = c.get("bg_recessed") {
            body.push_str(&format!("  --srx-band: {};\n", v.rgb.to_hex()));
        }
        if let Some(v) = c.get("bg_elevated") {
            body.push_str(&format!("  --srx-panel: {};\n", v.rgb.to_hex()));
        }
        if let Some(v) = c.get("bg_overlay") {
            body.push_str(&format!("  --srx-elevated: {};\n", v.rgb.to_hex()));
        }
        if let Some(v) = c.get("bg_hover") {
            body.push_str(&format!("  --srx-overlay: {};\n", v.rgb.to_hex()));
        }
    }
    if let Some(v) = c.get("fg_primary") {
        let h = v.rgb.to_hex();
        body.push_str(&format!("  --srx-ink: {h};\n  --srx-cta-bg: {h};\n"));
    }
    if let Some(v) = c.get("fg_secondary") {
        let h = v.rgb.to_hex();
        body.push_str(&format!(
            "  --srx-prose: {h};\n  --srx-cta-hover: {h};\n  --srx-gradient-mid: {h};\n"
        ));
    }
    if let Some(v) = c.get("fg_muted") {
        body.push_str(&format!("  --srx-muted: {};\n", v.rgb.to_hex()));
    }
    if let Some(v) = c.get("fg_inverse") {
        let h = v.rgb.to_hex();
        body.push_str(&format!("  --srx-cta-ink: {h};\n  --srx-info-ink: {h};\n"));
    }
    if is_hc {
        if let Some(v) = c.get("border_default") {
            body.push_str(&format!("  --srx-border: {};\n", v.rgb.to_hex()));
        }
        let strong = if is_light {
            c.get("fg_primary")
        } else {
            c.get("focus_ring")
        };
        if let Some(v) = strong {
            body.push_str(&format!("  --srx-border-strong: {};\n", v.rgb.to_hex()));
        }
        body.push_str("  --srx-aura-1: transparent;\n  --srx-aura-2: transparent;\n");
    } else if let Some(v) = c.get("border_subtle") {
        body.push_str(&format!("  --srx-border: {};\n", rgba(v.rgb, "0.28")));
    }
    if let Some(v) = c.get("accent_primary") {
        let h = v.rgb.to_hex();
        body.push_str(&format!(
            "  --srx-accent: {h};\n  --srx-accent-hi: {h};\n  --srx-accent-deep: {h};\n"
        ));
        body.push_str(&format!(
            "  --srx-accent-soft: {};\n  --srx-accent-glow: {};\n",
            rgba(v.rgb, "0.13"),
            rgba(v.rgb, "0.22")
        ));
        if !is_hc {
            body.push_str(&format!(
                "  --srx-border-strong: {};\n  --srx-aura-1: {};\n",
                rgba(v.rgb, "0.44"),
                rgba(v.rgb, if is_light { "0.10" } else { "0.14" })
            ));
        }
    }
    if let Some(v) = c.get("accent_on_primary") {
        body.push_str(&format!("  --srx-accent-ink: {};\n", v.rgb.to_hex()));
    }
    if let Some(v) = c.get("focus_ring") {
        let h = v.rgb.to_hex();
        body.push_str(&format!("  --srx-focus: {h};\n"));
        if !is_light {
            body.push_str(&format!("  --srx-link-hover: {h};\n"));
        }
    }
    if is_light && let Some(v) = c.get("fg_primary") {
        body.push_str(&format!("  --srx-link-hover: {};\n", v.rgb.to_hex()));
    }
    if let Some(v) = c.get("status_pass") {
        body.push_str(&format!(
            "  --srx-ok: {};\n  --srx-ok-soft: {};\n",
            v.rgb.to_hex(),
            rgba(v.rgb, "0.12")
        ));
    }
    if let Some(v) = c.get("status_warn") {
        body.push_str(&format!(
            "  --srx-warn: {};\n  --srx-warn-soft: {};\n",
            v.rgb.to_hex(),
            rgba(v.rgb, "0.12")
        ));
    }
    if let Some(v) = c.get("status_fail") {
        body.push_str(&format!(
            "  --srx-danger: {};\n  --srx-danger-soft: {};\n",
            v.rgb.to_hex(),
            rgba(v.rgb, "0.12")
        ));
    }
    if let Some(v) = c.get("status_info") {
        let h = v.rgb.to_hex();
        body.push_str(&format!(
            "  --srx-info: {h};\n  --srx-link: {h};\n  --srx-info-soft: {};\n",
            rgba(v.rgb, "0.12")
        ));
        if !is_hc {
            body.push_str(&format!("  --srx-aura-2: {};\n", rgba(v.rgb, "0.08")));
        }
    }
    if is_flat || is_hc {
        body.push_str(
            "  --srx-shadow-lg: 0 0 0 1px var(--srx-border);\n  --srx-shadow-md: 0 0 0 1px var(--srx-border);\n  --srx-shadow-glow: 0 0 0 1px var(--srx-border-strong);\n",
        );
    } else if is_light {
        body.push_str(
            "  --srx-shadow-lg: 0 24px 60px -28px rgba(0, 0, 0, 0.18), 0 0 0 1px var(--srx-border);\n  --srx-shadow-md: 0 12px 28px -18px rgba(0, 0, 0, 0.14);\n  --srx-shadow-glow: 0 0 0 1px var(--srx-border-strong), 0 16px 36px -22px var(--srx-accent-glow);\n",
        );
    } else {
        body.push_str(
            "  --srx-shadow-lg: 0 24px 64px -24px rgba(0, 0, 0, 0.82), 0 0 0 1px var(--srx-border);\n  --srx-shadow-md: 0 12px 32px -16px rgba(0, 0, 0, 0.72);\n  --srx-shadow-glow: 0 0 0 1px var(--srx-border-strong), 0 18px 44px -20px var(--srx-accent-glow);\n",
        );
    }
    emit_syntax_vars(&mut body, theme);
    out.push_str(&format!("{selector} {{\n{body}}}\n"));
}

fn emit_syntax_block(out: &mut String, selector: &str, theme: &ThemeResolved) {
    let mut body = String::new();
    emit_syntax_vars(&mut body, theme);
    if !body.is_empty() {
        out.push_str(&format!("{selector} {{\n{body}}}\n"));
    }
}

fn emit_syntax_vars(body: &mut String, theme: &ThemeResolved) {
    let pairs: &[(&str, &str)] = &[
        ("keyword", "--srx-syn-kw"),
        ("type", "--srx-syn-ty"),
        ("function", "--srx-syn-fn"),
        ("string", "--srx-syn-str"),
        ("number", "--srx-syn-num"),
        ("comment", "--srx-syn-cmt"),
        ("macro", "--srx-syn-mac"),
        ("property", "--srx-syn-prop"),
        ("operator", "--srx-syn-op"),
    ];
    for (key, var) in pairs {
        if let Some(c) = theme.syntax.get(*key) {
            body.push_str(&format!("  {var}: {};\n", c.rgb.to_hex()));
        }
    }
    if let Some(c) = theme.diff.get("add_fg") {
        body.push_str(&format!("  --srx-diff-add: {};\n", c.rgb.to_hex()));
    }
    if let Some(c) = theme.diff.get("del_fg") {
        body.push_str(&format!("  --srx-diff-del: {};\n", c.rgb.to_hex()));
    }
}

fn emit_cvd_block(out: &mut String, selector: &str, theme: &ThemeResolved) {
    let pairs: &[(&str, &str, Option<&str>)] = &[
        ("status_pass", "--srx-ok", Some("--srx-ok-soft")),
        ("status_warn", "--srx-warn", Some("--srx-warn-soft")),
        ("status_fail", "--srx-danger", Some("--srx-danger-soft")),
        ("status_info", "--srx-info", Some("--srx-info-soft")),
    ];
    let mut body = String::new();
    for (key, var, soft_opt) in pairs {
        if let Some(c) = theme.cvd_overrides.get(*key) {
            body.push_str(&format!("  {var}: {};\n", c.rgb.to_hex()));
            if let Some(soft_var) = soft_opt {
                body.push_str(&format!("  {soft_var}: {};\n", rgba(c.rgb, "0.14")));
            }
        }
    }
    if let Some(c) = theme.cvd_overrides.get("diff_add_fg") {
        body.push_str(&format!("  --srx-diff-add: {};\n", c.rgb.to_hex()));
    }
    if let Some(c) = theme.cvd_overrides.get("diff_del_fg") {
        body.push_str(&format!("  --srx-diff-del: {};\n", c.rgb.to_hex()));
    }
    if !body.is_empty() {
        out.push_str(&format!("{selector} {{\n{body}}}\n"));
    }
}

/// Vendored Lucide v0.511.0 (ISC) minimal inline SVG icons.
pub fn icon(name: &str) -> &'static str {
    match name {
        "check" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 6 9 17l-5-5"/></svg>"#
        }
        "x" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>"#
        }
        "shield" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/></svg>"#
        }
        "shield-alert" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="M12 8v4"/><path d="M12 16h.01"/></svg>"#
        }
        "layers" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83Z"/><path d="m22 17.65-9.17 4.16a2 2 0 0 1-1.66 0L2 17.65"/><path d="m22 12.65-9.17 4.16a2 2 0 0 1-1.66 0L2 12.65"/></svg>"#
        }
        "book-open" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 7v14"/><path d="M3 18a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h5a4 4 0 0 1 4 4 4 4 0 0 1 4-4h5a1 1 0 0 1 1 1v13a1 1 0 0 1-1 1h-6a3 3 0 0 0-3 3 3 3 0 0 0-3-3z"/></svg>"#
        }
        "gamepad-2" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><line x1="6" x2="10" y1="11" y2="11"/><line x1="8" x2="8" y1="9" y2="13"/><line x1="15" x2="15.01" y1="12" y2="12"/><line x1="18" x2="18.01" y1="10" y2="10"/><path d="M17.32 5H6.68a4 4 0 0 0-3.978 3.59c-.006.052-.01.101-.017.152C2.604 9.416 2 14.456 2 16a3 3 0 0 0 3 3c1 0 1.5-.5 2-1l1.414-1.414A2 2 0 0 1 9.828 16h4.344a2 2 0 0 1 1.414.586L17 18c.5.5 1 1 2 1a3 3 0 0 0 3-3c0-1.545-.604-6.584-.685-7.258-.007-.05-.011-.1-.017-.151A4 4 0 0 0 17.32 5z"/></svg>"#
        }
        "search" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>"#
        }
        "external-link" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M15 3h6v6"/><path d="M10 14 21 3"/><path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/></svg>"#
        }
        "github" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M15 22v-4a4.8 4.8 0 0 0-1-3.5c3 0 6-2 6-5.5.08-1.25-.27-2.48-1-3.5.28-1.15.28-2.35 0-3.5 0 0-1 0-3 1.5-2.64-.5-5.36-.5-8 0C6 2 5 2 5 2c-.3 1.15-.3 2.35 0 3.5A5.403 5.403 0 0 0 4 9c0 3.5 3 5.5 6 5.5-.39.49-.68 1.05-.85 1.65-.17.6-.22 1.23-.15 1.85v4"/><path d="M9 18c-4.51 2-5-2-7-2"/></svg>"#
        }
        "download" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" x2="12" y1="15" y2="3"/></svg>"#
        }
        "sun" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="4"/><path d="M12 2v2"/><path d="M12 20v2"/><path d="m4.93 4.93 1.41 1.41"/><path d="m17.66 17.66 1.41 1.41"/><path d="M2 12h2"/><path d="M20 12h2"/><path d="m6.34 17.66-1.41 1.41"/><path d="m19.07 4.93-1.41 1.41"/></svg>"#
        }
        "moon" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/></svg>"#
        }
        "sun-moon" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 8a2.83 2.83 0 0 0 4 4 4 4 0 1 1-4-4"/><path d="M12 2v2"/><path d="M12 20v2"/><path d="m4.9 4.9 1.4 1.4"/><path d="m17.7 17.7 1.4 1.4"/><path d="M2 12h2"/><path d="M20 12h2"/><path d="m6.3 17.7-1.4 1.4"/><path d="m19.1 4.9-1.4 1.4"/></svg>"#
        }
        "terminal" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polyline points="4 17 10 11 4 5"/><line x1="12" x2="20" y1="19" y2="19"/></svg>"#
        }
        "cpu" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect width="16" height="16" x="4" y="4" rx="2"/><rect width="6" height="6" x="9" y="9" rx="1"/><path d="M15 2v2"/><path d="M15 20v2"/><path d="M2 15h2"/><path d="M2 9h2"/><path d="M20 15h2"/><path d="M20 9h2"/><path d="M9 2v2"/><path d="M9 20v2"/></svg>"#
        }
        "arrow-right" => {
            r#"<svg class="icon arrow-glide" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 12h14"/><path d="m12 5 7 7-7 7"/></svg>"#
        }
        "palette" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="13.5" cy="6.5" r=".5" fill="currentColor"/><circle cx="17.5" cy="10.5" r=".5" fill="currentColor"/><circle cx="8.5" cy="7.5" r=".5" fill="currentColor"/><circle cx="6.5" cy="12.5" r=".5" fill="currentColor"/><path d="M12 2C6.5 2 2 6.5 2 12s4.5 10 10 10c.926 0 1.648-.746 1.648-1.688 0-.437-.18-.835-.437-1.125-.29-.289-.438-.652-.438-1.125a1.64 1.64 0 0 1 1.668-1.668h1.996c3.051 0 5.555-2.503 5.555-5.554C21.965 6.012 17.461 2 12 2z"/></svg>"#
        }
        "file-text" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/><path d="M10 9H8"/><path d="M16 13H8"/><path d="M16 17H8"/></svg>"#
        }
        "compass" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="10"/><polygon points="16.24 7.76 14.12 14.12 7.76 16.24 9.88 9.88 16.24 7.76"/></svg>"#
        }
        "lock" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect width="18" height="11" x="3" y="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg>"#
        }
        "git-branch" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><line x1="6" x2="6" y1="3" y2="15"/><circle cx="18" cy="6" r="3"/><circle cx="6" cy="18" r="3"/><path d="M18 9a9 9 0 0 1-9 9"/></svg>"#
        }
        "zap" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 14a1 1 0 0 1-.78-1.63l9.9-10.2a.5.5 0 0 1 .86.46l-1.92 6.02A1 1 0 0 0 13 10h7a1 1 0 0 1 .78 1.63l-9.9 10.2a.5.5 0 0 1-.86-.46l1.92-6.02A1 1 0 0 0 11 14z"/></svg>"#
        }
        "sparkles" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9.937 15.5A2 2 0 0 0 8.5 14.063l-6.135-1.582a.5.5 0 0 1 0-.962L8.5 9.936A2 2 0 0 0 9.937 8.5l1.582-6.135a.5.5 0 0 1 .963 0L14.063 8.5A2 2 0 0 0 15.5 9.937l6.135 1.581a.5.5 0 0 1 0 .964L15.5 14.063a2 2 0 0 0-1.437 1.437l-1.582 6.135a.5.5 0 0 1-.963 0z"/><path d="M20 3v4"/><path d="M22 5h-4"/><path d="M4 17v2"/><path d="M5 18H3"/></svg>"#
        }
        _ => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="12" cy="12" r="9"/></svg>"#
        }
    }
}

pub const ICON_NAMES: &[&str] = &[
    "check",
    "x",
    "shield",
    "shield-alert",
    "layers",
    "book-open",
    "gamepad-2",
    "search",
    "external-link",
    "github",
    "download",
    "sun",
    "moon",
    "sun-moon",
    "terminal",
    "cpu",
    "arrow-right",
    "palette",
    "file-text",
    "compass",
    "lock",
    "git-branch",
    "zap",
    "sparkles",
];
