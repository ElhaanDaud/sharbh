use crate::error::SiteError;
use crate::ingest::GameScenario;
use crate::markdown::html_escape;
use crate::theme::icon;
use srx_docgen::check::slugify;
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy)]
pub struct TrackStep {
    pub title: &'static str,
    pub target: &'static str,
    pub is_repo_file: bool,
    pub note: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct PersonaTrack {
    pub slug: &'static str,
    pub title: &'static str,
    pub role: &'static str,
    pub read_time: &'static str,
    pub summary: &'static str,
    pub icon_name: &'static str,
    pub games: &'static [&'static str],
    pub steps: &'static [TrackStep],
}

pub const PERSONA_TRACKS: &[PersonaTrack] = &[
    PersonaTrack {
        slug: "intern",
        title: "Intern Track",
        role: "New contributor or student",
        read_time: "20 min",
        summary: "Learn Sharbh vocabulary, brand rules, verdict tiers, and safe recovery first.",
        icon_name: "compass",
        games: &["undo", "lattice"],
        steps: &[
            TrackStep {
                title: "Sharbh Overview",
                target: "/",
                is_repo_file: false,
                note: "Read the six surfaces and local-first model.",
            },
            TrackStep {
                title: "Key Terms Glossary",
                target: "/#key-terms",
                is_repo_file: false,
                note: "Understand ADE, sandbox tiers, CAS, and srxd.",
            },
            TrackStep {
                title: "Brand and Iconography Rules",
                target: "brand/ICONOGRAPHY.md",
                is_repo_file: true,
                note: "See non-color status badges and palette tokens.",
            },
            TrackStep {
                title: "Four-Tier Verdict Legend",
                target: "/tools/",
                is_repo_file: false,
                note: "Filter analyzed tools by Supersede, Foundation, Interop, or Disqualified.",
            },
        ],
    },
    PersonaTrack {
        slug: "developer",
        title: "Developer Track",
        role: "Application or systems engineer",
        read_time: "30 min",
        summary: "Master prompt budgets, CAS /undo checkpoints, and fail-closed sandbox policies.",
        icon_name: "terminal",
        games: &["cedar", "tokens", "undo"],
        steps: &[
            TrackStep {
                title: "Sharbh Overview",
                target: "/",
                is_repo_file: false,
                note: "Review the six surfaces and crate partition.",
            },
            TrackStep {
                title: "Token Compression Pipeline",
                target: "features/tokens.md#1-six-stage-compression-pipeline",
                is_repo_file: true,
                note: "Learn how Sharbh keeps idle prompts small.",
            },
            TrackStep {
                title: "CAS Checkpoints and /undo",
                target: "features/vcs.md#1-core-mechanisms",
                is_repo_file: true,
                note: "See two-phase snapshot recovery.",
            },
            TrackStep {
                title: "Sandbox Security Invariants",
                target: "specs/sandbox.md#4-security-privacy-and-failure-invariants",
                is_repo_file: true,
                note: "Review host-secret and egress boundaries.",
            },
        ],
    },
    PersonaTrack {
        slug: "architect",
        title: "Architect Track",
        role: "Staff or principal systems architect",
        read_time: "45 min",
        summary: "Inspect the srxd kernel, IPC boundary, accepted ADRs, and blind relay design.",
        icon_name: "cpu",
        games: &["cedar", "lattice"],
        steps: &[
            TrackStep {
                title: "Master Architecture",
                target: "design/architecture.md",
                is_repo_file: true,
                note: "Study kernel isolation and process boundaries.",
            },
            TrackStep {
                title: "Accepted ADRs",
                target: "adr/README.md",
                is_repo_file: true,
                note: "Read all eight accepted architectural decisions.",
            },
            TrackStep {
                title: "Kernel and Proto Specs",
                target: "specs/kernel.md",
                is_repo_file: true,
                note: "Inspect daemon invariants and state ownership.",
            },
            TrackStep {
                title: "Collab and Relay Invariants",
                target: "specs/collab.md#4-security-privacy-and-failure-invariants",
                is_repo_file: true,
                note: "Review zero-knowledge blind relay rules.",
            },
        ],
    },
    PersonaTrack {
        slug: "manager",
        title: "Product Manager Track",
        role: "Product or engineering manager",
        read_time: "20 min",
        summary: "Review cross-ADE coverage, token economics, licenses, and release milestones.",
        icon_name: "layers",
        games: &["tokens", "lattice"],
        steps: &[
            TrackStep {
                title: "Overview and Target Budgets",
                target: "/",
                is_repo_file: false,
                note: "Compare pre-code budgets across surfaces.",
            },
            TrackStep {
                title: "Cross-ADE Matrix",
                target: "/matrix/",
                is_repo_file: false,
                note: "Compare Sharbh capabilities against tracked rivals.",
            },
            TrackStep {
                title: "Release Roadmap",
                target: "/roadmap/",
                is_repo_file: false,
                note: "Track the 30 + 4 + 2 + 8 = 44 crate schedule.",
            },
            TrackStep {
                title: "Clean-Room License Allowlist",
                target: "AGENTS.md",
                is_repo_file: true,
                note: "Verify permissive license and IP rules.",
            },
        ],
    },
];

