use crate::ingest::strip_front_matter;
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use srx_docgen::check::slugify;
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone)]
pub struct TocItem {
    pub level: u8,
    pub slug: String,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct RenderedDoc {
    pub html: String,
    pub toc: Vec<TocItem>,
    pub read_minutes: usize,
}

pub fn html_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn render_markdown(md: &str, base_path: &str) -> String {
    render_markdown_for_doc(md, base_path, None)
}

pub fn render_markdown_for_doc(md: &str, base_path: &str, source_dir: Option<&str>) -> String {
    let empty = BTreeMap::new();
    render_markdown_doc(md, base_path, source_dir, &empty).html
}

pub fn render_markdown_doc(
    md: &str,
    base_path: &str,
    source_dir: Option<&str>,
    route_map: &BTreeMap<String, String>,
) -> RenderedDoc {
    let clean_md = strip_front_matter(md);
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);

    let parser = Parser::new_ext(clean_md, opts);
    let mut out = String::with_capacity(clean_md.len().saturating_mul(2));
    let mut slug_counts: HashMap<String, usize> = HashMap::new();
    let mut toc: Vec<TocItem> = Vec::new();
    let mut word_count = 0usize;

    let mut in_heading: Option<HeadingLevel> = None;
    let mut heading_text = String::new();
    let mut heading_html = String::new();
    let mut in_table_head = false;
    let mut in_image = false;
    let mut img_url = String::new();
    let mut img_alt = String::new();
    let mut pending_blockquote = false;
    let mut blockquote_open = false;

