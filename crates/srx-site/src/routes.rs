use crate::cli::{BuildMode, SiteTarget};
use crate::error::SiteError;
use crate::ingest::{SUBTRACK_DEFS, SiteData, ToolRow};
use crate::learn::{
    PERSONA_TRACKS, render_drill, render_learn_hub, render_persona_track, render_play_hub,
};
use crate::markdown::{html_escape, render_markdown_for_doc};
use crate::theme::icon;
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

    // Enforce /r/ ban on both static surfaces.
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
    let nav_items: &[(&str, &str)] = match target {
        SiteTarget::GhPages => &[
            ("/specs/", "Specs"),
            ("/adr/", "ADRs"),
            ("/features/", "Features"),
            ("/research/", "Research"),
            ("/audit/", "Audit"),
        ],
        SiteTarget::Website => &[
            ("/surfaces/", "Surfaces"),
            ("/tools/", "Tools"),
            ("/matrix/", "Matrix"),
            ("/learn/", "Learn"),
            ("/brand/", "Brand"),
        ],
    };
    let cross_link = match target {
        SiteTarget::GhPages => ("https://sharbh.dev/", "Website"),
        SiteTarget::Website => ("https://sarvex.github.io/sharbh/", "Docs"),
    };
    let pill_text = if data.release_manifest.is_some() {
        format!("v{}", data.facts.version)
    } else {
        format!("v{} — Pre-GA", data.facts.version)
    };
    let pill_class = if data.release_manifest.is_some() {
        "status-pill status-pill--ok"
    } else {
        "status-pill status-pill--warn"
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
        "<a href=\"{}\">{}</a>",
        cross_link.0, cross_link.1
    ));

    let csp_meta = if target == SiteTarget::GhPages {
        format!("<meta http-equiv=\"Content-Security-Policy\" content=\"{GH_PAGES_CSP}\">\n")
    } else {
        String::new()
    };
    let short_sha: String = git_sha.chars().take(7).collect();
    let canonical = resolver.canonical(route);

    format!(
        "<!doctype html>\n\
<html lang=\"en\">\n\
<head>\n\
<meta charset=\"utf-8\">\n\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
{csp_meta}<title>{} — Sharbh</title>\n\
<meta name=\"description\" content=\"{}\">\n\
<link rel=\"canonical\" href=\"{}\">\n\
<meta property=\"og:title\" content=\"{}\">\n\
<meta property=\"og:image\" content=\"{}\">\n\
<link rel=\"icon\" type=\"image/svg+xml\" href=\"{}\">\n\
<link rel=\"stylesheet\" href=\"{}\">\n\
</head>\n\
<body>\n\
<a class=\"skip-link\" href=\"#content\">Skip to content</a>\n\
<header class=\"site-header\"><div class=\"header-inner\">\n\
<a class=\"brand-link\" href=\"{}\"><img src=\"{}\" alt=\"\" width=\"28\" height=\"28\"><span>SHARBH</span><span class=\"{pill_class}\">{}</span></a>\n\
<nav class=\"nav-primary\" aria-label=\"Primary\">{nav_links}</nav>\n\
<div class=\"nav-actions\">\n\
<a href=\"{}\">{} {}</a>\n\
<a href=\"https://github.com/sarvex/sharbh\" aria-label=\"GitHub Repository\">{}</a>\n\
<details class=\"nav-drawer\"><summary>Menu</summary><nav class=\"nav-drawer-panel\" aria-label=\"Mobile\">{drawer_links}</nav></details>\n\
</div></div></header>\n\
<main id=\"content\"><div class=\"container\">\n\
{body_html}\n\
</div></main>\n\
<footer class=\"site-footer\"><div class=\"footer-inner\">\n\
<span>MIT License &middot; NOTICE &middot; ASD-STE100 Issue 9</span>\n\
<span>0 B JS &middot; 0 B WASM &middot; Zero Trackers &middot; Commit <code>{}</code></span>\n\
</div></footer>\n\
</body>\n\
</html>\n",
        html_escape(title),
        html_escape(description),
        html_escape(&canonical),
        html_escape(title),
        html_escape(&format!(
            "{}{}",
            resolver.origin,
            resolver.asset("brand/emblem.jpg")
        )),
        html_escape(&resolver.asset("brand/mark.svg")),
        html_escape(&resolver.asset("site.css")),
        html_escape(&resolver.href("/")),
        html_escape(&resolver.asset("brand/mark.svg")),
        html_escape(&pill_text),
        cross_link.0,
        cross_link.1,
        icon("external-link"),
        icon("github"),
        html_escape(&short_sha),
    )
}

