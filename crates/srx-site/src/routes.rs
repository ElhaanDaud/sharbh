use crate::cli::{BuildMode, SiteTarget};
use crate::error::SiteError;
use crate::ingest::{DocPage, SUBTRACK_DEFS, SiteData, ToolRow};
use crate::learn::{
    PERSONA_TRACKS, render_drill, render_game_cards, render_games_arcade, render_learn_hub,
    render_persona_track, render_play_hub,
};
use crate::markdown::{html_escape, render_markdown_doc};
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

fn build_doc_route_map(
    data: &SiteData,
    target: SiteTarget,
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
        SiteTarget::GhPages => ("https://sharbh.dev/", "Website"),
        SiteTarget::Website => ("https://sarvex.github.io/sharbh/", "GH Pages"),
    };
    let pill_text = if data.release_manifest.is_some() {
        format!("v{}", data.facts.version)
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
        "<a href=\"{}\">{}</a>",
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

    let theme_radios = "\
<input class=\"theme-radio\" type=\"radio\" name=\"srx-theme\" id=\"theme-obsidian\" checked>\
<input class=\"theme-radio\" type=\"radio\" name=\"srx-theme\" id=\"theme-light\">\
<input class=\"theme-radio\" type=\"radio\" name=\"srx-theme\" id=\"theme-parchment\">\
<input class=\"theme-radio\" type=\"radio\" name=\"srx-theme\" id=\"theme-twilight\">\
<input class=\"theme-radio\" type=\"radio\" name=\"srx-theme\" id=\"theme-oled\">\
<input class=\"theme-radio\" type=\"radio\" name=\"srx-theme\" id=\"theme-hc-dark\">\
<input class=\"theme-radio\" type=\"radio\" name=\"srx-theme\" id=\"theme-hc-light\">\n";

    let theme_picker = format!(
        "<details class=\"theme-picker\">\
<summary aria-label=\"Switch Theme\">{} <span>Theme</span></summary>\
<div class=\"theme-panel\" role=\"radiogroup\" aria-label=\"Color Theme\">\
<div class=\"theme-panel-title\">7 Polarity Themes</div>\
<label class=\"theme-opt\" for=\"theme-obsidian\"><span class=\"theme-dot theme-dot--obsidian\"></span>Forged Obsidian</label>\
<label class=\"theme-opt\" for=\"theme-light\"><span class=\"theme-dot theme-dot--light\"></span>Crisp Light</label>\
<label class=\"theme-opt\" for=\"theme-parchment\"><span class=\"theme-dot theme-dot--parchment\"></span>Parchment</label>\
<label class=\"theme-opt\" for=\"theme-twilight\"><span class=\"theme-dot theme-dot--twilight\"></span>Twilight</label>\
<label class=\"theme-opt\" for=\"theme-oled\"><span class=\"theme-dot theme-dot--oled\"></span>OLED Black</label>\
<label class=\"theme-opt\" for=\"theme-hc-dark\"><span class=\"theme-dot theme-dot--hc-dark\"></span>HC Dark</label>\
<label class=\"theme-opt\" for=\"theme-hc-light\"><span class=\"theme-dot theme-dot--hc-light\"></span>HC Light</label>\
</div></details>",
        icon("palette")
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
<body>\n\
{theme_radios}\
<div class=\"page-backdrop\" aria-hidden=\"true\"></div>\n\
<a class=\"skip-link\" href=\"#content\">Skip to content</a>\n\
<header class=\"site-header\"><div class=\"header-inner\">\n\
<a class=\"brand-link\" href=\"{}\"><img src=\"{}\" alt=\"\" width=\"30\" height=\"30\"><span>SHARBH</span><span class=\"{pill_class}\">{}</span></a>\n\
<nav class=\"nav-primary\" aria-label=\"Primary\">{nav_links}</nav>\n\
<div class=\"nav-actions\">\n\
{theme_picker}\n\
<a class=\"nav-ext-link nav-pill-hide\" href=\"{}\">{} {}</a>\n\
<a class=\"nav-icon-btn\" href=\"https://github.com/sarvex/sharbh\" aria-label=\"GitHub Repository\">{}</a>\n\
<details class=\"nav-drawer\"><summary>Menu</summary><nav class=\"nav-drawer-panel\" aria-label=\"Mobile\">{drawer_links}</nav></details>\n\
</div></div></header>\n\
<main id=\"content\"><div class=\"container\">\n\
{body_html}\n\
</div></main>\n\
<footer class=\"site-footer\"><div class=\"footer-inner\">\n\
<span><strong>SHARBH</strong> &middot; MIT License &middot; NOTICE &middot; ASD-STE100 Issue 9</span>\n\
<span class=\"nowrap\">0 B JS &middot; 0 B WASM &middot; Zero Trackers &middot; Commit <code>{}</code></span>\n\
</div></footer>\n\
</body>\n\
</html>\n",
        html_escape(&page_title),
        html_escape(description),
        html_escape(&canonical),
        html_escape(&page_title),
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
        s.push_str(&format!(
            "<div class=\"sidebar-group-title\">{heading}</div>\n<ul class=\"doc-nav-list\">\n"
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
        s.push_str("</ul>\n");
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
<div class=\"doc-layout\">\n\
{sidebar}\
<article class=\"doc-article\">\n\
<div class=\"doc-meta-bar\">\
<span class=\"status-pill status-pill--accent\">{group_label}</span>\
<span>{} min read</span>\
<span>Source: <a href=\"https://github.com/sarvex/sharbh/blob/main/{}\"><code>{}</code></a></span>\
</div>\n\
{}\n\
{pager}\
</article>\n\
{toc_html}\
</div>\n",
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
<p class=\"lead\">Read every guide, crate specification, Architecture Decision Record, feature specification, and research brief directly in-site with sticky navigation and table of contents.</p>\n",
        resolver.href("/"),
        icon("book-open")
    );

    let sections: &[(&str, &str, &str, &str, &[DocPage])] = &[
        (
            "Core Architecture Guides",
            p.guides,
            "compass",
            "Concept brief, architecture, renderer, roadmap, design system, and workspace rules.",
            &data.guide_docs,
        ),
        (
            "Normative Crate Specifications",
            p.specs,
            "cpu",
            "Security invariants, kernel contracts, wire protocol, PTY, sandbox, and surfaces.",
            &data.specs_docs,
        ),
        (
            "Architecture Decision Records",
            p.adr,
            "file-text",
            "Accepted decisions covering UI, CRDTs, search, buffer, VT, transport, sandbox, and microVMs.",
            &data.adr_docs,
        ),
        (
            "Feature Specifications",
            p.features,
            "layers",
            "Editor, terminal, orchestration, tokens, VCS checkpoints, verification, voice, and auth.",
            &data.feature_docs,
        ),
        (
            "Academic Research Briefs",
            p.research,
            "sparkles",
            "Verified domain briefs backed by the research catalog and BibTeX references.",
            &data.research_briefs,
        ),
    ];

    for (heading, base, ic, desc, docs) in sections {
        s.push_str(&format!(
            "<div class=\"section-head\"><div><div class=\"eyebrow\">{} {} DOCS</div><h2>{heading}</h2><p class=\"muted\">{desc}</p></div><a class=\"btn\" href=\"{}\">Section Index {}</a></div>\n<div class=\"grid grid-3\">\n",
            icon(ic),
            docs.len(),
            resolver.href(&format!("{base}/")),
            icon("arrow-right")
        ));
        for d in *docs {
            s.push_str(&format!(
                "<a class=\"card-link\" href=\"{}\"><div><h3>{}</h3><p class=\"muted\">{}</p></div><span class=\"card-foot\">Read Doc {}</span></a>\n",
                resolver.href(&format!("{base}/{}/", d.slug)),
                html_escape(&d.title),
                html_escape(&d.summary),
                icon("arrow-right")
            ));
        }
        s.push_str("</div>\n");
    }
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
            "<tr><td><a href=\"{}\"><strong>{}</strong></a><br><code class=\"muted\">{}</code></td><td>{}</td><td class=\"nowrap\"><a href=\"https://github.com/sarvex/sharbh/blob/main/{}\">GitHub</a></td></tr>\n",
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
    let route_map = build_doc_route_map(data, SiteTarget::GhPages, &p);
    let ctx = ShellCtx {
        target: SiteTarget::GhPages,
        resolver,
        data,
        git_sha,
    };
    let mut insert = |route: &str, title: &str, desc: &str, body: &str| {
        pages.insert(route.to_owned(), page_shell(&ctx, route, title, desc, body));
    };

    // Verdict proportional SVG widths (0..=1000, pure SVG attributes, zero inline style)
    let total = data.facts.dossiers.total.max(1) as f64;
    let w_sup = ((data.facts.dossiers.supersede as f64 / total) * 1000.0).round() as u32;
    let w_fnd = ((data.facts.dossiers.foundation as f64 / total) * 1000.0).round() as u32;
    let w_int = ((data.facts.dossiers.interop as f64 / total) * 1000.0).round() as u32;
    let x_fnd = w_sup;
    let x_int = x_fnd + w_fnd;
    let x_dis = x_int + w_int;
    let w_dis = 1000u32.saturating_sub(x_dis);

    let total_docs = data.guide_docs.len()
        + data.specs_docs.len()
        + data.adr_docs.len()
        + data.feature_docs.len()
        + data.research_briefs.len();

    let home = format!(
        "<section class=\"hero-split\">\n\
<div class=\"rise stagger-1\">\n\
<div class=\"hero-pills\">\
<span class=\"status-pill status-pill--accent\"><span class=\"beacon-dot\"></span>v{} Engineering Corpus</span>\
<span class=\"status-pill status-pill--info\">0 B JS &middot; 0 B WASM</span>\
</div>\n\
<h1><span class=\"gradient-text\">Sharbh Engineering &amp; Research Docs</span></h1>\n\
<p class=\"lead\">Canonical repository documentation site hosting all <strong>{total_docs} rendered docs</strong>, {} verified papers, clean-room audit of {} tools, and interactive learning games.</p>\n\
<div class=\"btn-row\">\n\
<a class=\"btn btn-primary\" href=\"{}\">{} Browse All Docs {}</a>\n\
<a class=\"btn\" href=\"{}\">{} Explore {}-Tool Audit</a>\n\
<a class=\"btn\" href=\"{}\">{} Play Games</a>\n\
</div>\n\
<div class=\"kpi-strip\">\n\
<div class=\"kpi-box\"><span class=\"kpi-num\">{total_docs}</span><span class=\"kpi-label\">Rendered Docs</span></div>\n\
<div class=\"kpi-box\"><span class=\"kpi-num\">{}</span><span class=\"kpi-label\">Tool Dossiers</span></div>\n\
<div class=\"kpi-box\"><span class=\"kpi-num\">{}</span><span class=\"kpi-label\">Papers</span></div>\n\
<div class=\"kpi-box\"><span class=\"kpi-num\">{}</span><span class=\"kpi-label\">Runtime Crates</span></div>\n\
</div>\n\
</div>\n\
<div class=\"media-frame rise stagger-2\">\n\
{}\n\
<div class=\"media-caption\"><span>srx doctor · srx-verify · /context</span><span>Design Preview v{}</span></div>\n\
</div>\n\
</section>\n\
<section class=\"verdict-card reveal-card\">\n\
<div class=\"eyebrow\">{} CLEAN-ROOM VERDICT DISTRIBUTION</div>\n\
<h3>{} Analyzed Tools Across Four Canonical Verdict Tiers</h3>\n\
<svg class=\"verdict-bar-svg\" viewBox=\"0 0 1000 22\" preserveAspectRatio=\"none\" role=\"img\" aria-label=\"Tool verdict distribution\">\
<rect x=\"0\" y=\"0\" width=\"{w_sup}\" height=\"22\" fill=\"#F59E0B\"/>\
<rect x=\"{x_fnd}\" y=\"0\" width=\"{w_fnd}\" height=\"22\" fill=\"#60A5FA\"/>\
<rect x=\"{x_int}\" y=\"0\" width=\"{w_int}\" height=\"22\" fill=\"#34D399\"/>\
<rect x=\"{x_dis}\" y=\"0\" width=\"{w_dis}\" height=\"22\" fill=\"#FB7185\"/>\
</svg>\n\
<div class=\"verdict-legend\">\n\
<a class=\"legend-item\" href=\"{}\"><span class=\"legend-dot legend-dot--sup\"></span><strong>{}</strong> Supersede</a>\n\
<a class=\"legend-item\" href=\"{}\"><span class=\"legend-dot legend-dot--fnd\"></span><strong>{}</strong> Foundation</a>\n\
<a class=\"legend-item\" href=\"{}\"><span class=\"legend-dot legend-dot--int\"></span><strong>{}</strong> Interop</a>\n\
<a class=\"legend-item\" href=\"{}\"><span class=\"legend-dot legend-dot--dis\"></span><strong>{}</strong> Disqualified</a>\n\
</div>\n\
</section>\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">DOCUMENTATION INDEX</div><h2>Explore Every Specification In-Site</h2></div><a class=\"btn\" href=\"{}\">Open Docs Hub {}</a></div>\n\
<div class=\"grid grid-3 reveal-card\">\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"icon-chip\">{}</div><h3>Core Guides ({})</h3><p>Architecture, concept brief, renderer, roadmap, design system, and rules.</p></div><span class=\"card-foot\">Read Guides {}</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"icon-chip icon-chip--info\">{}</div><h3>Crate Specs ({})</h3><p>Normative invariants for kernel, proto, PTY, sandbox, agent, and collab.</p></div><span class=\"card-foot\">Read Specs {}</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"icon-chip\">{}</div><h3>Accepted ADRs ({})</h3><p>Architecture decisions covering UI, CRDTs, search, VT, transport, and microVMs.</p></div><span class=\"card-foot\">Read ADRs {}</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"icon-chip icon-chip--ok\">{}</div><h3>Feature Specs ({})</h3><p>Detailed specs across terminal, editor, tokens, VCS, voice, and auth.</p></div><span class=\"card-foot\">Read Features {}</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"icon-chip icon-chip--info\">{}</div><h3>Research ({} Papers)</h3><p>{} domain briefs plus pure-CSS domain filter and BibTeX export.</p></div><span class=\"card-foot\">Browse Research {}</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"icon-chip icon-chip--danger\">{}</div><h3>Interactive Games (4)</h3><p>Cedar Gatekeeper, Token Golf, Trishula Lattice, and CAS /undo recovery.</p></div><span class=\"card-foot\">Play Arcade {}</span></a>\n\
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
        resolver.href("/games/"),
        icon("gamepad-2"),
        data.facts.dossiers.total,
        data.catalog.papers.len(),
        data.facts.roadmap.total,
        themed_svg_pair(
            resolver,
            "terminal",
            "Sharbh terminal workflow preview: srx doctor, srx-verify, srx-oracle, and /context",
            880,
            410
        ),
        html_escape(&data.facts.version),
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
        data.catalog.domains.len(),
        icon("arrow-right"),
        resolver.href("/games/"),
        icon("gamepad-2"),
        icon("arrow-right"),
    );
    insert(
        "/",
        "Engineering Docs",
        "Sharbh repository specifications, ADRs, research, audit index, and interactive games.",
        &home,
    );

    // /docs/ hub + section indexes + full rendered pages
    insert(
        "/docs/",
        "Documentation Hub",
        "Full rendered Sharbh documentation hub.",
        &render_docs_hub(data, &p, resolver),
    );
    insert(
        "/guides/",
        "Core Guides",
        "Core architecture, concept brief, renderer, roadmap, and design system guides.",
        &render_doc_index_table(
            "Core Architecture Guides",
            "Essential system overview, architecture, roadmap, brand system, and rules.",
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
            "Security invariants, kernel design, protocol contracts, and surface specifications.",
            &data.specs_docs,
            p.specs,
            resolver,
        ),
    );
    insert(
        "/adr/",
        "ADRs",
        "Accepted Sharbh Architecture Decision Records.",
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
        "Sharbh feature and subsystem specifications.",
        &render_doc_index_table(
            "Feature Specifications",
            "Complete subsystem specs across terminal, editor, tokens, VCS, voice, and collaboration.",
            &data.feature_docs,
            p.features,
            resolver,
        ),
    );

    // /research/ with domain brief cards + pure-CSS paper filter
    let mut res_body = format!(
        "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / <a href=\"{}\">Docs</a> / Research</p>\n\
<h1>Verified Research Catalog ({} Papers, {} Domain Briefs)</h1>\n\
<p class=\"lead\">Read full domain briefs in-site below, download <a href=\"{}\"><code>references.bib</code></a>, or filter verified papers with pure CSS (0 B JS).</p>\n\
<div class=\"grid grid-3\">\n",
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
    res_body.push_str("</div>\n<h2>Verified Paper Catalog</h2>\n");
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
        "Sharbh clean-room tool repository audit.",
        &audit_body,
    );

    // /games/ arcade + 4 games
    let href_fn = |r: &str| resolver.href(r);
    let prefix = format!("<a href=\"{}\">Home</a> / ", resolver.href("/"));
    insert(
        "/games/",
        "Interactive Games",
        "Four pure-HTML/CSS Sharbh learning games.",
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

    // /reference/
    let ref_body = format!(
        "<h1>Repository Reference and Governance</h1>\n<ul>\n\
<li><a href=\"{}\">AGENTS.md (in-site)</a> — Workspace rules, verdict taxonomy, and ASD-STE100 standard.</li>\n\
<li><a href=\"{}\">Brand Design System (in-site)</a> — 7 polarity themes, CVD floors, and typography.</li>\n\
<li><a href=\"https://github.com/sarvex/sharbh/blob/main/CONTRIBUTING.md\">CONTRIBUTING.md</a> — Contributor workflow and signed commit policy.</li>\n\
<li><a href=\"https://github.com/sarvex/sharbh/blob/main/SECURITY.md\">SECURITY.md</a> — Vulnerability disclosure policy.</li>\n\
<li><a href=\"https://github.com/sarvex/sharbh/blob/main/scripts/README.md\">scripts/README.md</a> — Pure-Rust <code>cargo xtask</code> automation guide.</li>\n\
</ul>\n",
        resolver.href("/guides/agents/"),
        resolver.href("/guides/design-system/")
    );
    insert(
        "/reference/",
        "Reference",
        "Governance, security, and packaging reference.",
        &ref_body,
    );

    // /llms.txt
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
        "<h1>404 — Page Not Found</h1>\n<p>Return to <a href=\"{}\">Engineering Home</a>, <a href=\"{}\">Docs Hub</a>, <a href=\"{}\">Games</a>, or <a href=\"https://sharbh.dev/\">sharbh.dev</a>.</p>\n",
        resolver.href("/"),
        resolver.href("/docs/"),
        resolver.href("/games/")
    );
    insert("/404.html", "Not Found", "Page not found.", &not_found);

    if mode == BuildMode::Full {
        let mut llms_full = format!("# Sharbh Normative Corpus (v{})\n\n", data.facts.version);
        for d in &data.specs_docs {
            llms_full.push_str(&format!("## {}\nSource: {}\n\n", d.title, d.rel_path));
        }
        static_files.insert("llms-full.txt".to_owned(), llms_full);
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
    let p = doc_prefix_for(SiteTarget::Website);
    let route_map = build_doc_route_map(data, SiteTarget::Website, &p);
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

    let pre_code_badge = if data.release_manifest.is_none() {
        "<span class=\"status-pill status-pill--warn\">Target Budget · Pre-Code</span>"
    } else {
        "<span class=\"status-pill status-pill--ok\">Signed Release Active</span>"
    };

    let home = format!(
        "<section class=\"hero-split\">\n\
<div class=\"rise stagger-1\">\n\
<div class=\"hero-pills\">\
<span class=\"status-pill status-pill--accent\"><span class=\"beacon-dot\"></span>Pure Rust &middot; 0 B JS &middot; 0 B WASM</span>\
{pre_code_badge}\
</div>\n\
<h1>Forge Code at <span class=\"gradient-text\">Zero Trust</span></h1>\n\
<p class=\"lead\">One memory-safe Rust Agentic Development Environment combining a terminal multiplexer, GPU editor, OS sandbox, and policy-bound agent runtime across six native surfaces.</p>\n\
<div class=\"btn-row\">\n\
<a class=\"btn btn-primary\" href=\"{}\">{} Play {total_rounds} Game Rounds {}</a>\n\
<a class=\"btn\" href=\"{}\">{} Read {total_docs} Docs</a>\n\
<a class=\"btn\" href=\"{}\">{} Explore {} Tools</a>\n\
</div>\n\
<div class=\"kpi-strip\">\n\
<div class=\"kpi-box\"><span class=\"kpi-num\">{}</span><span class=\"kpi-label\">Analyzed Tools</span></div>\n\
<div class=\"kpi-box\"><span class=\"kpi-num\">{}</span><span class=\"kpi-label\">Runtime Crates</span></div>\n\
<div class=\"kpi-box\"><span class=\"kpi-num\">{}</span><span class=\"kpi-label\">Verified Papers</span></div>\n\
<div class=\"kpi-box\"><span class=\"kpi-num\">0 B</span><span class=\"kpi-label\">JavaScript</span></div>\n\
</div>\n\
</div>\n\
<div class=\"media-frame rise stagger-2\">\n\
<img src=\"{}\" alt=\"Sharbh flagship forged obsidian and burnished gold emblem artwork\" width=\"1280\" height=\"720\">\n\
<div class=\"media-caption\"><span>Forged Obsidian &amp; Burnished Gold</span><span>7 Live CSS Themes &uarr;</span></div>\n\
</div>\n\
</section>\n\
<section class=\"reveal-card\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">INTERACTIVE WORKBENCH PREVIEW</div><h2>Inspect the Pure-Rust Architecture</h2><p class=\"muted\">Switch tabs below with zero JavaScript to explore terminal verification, Trishula containment, target budgets, and platform topology.</p></div></div>\n\
<div class=\"workbench\">\n\
<input class=\"wb-radio\" type=\"radio\" name=\"wb\" id=\"wb-1\" checked>\
<input class=\"wb-radio\" type=\"radio\" name=\"wb\" id=\"wb-2\">\
<input class=\"wb-radio\" type=\"radio\" name=\"wb\" id=\"wb-3\">\
<input class=\"wb-radio\" type=\"radio\" name=\"wb\" id=\"wb-4\">\
<div class=\"wb-tabs\">\
<label class=\"wb-tab\" for=\"wb-1\">{} Terminal &amp; Verify</label>\
<label class=\"wb-tab\" for=\"wb-2\">{} Trishula Containment</label>\
<label class=\"wb-tab\" for=\"wb-3\">{} Target Budgets</label>\
<label class=\"wb-tab\" for=\"wb-4\">{} Platform Topology</label>\
</div>\n\
<div class=\"wb-panels\">\n\
<div class=\"wb-panel wb-panel-1\">\
{}\
<div class=\"live-prompt\"><span class=\"muted\">$</span><span>srx verify --lane 0 --oracle holdout --cas-checkpoint #14</span><span class=\"prompt-cursor\" aria-hidden=\"true\"></span></div>\
</div>\n\
<div class=\"wb-panel wb-panel-2\">\
<div class=\"grid grid-2\">\
<img src=\"{}\" alt=\"Sharbh Trishula containment artwork\" width=\"1280\" height=\"720\" loading=\"lazy\">\
<div><h3>Three Independent Safety Axes</h3><p>Sharbh isolates every agent turn across Autonomy, Sandbox Isolation (Tier 1 microVM / Tier 2 OS LSM / Tier 3 worktree), and Egress (Airgap-Local / LAN-Mesh / Internet-Relay).</p>\
<div class=\"grid\">\
<div class=\"card\"><strong>Fail-Closed Cedar Policy</strong><p class=\"muted\">Zero host secrets enter agent sandboxes. Untrusted repo configs never relax host rules.</p></div>\
<div class=\"card\"><strong>Opaque Blind Relay</strong><p class=\"muted\">srx-relay splices inner-E2EE ciphertext without reading workspace content.</p></div>\
</div></div></div></div>\n\
<div class=\"wb-panel wb-panel-3\">\
{}\
<div class=\"bar-list\">\
<div class=\"bar-row\"><span>srx-pty idle RSS</span><div class=\"bar-track\"><div class=\"bar-fill bar-fill--ok bar-w-18\"></div></div><span class=\"bar-num\">11 MB</span></div>\
<div class=\"bar-row\"><span>srxd daemon RSS</span><div class=\"bar-track\"><div class=\"bar-fill bar-fill--gold bar-w-26\"></div></div><span class=\"bar-num\">38 MB</span></div>\
<div class=\"bar-row\"><span>Base prompt budget</span><div class=\"bar-track\"><div class=\"bar-fill bar-fill--info bar-w-44\"></div></div><span class=\"bar-num\">842 tok</span></div>\
<div class=\"bar-row\"><span>Electron baseline</span><div class=\"bar-track\"><div class=\"bar-fill bar-fill--gold bar-w-78\"></div></div><span class=\"bar-num\">420+ MB</span></div>\
</div></div>\n\
<div class=\"wb-panel wb-panel-4\">\
{}\
<p class=\"muted\">All six native surfaces communicate with user-owned <code>srxd</code> over typed IPC. Unauthenticated static web origins never touch <code>srxd</code> or mount <code>/r/</code>.</p>\
</div>\n\
</div></div></section>\n\
<section class=\"reveal-card\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">{} HANDS-ON SIMULATORS</div><h2>Interactive Learning Games</h2><p class=\"muted\">Live CSS score counter and glowing HUD progress pips — zero JavaScript, zero cookies, instant feedback.</p></div><a class=\"btn\" href=\"{}\">Open Full Arcade {}</a></div>\n\
{}\n\
</section>\n\
<section class=\"reveal-card\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">{} COMPLETE DOCUMENTATION</div><h2>Read Every Spec, ADR, and Role Track In-Site</h2></div><a class=\"btn\" href=\"{}\">Open Docs Hub {}</a></div>\n\
<div class=\"grid grid-4\">\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"icon-chip icon-chip--info\">{}</div><h3>Crate Specs ({})</h3><p class=\"muted\">Kernel, proto, PTY, sandbox, agent, and collab invariants.</p></div><span class=\"card-foot\">Browse Specs {}</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"icon-chip\">{}</div><h3>ADRs ({})</h3><p class=\"muted\">Eight accepted pure-Rust architecture decisions.</p></div><span class=\"card-foot\">Browse ADRs {}</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"icon-chip icon-chip--ok\">{}</div><h3>Features ({})</h3><p class=\"muted\">Editor, terminal, tokens, VCS, voice, and verification.</p></div><span class=\"card-foot\">Browse Features {}</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"icon-chip icon-chip--danger\">{}</div><h3>Research ({})</h3><p class=\"muted\">{} verified papers and domain briefs.</p></div><span class=\"card-foot\">Browse Briefs {}</span></a>\n\
</div>\n\
</section>\n\
<section class=\"reveal-card\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">SIX NATIVE SURFACES</div><h2>One Daemon, Every Screen</h2></div><a class=\"btn\" href=\"{}\">Security Boundary {}</a></div>\n\
<div class=\"grid grid-3\">\n\
<div class=\"card\"><div class=\"icon-chip\">{}</div><h3>CLI</h3><p>Headless automation, policy checks, and structured JSON output.</p></div>\n\
<div class=\"card\"><div class=\"icon-chip\">{}</div><h3>TUI</h3><p>Persistent workspace sessions over SSH and local PTYs.</p></div>\n\
<div class=\"card\"><div class=\"icon-chip icon-chip--info\">{}</div><h3>Desktop GUI</h3><p>Native GPU editor and terminal multiplexer.</p></div>\n\
<div class=\"card\"><div class=\"icon-chip icon-chip--ok\">{}</div><h3>Web (v0.3.0)</h3><p>Origin-isolated browser workspace on <code>app.sharbh.dev</code>.</p></div>\n\
<div class=\"card\"><div class=\"icon-chip\">{}</div><h3>Mobile and Tablet</h3><p>Diff review and approval handoff over single-use QR pairing.</p></div>\n\
<div class=\"card\"><div class=\"icon-chip icon-chip--danger\">{}</div><h3>TV Kiosk</h3><p>Read-only ambient build and agent status wallboard.</p></div>\n\
</div>\n\
</section>\n\
<h2 id=\"key-terms\">Key Terms</h2>\n\
<div class=\"grid grid-2 reveal-card\">\n\
<div class=\"card\"><h3>ADE</h3><p>Agentic Development Environment combining editor, terminal, sandbox, and agent policy.</p></div>\n\
<div class=\"card\"><h3>CAS and HolisticCheckpoint</h3><p>Content-Addressable Storage snapshots that revert files and agent state together via <code>/undo</code>.</p></div>\n\
<div class=\"card\"><h3>Trishula Axes</h3><p>Independent Autonomy, Sandbox (Tier 1–3), and Egress (Airgap-Local, LAN/VPN-Mesh, Internet-Relay) controls.</p></div>\n\
<div class=\"card\"><h3>srxd and srx-relay</h3><p><code>srxd</code> is the local workspace daemon. <code>srx-relay</code> splices opaque inner-E2EE ciphertext without reading payloads.</p></div>\n\
</div>\n",
        resolver.href("/games/"),
        icon("gamepad-2"),
        icon("arrow-right"),
        resolver.href("/docs/"),
        icon("book-open"),
        resolver.href("/tools/"),
        icon("search"),
        data.facts.dossiers.total,
        data.facts.dossiers.total,
        data.facts.roadmap.total,
        data.catalog.papers.len(),
        resolver.asset("brand/hero.jpg"),
        icon("terminal"),
        icon("shield"),
        icon("zap"),
        icon("layers"),
        themed_svg_pair(
            resolver,
            "terminal",
            "Sharbh terminal workflow preview: srx doctor, srx-verify, srx-oracle, and /context",
            880,
            410
        ),
        resolver.asset("brand/containment.jpg"),
        themed_svg_pair(
            resolver,
            "budgets",
            "Sharbh target resource and prompt budget comparison chart",
            880,
            356
        ),
        themed_svg_pair(
            resolver,
            "topology",
            "Sharbh srxd kernel, six native surfaces, and three web origins",
            880,
            410
        ),
        icon("gamepad-2"),
        resolver.href("/games/"),
        icon("arrow-right"),
        render_game_cards(&data.scenarios, &|r| resolver.href(r), "/games"),
        icon("book-open"),
        resolver.href("/docs/"),
        icon("arrow-right"),
        resolver.href(&format!("{}/", p.specs)),
        icon("cpu"),
        data.specs_docs.len(),
        icon("arrow-right"),
        resolver.href(&format!("{}/", p.adr)),
        icon("file-text"),
        data.adr_docs.len(),
        icon("arrow-right"),
        resolver.href(&format!("{}/", p.features)),
        icon("layers"),
        data.feature_docs.len(),
        icon("arrow-right"),
        resolver.href(&format!("{}/", p.research)),
        icon("sparkles"),
        data.research_briefs.len(),
        data.catalog.papers.len(),
        icon("arrow-right"),
        resolver.href("/surfaces/"),
        icon("arrow-right"),
        icon("terminal"),
        icon("layers"),
        icon("cpu"),
        icon("lock"),
        icon("shield"),
        icon("sparkles"),
    );
    insert(
        "/",
        "Sharbh",
        "Local-first, pure-Rust Agentic Development Environment.",
        &home,
    );

    // /docs/ hub + section indexes + full rendered pages
    insert(
        "/docs/",
        "Documentation Hub",
        "Read every Sharbh guide, spec, ADR, feature doc, and research brief in-site.",
        &render_docs_hub(data, &p, resolver),
    );
    insert(
        &format!("{}/", p.guides),
        "Core Guides",
        "Core Sharbh guides and design system documentation.",
        &render_doc_index_table(
            "Core Architecture Guides",
            "Essential overview, architecture, renderer, roadmap, brand system, and workspace rules.",
            &data.guide_docs,
            p.guides,
            resolver,
        ),
    );
    insert(
        &format!("{}/", p.specs),
        "Crate Specs",
        "Normative Rust crate specifications.",
        &render_doc_index_table(
            "Normative Crate Specifications",
            "Security invariants, kernel design, protocol contracts, and surface specifications.",
            &data.specs_docs,
            p.specs,
            resolver,
        ),
    );
    insert(
        &format!("{}/", p.adr),
        "ADRs",
        "Accepted Sharbh Architecture Decision Records.",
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
        "Sharbh feature and subsystem specifications.",
        &render_doc_index_table(
            "Feature Specifications",
            "Subsystem specs across terminal, editor, tokens, VCS, voice, and collaboration.",
            &data.feature_docs,
            p.features,
            resolver,
        ),
    );
    insert(
        &format!("{}/", p.research),
        "Research Briefs",
        "Verified academic domain briefs.",
        &render_doc_index_table(
            "Research Domain Briefs",
            "Twelve verified domain briefs backing Sharbh design decisions.",
            &data.research_briefs,
            p.research,
            resolver,
        ),
    );

    // /games/ arcade + 4 games
    let href_fn = |r: &str| resolver.href(r);
    let games_bc = format!("<a href=\"{}\">Home</a> / ", resolver.href("/"));
    insert(
        "/games/",
        "Interactive Games",
        "Pure-HTML/CSS interactive Sharbh learning games.",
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

    // /surfaces/
    let surfaces_body = format!(
        "<h1>Six Native Surfaces and Security Boundary</h1>\n\
<p class=\"lead\">Every surface speaks to user-owned <code>srxd</code> over typed IPC. Unauthenticated static websites never connect to <code>srxd</code> or mount <code>/r/</code>.</p>\n\
<div class=\"btn-row\"><a class=\"btn btn-primary\" href=\"{}\">Read Surfaces Spec {}</a></div>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Surface</th><th>Transport</th><th>Isolation</th></tr></thead><tbody>\n\
<tr><td>CLI and TUI</td><td>Local UDS / Named Pipe</td><td>OS user boundary</td></tr>\n\
<tr><td>Desktop GUI</td><td>Local IPC</td><td>Sandbox Tier 1–3</td></tr>\n\
<tr><td>Web (<code>app.sharbh.dev</code>, v0.3.0)</td><td>WebTransport / WSS via blind relay</td><td>COOP, COEP, zero stored secrets</td></tr>\n\
<tr><td>Mobile and Tablet</td><td>iroh QUIC / blind relay</td><td>Single-use QR pairing</td></tr>\n\
<tr><td>TV Kiosk</td><td>Read-only LAN stream</td><td>Zero write authority</td></tr>\n\
</tbody></table></div>\n",
        resolver.href(&format!("{}/surfaces/", p.specs)),
        icon("arrow-right")
    );
    insert(
        "/surfaces/",
        "Surfaces",
        "Sharbh six native surfaces and srxd isolation boundary.",
        &surfaces_body,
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
        "Filter analyzed developer tools by verdict and sub-track.",
        &tools_body,
    );

    // /matrix/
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

    // /roadmap/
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

    // /downloads/
    let downloads_body = match &data.release_manifest {
        None => format!(
            "<h1>Downloads</h1>\n<div class=\"alert alert-warning\"><strong>Pre-GA Status:</strong> Current repository version is <code>v{}</code>. Verified multi-OS release installers activate here automatically when a signed release manifest publishes to GitHub Releases.</div>\n<p><a class=\"btn\" href=\"{}\">View Release Roadmap {}</a></p>\n",
            html_escape(&data.facts.version),
            resolver.href("/roadmap/"),
            icon("arrow-right")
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
    let brand_body = render_brand_page(resolver, &p);
    insert(
        "/brand/",
        "Brand Kit",
        "Sharbh Forged Obsidian & Burnished Gold tokens, iconography, and visual asset gallery.",
        &brand_body,
    );

    // /learn/ + persona tracks + /learn/play/ compatibility aliases
    let learn_hub = render_learn_hub(&data.scenarios, &href_fn, "/games");
    insert(
        "/learn/",
        "Learn Sharbh",
        "Role-based onboarding tracks and interactive pure-HTML/CSS games.",
        &learn_hub,
    );
    for track in PERSONA_TRACKS {
        let html = render_persona_track(track, &data.scenarios, &route_map, &href_fn, "/games");
        insert(
            &format!("/learn/{}/", track.slug),
            track.title,
            track.summary,
            &html,
        );
    }
    let play_hub = render_play_hub(&data.scenarios, &href_fn, "/learn/play");
    insert(
        "/learn/play/",
        "Interactive Drills",
        "Pure-HTML/CSS Sharbh learning drills.",
        &play_hub,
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

fn render_brand_page(resolver: &UrlResolver, p: &DocPrefix) -> String {
    let tokens = [
        (
            "obsidian-void",
            "--srx-bg",
            "swatch--bg-d",
            "#07090F",
            "swatch--bg-l",
            "#F8F9FC",
            "Canvas surface",
        ),
        (
            "slate-panel",
            "--srx-panel",
            "swatch--panel-d",
            "#0E131D",
            "swatch--panel-l",
            "#FFFFFF",
            "Panel and reader surface",
        ),
        (
            "burnished-gold",
            "--srx-accent",
            "swatch--accent-d",
            "#F59E0B",
            "swatch--accent-l",
            "#C2410C",
            "Primary CTA (9.6:1 AAA dark ink)",
        ),
        (
            "molten-amber",
            "--srx-warn",
            "swatch--warn-d",
            "#FBBF24",
            "swatch--warn-l",
            "#92400E",
            "Warning and Interop signal",
        ),
        (
            "luminous-gold",
            "--srx-focus",
            "swatch--focus-d",
            "#FDE68A",
            "swatch--focus-l",
            "#0369A1",
            "2 px keyboard focus ring",
        ),
        (
            "crimson-rose",
            "--srx-danger",
            "swatch--danger-d",
            "#FB7185",
            "swatch--danger-l",
            "#B91C1C",
            "Fail, Blocked, Disqualified",
        ),
        (
            "storm-cobalt",
            "--srx-info",
            "swatch--info-d",
            "#60A5FA",
            "swatch--info-l",
            "#0369A1",
            "Info and Foundation signal",
        ),
        (
            "emerald-seal",
            "--srx-ok",
            "swatch--ok-d",
            "#34D399",
            "swatch--ok-l",
            "#15803D",
            "Pass and Airgap-Local",
        ),
        (
            "silver-crescent",
            "--srx-ink",
            "swatch--ink-d",
            "#F8FAFC",
            "swatch--ink-l",
            "#0F172A",
            "Primary headline ink",
        ),
        (
            "muted-ash",
            "--srx-muted",
            "swatch--muted-d",
            "#94A3B8",
            "swatch--muted-l",
            "#475569",
            "Secondary captions",
        ),
    ];

    let mut s = format!(
        "<div class=\"eyebrow\">{} DESIGN SYSTEM &amp; VISUAL GALLERY</div>\n\
<h1>Brand Kit &amp; 7-Theme Tokens</h1>\n\
<p class=\"lead\">Forged Obsidian &amp; Burnished Gold paired with all seven polarity themes from <code>brand/tokens.toml</code>. Use the <strong>Theme</strong> switcher in the header to test every theme live with zero JavaScript.</p>\n\
<div class=\"btn-row\">\
<a class=\"btn btn-primary\" href=\"{}\">Read Design System Spec {}</a>\
<a class=\"btn\" href=\"{}\">Read Iconography Spec {}</a>\
</div>\n\
<input class=\"filter-input\" type=\"checkbox\" id=\"brand-preview-light\">\n\
<label class=\"btn\" for=\"brand-preview-light\">Toggle Light / Dark Card Preview</label>\n\
<div class=\"brand-preview-box\"><strong>Sharbh Preview Card</strong><p>Primary CTA contrast passes WCAG AA/AAA in both dark and light modes.</p><span class=\"preview-cta\">Explore Tools</span></div>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Token</th><th>CSS Variable</th><th>Dark</th><th>Light</th><th>Role</th></tr></thead><tbody>\n",
        icon("palette"),
        resolver.href(&format!("{}/design-system/", p.guides)),
        icon("arrow-right"),
        resolver.href(&format!("{}/iconography/", p.guides)),
        icon("arrow-right")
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
        ("mark.svg", "Primary Mark", true),
        ("mono.svg", "Monochrome Mark", true),
        ("hero.jpg", "Flagship Hero", false),
        ("containment.jpg", "Trishula Containment", false),
        ("emblem.jpg", "Social Emblem", false),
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
