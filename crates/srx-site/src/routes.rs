use crate::cli::{BuildMode, SiteTarget};
use crate::diagrams::{
    render_hero_crest_svg, render_ipc_topology_svg, render_subtrack_heatmap_svg,
    render_verdict_bar_svg,
};
use crate::error::SiteError;
use crate::ingest::{DocPage, SUBTRACK_DEFS, SiteData, ToolRow, strip_front_matter};
use crate::learn::{
    PERSONA_TRACKS, render_drill, render_game_cards, render_games_arcade,
    render_home_micro_playground, render_learn_hub, render_persona_track, render_play_hub,
};
use crate::markdown::{html_escape, render_markdown_doc};
use crate::theme::{THEME_FAMILIES, icon};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

const GH_PAGES_CSP: &str = "default-src 'none'; script-src 'none'; style-src 'self'; img-src 'self'; connect-src 'none'; base-uri 'none'; object-src 'none'";
const WEBSITE_HEADERS: &str = "/*\n  Content-Security-Policy: default-src 'none'; script-src 'none'; style-src 'self'; img-src 'self'; connect-src 'none'; frame-ancestors 'none'; base-uri 'none'; object-src 'none'\n  X-Frame-Options: DENY\n  X-Content-Type-Options: nosniff\n  Referrer-Policy: strict-origin-when-cross-origin\n\n/assets/*\n  Cache-Control: public, max-age=31536000, immutable\n";

#[derive(Debug, Clone)]
pub struct UrlResolver {
    pub origin: String,
    pub base_path: String,
}

impl UrlResolver {
    pub fn new(origin: &str, base_path: &str) -> Self {
        let clean_origin = origin.trim_end_matches('/').to_owned();
        let trimmed = base_path.trim().trim_matches('/');
        let clean_base = if trimmed.is_empty() {
            String::new()
        } else {
            format!("/{trimmed}")
        };
        Self {
            origin: clean_origin,
            base_path: clean_base,
        }
    }

    pub fn href(&self, route: &str) -> String {
        if route.starts_with("http://") || route.starts_with("https://") {
            return route.to_owned();
        }
        let path = if route.starts_with('/') {
            route.to_owned()
        } else {
            format!("/{route}")
        };
        if self.base_path.is_empty() {
            path
        } else {
            format!("{}{}", self.base_path, path)
        }
    }

    pub fn canonical(&self, route: &str) -> String {
        format!("{}{}", self.origin, self.href(route))
    }

    pub fn asset(&self, rel: &str) -> String {
        let clean = rel.trim_start_matches('/');
        self.href(&format!("/assets/{clean}"))
    }
}

#[derive(Debug, Clone)]
struct DocPrefix {
    guides: &'static str,
    specs: &'static str,
    adr: &'static str,
    features: &'static str,
    research: &'static str,
}

fn doc_prefix_for(target: SiteTarget) -> DocPrefix {
    match target {
        SiteTarget::Website => DocPrefix {
            guides: "/docs/guides",
            specs: "/docs/specs",
            adr: "/docs/adr",
            features: "/docs/features",
            research: "/docs/research",
        },
        SiteTarget::GhPages => DocPrefix {
            guides: "/guides",
            specs: "/specs",
            adr: "/adr",
            features: "/features",
            research: "/research",
        },
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DossierLinkMode {
    GitHub,
    LocalAudit,
    GhPagesAudit,
}

fn build_doc_route_map(
    data: &SiteData,
    target: SiteTarget,
    mode: BuildMode,
    p: &DocPrefix,
) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for d in &data.specs_docs {
        map.insert(d.rel_path.clone(), format!("{}/{}/", p.specs, d.slug));
    }
    for d in &data.adr_docs {
        map.insert(d.rel_path.clone(), format!("{}/{}/", p.adr, d.slug));
    }
    for d in &data.feature_docs {
        map.insert(d.rel_path.clone(), format!("{}/{}/", p.features, d.slug));
    }
    for d in &data.research_briefs {
        map.insert(d.rel_path.clone(), format!("{}/{}/", p.research, d.slug));
    }
    for d in &data.guide_docs {
        map.insert(d.rel_path.clone(), format!("{}/{}/", p.guides, d.slug));
    }
    map.insert("specs/README.md".to_owned(), format!("{}/", p.specs));
    map.insert("adr/README.md".to_owned(), format!("{}/", p.adr));
    map.insert("features/README.md".to_owned(), format!("{}/", p.features));
    map.insert("research/README.md".to_owned(), format!("{}/", p.research));
    if target == SiteTarget::Website {
        map.insert("features/matrix.md".to_owned(), "/matrix/".to_owned());
        map.insert("design/roadmap.md".to_owned(), "/roadmap/".to_owned());
        for (slug, doc) in &data.learn_handbooks {
            map.insert(doc.rel_path.clone(), format!("/learn/{slug}/"));
        }
    }
    if target == SiteTarget::GhPages && mode == BuildMode::Full {
        for tool in &data.tools {
            map.insert(tool.dossier_path.clone(), format!("/audit/{}/", tool.slug));
        }
    }
    map
}

pub fn emit_site(
    data: &SiteData,
    target: SiteTarget,
    mode: BuildMode,
    resolver: &UrlResolver,
    git_sha: &str,
    out_dir: &Path,
) -> Result<usize, SiteError> {
    let mut pages: BTreeMap<String, String> = BTreeMap::new();
    let mut static_files: BTreeMap<String, String> = BTreeMap::new();

    match target {
        SiteTarget::GhPages => {
            static_files.insert(".nojekyll".to_owned(), String::new());
            build_gh_pages(data, mode, resolver, git_sha, &mut pages, &mut static_files)?;
        }
        SiteTarget::Website => {
            static_files.insert("_headers".to_owned(), WEBSITE_HEADERS.to_owned());
            build_website(data, mode, resolver, git_sha, &mut pages, &mut static_files)?;
        }
    }

    for route in pages.keys() {
        if route == "/r" || route == "/r/" || route.starts_with("/r/") {
            return Err(SiteError::SecurityViolation(format!(
                "Route '{route}' is reserved for app.sharbh.dev and banned on {}.",
                target.as_str()
            )));
        }
    }

    let mut sitemap_urls: Vec<String> = Vec::new();
    for (route, html) in &pages {
        if route == "/404.html" {
            fs::write(out_dir.join("404.html"), html)?;
            continue;
        }
        let rel_dir = route.trim_matches('/');
        let dir = if rel_dir.is_empty() {
            out_dir.to_path_buf()
        } else {
            out_dir.join(rel_dir)
        };
        fs::create_dir_all(&dir)?;
        fs::write(dir.join("index.html"), html)?;
        sitemap_urls.push(resolver.canonical(route));
    }

    sitemap_urls.sort();
    let mut sitemap = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for u in &sitemap_urls {
        sitemap.push_str(&format!("  <url><loc>{}</loc></url>\n", html_escape(u)));
    }
    sitemap.push_str("</urlset>\n");
    static_files.insert("sitemap.xml".to_owned(), sitemap);
    static_files.insert(
        "robots.txt".to_owned(),
        format!(
            "User-agent: *\nAllow: /\nSitemap: {}\n",
            resolver.canonical("/sitemap.xml")
        ),
    );

    for (rel, content) in &static_files {
        let dest = out_dir.join(rel);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&dest, content)?;
    }

    Ok(pages.len())
}

struct ShellCtx<'a> {
    target: SiteTarget,
    resolver: &'a UrlResolver,
    data: &'a SiteData,
    git_sha: &'a str,
}

fn page_shell_compact(
    ctx: &ShellCtx<'_>,
    route: &str,
    title: &str,
    description: &str,
    body_html: &str,
) -> String {
    let ShellCtx {
        resolver,
        data,
        git_sha,
        ..
    } = *ctx;
    let nav_items: &[(&str, &str)] = &[
        ("/docs/", "Docs"),
        ("/specs/", "Specs"),
        ("/adr/", "ADRs"),
        ("/features/", "Features"),
        ("/research/", "Research"),
        ("/audit/", "Audit"),
        ("/games/", "Games"),
    ];
    let mut nav_links = String::new();
    for (path, label) in nav_items {
        let current = if route == *path || (path != &"/" && route.starts_with(path)) {
            " aria-current=\"page\""
        } else {
            ""
        };
        nav_links.push_str(&format!(
            "<a href=\"{}\"{current}>{label}</a>",
            resolver.href(path)
        ));
    }
    let page_title = format!("{title} — Sharbh");
    let short_sha: String = git_sha.chars().take(7).collect();
    let canonical = resolver.canonical(route);
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n\
<meta charset=\"utf-8\">\n\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
<title>{}</title>\n\
<meta name=\"description\" content=\"{}\">\n\
<link rel=\"canonical\" href=\"{}\">\n\
<meta http-equiv=\"Content-Security-Policy\" content=\"{GH_PAGES_CSP}\">\n\
<link rel=\"icon\" type=\"image/svg+xml\" href=\"{}\">\n\
<link rel=\"stylesheet\" href=\"{}\">\n\
</head>\n<body class=\"surface-telemetry\">\n\
<a class=\"skip-link\" href=\"#content\">Skip to content</a>\n\
<header class=\"site-header\"><div class=\"header-inner\">\
<a class=\"brand-link\" href=\"{}\"><img src=\"{}\" alt=\"\" width=\"26\" height=\"26\"><span>SHARBH</span></a>\
<nav class=\"nav-primary\" aria-label=\"Primary\">{nav_links}</nav>\
<div class=\"nav-actions\"><a class=\"nav-ext-link nav-pill-hide\" href=\"https://sharbh.dev/\">Forge</a></div>\
</div></header>\n\
<main id=\"content\"><div class=\"container\">\n{body_html}\n</div></main>\n\
<footer class=\"site-footer\"><div class=\"footer-bottom\"><div class=\"footer-inner\">\
<span><strong>SHARBH</strong> v{} &middot; {short_sha}</span>\
<span class=\"nowrap\">0 B JS &middot; 0 B WASM &middot; <a href=\"{}\">Audit Index</a> &middot; <a href=\"https://sharbh.dev/\">sharbh.dev</a></span>\
</div></div></footer>\n</body>\n</html>\n",
        html_escape(&page_title),
        html_escape(description),
        html_escape(&canonical),
        resolver.asset("brand/mark.svg"),
        resolver.asset("site.css"),
        resolver.href("/"),
        resolver.asset("brand/mark.svg"),
        html_escape(&data.facts.version),
        resolver.href("/audit/"),
    )
}