pub fn validate_tracks_and_scenarios(
    repo_root: &Path,
    scenarios: &[GameScenario],
) -> Result<(), SiteError> {
    for track in PERSONA_TRACKS {
        for step in track.steps {
            if step.is_repo_file {
                validate_repo_ref(repo_root, step.target, &format!("track '{}'", track.slug))?;
            }
        }
    }
    for scenario in scenarios {
        validate_repo_ref(
            repo_root,
            &scenario.spec_ref,
            &format!("scenario '{}'", scenario.game),
        )?;
    }
    Ok(())
}

fn validate_repo_ref(repo_root: &Path, raw_ref: &str, ctx: &str) -> Result<(), SiteError> {
    let (file_part, anchor_opt) = match raw_ref.split_once('#') {
        Some((f, a)) => (f, Some(a)),
        None => (raw_ref, None),
    };
    let path = repo_root.join(file_part);
    if !path.is_file() {
        return Err(SiteError::BrokenLink(format!(
            "{ctx}: missing repository file '{file_part}'."
        )));
    }
    if let Some(anchor) = anchor_opt {
        let text = fs::read_to_string(&path)?;
        let headings = collect_heading_slugs(&text);
        if !headings.contains(anchor) {
            return Err(SiteError::BrokenLink(format!(
                "{ctx}: missing heading anchor '#{anchor}' in '{file_part}'."
            )));
        }
    }
    Ok(())
}

fn collect_heading_slugs(md: &str) -> HashSet<String> {
    let mut set = HashSet::new();
    let mut in_fence = false;
    for line in md.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("````") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        if trimmed.starts_with('#') {
            let heading = trimmed.trim_start_matches('#').trim();
            if !heading.is_empty() {
                set.insert(slugify(heading));
            }
        }
    }
    set
}

fn resolve_doc_ref(
    raw_ref: &str,
    doc_route_map: &BTreeMap<String, String>,
    href: &dyn Fn(&str) -> String,
) -> String {
    let (file_part, anchor_opt) = match raw_ref.split_once('#') {
        Some((f, a)) => (f, Some(a)),
        None => (raw_ref, None),
    };
    if let Some(local_route) = doc_route_map.get(file_part) {
        let mut url = href(local_route);
        if let Some(a) = anchor_opt {
            url.push('#');
            url.push_str(a);
        }
        return url;
    }
    format!("https://github.com/sarvex/sharbh/blob/main/{raw_ref}")
}

fn game_meta(game: &str) -> (&'static str, &'static str, &'static str, &'static str) {
    match game {
        "cedar" => ("SECURITY GATEKEEPER", "INTERCEPT", "lock", "icon-chip"),
        "tokens" => ("TOKEN GOLF", "HOLE", "zap", "icon-chip icon-chip--ok"),
        "lattice" => (
            "TRISHULA MATRIX",
            "MATRIX",
            "shield",
            "icon-chip icon-chip--info",
        ),
        "undo" => (
            "CAS RECOVERY",
            "SNAPSHOT",
            "git-branch",
            "icon-chip icon-chip--danger",
        ),
        _ => ("INTERACTIVE DRILL", "ROUND", "gamepad-2", "icon-chip"),
    }
}

