use crate::error::SiteError;
use crate::ingest::GameScenario;
use crate::markdown::html_escape;
use crate::theme::icon;
use srx_docgen::check::slugify;
use std::collections::HashSet;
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

pub fn render_learn_hub(scenarios: &[GameScenario], href: &dyn Fn(&str) -> String) -> String {
    let mut html = String::new();
    html.push_str("<p class=\"breadcrumb\"><a href=\"");
    html.push_str(&href("/"));
    html.push_str("\">Home</a> / Learn</p>\n");
    html.push_str("<h1>Learn Sharbh by Role</h1>\n");
    html.push_str("<p class=\"prose\">Choose a reading track tailored to your role. Then practice core invariants with four pure-HTML/CSS interactive drills (zero JavaScript, zero WebAssembly, zero cookies).</p>\n");
    html.push_str("<div class=\"grid grid-2\">\n");
    for track in PERSONA_TRACKS {
        html.push_str("<article class=\"card\">");
        html.push_str(&format!(
            "<h3>{} {}</h3><p class=\"muted\">{} &middot; {}</p><p>{}</p><p><a class=\"btn\" href=\"{}\">Open Track</a></p>",
            icon("book-open"),
            html_escape(track.title),
            html_escape(track.role),
            html_escape(track.read_time),
            html_escape(track.summary),
            href(&format!("/learn/{}/", track.slug))
        ));
        html.push_str("</article>\n");
    }
    html.push_str("</div>\n");
    html.push_str("<h2>Interactive Drills</h2>\n<div class=\"grid grid-2\">\n");
    for sc in scenarios {
        html.push_str("<article class=\"card\">");
        html.push_str(&format!(
            "<h3>{} {}</h3><p>{}</p><p class=\"muted\">{} rounds &middot; Personas: {}</p><p><a class=\"btn btn-primary\" href=\"{}\">Start Drill</a></p>",
            icon("gamepad-2"),
            html_escape(&sc.title),
            html_escape(&sc.subtitle),
            sc.rounds.len(),
            html_escape(&sc.personas.join(", ")),
            href(&format!("/learn/play/{}/", sc.game))
        ));
        html.push_str("</article>\n");
    }
    html.push_str("</div>\n");
    html
}

pub fn render_persona_track(
    track: &PersonaTrack,
    scenarios: &[GameScenario],
    href: &dyn Fn(&str) -> String,
) -> String {
    let mut html = String::new();
    html.push_str(&format!(
        "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / <a href=\"{}\">Learn</a> / {}</p>\n",
        href("/"),
        href("/learn/"),
        html_escape(track.title)
    ));
    html.push_str(&format!("<h1>{}</h1>\n", html_escape(track.title)));
    html.push_str(&format!(
        "<p class=\"prose\"><strong>{}</strong> &middot; Estimated time: {}. {}</p>\n",
        html_escape(track.role),
        html_escape(track.read_time),
        html_escape(track.summary)
    ));
    html.push_str("<h2>Ordered Readings</h2>\n<ol>\n");
    for step in track.steps {
        let link = if step.is_repo_file {
            format!("https://github.com/sarvex/sharbh/blob/main/{}", step.target)
        } else {
            href(step.target)
        };
        html.push_str(&format!(
            "<li><a href=\"{}\"><strong>{}</strong></a> — {}</li>\n",
            html_escape(&link),
            html_escape(step.title),
            html_escape(step.note)
        ));
    }
    html.push_str("</ol>\n<h2>Assigned Drills</h2>\n<div class=\"grid grid-2\">\n");
    for slug in track.games {
        if let Some(sc) = scenarios.iter().find(|s| s.game == *slug) {
            html.push_str(&format!(
                "<article class=\"card\"><h3>{} {}</h3><p>{}</p><p><a class=\"btn btn-primary\" href=\"{}\">Play {} Rounds</a></p></article>\n",
                icon("gamepad-2"),
                html_escape(&sc.title),
                html_escape(&sc.subtitle),
                href(&format!("/learn/play/{}/", sc.game)),
                sc.rounds.len()
            ));
        }
    }
    html.push_str("</div>\n");
    html
}