fn page_shell(
    ctx: &ShellCtx<'_>,
    route: &str,
    title: &str,
    description: &str,
    body_html: &str,
) -> String {
    let ShellCtx {
        target,
        resolver,
        data,
        git_sha,
    } = *ctx;
    let p = doc_prefix_for(target);
    let body_cls = match target {
        SiteTarget::Website => "surface-flagship",
        SiteTarget::GhPages => "surface-telemetry",
    };
    let nav_items: &[(&str, &str)] = match target {
        SiteTarget::Website => &[
            ("/docs/", "Docs"),
            ("/games/", "Games"),
            ("/tools/", "Tools"),
            ("/matrix/", "Matrix"),
            ("/learn/", "Learn"),
            ("/brand/", "Brand"),
        ],
        SiteTarget::GhPages => &[
            ("/docs/", "Docs"),
            ("/specs/", "Specs"),
            ("/adr/", "ADRs"),
            ("/features/", "Features"),
            ("/research/", "Research"),
            ("/audit/", "Audit"),
            ("/games/", "Games"),
        ],
    };
    let cross_link = match target {
        SiteTarget::GhPages => ("https://sharbh.dev/", "Forge"),
        SiteTarget::Website => ("https://sharbhdev.github.io/sharbh/", "GH Pages"),
    };
    let pill_text = if data.release_manifest.is_some() {
        format!("v{}", data.facts.version)
    } else if data.facts.version.starts_with("0.0.") {
        format!("v{} · Pre-ADE", data.facts.version)
    } else {
        format!("v{} · Pre-GA", data.facts.version)
    };
    let pill_class = if data.release_manifest.is_some() {
        "status-pill status-pill--ok nav-pill-hide"
    } else {
        "status-pill status-pill--warn nav-pill-hide"
    };

    let mut nav_links = String::new();
    let mut drawer_links = String::new();
    for (path, label) in nav_items {
        let current = if route == *path || (path != &"/" && route.starts_with(path)) {
            " aria-current=\"page\""
        } else {
            ""
        };
        let url = resolver.href(path);
        nav_links.push_str(&format!("<a href=\"{url}\"{current}>{label}</a>"));
        drawer_links.push_str(&format!("<a href=\"{url}\"{current}>{label}</a>"));
    }
    drawer_links.push_str(&format!(
        "<a href=\"{}\">{}</a><a href=\"https://github.com/SharbhDev/sharbh\">GitHub Source</a>",
        cross_link.0, cross_link.1
    ));

    let csp_meta = if target == SiteTarget::GhPages {
        format!("<meta http-equiv=\"Content-Security-Policy\" content=\"{GH_PAGES_CSP}\">\n")
    } else {
        String::new()
    };
    let page_title = if title == "Sharbh" {
        "Sharbh — Local-First Pure-Rust ADE".to_owned()
    } else {
        format!("{} — Sharbh", title)
    };
    let short_sha: String = git_sha.chars().take(7).collect();
    let canonical = resolver.canonical(route);

    let mut theme_radios = String::from(
        "<input class=\"theme-radio\" type=\"radio\" name=\"srx-theme\" id=\"theme-auto\" checked>\
<input class=\"theme-radio\" type=\"radio\" name=\"srx-theme\" id=\"theme-obsidian\">\
<input class=\"theme-radio\" type=\"radio\" name=\"srx-theme\" id=\"theme-light\">",
    );
    for (idx, &(radio_id, _, _, _, _, _)) in THEME_FAMILIES.iter().enumerate() {
        let chk = if idx == 0 { " checked" } else { "" };
        theme_radios.push_str(&format!(
            "<input class=\"theme-radio\" type=\"radio\" name=\"srx-family\" id=\"{radio_id}\"{chk}>"
        ));
    }
    theme_radios.push_str(
        "<input class=\"theme-radio\" type=\"checkbox\" id=\"cvd-safe\">\
<input class=\"theme-radio\" type=\"checkbox\" id=\"no-aura\">\n",
    );

    let mut embers = String::new();
    for _ in 0..14 {
        embers.push_str("<span class=\"ember\" aria-hidden=\"true\"></span>");
    }

    let mut fam_opts = String::new();
    for &(radio_id, slug, name, subtitle, _, _) in THEME_FAMILIES {
        fam_opts.push_str(&format!(
            "<label class=\"theme-opt\" for=\"{radio_id}\" title=\"{subtitle}\"><span class=\"theme-dot theme-dot--{slug}\"></span><span>{name}</span></label>"
        ));
    }
    let theme_drawer = format!(
        "<div id=\"theme-drawer\" class=\"theme-drawer\" popover=\"auto\">\
<div class=\"pop-head\"><strong>{} Theme Studio</strong><button type=\"button\" class=\"pop-close\" popovertarget=\"theme-drawer\" popovertargetaction=\"hide\">Esc</button></div>\
<div class=\"theme-mode-row\">\
<label class=\"theme-opt\" for=\"theme-light\">{} Day</label>\
<label class=\"theme-opt\" for=\"theme-auto\">{} Auto</label>\
<label class=\"theme-opt\" for=\"theme-obsidian\">{} Night</label>\
</div>\
<div class=\"theme-section-lbl\">10 Trinity Families + HC</div>\
<div class=\"theme-fam-grid\">{fam_opts}</div>\
<div class=\"theme-divider\">\
<label class=\"theme-opt\" for=\"cvd-safe\">{} CVD-Safe Overlay</label>\
<label class=\"theme-opt\" for=\"no-aura\">{} Pause Ambient Embers</label>\
</div>\
<p class=\"muted\">11 families · 44 live states · 0 B JS</p>\
</div>\n",
        icon("palette"),
        icon("sun"),
        icon("sun-moon"),
        icon("moon"),
        icon("shield"),
        icon("sparkles")
    );

    let qj_links: Vec<(&str, String, &str)> = vec![
        ("Docs Hub", resolver.href("/docs/"), "Hub"),
        ("Games Arcade", resolver.href("/games/"), "Game"),
        ("Cedar Gatekeeper", resolver.href("/games/cedar/"), "Game"),
        ("Token Golf", resolver.href("/games/tokens/"), "Game"),
        ("Trishula Lattice", resolver.href("/games/lattice/"), "Game"),
        ("CAS /undo", resolver.href("/games/undo/"), "Game"),
        (
            "Kernel Spec",
            resolver.href(&format!("{}/kernel/", p.specs)),
            "Spec",
        ),
        (
            "Sandbox Spec",
            resolver.href(&format!("{}/sandbox/", p.specs)),
            "Spec",
        ),
        (
            "Collab Spec",
            resolver.href(&format!("{}/collab/", p.specs)),
            "Spec",
        ),
        (
            "PTY Spec",
            resolver.href(&format!("{}/pty/", p.specs)),
            "Spec",
        ),
        (
            "ADR-0001 UI",
            resolver.href(&format!("{}/0001-ui/", p.adr)),
            "ADR",
        ),
        (
            "ADR-0007 Sandbox",
            resolver.href(&format!("{}/0007-sandbox/", p.adr)),
            "ADR",
        ),
        (
            "Architecture",
            resolver.href(&format!("{}/architecture/", p.guides)),
            "Guide",
        ),
        (
            "Design System",
            resolver.href(&format!("{}/design-system/", p.guides)),
            "Guide",
        ),
    ];
    let mut qj_html = String::new();
    for (lbl, url, cat) in qj_links {
        qj_html.push_str(&format!(
            "<a class=\"qj-link\" href=\"{url}\"><span>{lbl}</span><span class=\"qj-cat\">{cat}</span></a>"
        ));
    }
    let quick_jump = format!(
        "<div id=\"quick-jump\" class=\"quick-jump\" popover=\"auto\">\
<div class=\"pop-head\"><strong>{} Quick Jump</strong><button type=\"button\" class=\"pop-close\" popovertarget=\"quick-jump\" popovertargetaction=\"hide\">Esc</button></div>\
<p class=\"muted\">Jump to core docs and games, or use browser find on <a href=\"{}\">Docs Hub</a>.</p>\
<div class=\"qj-grid\">{qj_html}</div>\
</div>\n",
        icon("search"),
        resolver.href("/docs/")
    );

    let footer_tools = match target {
        SiteTarget::Website => resolver.href("/tools/"),
        SiteTarget::GhPages => resolver.href("/audit/"),
    };
    let footer_html = format!(
        "<footer class=\"site-footer\">\
<div class=\"footer-cols\">\
<div class=\"footer-col\"><h4>Platform</h4><ul>\
<li><a href=\"{}\">Home</a></li>\
<li><a href=\"{}\">Docs Hub</a></li>\
<li><a href=\"{}\">Games Arcade</a></li>\
<li><a href=\"{footer_tools}\">Tool Explorer</a></li>\
</ul></div>\
<div class=\"footer-col\"><h4>Specifications</h4><ul>\
<li><a href=\"{}\">Crate Specs</a></li>\
<li><a href=\"{}\">Accepted ADRs</a></li>\
<li><a href=\"{}\">Feature Specs</a></li>\
<li><a href=\"{}\">Research Briefs</a></li>\
</ul></div>\
<div class=\"footer-col\"><h4>Guides</h4><ul>\
<li><a href=\"{}\">Architecture</a></li>\
<li><a href=\"{}\">Design System</a></li>\
<li><a href=\"{}\">Iconography</a></li>\
<li><a href=\"{}\">AGENTS.md</a></li>\
</ul></div>\
<div class=\"footer-col\"><h4>Origins</h4><ul>\
<li><a href=\"https://sharbh.dev/\">sharbh.dev</a></li>\
<li><a href=\"https://sharbhdev.github.io/sharbh/\">sharbhdev.github.io/sharbh</a></li>\
<li><a href=\"https://github.com/SharbhDev/sharbh\">GitHub Source</a></li>\
</ul></div>\
</div>\
<div class=\"footer-bottom\"><div class=\"footer-inner\">\
<span><strong>SHARBH</strong> &middot; MIT License &middot; NOTICE &middot; ASD-STE100 Issue 9</span>\
<span class=\"nowrap\">0 B JS &middot; 0 B WASM &middot; Zero Trackers &middot; Commit <code>{}</code></span>\
</div></div></footer>\n",
        resolver.href("/"),
        resolver.href("/docs/"),
        resolver.href("/games/"),
        resolver.href(&format!("{}/", p.specs)),
        resolver.href(&format!("{}/", p.adr)),
        resolver.href(&format!("{}/", p.features)),
        resolver.href(&format!("{}/", p.research)),
        resolver.href(&format!("{}/architecture/", p.guides)),
        resolver.href(&format!("{}/design-system/", p.guides)),
        resolver.href(&format!("{}/iconography/", p.guides)),
        resolver.href(&format!("{}/agents/", p.guides)),
        html_escape(&short_sha),
    );

    format!(
        "<!doctype html>\n\
<html lang=\"en\">\n\
<head>\n\
<meta charset=\"utf-8\">\n\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
{csp_meta}<title>{}</title>\n\
<meta name=\"description\" content=\"{}\">\n\
<link rel=\"canonical\" href=\"{}\">\n\
<meta property=\"og:title\" content=\"{}\">\n\
<meta property=\"og:image\" content=\"{}\">\n\
<link rel=\"icon\" type=\"image/svg+xml\" href=\"{}\">\n\
<link rel=\"stylesheet\" href=\"{}\">\n\
</head>\n\
<body class=\"{body_cls}\">\n\
{theme_radios}\
<div class=\"page-backdrop\" aria-hidden=\"true\">{embers}</div>\n\
<a class=\"skip-link\" href=\"#content\">Skip to content</a>\n\
<header class=\"site-header\"><div class=\"header-inner\">\n\
<a class=\"brand-link\" href=\"{}\"><img src=\"{}\" alt=\"\" width=\"30\" height=\"30\"><span>SHARBH</span><span class=\"{pill_class}\">{}</span></a>\n\
<nav class=\"nav-primary\" aria-label=\"Primary\">{nav_links}</nav>\n\
<div class=\"nav-actions\">\n\
<button type=\"button\" class=\"nav-btn\" popovertarget=\"quick-jump\" accesskey=\"k\">{} <span class=\"nav-pill-hide\">Jump</span><span class=\"kbd-chip nav-pill-hide\">K</span></button>\n\
<div class=\"mode-switch\" role=\"group\" aria-label=\"Color mode\">\
<label class=\"mode-opt\" for=\"theme-light\" title=\"Day mode\">{}<span class=\"sr-only\">Day</span></label>\
<label class=\"mode-opt\" for=\"theme-auto\" title=\"Auto system mode\">{}<span class=\"sr-only\">Auto</span></label>\
<label class=\"mode-opt\" for=\"theme-obsidian\" title=\"Night mode\">{}<span class=\"sr-only\">Night</span></label>\
</div>\n\
<button type=\"button\" class=\"nav-btn\" popovertarget=\"theme-drawer\" aria-label=\"Theme Studio\">{} <span class=\"nav-pill-hide\">Theme</span></button>\n\
<a class=\"nav-ext-link nav-pill-hide\" href=\"{}\">{} {}</a>\n\
<a class=\"nav-icon-btn\" href=\"https://github.com/SharbhDev/sharbh\" aria-label=\"GitHub Repository\">{}</a>\n\
<details class=\"nav-drawer\"><summary>Menu</summary><nav class=\"nav-drawer-panel\" aria-label=\"Mobile\">{drawer_links}</nav></details>\n\
</div></div><div class=\"read-progress\" aria-hidden=\"true\"></div></header>\n\
{theme_drawer}{quick_jump}\
<main id=\"content\"><div class=\"container\">\n\
{body_html}\n\
</div></main>\n\
{footer_html}\
</body>\n\
</html>\n",
        html_escape(&page_title),
        html_escape(description),
        html_escape(&canonical),
        html_escape(&page_title),
        html_escape(&format!(
            "{}{}",
            resolver.origin,
            resolver.asset("brand/social-banner.jpg")
        )),
        html_escape(&resolver.asset("brand/mark.svg")),
        html_escape(&resolver.asset("site.css")),
        html_escape(&resolver.href("/")),
        html_escape(&resolver.asset("brand/mark.svg")),
        html_escape(&pill_text),
        icon("search"),
        icon("sun"),
        icon("sun-moon"),
        icon("moon"),
        icon("palette"),
        cross_link.0,
        cross_link.1,
        icon("external-link"),
        icon("github"),
    )
}

fn themed_svg_pair(resolver: &UrlResolver, stem: &str, alt: &str, w: u32, h: u32) -> String {
    format!(
        "<img class=\"svg-dark\" src=\"{}\" alt=\"{}\" width=\"{w}\" height=\"{h}\" loading=\"lazy\">\
<img class=\"svg-light\" src=\"{}\" alt=\"{}\" width=\"{w}\" height=\"{h}\" loading=\"lazy\">",
        resolver.asset(&format!("brand/{stem}-dark.svg")),
        html_escape(alt),
        resolver.asset(&format!("brand/{stem}-light.svg")),
        html_escape(alt),
    )
}