pub fn render_game_cards(
    scenarios: &[GameScenario],
    href: &dyn Fn(&str) -> String,
    games_base: &str,
) -> String {
    let base = games_base.trim_end_matches('/');
    let mut html = String::from("<div class=\"grid grid-2\">\n");
    for sc in scenarios {
        let (category, _eyebrow, ic, chip_cls) = game_meta(&sc.game);
        let url = href(&format!("{base}/{}/", sc.game));
        let card_cls = format!("game-card game-card--{}", html_escape(&sc.game));
        let mut persona_pills = String::new();
        for p in &sc.personas {
            persona_pills.push_str(&format!(
                "<span class=\"badge-pill\">{}</span>",
                html_escape(p)
            ));
        }
        html.push_str(&format!(
            "<article class=\"{card_cls}\">\n\
<div>\n\
<div class=\"{chip_cls}\">{}</div>\n\
<div class=\"eyebrow\">{category}</div>\n\
<h3>{}</h3>\n\
<p>{}</p>\n\
</div>\n\
<div>\n\
<div class=\"game-meta\"><span class=\"status-pill status-pill--accent\">{} Rounds</span>{persona_pills}</div>\n\
<p class=\"btn-row\"><a class=\"btn btn-primary\" href=\"{url}\">Play Now {}</a></p>\n\
</div>\n\
</article>\n",
            icon(ic),
            html_escape(&sc.title),
            html_escape(&sc.subtitle),
            sc.rounds.len(),
            icon("arrow-right"),
        ));
    }
    html.push_str("</div>\n");
    html
}

pub fn render_games_arcade(
    scenarios: &[GameScenario],
    href: &dyn Fn(&str) -> String,
    games_base: &str,
    breadcrumb_prefix: &str,
) -> String {
    let total_rounds: usize = scenarios.iter().map(|s| s.rounds.len()).sum();
    let mut html = String::new();
    html.push_str(&format!(
        "<p class=\"breadcrumb\">{breadcrumb_prefix}Games</p>\n\
<div class=\"eyebrow\">{} PURE-CSS ARCADE &middot; 0 B JS &middot; 0 B WASM</div>\n\
<h1>Interactive Sharbh Games</h1>\n\
<p class=\"lead\">Practice fail-closed Cedar policies, prompt token compression, Trishula containment postures, and CAS <code>/undo</code> recovery across <strong>{total_rounds} interactive rounds</strong>. Live scores and HUD progress pips update with pure CSS.</p>\n",
        icon("gamepad-2")
    ));
    html.push_str(&render_game_cards(scenarios, href, games_base));
    html
}

pub fn render_learn_hub(
    scenarios: &[GameScenario],
    href: &dyn Fn(&str) -> String,
    games_base: &str,
) -> String {
    let mut html = String::new();
    html.push_str(&format!(
        "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / Learn</p>\n\
<div class=\"eyebrow\">{} ROLE-BASED ONBOARDING</div>\n\
<h1>Learn Sharbh by Role</h1>\n\
<p class=\"lead\">Choose a curated reading track tailored to your role. Every step links directly to rendered in-site docs, followed by pure-HTML/CSS interactive games.</p>\n\
<div class=\"grid grid-2\">\n",
        href("/"),
        icon("book-open")
    ));
    for track in PERSONA_TRACKS {
        html.push_str(&format!(
            "<article class=\"card\">\
<div class=\"icon-chip\">{}</div>\
<h3>{}</h3>\
<p class=\"muted\">{} &middot; {}</p>\
<p>{}</p>\
<p><a class=\"btn\" href=\"{}\">Open Track {}</a></p>\
</article>\n",
            icon(track.icon_name),
            html_escape(track.title),
            html_escape(track.role),
            html_escape(track.read_time),
            html_escape(track.summary),
            href(&format!("/learn/{}/", track.slug)),
            icon("arrow-right")
        ));
    }
    html.push_str("</div>\n<div class=\"section-head\"><div><div class=\"eyebrow\">HANDS-ON SIMULATORS</div><h2>Interactive Games</h2></div><a class=\"btn\" href=\"");
    html.push_str(&href(&format!("{}/", games_base.trim_end_matches('/'))));
    html.push_str("\">Open Arcade</a></div>\n");
    html.push_str(&render_game_cards(scenarios, href, games_base));
    html
}