fn build_gh_pages(
    data: &SiteData,
    mode: BuildMode,
    resolver: &UrlResolver,
    git_sha: &str,
    pages: &mut BTreeMap<String, String>,
    static_files: &mut BTreeMap<String, String>,
) -> Result<(), SiteError> {
    let ctx = ShellCtx {
        target: SiteTarget::GhPages,
        resolver,
        data,
        git_sha,
    };
    let mut insert = |route: &str, title: &str, desc: &str, body: &str| {
        pages.insert(route.to_owned(), page_shell(&ctx, route, title, desc, body));
    };

    // Home /
    let home = format!(
        "<h1>Sharbh Engineering and Research Documentation</h1>\n\
<p class=\"prose\">Canonical repository index for Sharbh (<code>v{}</code>). Built in pure Rust with 0 B JS and 0 B WASM.</p>\n\
<div class=\"btn-row\">\n\
<a class=\"btn btn-primary\" href=\"{}\">{} Crate Specs</a>\n\
<a class=\"btn\" href=\"https://sharbh.dev/\">{} Product Website</a>\n\
</div>\n\
<div class=\"grid grid-3\">\n\
<div class=\"card\"><h3>{} Tool Dossiers</h3><p class=\"muted\">Supersede: {} &middot; Foundation: {} &middot; Interop: {} &middot; Disqualified: {}</p><p><a href=\"{}\">Browse Audit</a></p></div>\n\
<div class=\"card\"><h3>{} Runtime Crates</h3><p class=\"muted\">{}</p><p><a href=\"{}\">Crate Specs ({})</a></p></div>\n\
<div class=\"card\"><h3>{} Verified Papers</h3><p class=\"muted\">{} domain briefs &middot; BibTeX export</p><p><a href=\"{}\">Browse Research</a></p></div>\n\
</div>\n",
        html_escape(&data.facts.version),
        resolver.href("/specs/"),
        icon("book-open"),
        icon("external-link"),
        data.facts.dossiers.total,
        data.facts.dossiers.supersede,
        data.facts.dossiers.foundation,
        data.facts.dossiers.interop,
        data.facts.dossiers.disqualified,
        resolver.href("/audit/"),
        data.facts.roadmap.total,
        html_escape(&data.facts.roadmap.partition_label()),
        resolver.href("/specs/"),
        data.facts.spec_count,
        data.catalog.papers.len(),
        data.catalog.domains.len(),
        resolver.href("/research/"),
    );
    insert(
        "/",
        "Engineering Docs",
        "Sharbh repository specifications, ADRs, research, and audit index.",
        &home,
    );

    // /specs/
    let mut specs_body = format!(
        "<h1>Normative Crate Specifications ({})</h1>\n<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Spec</th><th>Title</th><th>Source</th></tr></thead><tbody>\n",
        data.specs_docs.len()
    );
    for d in &data.specs_docs {
        specs_body.push_str(&format!(
            "<tr><td><code>{}</code></td><td>{}</td><td><a href=\"https://github.com/sarvex/sharbh/blob/main/{}\">GitHub</a></td></tr>\n",
            html_escape(&d.slug),
            html_escape(&d.title),
            html_escape(&d.rel_path)
        ));
    }
    specs_body.push_str("</tbody></table></div>\n");
    insert(
        "/specs/",
        "Crate Specs",
        "Normative Rust crate specifications.",
        &specs_body,
    );

    // /adr/
    let mut adr_body = format!(
        "<h1>Accepted Architecture Decision Records ({})</h1>\n<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>ID</th><th>Title</th><th>Status</th><th>Scope</th><th>Source</th></tr></thead><tbody>\n",
        data.facts.adrs.len()
    );
    for a in &data.facts.adrs {
        adr_body.push_str(&format!(
            "<tr><td><code>{}</code></td><td>{}</td><td>{}</td><td>{}</td><td><a href=\"https://github.com/sarvex/sharbh/blob/main/adr/{}\">GitHub</a></td></tr>\n",
            html_escape(&a.id),
            html_escape(&a.title),
            html_escape(&a.status),
            html_escape(&a.scope),
            html_escape(&a.filename)
        ));
    }
    adr_body.push_str("</tbody></table></div>\n");
    insert(
        "/adr/",
        "ADRs",
        "Accepted Sharbh Architecture Decision Records.",
        &adr_body,
    );

    // /features/
    let mut feat_body = format!(
        "<h1>Feature Specifications ({})</h1>\n<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Feature</th><th>Title</th><th>Source</th></tr></thead><tbody>\n",
        data.feature_docs.len()
    );
    for d in &data.feature_docs {
        feat_body.push_str(&format!(
            "<tr><td><code>{}</code></td><td>{}</td><td><a href=\"https://github.com/sarvex/sharbh/blob/main/{}\">GitHub</a></td></tr>\n",
            html_escape(&d.slug),
            html_escape(&d.title),
            html_escape(&d.rel_path)
        ));
    }
    feat_body.push_str("</tbody></table></div>\n");
    insert(
        "/features/",
        "Feature Specs",
        "Sharbh feature and subsystem specifications.",
        &feat_body,
    );

    // /research/ with pure-CSS domain filter
    let mut res_body = format!(
        "<h1>Verified Research Catalog ({} Papers, {} Domain Briefs)</h1>\n<p class=\"prose\">Download BibTeX: <a href=\"{}\"><code>references.bib</code></a>. Filter by domain below with pure CSS (0 B JS).</p>\n",
        data.catalog.papers.len(),
        data.catalog.domains.len(),
        resolver.href("/research/references.bib")
    );
    res_body
        .push_str("<input class=\"filter-input\" type=\"radio\" name=\"d\" id=\"d-all\" checked>");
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
    for p in &data.catalog.papers {
        res_body.push_str(&format!(
            "<tr data-d=\"{}\"><td>{}</td><td><code>{}</code></td><td>{}</td><td class=\"nowrap\">{}</td><td><a href=\"{}\">Source</a></td></tr>\n",
            html_escape(&p.domain),
            html_escape(&p.title),
            html_escape(&p.domain),
            html_escape(p.trust_tier.as_str()),
            html_escape(&p.published),
            html_escape(&p.abs_url)
        ));
    }
    res_body.push_str("</tbody></table></div>\n");
    insert(
        "/research/",
        "Research Catalog",
        "Verified academic paper catalog and domain briefs.",
        &res_body,
    );

    // /research/references.bib copy
    if data.catalog.papers.is_empty() {
        static_files.insert("research/references.bib".to_owned(), String::new());
    } else {
        let mut bib = String::new();
        for p in &data.catalog.papers {
            bib.push_str(&format!(
                "@misc{{{},\n  title = {{{}}},\n  year = {{{}}},\n  url = {{{}}}\n}}\n\n",
                p.bibtex_key(),
                p.title,
                p.published.chars().take(4).collect::<String>(),
                p.abs_url
            ));
        }
        static_files.insert("research/references.bib".to_owned(), bib);
    }

    // /audit/ + 24 static facets
    let audit_body = render_tool_explorer(
        data,
        resolver,
        "/audit",
        "Clean-Room Tool Audit",
        "All analyzed tools grouped by verdict tier and 20 canonical sub-tracks.",
    );
    insert(
        "/audit/",
        "Clean-Room Audit",
        "Sharbh 450-tool clean-room repository audit.",
        &audit_body,
    );

    // /reference/
    let ref_body = "<h1>Repository Reference and Governance</h1>\n<ul>\n\
<li><a href=\"https://github.com/sarvex/sharbh/blob/main/AGENTS.md\">AGENTS.md</a> — Workspace rules, verdict taxonomy, and ASD-STE100 standard.</li>\n\
<li><a href=\"https://github.com/sarvex/sharbh/blob/main/CONTRIBUTING.md\">CONTRIBUTING.md</a> — Contributor workflow and signed commit policy.</li>\n\
<li><a href=\"https://github.com/sarvex/sharbh/blob/main/SECURITY.md\">SECURITY.md</a> — Vulnerability disclosure policy.</li>\n\
<li><a href=\"https://github.com/sarvex/sharbh/blob/main/SUPPORT.md\">SUPPORT.md</a> — Support channels.</li>\n\
<li><a href=\"https://github.com/sarvex/sharbh/blob/main/scripts/README.md\">scripts/README.md</a> — Pure-Rust <code>cargo xtask</code> packaging and automation guide.</li>\n\
</ul>\n";
    insert(
        "/reference/",
        "Reference",
        "Governance, security, and packaging reference.",
        ref_body,
    );

    // /llms.txt (Phase 1!)
    let mut llms = format!(
        "# Sharbh\n\n> Local-first pure-Rust Agentic Development Environment (ADE). Version: {}.\n\n## Normative Specs\n",
        data.facts.version
    );
    for d in &data.specs_docs {
        llms.push_str(&format!(
            "- [{}](https://github.com/sarvex/sharbh/blob/main/{})\n",
            d.title, d.rel_path
        ));
    }
    llms.push_str("\n## ADRs\n");
    for a in &data.facts.adrs {
        llms.push_str(&format!(
            "- [{} — {}](https://github.com/sarvex/sharbh/blob/main/adr/{})\n",
            a.id, a.title, a.filename
        ));
    }
    llms.push_str("\n## Website\n- [sharbh.dev](https://sharbh.dev/)\n");
    static_files.insert("llms.txt".to_owned(), llms);

    // /404.html
    let not_found = format!(
        "<h1>404 — Page Not Found</h1>\n<p>Return to <a href=\"{}\">Engineering Home</a>, <a href=\"{}\">Crate Specs</a>, or <a href=\"https://sharbh.dev/\">sharbh.dev</a>.</p>\n",
        resolver.href("/"),
        resolver.href("/specs/")
    );
    insert("/404.html", "Not Found", "Page not found.", &not_found);

    if mode == BuildMode::Full {
        let mut llms_full = format!("# Sharbh Normative Corpus (v{})\n\n", data.facts.version);
        for d in &data.specs_docs {
            llms_full.push_str(&format!("## {}\nSource: {}\n\n", d.title, d.rel_path));
        }
        static_files.insert("llms-full.txt".to_owned(), llms_full);
    }

    insert_facet_pages(
        data,
        SiteTarget::GhPages,
        resolver,
        git_sha,
        "/audit",
        pages,
    );

    Ok(())
}