fn render_living_terminal_cinema() -> &'static str {
    "<input class=\"stage-cb\" type=\"checkbox\" id=\"term-pause\">\
<div class=\"term-cinema\">\
<span class=\"tc-line tc-l1\"><span class=\"syn-fn\">$ srx</span> verify --lane 0 --oracle holdout --cas #14 <span class=\"prompt-cursor\"></span></span>\
<span class=\"tc-line tc-l2\">[cedar] policy check: read ~/.ssh/id_ed25519 (0.18 ms)</span>\
<span class=\"tc-line tc-l3\">[BLOCK] FORBID HostSecrets · zero bytes leaked · audit #42</span>\
<span class=\"tc-line tc-l4\">[srx-oracle] turn #15 failed holdout test → invoking /undo #14</span>\
<span class=\"tc-line tc-l5\">[RESTORED] CAS #14 atomic (files + memory) · 1.4 ms · 11 MB RSS</span>\
</div>\
<div class=\"term-controls\"><span>Pure-CSS 14s terminal cinema · 0 B JS</span><label class=\"pause-btn\" for=\"term-pause\">Pause / Resume</label></div>"
}

fn render_doc_sidebar(
    data: &SiteData,
    p: &DocPrefix,
    resolver: &UrlResolver,
    active_route: &str,
) -> String {
    let mut s = String::from("<aside class=\"doc-sidebar\" aria-label=\"Documentation\">\n");
    let groups: &[(&str, &str, &[DocPage])] = &[
        ("Core Guides", p.guides, &data.guide_docs),
        ("Crate Specs", p.specs, &data.specs_docs),
        ("ADRs", p.adr, &data.adr_docs),
        ("Features", p.features, &data.feature_docs),
        ("Research", p.research, &data.research_briefs),
    ];
    for (heading, base, docs) in groups {
        if docs.is_empty() {
            continue;
        }
        let open_attr = if active_route.starts_with(&format!("{base}/")) {
            " open"
        } else {
            ""
        };
        s.push_str(&format!(
            "<details class=\"nav-group\"{open_attr}><summary><span>{heading}</span><span>{}</span></summary>\n<ul class=\"doc-nav-list\">\n",
            docs.len()
        ));
        for d in *docs {
            let route = format!("{base}/{}/", d.slug);
            let current = if route == active_route {
                " aria-current=\"page\""
            } else {
                ""
            };
            s.push_str(&format!(
                "<li><a href=\"{}\"{current}>{}</a></li>\n",
                resolver.href(&route),
                html_escape(&d.title)
            ));
        }
        s.push_str("</ul></details>\n");
    }
    s.push_str("</aside>\n");
    s
}

#[allow(clippy::too_many_arguments)]
fn emit_doc_section(
    ctx: &ShellCtx<'_>,
    data: &SiteData,
    p: &DocPrefix,
    route_map: &BTreeMap<String, String>,
    group_label: &str,
    section_base: &str,
    docs: &[DocPage],
    pages: &mut BTreeMap<String, String>,
) {
    let resolver = ctx.resolver;
    for (idx, doc) in docs.iter().enumerate() {
        let route = format!("{section_base}/{}/", doc.slug);
        let rendered = render_markdown_doc(
            &doc.body_md,
            &resolver.base_path,
            Some(&doc.source_dir),
            route_map,
        );
        let sidebar = render_doc_sidebar(data, p, resolver, &route);
        let mut toc_html = String::new();
        if !rendered.toc.is_empty() {
            toc_html.push_str(
                "<aside class=\"doc-toc\" aria-label=\"On this page\">\n\
<div class=\"sidebar-group-title\">On This Page</div>\n<ul>\n",
            );
            for item in &rendered.toc {
                let cls = if item.level == 3 {
                    " class=\"toc-h3\""
                } else {
                    ""
                };
                toc_html.push_str(&format!(
                    "<li><a{cls} href=\"#{}\">{}</a></li>\n",
                    html_escape(&item.slug),
                    html_escape(&item.text)
                ));
            }
            toc_html.push_str("</ul>\n</aside>\n");
        }
        let mut pager =
            String::from("<nav class=\"doc-pager\" aria-label=\"Document pagination\">");
        if idx > 0 {
            let prev = &docs[idx - 1];
            pager.push_str(&format!(
                "<a href=\"{}\"><span class=\"doc-pager-dir\">Previous</span><strong>{}</strong></a>",
                resolver.href(&format!("{section_base}/{}/", prev.slug)),
                html_escape(&prev.title)
            ));
        } else {
            pager.push_str("<span></span>");
        }
        if idx + 1 < docs.len() {
            let next = &docs[idx + 1];
            pager.push_str(&format!(
                "<a class=\"doc-pager-next\" href=\"{}\"><span class=\"doc-pager-dir\">Next</span><strong>{}</strong></a>",
                resolver.href(&format!("{section_base}/{}/", next.slug)),
                html_escape(&next.title)
            ));
        } else {
            pager.push_str("<span></span>");
        }
        pager.push_str("</nav>\n");
        let body = format!(
            "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / <a href=\"{}\">Docs</a> / <a href=\"{}\">{group_label}</a> / {}</p>\n\
<div class=\"doc-layout\">\n{sidebar}\
<article class=\"doc-article\">\n\
<div class=\"doc-meta-bar\">\
<span class=\"status-pill status-pill--accent\">{group_label}</span>\
<span>{} min read</span>\
<span>Source: <a href=\"https://github.com/SharbhDev/sharbh/blob/main/{}\"><code>{}</code></a></span>\
</div>\n{}\n{pager}</article>\n{toc_html}</div>\n",
            resolver.href("/"),
            resolver.href("/docs/"),
            resolver.href(&format!("{section_base}/")),
            html_escape(&doc.title),
            rendered.read_minutes,
            html_escape(&doc.rel_path),
            html_escape(&doc.rel_path),
            rendered.html
        );
        pages.insert(
            route.clone(),
            page_shell(ctx, &route, &doc.title, &doc.summary, &body),
        );
    }
}

fn render_docs_hub(data: &SiteData, p: &DocPrefix, resolver: &UrlResolver) -> String {
    let total_docs = data.guide_docs.len()
        + data.specs_docs.len()
        + data.adr_docs.len()
        + data.feature_docs.len()
        + data.research_briefs.len();
    let mut s = format!(
        "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / Docs</p>\n\
<div class=\"eyebrow\">{} FULL IN-SITE DOCUMENTATION &middot; {total_docs} RENDERED PAGES</div>\n\
<h1>Sharbh Documentation Hub</h1>\n\
<p class=\"lead\">Filter by role lens below. Every guide, crate spec, ADR, feature spec, and research brief renders in-site with syntax highlighting, compiled Mermaid SVGs, and TOC sidebars.</p>\n\
<input class=\"filter-input\" type=\"radio\" name=\"rl\" id=\"rl-all\" checked>\
<input class=\"filter-input\" type=\"radio\" name=\"rl\" id=\"rl-intern\">\
<input class=\"filter-input\" type=\"radio\" name=\"rl\" id=\"rl-dev\">\
<input class=\"filter-input\" type=\"radio\" name=\"rl\" id=\"rl-arch\">\
<input class=\"filter-input\" type=\"radio\" name=\"rl\" id=\"rl-pm\">\
<div class=\"filter-bar\">\
<label class=\"filter-pill\" for=\"rl-all\">All ({total_docs})</label>\
<label class=\"filter-pill\" for=\"rl-intern\">Intern</label>\
<label class=\"filter-pill\" for=\"rl-dev\">Developer</label>\
<label class=\"filter-pill\" for=\"rl-arch\">Architect</label>\
<label class=\"filter-pill\" for=\"rl-pm\">Product Manager</label>\
</div>\n<div class=\"grid grid-3 docs-lens-grid spotlight-grid\">\n",
        resolver.href("/"),
        icon("book-open")
    );
    let sections: &[(&str, &str, &str, &[DocPage])] = &[
        ("Guide", p.guides, "intern dev arch pm", &data.guide_docs),
        ("Spec", p.specs, "dev arch", &data.specs_docs),
        ("ADR", p.adr, "arch dev", &data.adr_docs),
        ("Feature", p.features, "dev pm intern", &data.feature_docs),
        ("Research", p.research, "arch pm", &data.research_briefs),
    ];
    for (badge, base, roles, docs) in sections {
        for d in *docs {
            s.push_str(&format!(
                "<a class=\"card-link\" data-roles=\"{roles}\" href=\"{}\"><div><div class=\"eyebrow\">{badge}</div><h3>{}</h3><p class=\"muted\">{}</p></div><span class=\"card-foot\">Read Doc {}</span></a>\n",
                resolver.href(&format!("{base}/{}/", d.slug)),
                html_escape(&d.title),
                html_escape(&d.summary),
                icon("arrow-right")
            ));
        }
    }
    s.push_str("</div>\n");
    s
}

fn render_doc_index_table(
    title: &str,
    lead: &str,
    docs: &[DocPage],
    base: &str,
    resolver: &UrlResolver,
) -> String {
    let mut s = format!(
        "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / <a href=\"{}\">Docs</a> / {}</p>\n\
<h1>{} ({})</h1>\n<p class=\"lead\">{}</p>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Document</th><th>Summary</th><th>Source</th></tr></thead><tbody>\n",
        resolver.href("/"),
        resolver.href("/docs/"),
        html_escape(title),
        html_escape(title),
        docs.len(),
        html_escape(lead)
    );
    for d in docs {
        s.push_str(&format!(
            "<tr><td><a href=\"{}\"><strong>{}</strong></a><br><code class=\"muted\">{}</code></td><td>{}</td><td class=\"nowrap\"><a href=\"https://github.com/SharbhDev/sharbh/blob/main/{}\">GitHub</a></td></tr>\n",
            resolver.href(&format!("{base}/{}/", d.slug)),
            html_escape(&d.title),
            html_escape(&d.slug),
            html_escape(&d.summary),
            html_escape(&d.rel_path)
        ));
    }
    s.push_str("</tbody></table></div>\n");
    s
}