pub fn render_persona_track(
    track: &PersonaTrack,
    scenarios: &[GameScenario],
    doc_route_map: &BTreeMap<String, String>,
    href: &dyn Fn(&str) -> String,
    games_base: &str,
) -> String {
    let base = games_base.trim_end_matches('/');
    let mut html = String::new();
    html.push_str(&format!(
        "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / <a href=\"{}\">Learn</a> / {}</p>\n\
<div class=\"eyebrow\">{} {}</div>\n\
<h1>{}</h1>\n\
<p class=\"lead\"><strong>{}</strong> &middot; Estimated time: {}. {}</p>\n\
<h2>Ordered Readings</h2>\n<div class=\"grid grid-2\">\n",
        href("/"),
        href("/learn/"),
        html_escape(track.title),
        icon(track.icon_name),
        html_escape(track.read_time),
        html_escape(track.title),
        html_escape(track.role),
        html_escape(track.read_time),
        html_escape(track.summary)
    ));
    for (idx, step) in track.steps.iter().enumerate() {
        let link = if step.is_repo_file {
            resolve_doc_ref(step.target, doc_route_map, href)
        } else {
            href(step.target)
        };
        html.push_str(&format!(
            "<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">STEP {:02}</div><h3>{}</h3><p>{}</p></div><span class=\"card-foot\">Read Doc {}</span></a>\n",
            html_escape(&link),
            idx + 1,
            html_escape(step.title),
            html_escape(step.note),
            icon("arrow-right")
        ));
    }
    html.push_str("</div>\n<h2>Assigned Games</h2>\n<div class=\"grid grid-2\">\n");
    for slug in track.games {
        if let Some(sc) = scenarios.iter().find(|s| s.game == *slug) {
            let (category, _eyebrow, ic, chip_cls) = game_meta(&sc.game);
            html.push_str(&format!(
                "<article class=\"game-card game-card--{}\"><div><div class=\"{chip_cls}\">{}</div><div class=\"eyebrow\">{category}</div><h3>{}</h3><p>{}</p></div><p><a class=\"btn btn-primary\" href=\"{}\">Play {} Rounds {}</a></p></article>\n",
                html_escape(&sc.game),
                icon(ic),
                html_escape(&sc.title),
                html_escape(&sc.subtitle),
                href(&format!("{base}/{}/", sc.game)),
                sc.rounds.len(),
                icon("arrow-right")
            ));
        }
    }
    html.push_str("</div>\n");
    html
}

pub fn render_play_hub(
    scenarios: &[GameScenario],
    href: &dyn Fn(&str) -> String,
    games_base: &str,
) -> String {
    let prefix = format!(
        "<a href=\"{}\">Home</a> / <a href=\"{}\">Learn</a> / ",
        href("/"),
        href("/learn/")
    );
    render_games_arcade(scenarios, href, games_base, &prefix)
}