    for event in parser {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                in_heading = Some(level);
                heading_text.clear();
                heading_html.clear();
            }
            Event::End(TagEnd::Heading(level)) => {
                let tag = heading_tag(level);
                let base_slug = slugify(&heading_text);
                let count = slug_counts.entry(base_slug.clone()).or_insert(0);
                let final_slug = if *count == 0 {
                    base_slug
                } else {
                    format!("{base_slug}-{}", *count)
                };
                *count += 1;
                if matches!(level, HeadingLevel::H2 | HeadingLevel::H3) && !heading_text.is_empty()
                {
                    toc.push(TocItem {
                        level: if level == HeadingLevel::H2 { 2 } else { 3 },
                        slug: final_slug.clone(),
                        text: heading_text.trim().to_owned(),
                    });
                }
                out.push_str(&format!(
                    "<{tag} id=\"{}\">{}</{tag}>\n",
                    html_escape(&final_slug),
                    heading_html
                ));
                in_heading = None;
            }
            Event::Start(Tag::Table(_)) => {
                out.push_str("<div class=\"table-scroll\" tabindex=\"0\"><table>\n");
            }
            Event::End(TagEnd::Table) => {
                out.push_str("</table></div>\n");
            }
            Event::Start(Tag::TableHead) => {
                in_table_head = true;
                out.push_str("<thead><tr>");
            }
            Event::End(TagEnd::TableHead) => {
                in_table_head = false;
                out.push_str("</tr></thead>\n");
            }
            Event::Start(Tag::TableRow) => out.push_str("<tr>"),
            Event::End(TagEnd::TableRow) => out.push_str("</tr>\n"),
            Event::Start(Tag::TableCell) => {
                if in_table_head {
                    out.push_str("<th>");
                } else {
                    out.push_str("<td>");
                }
            }
            Event::End(TagEnd::TableCell) => {
                if in_table_head {
                    out.push_str("</th>");
                } else {
                    out.push_str("</td>");
                }
            }
            Event::Start(Tag::BlockQuote(_)) => {
                pending_blockquote = true;
                blockquote_open = false;
            }
            Event::End(TagEnd::BlockQuote(_)) => {
                if pending_blockquote {
                    out.push_str("<blockquote></blockquote>\n");
                    pending_blockquote = false;
                } else if blockquote_open {
                    out.push_str("</div>\n");
                    blockquote_open = false;
                } else {
                    out.push_str("</blockquote>\n");
                }
            }
            Event::Start(Tag::Paragraph) => {
                if pending_blockquote {
                    // Defer opening until first text check catches GFM alerts.
                } else {
                    out.push_str("<p>");
                }
            }
            Event::End(TagEnd::Paragraph) => {
                if pending_blockquote {
                    pending_blockquote = false;
                    out.push_str("<blockquote><p></p>");
                } else {
                    out.push_str("</p>\n");
                }
            }
            Event::Start(Tag::List(Some(start))) => {
                out.push_str(&format!("<ol start=\"{start}\">\n"));
            }
            Event::Start(Tag::List(None)) => out.push_str("<ul>\n"),
            Event::End(TagEnd::List(true)) => out.push_str("</ol>\n"),
            Event::End(TagEnd::List(false)) => out.push_str("</ul>\n"),
            Event::Start(Tag::Item) => out.push_str("<li>"),
            Event::End(TagEnd::Item) => out.push_str("</li>\n"),
            Event::Start(Tag::Strong) => {
                push_target(&mut out, &mut heading_html, in_heading, "<strong>")
            }
            Event::End(TagEnd::Strong) => {
                push_target(&mut out, &mut heading_html, in_heading, "</strong>")
            }
            Event::Start(Tag::Emphasis) => {
                push_target(&mut out, &mut heading_html, in_heading, "<em>")
            }
            Event::End(TagEnd::Emphasis) => {
                push_target(&mut out, &mut heading_html, in_heading, "</em>")
            }
            Event::Start(Tag::Strikethrough) => {
                push_target(&mut out, &mut heading_html, in_heading, "<del>")
            }
            Event::End(TagEnd::Strikethrough) => {
                push_target(&mut out, &mut heading_html, in_heading, "</del>")
            }
            Event::Start(Tag::CodeBlock(_)) => out.push_str("<pre><code>"),
            Event::End(TagEnd::CodeBlock) => out.push_str("</code></pre>\n"),
            Event::Start(Tag::Link { dest_url, .. }) => {
                let safe = sanitize_href(&dest_url, source_dir, base_path, route_map);
                let chunk = format!("<a href=\"{}\">", html_escape(&safe));
                push_target(&mut out, &mut heading_html, in_heading, &chunk);
            }
            Event::End(TagEnd::Link) => {
                push_target(&mut out, &mut heading_html, in_heading, "</a>")
            }
            Event::Start(Tag::Image { dest_url, .. }) => {
                in_image = true;
                img_url = dest_url.to_string();
                img_alt.clear();
            }
            Event::End(TagEnd::Image) => {
                in_image = false;
                let rendered = render_image(&img_url, &img_alt, base_path);
                push_target(&mut out, &mut heading_html, in_heading, &rendered);
            }
            Event::Code(code) => {
                if in_image {
                    img_alt.push_str(&code);
                } else {
                    if in_heading.is_some() {
                        heading_text.push_str(&code);
                    }
                    let chunk = format!("<code>{}</code>", html_escape(&code));
                    push_target(&mut out, &mut heading_html, in_heading, &chunk);
                }
            }
            Event::Text(text) => {
                if in_image {
                    img_alt.push_str(&text);
                    continue;
                }
                if pending_blockquote {
                    pending_blockquote = false;
                    if let Some((cls, label, rest)) = parse_gfm_alert(&text) {
                        blockquote_open = true;
                        out.push_str(&format!(
                            "<div class=\"alert alert-{cls}\"><strong>{label}:</strong> {}",
                            html_escape(rest)
                        ));
                        continue;
                    }
                    out.push_str("<blockquote><p>");
                }
                if in_heading.is_some() {
                    heading_text.push_str(&text);
                }
                word_count += text.split_whitespace().count();
                let esc = html_escape(&text);
                push_target(&mut out, &mut heading_html, in_heading, &esc);
            }
            Event::Html(raw) | Event::InlineHtml(raw) => {
                let sanitized = sanitize_raw_html(&raw, base_path);
                push_target(&mut out, &mut heading_html, in_heading, &sanitized);
            }
            Event::SoftBreak => push_target(&mut out, &mut heading_html, in_heading, "\n"),
            Event::HardBreak => push_target(&mut out, &mut heading_html, in_heading, "<br>"),
            Event::Rule => out.push_str("<hr>\n"),
            Event::TaskListMarker(checked) => {
                if checked {
                    out.push_str("[x] ");
                } else {
                    out.push_str("[ ] ");
                }
            }
            _ => {}
        }
    }

    let read_minutes = (word_count / 220).max(1);
    RenderedDoc {
        html: out,
        toc,
        read_minutes,
    }
}

fn push_target(
    out: &mut String,
    heading_html: &mut String,
    in_heading: Option<HeadingLevel>,
    s: &str,
) {
    if in_heading.is_some() {
        heading_html.push_str(s);
    } else {
        out.push_str(s);
    }
}

fn heading_tag(level: HeadingLevel) -> &'static str {
    match level {
        HeadingLevel::H1 => "h1",
        HeadingLevel::H2 => "h2",
        HeadingLevel::H3 => "h3",
        HeadingLevel::H4 => "h4",
        HeadingLevel::H5 => "h5",
        HeadingLevel::H6 => "h6",
    }
}