fn build_gh_pages(
    data: &SiteData,
    mode: BuildMode,
    resolver: &UrlResolver,
    git_sha: &str,
    pages: &mut BTreeMap<String, String>,
    static_files: &mut BTreeMap<String, String>,
) -> Result<(), SiteError> {
    let p = doc_prefix_for(SiteTarget::GhPages);
    let route_map = build_doc_route_map(data, SiteTarget::GhPages, mode, &p);
    let dossier_link_mode = if mode == BuildMode::Full {
        DossierLinkMode::LocalAudit
    } else {
        DossierLinkMode::GitHub
    };
    let ctx = ShellCtx {
        target: SiteTarget::GhPages,
        resolver,
        data,
        git_sha,
    };
    let mut insert = |route: &str, title: &str, desc: &str, body: &str| {
        pages.insert(route.to_owned(), page_shell(&ctx, route, title, desc, body));
    };

    let total_docs = data.guide_docs.len()
        + data.specs_docs.len()
        + data.adr_docs.len()
        + data.feature_docs.len()
        + data.research_briefs.len();
    let verdict_svg = render_verdict_bar_svg(
        data.facts.dossiers.supersede,
        data.facts.dossiers.foundation,
        data.facts.dossiers.interop,
        data.facts.dossiers.disqualified,
    );
    let heatmap_svg = render_subtrack_heatmap_svg(&data.tools, "/audit", &|r| resolver.href(r));
    let short_sha: String = git_sha.chars().take(7).collect();

    let home = format!(
        "<section class=\"hero-split\">\n\
<div>\n\
<div class=\"hero-pills\">\
<span class=\"status-pill\"><span class=\"beacon-dot\"></span>Telemetry Deck · v{} · {short_sha}</span>\
</div>\n\
<h1 class=\"clip-title\"><span class=\"gradient-text\">Engineering &amp; Specification Deck</span></h1>\n\
<p class=\"lead\">Canonical Sharbh repository corpus: <strong>{total_docs} syntax-highlighted docs</strong>, {} verified papers, {}-tool clean-room audit, and <code>/llms.txt</code>.</p>\n\
<div class=\"btn-row\">\
<a class=\"btn btn-primary\" href=\"{}\">{} Browse {total_docs} Docs {}</a>\
<a class=\"btn\" href=\"{}\">{} Audit ({})</a>\
<a class=\"btn\" href=\"{}\"><code>/llms.txt</code></a>\
</div>\n\
</div>\n\
<div class=\"forge-beam\"><div class=\"ade-stage\">{}</div></div>\n\
</section>\n\
<section class=\"telemetry-rail\"><div class=\"rail-grid\">\
<div class=\"rail-cell\"><span class=\"rail-num\">{total_docs}</span><span class=\"rail-lbl\">Rendered Docs</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">{}</span><span class=\"rail-lbl\">Tool Dossiers</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">{}</span><span class=\"rail-lbl\">Verified Papers</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">{}</span><span class=\"rail-lbl\">Crate Partition</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">{}</span><span class=\"rail-lbl\">Specs + ADRs</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">0 B</span><span class=\"rail-lbl\">JS / WASM</span></div>\
</div></section>\n\
<section class=\"verdict-card reveal-card\">\n\
<div class=\"eyebrow\">{} CLEAN-ROOM VERDICT DISTRIBUTION</div>\n\
<h3>{} Analyzed Tools Across Four Verdict Tiers</h3>\n\
{verdict_svg}\n\
<div class=\"verdict-legend\">\
<a class=\"legend-item\" href=\"{}\"><span class=\"legend-dot legend-dot--sup\"></span><strong>{}</strong> Supersede</a>\
<a class=\"legend-item\" href=\"{}\"><span class=\"legend-dot legend-dot--fnd\"></span><strong>{}</strong> Foundation</a>\
<a class=\"legend-item\" href=\"{}\"><span class=\"legend-dot legend-dot--int\"></span><strong>{}</strong> Interop</a>\
<a class=\"legend-item\" href=\"{}\"><span class=\"legend-dot legend-dot--dis\"></span><strong>{}</strong> Disqualified</a>\
</div>\n\
</section>\n\
<section class=\"verdict-card reveal-card\">\n\
<div class=\"eyebrow\">CLICKABLE 20-SUBTRACK HEATMAP</div>\n\
<h3>Click Any Track Row to Inspect Filtered Dossiers</h3>\n\
<div class=\"diagram-wrap\">{heatmap_svg}</div>\n\
</section>\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">SPECIFICATION INDEX</div><h2>Explore Every Section In-Site</h2></div><a class=\"btn\" href=\"{}\">Open Docs Hub {}</a></div>\n\
<div class=\"grid grid-3 spotlight-grid reveal-card\">\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"icon-chip\">{}</div><h3>Core Guides ({})</h3><p>Architecture, concept brief, renderer, roadmap, and design system.</p></div><span class=\"card-foot\">Read Guides {}</span></a>\
<a class=\"card-link\" href=\"{}\"><div><div class=\"icon-chip icon-chip--info\">{}</div><h3>Crate Specs ({})</h3><p>Normative kernel, proto, PTY, sandbox, agent, and collab specs.</p></div><span class=\"card-foot\">Read Specs {}</span></a>\
<a class=\"card-link\" href=\"{}\"><div><div class=\"icon-chip\">{}</div><h3>Accepted ADRs ({})</h3><p>UI, CRDTs, search, VT, transport, sandbox, and microVMs.</p></div><span class=\"card-foot\">Read ADRs {}</span></a>\
<a class=\"card-link\" href=\"{}\"><div><div class=\"icon-chip icon-chip--ok\">{}</div><h3>Feature Specs ({})</h3><p>Terminal, editor, tokens, VCS, voice, and auth specs.</p></div><span class=\"card-foot\">Read Features {}</span></a>\
<a class=\"card-link\" href=\"{}\"><div><div class=\"icon-chip icon-chip--info\">{}</div><h3>Research ({} Papers)</h3><p>{} domain briefs plus pure-CSS filter and BibTeX export.</p></div><span class=\"card-foot\">Browse Research {}</span></a>\
<a class=\"card-link\" href=\"{}\"><div><div class=\"icon-chip icon-chip--danger\">{}</div><h3>Interactive Games (4)</h3><p>Cedar Gatekeeper, Token Golf, Trishula Lattice, and CAS /undo.</p></div><span class=\"card-foot\">Launch Arcade {}</span></a>\
</div>\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">SHARBH TRINITY ARTWORK</div><h2>Prangri, Sharbh, and Shulni</h2></div><a class=\"btn\" href=\"{}\">Iconography {}</a></div>\n\
<div class=\"cinema-frame\"><img class=\"cinema-img\" src=\"{}\" alt=\"Sharbh Trinity banner showing Prangri, Sharbh, and Shulni\" width=\"1280\" height=\"720\" loading=\"lazy\"></div>\n\
<div class=\"grid grid-3\">\
<div class=\"gallery-card\"><img src=\"{}\" alt=\"Prangri hero artwork\" loading=\"lazy\"><div class=\"gallery-label\"><span>Prangri (Left Wing)</span><a href=\"{}\">prangri-hero.jpg</a></div></div>\
<div class=\"gallery-card\"><img src=\"{}\" alt=\"Sharbh hero artwork\" loading=\"lazy\"><div class=\"gallery-label\"><span>Sharbh (Center)</span><a href=\"{}\">hero.jpg</a></div></div>\
<div class=\"gallery-card\"><img src=\"{}\" alt=\"Shulni hero artwork\" loading=\"lazy\"><div class=\"gallery-label\"><span>Shulni (Right Wing)</span><a href=\"{}\">shulni-hero.jpg</a></div></div>\
</div>\n",
        html_escape(&data.facts.version),
        data.catalog.papers.len(),
        data.facts.dossiers.total,
        resolver.href("/docs/"),
        icon("book-open"),
        icon("arrow-right"),
        resolver.href("/audit/"),
        icon("search"),
        data.facts.dossiers.total,
        resolver.href("/llms.txt"),
        render_living_terminal_cinema(),
        data.facts.dossiers.total,
        data.catalog.papers.len(),
        data.facts.roadmap.total,
        data.specs_docs.len() + data.adr_docs.len(),
        icon("shield"),
        data.facts.dossiers.total,
        resolver.href("/audit/verdict/supersede/"),
        data.facts.dossiers.supersede,
        resolver.href("/audit/verdict/foundation/"),
        data.facts.dossiers.foundation,
        resolver.href("/audit/verdict/interop/"),
        data.facts.dossiers.interop,
        resolver.href("/audit/verdict/disqualified/"),
        data.facts.dossiers.disqualified,
        resolver.href("/docs/"),
        icon("arrow-right"),
        resolver.href("/guides/"),
        icon("compass"),
        data.guide_docs.len(),
        icon("arrow-right"),
        resolver.href("/specs/"),
        icon("cpu"),
        data.specs_docs.len(),
        icon("arrow-right"),
        resolver.href("/adr/"),
        icon("file-text"),
        data.adr_docs.len(),
        icon("arrow-right"),
        resolver.href("/features/"),
        icon("layers"),
        data.feature_docs.len(),
        icon("arrow-right"),
        resolver.href("/research/"),
        icon("sparkles"),
        data.catalog.papers.len(),
        data.research_briefs.len(),
        icon("arrow-right"),
        resolver.href("/games/"),
        icon("gamepad-2"),
        icon("arrow-right"),
        resolver.href("/guides/iconography/"),
        icon("arrow-right"),
        resolver.asset("brand/trinity-banner.jpg"),
        resolver.asset("brand/prangri-hero.jpg"),
        resolver.asset("brand/prangri-hero.jpg"),
        resolver.asset("brand/hero.jpg"),
        resolver.asset("brand/hero.jpg"),
        resolver.asset("brand/shulni-hero.jpg"),
        resolver.asset("brand/shulni-hero.jpg"),
    );
    insert(
        "/",
        "Engineering Docs",
        "Sharbh engineering telemetry deck, specs, ADRs, research, audit, and games.",
        &home,
    );
    insert(
        "/docs/",
        "Documentation Hub",
        "Full rendered Sharbh documentation hub.",
        &render_docs_hub(data, &p, resolver),
    );
    insert(
        "/guides/",
        "Core Guides",
        "Core architecture guides.",
        &render_doc_index_table(
            "Core Architecture Guides",
            "Essential overview, architecture, roadmap, brand system, and rules.",
            &data.guide_docs,
            p.guides,
            resolver,
        ),
    );
    insert(
        "/specs/",
        "Crate Specs",
        "Normative Rust crate specifications.",
        &render_doc_index_table(
            "Normative Crate Specifications",
            "Security invariants, kernel design, protocol contracts, and surfaces.",
            &data.specs_docs,
            p.specs,
            resolver,
        ),
    );
    insert(
        "/adr/",
        "ADRs",
        "Accepted Sharbh ADRs.",
        &render_doc_index_table(
            "Architecture Decision Records",
            "All accepted architectural decisions with rationale and trade-offs.",
            &data.adr_docs,
            p.adr,
            resolver,
        ),
    );
    insert(
        "/features/",
        "Feature Specs",
        "Sharbh feature specs.",
        &render_doc_index_table(
            "Feature Specifications",
            "Complete subsystem specs across terminal, editor, tokens, VCS, and voice.",
            &data.feature_docs,
            p.features,
            resolver,
        ),
    );

    let mut res_body = format!(
        "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / <a href=\"{}\">Docs</a> / Research</p>\n\
<h1>Verified Research Catalog ({} Papers, {} Domain Briefs)</h1>\n\
<p class=\"lead\">Read full domain briefs in-site below, download <a href=\"{}\"><code>references.bib</code></a>, or filter verified papers with pure CSS.</p>\n\
<div class=\"grid grid-3 spotlight-grid\">\n",
        resolver.href("/"),
        resolver.href("/docs/"),
        data.catalog.papers.len(),
        data.research_briefs.len(),
        resolver.href("/research/references.bib")
    );
    for b in &data.research_briefs {
        res_body.push_str(&format!(
            "<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">DOMAIN BRIEF</div><h3>{}</h3><p class=\"muted\">{}</p></div><span class=\"card-foot\">Read Brief {}</span></a>\n",
            resolver.href(&format!("{}/{}/", p.research, b.slug)),
            html_escape(&b.title),
            html_escape(&b.summary),
            icon("arrow-right")
        ));
    }
    res_body.push_str("</div>\n<h2>Verified Paper Catalog</h2>\n<input class=\"filter-input\" type=\"radio\" name=\"d\" id=\"d-all\" checked>");
    for dom in &data.catalog.domains {
        res_body.push_str(&format!(
            "<input class=\"filter-input\" type=\"radio\" name=\"d\" id=\"d-{}\">",
            html_escape(&dom.slug)
        ));
    }
    res_body.push_str(
        "<div class=\"filter-bar\"><label class=\"filter-pill\" for=\"d-all\">All</label>",
    );
    for dom in &data.catalog.domains {
        res_body.push_str(&format!(
            "<label class=\"filter-pill\" for=\"d-{}\">{}</label>",
            html_escape(&dom.slug),
            html_escape(&dom.slug)
        ));
    }
    res_body.push_str("</div>\n<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Title</th><th>Domain</th><th>Tier</th><th>Published</th><th>Link</th></tr></thead><tbody>\n");
    for paper in &data.catalog.papers {
        res_body.push_str(&format!(
            "<tr data-d=\"{}\"><td>{}</td><td><code>{}</code></td><td>{}</td><td class=\"nowrap\">{}</td><td><a href=\"{}\">Source</a></td></tr>\n",
            html_escape(&paper.domain),
            html_escape(&paper.title),
            html_escape(&paper.domain),
            html_escape(paper.trust_tier.as_str()),
            html_escape(&paper.published),
            html_escape(&paper.abs_url)
        ));
    }
    res_body.push_str("</tbody></table></div>\n");
    insert(
        "/research/",
        "Research Catalog",
        "Verified academic paper catalog and full in-site domain briefs.",
        &res_body,
    );

    if data.catalog.papers.is_empty() {
        static_files.insert("research/references.bib".to_owned(), String::new());
    } else {
        let mut bib = String::new();
        for paper in &data.catalog.papers {
            bib.push_str(&format!(
                "@misc{{{},\n  title = {{{}}},\n  year = {{{}}},\n  url = {{{}}}\n}}\n\n",
                paper.bibtex_key(),
                paper.title,
                paper.published.chars().take(4).collect::<String>(),
                paper.abs_url
            ));
        }
        static_files.insert("research/references.bib".to_owned(), bib);
    }

    let audit_body = render_tool_explorer(
        data,
        resolver,
        "/audit",
        "Clean-Room Tool Audit",
        "All analyzed tools grouped by verdict tier and 20 canonical sub-tracks.",
        dossier_link_mode,
    );
    insert(
        "/audit/",
        "Clean-Room Audit",
        "Sharbh clean-room tool repository audit.",
        &audit_body,
    );

    let href_fn = |r: &str| resolver.href(r);
    let prefix = format!("<a href=\"{}\">Home</a> / ", resolver.href("/"));
    insert(
        "/games/",
        "Interactive Games",
        "Four pure-HTML/CSS Sharbh simulators.",
        &render_games_arcade(&data.scenarios, &href_fn, "/games", &prefix),
    );
    for sc in &data.scenarios {
        let html = render_drill(sc, &data.scenarios, &route_map, &href_fn, "/games");
        insert(
            &format!("/games/{}/", sc.game),
            &sc.title,
            &sc.subtitle,
            &html,
        );
    }

    let full_links = if mode == BuildMode::Full {
        format!(
            "<li><a href=\"{}\">llms-full.txt</a> — Full normative Markdown corpus (excludes competitor dossiers).</li>\n\
<li><a href=\"{}\">rss.xml</a> — Changelog RSS 2.0 feed.</li>\n",
            resolver.href("/llms-full.txt"),
            resolver.href("/rss.xml")
        )
    } else {
        String::new()
    };
    let ref_body = format!(
        "<h1>Repository Reference and Governance</h1>\n<ul>\n\
<li><a href=\"{}\">AGENTS.md (in-site)</a> — Workspace rules and ASD-STE100 standard.</li>\n\
<li><a href=\"{}\">Brand Design System (in-site)</a> — 7 polarity themes and CVD floors.</li>\n\
{full_links}\
<li><a href=\"https://github.com/SharbhDev/sharbh/blob/main/CONTRIBUTING.md\">CONTRIBUTING.md</a> — Signed commit policy.</li>\n\
<li><a href=\"https://github.com/SharbhDev/sharbh/blob/main/SECURITY.md\">SECURITY.md</a> — Disclosure policy.</li>\n\
</ul>\n",
        resolver.href("/guides/agents/"),
        resolver.href("/guides/design-system/")
    );
    insert(
        "/reference/",
        "Reference",
        "Governance and security reference.",
        &ref_body,
    );

    let mut llms = format!(
        "# Sharbh\n\n> Local-first pure-Rust Agentic Development Environment (ADE). Version: {}.\n\n## Normative Specs\n",
        data.facts.version
    );
    for d in &data.specs_docs {
        llms.push_str(&format!(
            "- [{}]({})\n",
            d.title,
            resolver.canonical(&format!("{}/{}/", p.specs, d.slug))
        ));
    }
    llms.push_str("\n## ADRs\n");
    for d in &data.adr_docs {
        llms.push_str(&format!(
            "- [{}]({})\n",
            d.title,
            resolver.canonical(&format!("{}/{}/", p.adr, d.slug))
        ));
    }
    llms.push_str("\n## Website\n- [sharbh.dev](https://sharbh.dev/)\n");
    static_files.insert("llms.txt".to_owned(), llms);

    let not_found = format!(
        "<h1>404 — Page Not Found</h1>\n<p>Return to <a href=\"{}\">Telemetry Home</a>, <a href=\"{}\">Docs Hub</a>, or <a href=\"{}\">Games</a>.</p>\n",
        resolver.href("/"),
        resolver.href("/docs/"),
        resolver.href("/games/")
    );
    insert("/404.html", "Not Found", "Page not found.", &not_found);

    if mode == BuildMode::Full {
        let mut llms_full = format!(
            "# Sharbh Normative Corpus (v{})\n\n> Normative guides, crate specs, ADRs, feature specs, and persona handbooks. Excludes competitor dossiers.\n",
            data.facts.version
        );
        let groups: &[&[DocPage]] = &[
            &data.guide_docs,
            &data.specs_docs,
            &data.adr_docs,
            &data.feature_docs,
        ];
        for docs in groups {
            for d in *docs {
                if d.rel_path == "features/unified.md" {
                    continue;
                }
                llms_full.push_str(&format!(
                    "\n---\n\n<!-- source: {} -->\n{}\n",
                    d.rel_path,
                    strip_front_matter(&d.body_md).trim()
                ));
            }
        }
        for d in data.learn_handbooks.values() {
            llms_full.push_str(&format!(
                "\n---\n\n<!-- source: {} -->\n{}\n",
                d.rel_path,
                strip_front_matter(&d.body_md).trim()
            ));
        }
        static_files.insert("llms-full.txt".to_owned(), llms_full);
        static_files.insert(
            "rss.xml".to_owned(),
            render_changelog_rss(&data.changelog_md, resolver, &data.facts.version),
        );
    }

    emit_doc_section(
        &ctx,
        data,
        &p,
        &route_map,
        "Guides",
        p.guides,
        &data.guide_docs,
        pages,
    );
    emit_doc_section(
        &ctx,
        data,
        &p,
        &route_map,
        "Specs",
        p.specs,
        &data.specs_docs,
        pages,
    );
    emit_doc_section(
        &ctx,
        data,
        &p,
        &route_map,
        "ADRs",
        p.adr,
        &data.adr_docs,
        pages,
    );
    emit_doc_section(
        &ctx,
        data,
        &p,
        &route_map,
        "Features",
        p.features,
        &data.feature_docs,
        pages,
    );
    emit_doc_section(
        &ctx,
        data,
        &p,
        &route_map,
        "Research",
        p.research,
        &data.research_briefs,
        pages,
    );
    insert_facet_pages(
        data,
        SiteTarget::GhPages,
        resolver,
        git_sha,
        "/audit",
        dossier_link_mode,
        pages,
    );
    if mode == BuildMode::Full {
        emit_audit_dossiers(&ctx, data, &route_map, pages)?;
    }
    Ok(())
}