pub fn render_play_hub(scenarios: &[GameScenario], href: &dyn Fn(&str) -> String) -> String {
    let mut html = String::new();
    html.push_str(&format!(
        "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / <a href=\"{}\">Learn</a> / Play</p>\n",
        href("/"),
        href("/learn/")
    ));
    html.push_str("<h1>Interactive Learning Drills</h1>\n");
    html.push_str("<p class=\"prose\">Every drill runs with pure HTML and CSS (0 B JavaScript, 0 B WebAssembly). Scores live only in page memory and reset when you leave the page.</p>\n");
    html.push_str("<div class=\"grid grid-2\">\n");
    for sc in scenarios {
        let spec_url = format!("https://github.com/sarvex/sharbh/blob/main/{}", sc.spec_ref);
        html.push_str(&format!(
            "<article class=\"card\"><h3>{} {}</h3><p>{}</p><p class=\"muted\">{} rounds &middot; Spec: <a href=\"{}\"><code>{}</code></a></p><p><a class=\"btn btn-primary\" href=\"{}\">Launch Drill</a></p></article>\n",
            icon("gamepad-2"),
            html_escape(&sc.title),
            html_escape(&sc.subtitle),
            sc.rounds.len(),
            html_escape(&spec_url),
            html_escape(&sc.spec_ref),
            href(&format!("/learn/play/{}/", sc.game))
        ));
    }
    html.push_str("</div>\n");
    html
}

pub fn render_drill(scenario: &GameScenario, href: &dyn Fn(&str) -> String) -> String {
    let spec_url = format!(
        "https://github.com/sarvex/sharbh/blob/main/{}",
        scenario.spec_ref
    );
    let mut html = String::new();
    html.push_str(&format!(
        "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / <a href=\"{}\">Learn</a> / <a href=\"{}\">Play</a> / {}</p>\n",
        href("/"),
        href("/learn/"),
        href("/learn/play/"),
        html_escape(&scenario.title)
    ));
    html.push_str(&format!("<h1>{}</h1>\n", html_escape(&scenario.title)));
    html.push_str(&format!(
        "<p class=\"prose\">{} <br><span class=\"muted\">Grounded in <a href=\"{}\"><code>{}</code></a> &middot; <span class=\"nowrap\">0 B JS</span> &middot; <span class=\"nowrap\">0 B WASM</span></span></p>\n",
        html_escape(&scenario.subtitle),
        html_escape(&spec_url),
        html_escape(&scenario.spec_ref)
    ));
    html.push_str("<div class=\"drill-form\">\n");

    for (idx, round) in scenario.rounds.iter().enumerate() {
        let correct_label = round
            .choices
            .get(round.answer_index)
            .map(String::as_str)
            .unwrap_or("");
        html.push_str("<div class=\"round-card\"><fieldset>");
        html.push_str(&format!(
            "<legend>Round {}: {}</legend>",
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
                "<label class=\"choice-label\"><input class=\"choice-input\" type=\"radio\" name=\"r-{}\" data-correct=\"{is_correct}\"> {}</label>",
                html_escape(&round.id),
                html_escape(choice)
            ));
        }
        html.push_str(&format!(
            "</fieldset><div class=\"choice-feedback choice-feedback--ok\">{} <strong>Pass:</strong> {}</div>",
            icon("check"),
            html_escape(&round.explanation)
        ));
        html.push_str(&format!(
            "<div class=\"choice-feedback choice-feedback--bad\">{} <strong>Review:</strong> Expected <strong>{}</strong>. {}</div>",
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
    html.push_str(&format!(
        "<div class=\"score-banner\"><span>{} Ephemeral Score</span><span><span class=\"score-value\"></span> / {}</span></div>\n",
        icon("check"),
        scenario.rounds.len()
    ));
    html.push_str("</div>\n");
    html
}