pub fn render_drill(
    scenario: &GameScenario,
    scenarios: &[GameScenario],
    doc_route_map: &BTreeMap<String, String>,
    href: &dyn Fn(&str) -> String,
    games_base: &str,
) -> String {
    let base = games_base.trim_end_matches('/');
    let spec_url = resolve_doc_ref(&scenario.spec_ref, doc_route_map, href);
    let (category, eyebrow_word, ic, _chip_cls) = game_meta(&scenario.game);

    let mut html = String::new();
    html.push_str(&format!(
        "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / <a href=\"{}\">Games</a> / {}</p>\n\
<div class=\"eyebrow\">{} {category}</div>\n\
<h1>{}</h1>\n\
<p class=\"lead\">{}</p>\n\
<div class=\"game-meta\">\
<span class=\"status-pill status-pill--accent\"><span class=\"nowrap\">0 B JS</span></span>\
<span class=\"status-pill status-pill--info\"><span class=\"nowrap\">0 B WASM</span></span>\
<span class=\"status-pill\">Spec: <a href=\"{}\"><code>{}</code></a></span>\
</div>\n",
        href("/"),
        href(&format!("{base}/")),
        html_escape(&scenario.title),
        icon(ic),
        html_escape(&scenario.title),
        html_escape(&scenario.subtitle),
        html_escape(&spec_url),
        html_escape(&scenario.spec_ref)
    ));

    // Round cards precede .score-banner in DOM so counter(srx-score) evaluates all checked inputs.
    // CSS order: -1 keeps .score-banner visually sticky at the top of .drill-form.
    html.push_str("<div class=\"drill-form\">\n");
    for (idx, round) in scenario.rounds.iter().enumerate() {
        let correct_label = round
            .choices
            .get(round.answer_index)
            .map(String::as_str)
            .unwrap_or("");
        html.push_str("<div class=\"round-card\"><fieldset>");
        html.push_str(&format!(
            "<div class=\"round-eyebrow\">{eyebrow_word} #{:02}</div>\n<legend>{}</legend>",
            idx + 1,
            html_escape(&round.prompt)
        ));
        for (c_idx, choice) in round.choices.iter().enumerate() {
            let is_correct = if c_idx == round.answer_index {
                "true"
            } else {
                "false"
            };
            html.push_str(&format!(
                "<label class=\"choice-label\"><input class=\"choice-input\" type=\"radio\" name=\"r-{}\" data-correct=\"{is_correct}\"><span>{}</span></label>",
                html_escape(&round.id),
                html_escape(choice)
            ));
        }
        html.push_str(&format!(
            "</fieldset><div class=\"choice-feedback choice-feedback--ok\">{}<div><strong>Pass:</strong> {}</div></div>",
            icon("check"),
            html_escape(&round.explanation)
        ));
        html.push_str(&format!(
            "<div class=\"choice-feedback choice-feedback--bad\">{}<div><strong>Review:</strong> Expected <strong>{}</strong>. {}</div></div>",
            icon("x"),
            html_escape(correct_label),
            html_escape(&round.explanation)
        ));
        html.push_str(&format!(
            "<details class=\"round-fallback\"><summary>Show answer without CSS :has()</summary><p><strong>{}</strong> — {}</p></details></div>\n",
            html_escape(correct_label),
            html_escape(&round.explanation)
        ));
    }

    let mut pips = String::new();
    for _ in 0..scenario.rounds.len() {
        pips.push_str("<span class=\"hud-pip\" aria-hidden=\"true\"></span>");
    }
    html.push_str(&format!(
        "<div class=\"score-banner\">\
<span class=\"score-title\">{} Ephemeral Score</span>\
<span class=\"hud-pips\" aria-hidden=\"true\">{pips}</span>\
<span class=\"score-counter-wrap\"><span class=\"score-value\"></span> / {}</span>\
</div>\n</div>\n",
        icon("sparkles"),
        scenario.rounds.len()
    ));

    let current_idx = scenarios
        .iter()
        .position(|s| s.game == scenario.game)
        .unwrap_or(0);
    let next_sc = scenarios.get((current_idx + 1) % scenarios.len().max(1));
    html.push_str("<div class=\"btn-row\">");
    html.push_str(&format!(
        "<a class=\"btn\" href=\"{}\">All Games</a>",
        href(&format!("{base}/"))
    ));
    if let Some(next) = next_sc
        && next.game != scenario.game
    {
        html.push_str(&format!(
            "<a class=\"btn btn-primary\" href=\"{}\">Next: {} {}</a>",
            href(&format!("{base}/{}/", next.game)),
            html_escape(&next.title),
            icon("arrow-right")
        ));
    }
    html.push_str("</div>\n");
    html
}