fn build_website(
    data: &SiteData,
    mode: BuildMode,
    resolver: &UrlResolver,
    git_sha: &str,
    pages: &mut BTreeMap<String, String>,
    _static_files: &mut BTreeMap<String, String>,
) -> Result<(), SiteError> {
    let p = doc_prefix_for(SiteTarget::Website);
    let route_map = build_doc_route_map(data, SiteTarget::Website, mode, &p);
    let dossier_link_mode = if mode == BuildMode::Full {
        DossierLinkMode::GhPagesAudit
    } else {
        DossierLinkMode::GitHub
    };
    let ctx = ShellCtx {
        target: SiteTarget::Website,
        resolver,
        data,
        git_sha,
    };
    let mut insert = |route: &str, title: &str, desc: &str, body: &str| {
        pages.insert(route.to_owned(), page_shell(&ctx, route, title, desc, body));
    };

    let total_docs = data.guide_docs.len()
        + data.specs_docs.len()
        + data.adr_docs.len()
        + data.feature_docs.len()
        + data.research_briefs.len();
    let total_rounds: usize = data.scenarios.iter().map(|s| s.rounds.len()).sum();
    let verdict_svg = render_verdict_bar_svg(
        data.facts.dossiers.supersede,
        data.facts.dossiers.foundation,
        data.facts.dossiers.interop,
        data.facts.dossiers.disqualified,
    );

    let pre_code_badge = if data.release_manifest.is_none() {
        "<span class=\"status-pill status-pill--warn\">Target Budget · Pre-Code</span>"
    } else {
        "<span class=\"status-pill status-pill--ok\">Signed Release Active</span>"
    };

    let home = format!(
        "<section class=\"apple-hero\">\n\
{}\
<div class=\"hero-pills\"><span class=\"eyebrow\">SHARBH · PURE-RUST ADE</span>{pre_code_badge}</div>\
<h1 class=\"clip-title\"><span class=\"gradient-text\">Zero Trust. Native Speed.</span></h1>\
<p class=\"lead\">One memory-safe Rust workspace combining a terminal multiplexer, GPU editor, OS sandbox, and policy-bound agent runtime across six native surfaces.</p>\
<div class=\"btn-row\">\
<a class=\"btn btn-primary\" href=\"#live-playground\">{} Try Live Containment {}</a>\
<a class=\"btn\" href=\"{}\">{} Read {total_docs} Docs</a>\
<a class=\"btn\" href=\"{}\">{} Play {total_rounds} Rounds</a>\
</div>\
<div class=\"apple-hero-stage forge-beam\"><div class=\"ade-stage\">\
<input class=\"wb-radio\" type=\"radio\" name=\"wb\" id=\"wb-1\" checked>\
<input class=\"wb-radio\" type=\"radio\" name=\"wb\" id=\"wb-2\">\
<input class=\"wb-radio\" type=\"radio\" name=\"wb\" id=\"wb-3\">\
<div class=\"ade-topbar\">\
<div class=\"ade-dots\"><span class=\"ade-dot ade-dot--r\"></span><span class=\"ade-dot ade-dot--y\"></span><span class=\"ade-dot ade-dot--g\"></span></div>\
<div class=\"ade-tabs\">\
<label class=\"ade-tab\" for=\"wb-1\">Live Terminal</label>\
<label class=\"ade-tab\" for=\"wb-2\">Trishula</label>\
<label class=\"ade-tab\" for=\"wb-3\">Budgets</label>\
</div></div>\
<div class=\"ade-panes\">\
<div class=\"ade-pane ade-pane-1\">{}</div>\
<div class=\"ade-pane ade-pane-2\">{}</div>\
<div class=\"ade-pane ade-pane-3\">{}</div>\
</div></div></div>\n\
</section>\n\
<section class=\"telemetry-rail\"><div class=\"rail-grid\">\
<div class=\"rail-cell\"><span class=\"rail-num\">11 MB</span><span class=\"rail-lbl\">PTY Idle RSS</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">38 MB</span><span class=\"rail-lbl\">srxd Daemon</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">842 tok</span><span class=\"rail-lbl\">Base Prompt</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">{}</span><span class=\"rail-lbl\">Audited Tools</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">{}</span><span class=\"rail-lbl\">Runtime Crates</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">0 B</span><span class=\"rail-lbl\">JS / WASM</span></div>\
</div></section>\n\
<section class=\"manifesto-section\">\n\
<div class=\"eyebrow\">ARCHITECTURE MANIFESTO</div>\
<p class=\"manifesto-line\">Most ADEs wrap a browser and <span class=\"manifesto-accent\">trust every prompt</span>.</p>\
<p class=\"manifesto-line\">Sharbh compiles to native Rust with <span class=\"manifesto-accent\">fail-closed Cedar policy</span>.</p>\
<p class=\"manifesto-line\">Every command runs inside <span class=\"manifesto-accent\">isolated OS containment</span>.</p>\
<p class=\"manifesto-line\">Every mistake reverts cleanly with <span class=\"manifesto-accent\">atomic /undo</span>.</p>\
</section>\n\
<section class=\"stack-stage\">\n\
<div class=\"stack-sticky\">\
<div>\
<div class=\"eyebrow\">SCROLL-DRIVEN 3D ARCHITECTURE</div>\
<h2>Four Isolated Planes, One Daemon</h2>\
<p class=\"lead\">As you scroll, Sharbh separates into its four sovereign containment layers — keeping untrusted tool execution isolated from your host credentials and workspace history.</p>\
<div class=\"game-meta\"><span class=\"status-pill status-pill--accent\">Plane 4 · 6 Surfaces</span><span class=\"status-pill status-pill--info\">Plane 3 · Blind E2EE Relay</span><span class=\"status-pill status-pill--warn\">Plane 2 · srxd + CAS</span><span class=\"status-pill status-pill--ok\">Plane 1 · Tier 1–3 LSM</span></div>\
</div>\
<div class=\"stack-scene\"><div class=\"stack-iso\">\
<div class=\"stack-layer stack-l1\"><span class=\"stack-tag\">PLANE 01 · SANDBOX</span><span class=\"stack-title\">MicroVM · OS LSM · CoW Worktree</span></div>\
<div class=\"stack-layer stack-l2\"><span class=\"stack-tag\">PLANE 02 · KERNEL</span><span class=\"stack-title\">srxd · Cedar Gate · CAS /undo</span></div>\
<div class=\"stack-layer stack-l3\"><span class=\"stack-tag\">PLANE 03 · TRANSPORT</span><span class=\"stack-title\">Typed IPC · srx-relay (E2EE)</span></div>\
<div class=\"stack-layer stack-l4\"><span class=\"stack-tag\">PLANE 04 · SURFACES</span><span class=\"stack-title\">CLI · TUI · GUI · Web · Mobile · TV</span></div>\
</div></div>\
</div>\n\
</section>\n\
<section class=\"reveal-card\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">TRUE-SCALE TELEMETRY</div><h2>Engineered for Headroom</h2></div></div>\
<div class=\"grid grid-3\">\
<div class=\"card\"><span class=\"mega-stat\">38×</span><h3>Memory Efficiency</h3><p>11 MB PTY idle target versus 420+ MB Electron ADE baselines.</p></div>\
<div class=\"card\"><span class=\"mega-stat\">842</span><h3>Base Prompt Tokens</h3><p>Six-stage lossless compression cuts bloat before inference starts.</p></div>\
<div class=\"card\"><span class=\"mega-stat\">0 B</span><h3>Client JavaScript</h3><p>Zero runtime scripts or WASM on both static web surfaces.</p></div>\
</div>\
<div class=\"bento-12\">\
<div class=\"card span-7\">\
<div class=\"eyebrow\">TARGET IDLE MEMORY RATIO (TRUE SCALE)</div>\
<div class=\"bar-list\">\
<div class=\"bar-row\"><span>srx-pty (2.6%)</span><div class=\"bar-track\"><div class=\"bar-fill bar-fill--ok bar-w-3\"></div></div><span class=\"bar-num\">11 MB</span></div>\
<div class=\"bar-row\"><span>srxd kernel (9.0%)</span><div class=\"bar-track\"><div class=\"bar-fill bar-fill--gold bar-w-9\"></div></div><span class=\"bar-num\">38 MB</span></div>\
<div class=\"bar-row\"><span>Electron ADE (100%)</span><div class=\"bar-track\"><div class=\"bar-fill bar-fill--danger bar-w-100\"></div></div><span class=\"bar-num\">420+ MB</span></div>\
</div></div>\
<div class=\"card span-5\">\
<div class=\"eyebrow\">CLEAN-ROOM AUDIT ({} TOOLS)</div>\
{verdict_svg}\
<div class=\"verdict-legend\">\
<a class=\"legend-item\" href=\"{}\"><span class=\"legend-dot legend-dot--sup\"></span><strong>{}</strong> Sup</a>\
<a class=\"legend-item\" href=\"{}\"><span class=\"legend-dot legend-dot--fnd\"></span><strong>{}</strong> Fnd</a>\
<a class=\"legend-item\" href=\"{}\"><span class=\"legend-dot legend-dot--int\"></span><strong>{}</strong> Int</a>\
<a class=\"legend-item\" href=\"{}\"><span class=\"legend-dot legend-dot--dis\"></span><strong>{}</strong> Dis</a>\
</div></div>\
</div>\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">{} LIVE IPC &amp; BLIND-RELAY BUS</div><h2>Hover Any Surface to Trace Its Conduit</h2></div><a class=\"btn\" href=\"{}\">Security Boundary {}</a></div>\
<div class=\"topo-wrap\">{}</div>\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">SHARBH TRINITY ARTWORK</div><h2>Prangri, Sharbh, and Shulni</h2></div><a class=\"btn\" href=\"{}\">Brand Kit {}</a></div>\n\
<div class=\"cinema-frame\"><img class=\"cinema-img\" src=\"{}\" alt=\"Sharbh Trinity panoramic banner showing Prangri, Sharbh, and Shulni\" width=\"1280\" height=\"720\" loading=\"lazy\"></div>\n\
<div class=\"grid grid-3\">\
<div class=\"gallery-card\"><img src=\"{}\" alt=\"Prangri hero artwork\" loading=\"lazy\"><div class=\"gallery-label\"><span>Prangri (pg)</span><a href=\"{}\">prangri-hero.jpg</a></div></div>\
<div class=\"gallery-card\"><img src=\"{}\" alt=\"Sharbh hero artwork\" loading=\"lazy\"><div class=\"gallery-label\"><span>Sharbh (sr / srx)</span><a href=\"{}\">hero.jpg</a></div></div>\
<div class=\"gallery-card\"><img src=\"{}\" alt=\"Shulni hero artwork\" loading=\"lazy\"><div class=\"gallery-label\"><span>Shulni (sn / .sn)</span><a href=\"{}\">shulni-hero.jpg</a></div></div>\
</div>\n\
<div class=\"grid grid-2\">\
<div class=\"cinema-frame\"><img class=\"cinema-img\" src=\"{}\" alt=\"Sharbh flagship artwork\" width=\"1280\" height=\"720\" loading=\"lazy\"></div>\
<div class=\"cinema-frame\"><img class=\"cinema-img\" src=\"{}\" alt=\"Sharbh containment artwork\" width=\"1280\" height=\"720\" loading=\"lazy\"></div>\
</div>\n\
</section>\n\
<section id=\"live-playground\" class=\"reveal-card\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">{} 10-SECOND SUPERPOWER DEMO</div><h2>Feel Sharbh Without Leaving the Page</h2><p class=\"muted\">Test fail-closed Cedar blocking, 6-stage token compression, and atomic <code>/undo</code> — zero JavaScript.</p></div><a class=\"btn\" href=\"{}\">Open Full Arcade {}</a></div>\
{}\n\
</section>\n\
<section class=\"reveal-card\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">{} HANDS-ON SIMULATORS</div><h2>Interactive Games Arcade</h2></div><a class=\"btn\" href=\"{}\">Open Full Arcade {}</a></div>\
{}\n\
</section>\n\
<h2 id=\"key-terms\">Key Terms</h2>\n\
<div class=\"grid grid-2 reveal-card\">\
<div class=\"card\"><h3>ADE</h3><p>Agentic Development Environment combining editor, terminal, sandbox, and agent policy.</p></div>\
<div class=\"card\"><h3>CAS and HolisticCheckpoint</h3><p>Content-Addressable Storage snapshots that revert files and agent state together via <code>/undo</code>.</p></div>\
<div class=\"card\"><h3>Trishula Axes</h3><p>Independent Autonomy, Sandbox (Tier 1–3), and Egress (Airgap-Local, LAN/VPN-Mesh, Internet-Relay) controls.</p></div>\
<div class=\"card\"><h3>srxd and srx-relay</h3><p><code>srxd</code> is the local workspace daemon. <code>srx-relay</code> splices opaque inner-E2EE ciphertext without reading payloads.</p></div>\
</div>\n",
        render_hero_crest_svg(),
        icon("zap"),
        icon("arrow-right"),
        resolver.href("/docs/"),
        icon("book-open"),
        resolver.href("/games/"),
        icon("gamepad-2"),
        render_living_terminal_cinema(),
        themed_svg_pair(
            resolver,
            "topology",
            "Sharbh srxd kernel and six native surfaces topology",
            880,
            410
        ),
        themed_svg_pair(
            resolver,
            "budgets",
            "Sharbh target resource and prompt budget chart",
            880,
            356
        ),
        data.facts.dossiers.total,
        data.facts.roadmap.total,
        data.facts.dossiers.total,
        resolver.href("/tools/verdict/supersede/"),
        data.facts.dossiers.supersede,
        resolver.href("/tools/verdict/foundation/"),
        data.facts.dossiers.foundation,
        resolver.href("/tools/verdict/interop/"),
        data.facts.dossiers.interop,
        resolver.href("/tools/verdict/disqualified/"),
        data.facts.dossiers.disqualified,
        icon("cpu"),
        resolver.href("/surfaces/"),
        icon("arrow-right"),
        render_ipc_topology_svg(),
        resolver.href("/brand/"),
        icon("arrow-right"),
        resolver.asset("brand/trinity-banner.jpg"),
        resolver.asset("brand/prangri-hero.jpg"),
        resolver.asset("brand/prangri-hero.jpg"),
        resolver.asset("brand/hero.jpg"),
        resolver.asset("brand/hero.jpg"),
        resolver.asset("brand/shulni-hero.jpg"),
        resolver.asset("brand/shulni-hero.jpg"),
        resolver.asset("brand/hero.jpg"),
        resolver.asset("brand/containment.jpg"),
        icon("sparkles"),
        resolver.href("/games/"),
        icon("arrow-right"),
        render_home_micro_playground(&|r| resolver.href(r)),
        icon("gamepad-2"),
        resolver.href("/games/"),
        icon("arrow-right"),
        render_game_cards(&data.scenarios, &|r| resolver.href(r), "/games"),
    );
    insert(
        "/",
        "Sharbh",
        "Local-first, pure-Rust Agentic Development Environment.",
        &home,
    );

    insert(
        "/docs/",
        "Documentation Hub",
        "Read every Sharbh guide, spec, ADR, feature doc, and research brief in-site.",
        &render_docs_hub(data, &p, resolver),
    );
    insert(
        &format!("{}/", p.guides),
        "Core Guides",
        "Core Sharbh guides.",
        &render_doc_index_table(
            "Core Architecture Guides",
            "Essential overview, architecture, renderer, roadmap, brand system, and rules.",
            &data.guide_docs,
            p.guides,
            resolver,
        ),
    );
    insert(
        &format!("{}/", p.specs),
        "Crate Specs",
        "Normative Rust crate specs.",
        &render_doc_index_table(
            "Normative Crate Specifications",
            "Security invariants, kernel design, protocol contracts, and surfaces.",
            &data.specs_docs,
            p.specs,
            resolver,
        ),
    );
    insert(
        &format!("{}/", p.adr),
        "ADRs",
        "Accepted Sharbh ADRs.",
        &render_doc_index_table(
            "Architecture Decision Records",
            "All accepted architectural decisions with rationale and trade-offs.",
            &data.adr_docs,
            p.adr,
            resolver,
        ),
    );
    insert(
        &format!("{}/", p.features),
        "Feature Specs",
        "Sharbh feature specs.",
        &render_doc_index_table(
            "Feature Specifications",
            "Subsystem specs across terminal, editor, tokens, VCS, voice, and collab.",
            &data.feature_docs,
            p.features,
            resolver,
        ),
    );
    insert(
        &format!("{}/", p.research),
        "Research Briefs",
        "Verified domain briefs.",
        &render_doc_index_table(
            "Research Domain Briefs",
            "Twelve verified domain briefs backing Sharbh design decisions.",
            &data.research_briefs,
            p.research,
            resolver,
        ),
    );

    let href_fn = |r: &str| resolver.href(r);
    let games_bc = format!("<a href=\"{}\">Home</a> / ", resolver.href("/"));
    insert(
        "/games/",
        "Interactive Games",
        "Pure-HTML/CSS interactive Sharbh simulators.",
        &render_games_arcade(&data.scenarios, &href_fn, "/games", &games_bc),
    );
    for sc in &data.scenarios {
        let html = render_drill(sc, &data.scenarios, &route_map, &href_fn, "/games");
        insert(
            &format!("/games/{}/", sc.game),
            &sc.title,
            &sc.subtitle,
            &html,
        );
    }

    let surfaces_body = format!(
        "<h1>Six Native Surfaces and Security Boundary</h1>\n\
<p class=\"lead\">Every surface speaks to user-owned <code>srxd</code> over typed IPC. Unauthenticated static websites never connect to <code>srxd</code> or mount <code>/r/</code>.</p>\n\
<div class=\"topo-wrap\">{}</div>\n\
<div class=\"btn-row\"><a class=\"btn btn-primary\" href=\"{}\">Read Surfaces Spec {}</a></div>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Surface</th><th>Transport</th><th>Isolation</th></tr></thead><tbody>\n\
<tr><td>CLI and TUI</td><td>Local UDS / Named Pipe</td><td>OS user boundary</td></tr>\n\
<tr><td>Desktop GUI</td><td>Local IPC</td><td>Sandbox Tier 1–3</td></tr>\n\
<tr><td>Web (<code>app.sharbh.dev</code>, v0.3.0)</td><td>WebTransport / WSS via blind relay</td><td>COOP, COEP, zero stored secrets</td></tr>\n\
<tr><td>Mobile and Tablet</td><td>iroh QUIC / blind relay</td><td>Single-use QR pairing</td></tr>\n\
<tr><td>TV Kiosk</td><td>Read-only LAN stream</td><td>Zero write authority</td></tr>\n\
</tbody></table></div>\n",
        render_ipc_topology_svg(),
        resolver.href(&format!("{}/surfaces/", p.specs)),
        icon("arrow-right")
    );
    insert(
        "/surfaces/",
        "Surfaces",
        "Sharbh six native surfaces and srxd isolation boundary.",
        &surfaces_body,
    );

    let tools_body = render_tool_explorer(
        data,
        resolver,
        "/tools",
        "Tool Verdict Explorer",
        "Filter analyzed tools by verdict tier or sub-track with pure CSS.",
        dossier_link_mode,
    );
    insert(
        "/tools/",
        "Tool Explorer",
        "Filter analyzed developer tools by verdict and sub-track.",
        &tools_body,
    );

    let matrix_doc = render_markdown_doc(
        &data.matrix_md,
        &resolver.base_path,
        Some("features"),
        &route_map,
    );
    insert(
        "/matrix/",
        "Cross-ADE Matrix",
        "Feature, token-saving, and auth-rotation comparison matrix.",
        &format!(
            "<article class=\"doc-article\">{}</article>\n",
            matrix_doc.html
        ),
    );
    let roadmap_doc = render_markdown_doc(
        &data.roadmap_md,
        &resolver.base_path,
        Some("design"),
        &route_map,
    );
    insert(
        "/roadmap/",
        "Roadmap",
        "Sharbh 30 + 4 + 2 + 8 = 44 crate release roadmap.",
        &format!(
            "<article class=\"doc-article\">{}</article>\n",
            roadmap_doc.html
        ),
    );

    let downloads_body = match &data.release_manifest {
        None => {
            let stage_label = if data.facts.version.starts_with("0.0.") {
                "Pre-ADE Status"
            } else {
                "Pre-GA Status"
            };
            format!(
                "<h1>Downloads</h1>\n<div class=\"alert alert-warning\"><strong>{stage_label}:</strong> Current repository version is <code>v{}</code>. Verified multi-OS release installers activate when a signed release manifest publishes.</div>\n\
<p class=\"prose\">Inspect the authorized SSH release signing key in <a href=\"https://github.com/SharbhDev/sharbh/blob/main/.srx/allowed_signers\"><code>.srx/allowed_signers</code></a>.</p>\n\
<p><a class=\"btn\" href=\"{}\">View Release Roadmap {}</a></p>\n",
                html_escape(&data.facts.version),
                resolver.href("/roadmap/"),
                icon("arrow-right")
            )
        }
        Some(rel) => {
            let mut s = format!(
                "<h1>Downloads — {}</h1>\n<p class=\"prose\">Published {} &middot; Manifest SHA-256: <code>{}</code></p>\n<div class=\"grid grid-2\">\n",
                html_escape(&rel.tag),
                html_escape(&rel.published_at),
                html_escape(&rel.manifest_sha256)
            );
            for a in &rel.artifacts {
                s.push_str(&format!(
                    "<article class=\"card\"><h3>{} {} ({})</h3><p><code>{}</code> ({} bytes)</p><p class=\"muted\">SHA-256: <code>{}</code></p><p><a class=\"btn btn-primary\" href=\"{}\">{} Download</a></p></article>\n",
                    icon("download"),
                    html_escape(&a.os),
                    html_escape(&a.arch),
                    html_escape(&a.filename),
                    a.bytes,
                    html_escape(&a.sha256),
                    html_escape(&a.url),
                    icon("download")
                ));
            }
            s.push_str(
                "</div>\n<h2>Verify Signatures</h2>\n\
<p class=\"prose\">Download <code>SHA256SUMS</code>, <code>SHA256SUMS.sig</code>, and <a href=\"https://github.com/SharbhDev/sharbh/blob/main/.srx/allowed_signers\"><code>.srx/allowed_signers</code></a>, then run:</p>\n\
<div class=\"code-frame cli-card\"><div class=\"code-head\"><span class=\"code-lang\">shell</span><span class=\"cli-hint\">Click command to select</span></div>\
<pre><code><span class=\"cli-line\"><span class=\"cli-cmd\">sha256sum -c SHA256SUMS</span></span>\n\
<span class=\"cli-line\"><span class=\"cli-cmd\">ssh-keygen -Y verify -f .srx/allowed_signers -I sarvex@sharbh -n file -s SHA256SUMS.sig &lt; SHA256SUMS</span></span></code></pre></div>\n",
            );
            s
        }
    };
    insert(
        "/downloads/",
        "Downloads",
        "Signed Sharbh release installers and verification commands.",
        &downloads_body,
    );

    let brand_body = render_brand_page(resolver, &p);
    insert(
        "/brand/",
        "Brand Kit",
        "Sharbh Forged Obsidian & Burnished Gold tokens and visual asset gallery.",
        &brand_body,
    );

    insert(
        "/learn/",
        "Learn Sharbh",
        "Role-based onboarding tracks and interactive pure-HTML/CSS games.",
        &render_learn_hub(&data.scenarios, &href_fn, "/games"),
    );
    for track in PERSONA_TRACKS {
        let rendered_hb = data.learn_handbooks.get(track.slug).map(|doc| {
            (
                doc,
                render_markdown_doc(&doc.body_md, &resolver.base_path, Some("learn"), &route_map),
            )
        });
        let hb_ref = rendered_hb.as_ref().map(|(doc, ren)| (*doc, ren));
        let html = render_persona_track(
            track,
            &data.scenarios,
            &route_map,
            &href_fn,
            "/games",
            hb_ref,
        );
        insert(
            &format!("/learn/{}/", track.slug),
            track.title,
            track.summary,
            &html,
        );
    }
    insert(
        "/learn/play/",
        "Interactive Drills",
        "Pure-HTML/CSS Sharbh learning drills.",
        &render_play_hub(&data.scenarios, &href_fn, "/learn/play"),
    );
    for sc in &data.scenarios {
        let html = render_drill(sc, &data.scenarios, &route_map, &href_fn, "/learn/play");
        insert(
            &format!("/learn/play/{}/", sc.game),
            &sc.title,
            &sc.subtitle,
            &html,
        );
    }

    let not_found = format!(
        "<h1>404 — Page Not Found</h1>\n<p>Return to <a href=\"{}\">Home</a>, <a href=\"{}\">Docs Hub</a>, <a href=\"{}\">Games</a>, or <a href=\"{}\">Tool Explorer</a>.</p>\n",
        resolver.href("/"),
        resolver.href("/docs/"),
        resolver.href("/games/"),
        resolver.href("/tools/")
    );
    insert("/404.html", "Not Found", "Page not found.", &not_found);

    emit_doc_section(
        &ctx,
        data,
        &p,
        &route_map,
        "Guides",
        p.guides,
        &data.guide_docs,
        pages,
    );
    emit_doc_section(
        &ctx,
        data,
        &p,
        &route_map,
        "Specs",
        p.specs,
        &data.specs_docs,
        pages,
    );
    emit_doc_section(
        &ctx,
        data,
        &p,
        &route_map,
        "ADRs",
        p.adr,
        &data.adr_docs,
        pages,
    );
    emit_doc_section(
        &ctx,
        data,
        &p,
        &route_map,
        "Features",
        p.features,
        &data.feature_docs,
        pages,
    );
    emit_doc_section(
        &ctx,
        data,
        &p,
        &route_map,
        "Research",
        p.research,
        &data.research_briefs,
        pages,
    );
    insert_facet_pages(
        data,
        SiteTarget::Website,
        resolver,
        git_sha,
        "/tools",
        dossier_link_mode,
        pages,
    );
    Ok(())
}