fn build_website(
    data: &SiteData,
    _mode: BuildMode,
    resolver: &UrlResolver,
    git_sha: &str,
    pages: &mut BTreeMap<String, String>,
    _static_files: &mut BTreeMap<String, String>,
) -> Result<(), SiteError> {
    let ctx = ShellCtx {
        target: SiteTarget::Website,
        resolver,
        data,
        git_sha,
    };
    let mut insert = |route: &str, title: &str, desc: &str, body: &str| {
        pages.insert(route.to_owned(), page_shell(&ctx, route, title, desc, body));
    };

    let pre_code_badge = if data.release_manifest.is_none() {
        "<span class=\"status-pill status-pill--warn\">Target Budget — v0.1.0 Pre-Code</span>"
    } else {
        "<span class=\"status-pill status-pill--ok\">Signed Release Active</span>"
    };

    let home = format!(
        "<section class=\"hero\">\n\
<div>\n\
<span class=\"status-pill status-pill--accent\">Pure Rust &middot; 0 B JS &middot; 0 B WASM</span> {pre_code_badge}\n\
<h1>Sharbh: Local-First Agentic Development Environment</h1>\n\
<p class=\"prose\">One memory-safe Rust workspace combining a terminal multiplexer, code editor, OS sandbox, and policy-bound agent runtime across six native surfaces.</p>\n\
<div class=\"btn-row\">\n\
<a class=\"btn btn-primary\" href=\"{}\">{} Explore {} Tools</a>\n\
<a class=\"btn\" href=\"{}\">{} Start Learning</a>\n\
</div>\n\
</div>\n\
<div class=\"raster-frame\"><img src=\"{}\" alt=\"Sharbh flagship artwork\" width=\"1280\" height=\"720\"></div>\n\
</section>\n\
<h2>Target Resource Budgets {pre_code_badge}</h2>\n\
<div class=\"diagram-wrap\"><picture>\n\
<source media=\"(prefers-color-scheme: light)\" srcset=\"{}\">\n\
<img src=\"{}\" alt=\"Sharbh target resource and prompt budget comparison chart\" width=\"880\" height=\"356\" loading=\"lazy\">\n\
</picture></div>\n\
<h2>Six Native Surfaces</h2>\n\
<div class=\"grid grid-3\">\n\
<div class=\"card\"><h3>CLI</h3><p>Headless automation, policy checks, and JSON output.</p></div>\n\
<div class=\"card\"><h3>TUI</h3><p>Persistent workspace sessions over SSH and local PTYs.</p></div>\n\
<div class=\"card\"><h3>Desktop GUI</h3><p>Native GPU editor and terminal multiplexer.</p></div>\n\
<div class=\"card\"><h3>Web (v0.3.0)</h3><p>Origin-isolated browser workspace over blind relay.</p></div>\n\
<div class=\"card\"><h3>Mobile and Tablet</h3><p>Diff review and approval handoff over QR pairing.</p></div>\n\
<div class=\"card\"><h3>TV Kiosk</h3><p>Ambient build and agent status wallboard.</p></div>\n\
</div>\n\
<h2>Platform Topology</h2>\n\
<div class=\"diagram-wrap\"><picture>\n\
<source media=\"(prefers-color-scheme: light)\" srcset=\"{}\">\n\
<img src=\"{}\" alt=\"Sharbh srxd kernel, six native surfaces, and three web origins\" width=\"880\" height=\"410\" loading=\"lazy\">\n\
</picture></div>\n\
<h2 id=\"key-terms\">Key Terms</h2>\n\
<div class=\"grid grid-2\">\n\
<div class=\"card\"><h3>ADE</h3><p>Agentic Development Environment combining editor, terminal, sandbox, and agent policy.</p></div>\n\
<div class=\"card\"><h3>CAS and HolisticCheckpoint</h3><p>Content-Addressable Storage snapshots that revert files and agent state together via <code>/undo</code>.</p></div>\n\
<div class=\"card\"><h3>Trishula Axes</h3><p>Independent Autonomy, Sandbox (Tier 1–3), and Egress (Airgap-Local, LAN/VPN-Mesh, Internet-Relay) controls.</p></div>\n\
<div class=\"card\"><h3>srxd and srx-relay</h3><p><code>srxd</code> is the local workspace daemon. <code>srx-relay</code> splices opaque inner-E2EE ciphertext without reading payloads.</p></div>\n\
</div>\n",
        resolver.href("/tools/"),
        icon("search"),
        data.facts.dossiers.total,
        resolver.href("/learn/"),
        icon("book-open"),
        resolver.asset("brand/hero.jpg"),
        resolver.asset("brand/budgets-light.svg"),
        resolver.asset("brand/budgets-dark.svg"),
        resolver.asset("brand/topology-light.svg"),
        resolver.asset("brand/topology-dark.svg"),
    );
    insert(
        "/",
        "Sharbh",
        "Local-first, pure-Rust Agentic Development Environment.",
        &home,
    );

    // /surfaces/
    let surfaces_body = "<h1>Six Native Surfaces and Security Boundary</h1>\n\
<p class=\"prose\">Every surface speaks to user-owned <code>srxd</code> over typed IPC. Unauthenticated static websites never connect to <code>srxd</code> or mount <code>/r/</code>.</p>\n\
<div class=\"btn-row\"><a class=\"btn btn-primary\" href=\"https://sarvex.github.io/sharbh/specs/\">Read Crate Specs on GitHub Pages</a></div>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Surface</th><th>Transport</th><th>Isolation</th></tr></thead><tbody>\n\
<tr><td>CLI and TUI</td><td>Local UDS / Named Pipe</td><td>OS user boundary</td></tr>\n\
<tr><td>Desktop GUI</td><td>Local IPC</td><td>Sandbox Tier 1–3</td></tr>\n\
<tr><td>Web (<code>app.sharbh.dev</code>, v0.3.0)</td><td>WebTransport / WSS via blind relay</td><td>COOP, COEP, zero stored secrets</td></tr>\n\
<tr><td>Mobile and Tablet</td><td>iroh QUIC / blind relay</td><td>Single-use QR pairing</td></tr>\n\
<tr><td>TV Kiosk</td><td>Read-only LAN stream</td><td>Zero write authority</td></tr>\n\
</tbody></table></div>\n";
    insert(
        "/surfaces/",
        "Surfaces",
        "Sharbh six native surfaces and srxd isolation boundary.",
        surfaces_body,
    );

    // /tools/ + 24 static facets
    let tools_body = render_tool_explorer(
        data,
        resolver,
        "/tools",
        "Tool Verdict Explorer",
        "Filter analyzed tools by verdict tier or sub-track with pure CSS. Use browser Cmd+F to search visible rows.",
    );
    insert(
        "/tools/",
        "Tool Explorer",
        "Filter 450 analyzed developer tools by verdict and sub-track.",
        &tools_body,
    );

    // /matrix/
    let matrix_html =
        render_markdown_for_doc(&data.matrix_md, &resolver.base_path, Some("features"));
    insert(
        "/matrix/",
        "Cross-ADE Matrix",
        "Feature, token-saving, and auth-rotation comparison matrix.",
        &matrix_html,
    );

    // /roadmap/
    let roadmap_html =
        render_markdown_for_doc(&data.roadmap_md, &resolver.base_path, Some("design"));
    insert(
        "/roadmap/",
        "Roadmap",
        "Sharbh 30 + 4 + 2 + 8 = 44 crate release roadmap.",
        &roadmap_html,
    );

    // /downloads/
    let downloads_body = match &data.release_manifest {
        None => format!(
            "<h1>Downloads</h1>\n<div class=\"alert alert-warning\"><strong>Pre-GA Status:</strong> Current repository version is <code>v{}</code>. Verified multi-OS release installers activate here automatically when a signed release manifest publishes to GitHub Releases.</div>\n<p><a class=\"btn\" href=\"{}\">View Release Roadmap</a></p>\n",
            html_escape(&data.facts.version),
            resolver.href("/roadmap/")
        ),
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
            s.push_str("</div>\n<h2>Verify Signatures</h2>\n<pre><code>sha256sum -c SHA256SUMS\nssh-keygen -Y verify -f .srx/allowed_signers -I sarvex@sharbh -n file -s SHA256SUMS.sig &lt; SHA256SUMS</code></pre>\n");
            s
        }
    };
    insert(
        "/downloads/",
        "Downloads",
        "Signed Sharbh release installers and verification commands.",
        &downloads_body,
    );

    // /brand/
    let brand_body = render_brand_page(resolver);
    insert(
        "/brand/",
        "Brand Kit",
        "Sharbh dark and light color tokens, iconography, and brand assets.",
        &brand_body,
    );

    // /learn/ + persona tracks + /learn/play/ + 4 drills
    let href_fn = |r: &str| resolver.href(r);
    let learn_hub = render_learn_hub(&data.scenarios, &href_fn);
    insert(
        "/learn/",
        "Learn Sharbh",
        "Role-based onboarding tracks and interactive pure-HTML/CSS drills.",
        &learn_hub,
    );
    for track in PERSONA_TRACKS {
        let html = render_persona_track(track, &data.scenarios, &href_fn);
        insert(
            &format!("/learn/{}/", track.slug),
            track.title,
            track.summary,
            &html,
        );
    }
    let play_hub = render_play_hub(&data.scenarios, &href_fn);
    insert(
        "/learn/play/",
        "Interactive Drills",
        "Pure-HTML/CSS Sharbh learning drills.",
        &play_hub,
    );
    for sc in &data.scenarios {
        let html = render_drill(sc, &href_fn);
        insert(
            &format!("/learn/play/{}/", sc.game),
            &sc.title,
            &sc.subtitle,
            &html,
        );
    }

    // /404.html
    let not_found = format!(
        "<h1>404 — Page Not Found</h1>\n<p>Return to <a href=\"{}\">Home</a>, <a href=\"{}\">Tool Explorer</a>, <a href=\"{}\">Learn</a>, or <a href=\"https://sarvex.github.io/sharbh/\">GitHub Pages Docs</a>.</p>\n",
        resolver.href("/"),
        resolver.href("/tools/"),
        resolver.href("/learn/")
    );
    insert("/404.html", "Not Found", "Page not found.", &not_found);

    insert_facet_pages(
        data,
        SiteTarget::Website,
        resolver,
        git_sha,
        "/tools",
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
) -> String {
    let mut s = format!(
        "<h1>{} ({} Tools)</h1>\n<p class=\"prose\">{}</p>\n",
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
        "<div class=\"filter-bar\">\n\
<label class=\"filter-pill\" for=\"v-all\">All</label>\n\
<label class=\"filter-pill\" for=\"v-sup\">Supersede</label>\n\
<label class=\"filter-pill\" for=\"v-fnd\">Foundation</label>\n\
<label class=\"filter-pill\" for=\"v-int\">Interop</label>\n\
<label class=\"filter-pill\" for=\"v-dis\">Disqualified</label>\n</div>\n",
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
    s.push_str(&render_tools_table(&data.tools));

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

fn render_tools_table(rows: &[ToolRow]) -> String {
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
        s.push_str(&format!(
            "<tr data-v=\"{}\" data-t=\"{}\"><td>{}</td><td><span class=\"status-pill {pill}\">{}</span></td><td>{}</td><td>{}</td><td><a href=\"https://github.com/sarvex/sharbh/blob/main/{}\">README</a></td></tr>\n",
            r.verdict_code,
            r.subtrack_id,
            html_escape(&r.name),
            html_escape(&r.verdict),
            html_escape(r.subtrack_id),
            html_escape(&r.license),
            html_escape(&r.dossier_path)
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
            render_tools_table(&filtered)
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
            render_tools_table(&filtered)
        );
        pages.insert(route.clone(), page_shell(&ctx, &route, label, label, &body));
    }
}

fn render_brand_page(resolver: &UrlResolver) -> String {
    let tokens = [
        (
            "obsidian-slate",
            "--srx-bg",
            "#0D1117",
            "#FFFFFF",
            "Canvas surface",
        ),
        (
            "deep-void",
            "--srx-panel",
            "#070A0F",
            "#F6F8FA",
            "Panel and header surface",
        ),
        (
            "forged-rust",
            "--srx-accent",
            "#EA580C",
            "#C2410C",
            "Primary CTA (#0D1117 dark text, #FFFFFF light text)",
        ),
        (
            "molten-amber",
            "--srx-warn",
            "#F59E0B",
            "#B45309",
            "Warning and Interop accent",
        ),
        (
            "luminous-gold",
            "--srx-focus",
            "#FDE68A",
            "#92400E",
            "2 px keyboard focus ring",
        ),
        (
            "crimson-fury",
            "--srx-danger",
            "#F87171",
            "#B91C1C",
            "Fail, Blocked, Disqualified",
        ),
        (
            "storm-cobalt",
            "--srx-info",
            "#38BDF8",
            "#0369A1",
            "Info and Foundation accent",
        ),
        (
            "emerald-seal",
            "--srx-ok",
            "#16A34A",
            "#15803D",
            "Pass and Airgap-Local",
        ),
        (
            "silver-crescent",
            "--srx-ink",
            "#F8FAFC",
            "#0F172A",
            "Primary text",
        ),
        (
            "muted-ash",
            "--srx-muted",
            "#94A3B8",
            "#475569",
            "Secondary captions",
        ),
    ];
    let mut s = String::from(
        "<h1>Brand Kit and Design Tokens</h1>\n<p class=\"prose\">Side-by-side dark and light swatches from <code>brand/ICONOGRAPHY.md</code> Section 2. Toggle preview mode below with zero JavaScript and zero storage.</p>\n\
<input class=\"filter-input\" type=\"checkbox\" id=\"brand-preview-light\">\n\
<label class=\"btn\" for=\"brand-preview-light\">Toggle Light / Dark Preview</label>\n\
<div class=\"brand-preview-box\"><strong>Sharbh Preview Card</strong><p>Primary CTA contrast passes WCAG AA (&gt;= 4.5:1) in both modes.</p><span class=\"preview-cta\">Explore Tools</span></div>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Token</th><th>CSS Variable</th><th>Dark</th><th>Light</th><th>Role</th></tr></thead><tbody>\n",
    );
    for (name, var, dark, light, role) in tokens {
        s.push_str(&format!(
            "<tr><td><code>{name}</code></td><td><code>{var}</code></td><td><span class=\"swatch\" style=\"background:{dark}\"></span><code>{dark}</code></td><td><span class=\"swatch\" style=\"background:{light}\"></span><code>{light}</code></td><td>{role}</td></tr>\n"
        ));
    }
    s.push_str(&format!(
        "</tbody></table></div>\n<h2>Brand Assets</h2>\n<div class=\"btn-row\">\n\
<a class=\"btn\" href=\"{}\">mark.svg</a>\n\
<a class=\"btn\" href=\"{}\">mono.svg</a>\n\
<a class=\"btn\" href=\"{}\">topology-dark.svg</a>\n\
<a class=\"btn\" href=\"{}\">topology-light.svg</a>\n\
</div>\n",
        resolver.asset("brand/mark.svg"),
        resolver.asset("brand/mono.svg"),
        resolver.asset("brand/topology-dark.svg"),
        resolver.asset("brand/topology-light.svg"),
    ));
    s
}