fn parse_gfm_alert(text: &str) -> Option<(&'static str, &'static str, &str)> {
    let trimmed = text.trim_start();
    for (marker, cls, label) in [
        ("[!NOTE]", "note", "Note"),
        ("[!TIP]", "tip", "Tip"),
        ("[!IMPORTANT]", "important", "Important"),
        ("[!WARNING]", "warning", "Warning"),
        ("[!CAUTION]", "caution", "Caution"),
    ] {
        if let Some(rest) = trimmed.strip_prefix(marker) {
            return Some((cls, label, rest.trim_start()));
        }
    }
    None
}

fn sanitize_href(
    raw: &str,
    source_dir: Option<&str>,
    base_path: &str,
    route_map: &BTreeMap<String, String>,
) -> String {
    let trimmed = raw.trim();
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("javascript:")
        || lower.starts_with("data:")
        || lower.starts_with("vbscript:")
    {
        return "#".to_owned();
    }
    if lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("mailto:")
        || trimmed.starts_with('#')
    {
        return trimmed.to_owned();
    }
    if let Some(dir) = source_dir {
        let (path_part, frag) = match trimmed.split_once('#') {
            Some((p, f)) => (p, Some(f)),
            None => (trimmed, None),
        };
        let mut segments: Vec<&str> = dir
            .split('/')
            .filter(|s| !s.is_empty() && *s != ".")
            .collect();
        for seg in path_part.split('/') {
            match seg {
                "" | "." => {}
                ".." => {
                    segments.pop();
                }
                other => segments.push(other),
            }
        }
        let resolved = segments.join("/");
        if let Some(local_route) = route_map.get(&resolved) {
            let bp = base_path.trim_end_matches('/');
            let mut url = if bp.is_empty() {
                local_route.clone()
            } else {
                format!("{bp}{local_route}")
            };
            if let Some(f) = frag {
                url.push('#');
                url.push_str(f);
            }
            return url;
        }
        let mut url = format!("https://github.com/sarvex/sharbh/blob/main/{resolved}");
        if let Some(f) = frag {
            url.push('#');
            url.push_str(f);
        }
        return url;
    }
    trimmed.to_owned()
}

fn rewrite_brand_asset(raw: &str, base_path: &str) -> Option<String> {
    let clean = raw
        .trim()
        .trim_start_matches("./")
        .trim_start_matches("../");
    let file = clean
        .strip_prefix("brand/assets/")
        .or_else(|| clean.strip_prefix("assets/"))?;
    if file.contains("..") || file.starts_with('/') || file.is_empty() {
        return None;
    }
    let bp = base_path.trim_end_matches('/');
    if bp.is_empty() {
        Some(format!("/assets/brand/{file}"))
    } else {
        Some(format!("{bp}/assets/brand/{file}"))
    }
}

fn render_image(url: &str, alt: &str, base_path: &str) -> String {
    let lower = url.to_ascii_lowercase();
    if lower.contains("shields.io") {
        return format!("<span class=\"badge-pill\">{}</span>", html_escape(alt));
    }
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return format!("<span class=\"badge-pill\">{}</span>", html_escape(alt));
    }
    if let Some(local) = rewrite_brand_asset(url, base_path) {
        return format!(
            "<img src=\"{}\" alt=\"{}\" loading=\"lazy\">",
            html_escape(&local),
            html_escape(alt)
        );
    }
    format!("<span class=\"muted\">{}</span>", html_escape(alt))
}

fn sanitize_raw_html(raw: &str, base_path: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.starts_with("<!--") && trimmed.ends_with("-->") {
        return String::new();
    }
    let lower = trimmed.to_ascii_lowercase();
    // Strict allowlist of structural tags only; everything else is escaped.
    match lower.as_str() {
        "<picture>" | "</picture>" | "<details>" | "</details>" | "<summary>" | "</summary>"
        | "<sub>" | "</sub>" => return lower,
        _ => {}
    }
    if lower.starts_with("<source ") && lower.ends_with('>') {
        if let Some(srcset) = extract_attr(trimmed, "srcset")
            && let Some(local) = rewrite_brand_asset(&srcset, base_path)
        {
            let media = extract_attr(trimmed, "media")
                .map(|m| format!(" media=\"{}\"", html_escape(&m)))
                .unwrap_or_default();
            return format!("<source{media} srcset=\"{}\">", html_escape(&local));
        }
        return String::new();
    }
    if lower.starts_with("<img ") && lower.ends_with('>') {
        if let Some(src) = extract_attr(trimmed, "src") {
            let alt = extract_attr(trimmed, "alt").unwrap_or_default();
            return render_image(&src, &alt, base_path);
        }
        return String::new();
    }
    html_escape(raw)
}

fn extract_attr(tag: &str, attr: &str) -> Option<String> {
    let needle = format!("{attr}=\"");
    let lower = tag.to_ascii_lowercase();
    let start = lower.find(&needle)? + needle.len();
    let rest = &tag[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_owned())
}