fn render_tool_explorer(
    data: &SiteData,
    resolver: &UrlResolver,
    prefix: &str,
    heading: &str,
    lead: &str,
    link_mode: DossierLinkMode,
) -> String {
    let mut s = format!(
        "<h1>{} ({} Tools)</h1>\n<p class=\"lead\">{}</p>\n",
        html_escape(heading),
        data.tools.len(),
        html_escape(lead)
    );
    s.push_str("<div class=\"grid grid-4\">\n\
<div class=\"card\"><span class=\"status-pill status-pill--accent\">Supersede</span><p class=\"muted\">Build first-party Rust replacement.</p></div>\n\
<div class=\"card\"><span class=\"status-pill status-pill--info\">Foundation</span><p class=\"muted\">Reuse permissive crate or open spec.</p></div>\n\
<div class=\"card\"><span class=\"status-pill status-pill--warn\">Interop</span><p class=\"muted\">Optional external target only.</p></div>\n\
<div class=\"card\"><span class=\"status-pill status-pill--danger\">Disqualified</span><p class=\"muted\">Excluded from code/runtime linkage.</p></div>\n\
</div>\n");
    s.push_str("<input class=\"filter-input\" type=\"radio\" name=\"v\" id=\"v-all\" checked>");
    for id in ["sup", "fnd", "int", "dis"] {
        s.push_str(&format!(
            "<input class=\"filter-input\" type=\"radio\" name=\"v\" id=\"v-{id}\">"
        ));
    }
    s.push_str(
        "<div class=\"filter-bar\">\
<label class=\"filter-pill\" for=\"v-all\">All</label>\
<label class=\"filter-pill\" for=\"v-sup\">Supersede</label>\
<label class=\"filter-pill\" for=\"v-fnd\">Foundation</label>\
<label class=\"filter-pill\" for=\"v-int\">Interop</label>\
<label class=\"filter-pill\" for=\"v-dis\">Disqualified</label></div>\n",
    );
    s.push_str("<input class=\"filter-input\" type=\"radio\" name=\"t\" id=\"t-all\" checked>");
    for (id, _) in SUBTRACK_DEFS {
        s.push_str(&format!(
            "<input class=\"filter-input\" type=\"radio\" name=\"t\" id=\"t-{id}\">"
        ));
    }
    s.push_str("<div class=\"filter-bar filter-bar-tracks\"><label class=\"filter-pill\" for=\"t-all\">All Tracks</label>");
    for (id, label) in SUBTRACK_DEFS {
        s.push_str(&format!(
            "<label class=\"filter-pill\" for=\"t-{id}\">{}</label>",
            html_escape(label)
        ));
    }
    s.push_str("</div>\n");
    s.push_str(&render_tools_table(&data.tools, resolver, link_mode));
    s.push_str("<h2>Static Facet Permalinks</h2>\n<div class=\"filter-bar\">");
    for tier in ["supersede", "foundation", "interop", "disqualified"] {
        s.push_str(&format!(
            "<a class=\"badge-pill\" href=\"{}\">{tier}</a>",
            resolver.href(&format!("{prefix}/verdict/{tier}/"))
        ));
    }
    for (id, _) in SUBTRACK_DEFS {
        s.push_str(&format!(
            "<a class=\"badge-pill\" href=\"{}\">track-{id}</a>",
            resolver.href(&format!("{prefix}/track/{id}/"))
        ));
    }
    s.push_str("</div>\n");
    s
}

fn render_tools_table(
    rows: &[ToolRow],
    resolver: &UrlResolver,
    link_mode: DossierLinkMode,
) -> String {
    let mut s = String::from(
        "<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Tool</th><th>Verdict</th><th>Track</th><th>License</th><th>Dossier</th></tr></thead><tbody>\n",
    );
    for r in rows {
        let pill = match r.verdict_code {
            "sup" => "status-pill--accent",
            "fnd" => "status-pill--info",
            "int" => "status-pill--warn",
            _ => "status-pill--danger",
        };
        let (href, label) = match link_mode {
            DossierLinkMode::GitHub => (
                format!(
                    "https://github.com/SharbhDev/sharbh/blob/main/{}",
                    r.dossier_path
                ),
                "README",
            ),
            DossierLinkMode::LocalAudit => {
                (resolver.href(&format!("/audit/{}/", r.slug)), "Dossier")
            }
            DossierLinkMode::GhPagesAudit => (
                format!("https://sharbhdev.github.io/sharbh/audit/{}/", r.slug),
                "Dossier",
            ),
        };
        s.push_str(&format!(
            "<tr data-v=\"{}\" data-t=\"{}\"><td>{}</td><td><span class=\"status-pill {pill}\">{}</span></td><td>{}</td><td>{}</td><td><a href=\"{}\">{label}</a></td></tr>\n",
            r.verdict_code,
            r.subtrack_id,
            html_escape(&r.name),
            html_escape(&r.verdict),
            html_escape(r.subtrack_id),
            html_escape(&r.license),
            html_escape(&href)
        ));
    }
    s.push_str("</tbody></table></div>\n");
    s
}

fn insert_facet_pages(
    data: &SiteData,
    target: SiteTarget,
    resolver: &UrlResolver,
    git_sha: &str,
    prefix: &str,
    link_mode: DossierLinkMode,
    pages: &mut BTreeMap<String, String>,
) {
    let ctx = ShellCtx {
        target,
        resolver,
        data,
        git_sha,
    };
    for (tier_slug, code, label) in [
        ("supersede", "sup", "Supersede"),
        ("foundation", "fnd", "Foundation"),
        ("interop", "int", "Interop"),
        ("disqualified", "dis", "Disqualified"),
    ] {
        let filtered: Vec<ToolRow> = data
            .tools
            .iter()
            .filter(|t| t.verdict_code == code)
            .cloned()
            .collect();
        let route = format!("{prefix}/verdict/{tier_slug}/");
        let body = format!(
            "<p class=\"breadcrumb\"><a href=\"{}\">All Tools</a> / {label}</p>\n<h1>{label} Tools ({})</h1>\n{}",
            resolver.href(&format!("{prefix}/")),
            filtered.len(),
            render_tools_table(&filtered, resolver, link_mode)
        );
        pages.insert(route.clone(), page_shell(&ctx, &route, label, label, &body));
    }
    for (id, label) in SUBTRACK_DEFS {
        let filtered: Vec<ToolRow> = data
            .tools
            .iter()
            .filter(|t| t.subtrack_id == *id)
            .cloned()
            .collect();
        let route = format!("{prefix}/track/{id}/");
        let body = format!(
            "<p class=\"breadcrumb\"><a href=\"{}\">All Tools</a> / {}</p>\n<h1>{} ({} Tools)</h1>\n{}",
            resolver.href(&format!("{prefix}/")),
            html_escape(label),
            html_escape(label),
            filtered.len(),
            render_tools_table(&filtered, resolver, link_mode)
        );
        pages.insert(route.clone(), page_shell(&ctx, &route, label, label, &body));
    }
}

fn emit_audit_dossiers(
    ctx: &ShellCtx<'_>,
    data: &SiteData,
    route_map: &BTreeMap<String, String>,
    pages: &mut BTreeMap<String, String>,
) -> Result<(), SiteError> {
    let resolver = ctx.resolver;
    for tool in &data.tools {
        let path = data.repo_root.join(&tool.dossier_path);
        if !path.is_file() {
            continue;
        }
        let md = fs::read_to_string(&path)?;
        let src_dir = format!("design/{}", tool.slug);
        let rendered = render_markdown_doc(&md, &resolver.base_path, Some(&src_dir), route_map);
        let pill = match tool.verdict_code {
            "sup" => "status-pill--accent",
            "fnd" => "status-pill--info",
            "int" => "status-pill--warn",
            _ => "status-pill--danger",
        };
        let route = format!("/audit/{}/", tool.slug);
        let desc = format!(
            "Clean-room audit dossier for {} ({}, {}).",
            tool.name, tool.verdict, tool.license
        );
        let body = format!(
            "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / <a href=\"{}\">Audit</a> / {}</p>\n\
<article class=\"doc-article\">\n\
<div class=\"doc-meta-bar\">\
<span class=\"status-pill {pill}\">{}</span>\
<span class=\"badge-pill\">{}</span>\
<span class=\"badge-pill\">{}</span>\
<span>{} min read</span>\
<span>Source: <a href=\"https://github.com/SharbhDev/sharbh/blob/main/{}\"><code>{}</code></a></span>\
</div>\n{}\n</article>\n",
            resolver.href("/"),
            resolver.href("/audit/"),
            html_escape(&tool.name),
            html_escape(&tool.verdict),
            html_escape(tool.subtrack_label),
            html_escape(&tool.license),
            rendered.read_minutes,
            html_escape(&tool.dossier_path),
            html_escape(&tool.dossier_path),
            rendered.html
        );
        pages.insert(
            route.clone(),
            page_shell_compact(ctx, &route, &tool.name, &desc, &body),
        );
    }
    Ok(())
}

fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

fn rfc2822_date(iso: &str) -> Option<String> {
    let mut parts = iso.trim().split('-');
    let year: i32 = parts.next()?.parse().ok()?;
    let month: usize = parts.next()?.parse().ok()?;
    let day: i32 = parts.next()?.parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const OFFSETS: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if month < 3 { year - 1 } else { year };
    let dow = ((y + y / 4 - y / 100 + y / 400 + OFFSETS[month - 1] + day).rem_euclid(7)) as usize;
    Some(format!(
        "{}, {:02} {} {:04} 00:00:00 +0000",
        DAYS[dow],
        day,
        MONTHS[month - 1],
        year
    ))
}

fn render_changelog_rss(changelog_md: &str, resolver: &UrlResolver, version: &str) -> String {
    let mut sections: Vec<(String, Option<String>, String)> = Vec::new();
    let mut cur_title: Option<String> = None;
    let mut cur_date: Option<String> = None;
    let mut cur_body = String::new();
    for line in changelog_md.lines() {
        if let Some(heading) = line.strip_prefix("## [") {
            if let Some(t) = cur_title.take() {
                sections.push((t, cur_date.take(), std::mem::take(&mut cur_body)));
            }
            let title = format!("[{heading}");
            let date = heading
                .split_once("] - ")
                .map(|(_, d)| d.trim().to_owned())
                .filter(|d| d.len() == 10);
            cur_title = Some(title);
            cur_date = date;
        } else if cur_title.is_some() {
            cur_body.push_str(line);
            cur_body.push('\n');
        }
    }
    if let Some(t) = cur_title {
        sections.push((t, cur_date, cur_body));
    }

    let site_url = resolver.canonical("/");
    let changelog_url = "https://github.com/SharbhDev/sharbh/blob/main/CHANGELOG.md";
    let mut xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<rss version=\"2.0\">\n\
  <channel>\n\
    <title>Sharbh Changelog (v{})</title>\n\
    <link>{}</link>\n\
    <description>Sharbh releases and repository changes.</description>\n",
        xml_escape(version),
        xml_escape(&site_url)
    );
    for (idx, (title, date_opt, body)) in sections.iter().enumerate() {
        let trimmed = body.trim();
        let desc: String = if trimmed.chars().count() > 1200 {
            let prefix: String = trimmed.chars().take(1197).collect();
            format!("{prefix}...")
        } else {
            trimmed.to_owned()
        };
        let guid = format!("sharbh-changelog-{idx}-{}", title.replace(' ', "-"));
        xml.push_str("    <item>\n");
        xml.push_str(&format!("      <title>{}</title>\n", xml_escape(title)));
        xml.push_str(&format!(
            "      <link>{}</link>\n",
            xml_escape(changelog_url)
        ));
        xml.push_str(&format!(
            "      <guid isPermaLink=\"false\">{}</guid>\n",
            xml_escape(&guid)
        ));
        if let Some(d) = date_opt.as_deref().and_then(rfc2822_date) {
            xml.push_str(&format!("      <pubDate>{d}</pubDate>\n"));
        }
        xml.push_str(&format!(
            "      <description>{}</description>\n",
            xml_escape(&desc)
        ));
        xml.push_str("    </item>\n");
    }
    xml.push_str("  </channel>\n</rss>\n");
    xml
}

fn render_brand_page(resolver: &UrlResolver, p: &DocPrefix) -> String {
    let tokens = [
        (
            "black-titanium",
            "--srx-bg",
            "swatch--bg-d",
            "#000000",
            "swatch--bg-l",
            "#FFFFFF",
            "Canvas surface",
        ),
        (
            "graphite-panel",
            "--srx-panel",
            "swatch--panel-d",
            "#111319",
            "swatch--panel-l",
            "#F5F5F7",
            "Panel and reader surface",
        ),
        (
            "brushed-champagne",
            "--srx-accent",
            "swatch--accent-d",
            "#C8A27A",
            "swatch--accent-l",
            "#8A6642",
            "Refined champagne-bronze accent",
        ),
        (
            "champagne-light",
            "--srx-warn",
            "swatch--warn-d",
            "#DEC2A3",
            "swatch--warn-l",
            "#8A6642",
            "Warning and Interop signal",
        ),
        (
            "pro-blue",
            "--srx-focus",
            "swatch--focus-d",
            "#2997FF",
            "swatch--focus-l",
            "#0066CC",
            "2 px keyboard focus ring",
        ),
        (
            "signal-red",
            "--srx-danger",
            "swatch--danger-d",
            "#FF453A",
            "swatch--danger-l",
            "#D70015",
            "Fail, Blocked, Disqualified",
        ),
        (
            "pro-blue-info",
            "--srx-info",
            "swatch--info-d",
            "#2997FF",
            "swatch--info-l",
            "#0066CC",
            "Info and Foundation signal",
        ),
        (
            "signal-green",
            "--srx-ok",
            "swatch--ok-d",
            "#30D158",
            "swatch--ok-l",
            "#1D8348",
            "Pass and Airgap-Local",
        ),
        (
            "warm-white",
            "--srx-ink",
            "swatch--ink-d",
            "#F5F5F7",
            "swatch--ink-l",
            "#1D1D1F",
            "Primary headline ink",
        ),
        (
            "titanium-muted",
            "--srx-muted",
            "swatch--muted-d",
            "#86868B",
            "swatch--muted-l",
            "#6E6E73",
            "Secondary captions",
        ),
    ];
    let mut s = format!(
        "<div class=\"eyebrow\">{} DESIGN SYSTEM &amp; VISUAL GALLERY</div>\n\
<h1>Brand Kit &amp; 10-Family Trinity Studio</h1>\n\
<p class=\"lead\">Open the <strong>Theme</strong> drawer in the header to test core polarity themes plus the live CVD-Safe overlay from <code>brand/tokens.toml</code> (10 symmetric families, 22 themes, 44 states).</p>\n\
<div class=\"btn-row\"><a class=\"btn btn-primary\" href=\"{}\">Design System Spec {}</a><a class=\"btn\" href=\"{}\">Iconography Spec {}</a></div>\n\
<input class=\"filter-input\" type=\"checkbox\" id=\"brand-preview-light\">\
<label class=\"btn\" for=\"brand-preview-light\">Toggle Light / Dark Card Preview</label>\
<div class=\"brand-preview-box\"><strong>Sharbh Preview Card</strong><p>Primary CTA contrast passes WCAG AA/AAA in both modes.</p><span class=\"preview-cta\">Explore Tools</span></div>\n\
<h2>Live 10-Family Trinity Switcher</h2>\n\
<p class=\"muted\">Click any family card below to preview it live across this page, then toggle Day, Auto, or Night in the header.</p>\n\
<div class=\"grid grid-4\">\n",
        icon("palette"),
        resolver.href(&format!("{}/design-system/", p.guides)),
        icon("arrow-right"),
        resolver.href(&format!("{}/iconography/", p.guides)),
        icon("arrow-right")
    );
    for &(radio_id, slug, name, subtitle, _, _) in THEME_FAMILIES {
        s.push_str(&format!(
            "<label class=\"card family-card\" for=\"{radio_id}\"><span class=\"family-card-head\"><span class=\"theme-dot theme-dot--{slug}\"></span><span>{name}</span></span><span class=\"family-card-sub\">{subtitle}</span></label>\n"
        ));
    }
    s.push_str(
        "</div>\n<h2>Core Token Table</h2>\n<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Token</th><th>CSS Variable</th><th>Dark</th><th>Light</th><th>Role</th></tr></thead><tbody>\n",
    );
    for (name, var, dc, dark, lc, light, role) in tokens {
        s.push_str(&format!(
            "<tr><td><code>{name}</code></td><td><code>{var}</code></td><td class=\"nowrap\"><span class=\"swatch {dc}\"></span><code>{dark}</code></td><td class=\"nowrap\"><span class=\"swatch {lc}\"></span><code>{light}</code></td><td>{role}</td></tr>\n"
        ));
    }
    s.push_str(
        "</tbody></table></div>\n<h2>Brand Asset Gallery</h2>\n<div class=\"grid grid-2\">\n",
    );
    let gallery: &[(&str, &str, bool)] = &[
        ("trinity-banner.jpg", "Trinity Panoramic Banner", false),
        ("social-banner.jpg", "Trinity Social Card", false),
        ("hero.jpg", "Sharbh Flagship Hero", false),
        ("prangri-hero.jpg", "Prangri Hero", false),
        ("shulni-hero.jpg", "Shulni Hero", false),
        ("containment.jpg", "Containment Scene", false),
        ("emblem.jpg", "Sharbh Emblem", false),
        ("prangri-emblem.jpg", "Prangri Emblem", false),
        ("shulni-emblem.jpg", "Shulni Emblem", false),
        ("icon.jpg", "Sharbh App Icon", false),
        ("prangri-icon.jpg", "Prangri App Icon", false),
        ("shulni-icon.jpg", "Shulni App Icon", false),
        ("mark.svg", "Sharbh Mark", true),
        ("mono.svg", "Sharbh Monochrome", true),
        ("prangri-mark.svg", "Prangri Mark", true),
        ("prangri-mono.svg", "Prangri Monochrome", true),
        ("shulni-mark.svg", "Shulni Mark", true),
        ("shulni-mono.svg", "Shulni Monochrome", true),
        ("terminal-dark.svg", "Terminal Preview", true),
        ("topology-dark.svg", "Platform Topology", true),
        ("budgets-dark.svg", "Target Budgets", true),
    ];
    for (file, label, contain) in gallery {
        let extra = if *contain {
            " gallery-card-contain"
        } else {
            ""
        };
        let url = resolver.asset(&format!("brand/{file}"));
        s.push_str(&format!(
            "<div class=\"gallery-card{extra}\"><img src=\"{url}\" alt=\"{label}\" loading=\"lazy\"><div class=\"gallery-label\"><span>{label}</span><a href=\"{url}\">{file}</a></div></div>\n"
        ));
    }
    s.push_str("</div>\n");
    s
}
