//! Pure-Rust HTML + CSS workspace UI for `app.sharbh.dev` and loopback `srx web serve`.
//!
//! Ships `0 B` JavaScript, zero inline `style=""` attributes, zero cookies, and auto dark/light mode.

use crate::security::WebSessionSummary;
use srx_policy::PolicyDecision;
use srx_proto::EgressTier;

/// Embedded pure-CSS stylesheet served at `/assets/app.css` (`style-src 'self'`).
pub const APP_CSS: &str = r#"/* Sharbh Web Workspace (app.sharbh.dev) — 0 B JS · COOP/COEP · Strict CSP */
:root {
  color-scheme: light dark;
  --bg: #000000; --panel: #111319; --elev: #181B24; --border: rgba(255,255,255,0.12);
  --border-hi: rgba(222,194,163,0.42); --ink: #F5F5F7; --prose: #A1A1AA; --muted: #86868B;
  --accent: #C8A27A; --accent-hi: #DEC2A3; --cta-bg: #F5F5F7; --cta-ink: #000000;
  --ok: #30D158; --ok-soft: rgba(48,209,88,0.13);
  --warn: #DEC2A3; --warn-soft: rgba(222,194,163,0.13);
  --bad: #FF453A; --bad-soft: rgba(255,69,58,0.13);
  --info: #2997FF; --info-soft: rgba(41,151,255,0.13);
  --font-sans: "SF Pro Display", "Segoe UI Variable", system-ui, -apple-system, sans-serif;
  --font-mono: ui-monospace, "SF Mono", Menlo, Consolas, monospace;
}
@media (prefers-color-scheme: light) {
  :root:has(#mode-auto:checked) {
    color-scheme: light;
    --bg: #FFFFFF; --panel: #F5F5F7; --elev: #FFFFFF; --border: rgba(0,0,0,0.11);
    --border-hi: rgba(138,102,66,0.42); --ink: #1D1D1F; --prose: #424245; --muted: #6E6E73;
    --accent: #8A6642; --accent-hi: #6E4F30; --cta-bg: #1D1D1F; --cta-ink: #FFFFFF;
    --ok: #1D8348; --ok-soft: rgba(29,131,72,0.10);
    --warn: #8A6642; --warn-soft: rgba(138,102,66,0.10);
    --bad: #D70015; --bad-soft: rgba(215,0,21,0.09);
    --info: #0066CC; --info-soft: rgba(0,102,204,0.10);
  }
}
:root:has(#mode-night:checked) { color-scheme: dark; }
:root:has(#mode-day:checked) {
  color-scheme: light;
  --bg: #FFFFFF; --panel: #F5F5F7; --elev: #FFFFFF; --border: rgba(0,0,0,0.11);
  --border-hi: rgba(138,102,66,0.42); --ink: #1D1D1F; --prose: #424245; --muted: #6E6E73;
  --accent: #8A6642; --accent-hi: #6E4F30; --cta-bg: #1D1D1F; --cta-ink: #FFFFFF;
  --ok: #1D8348; --ok-soft: rgba(29,131,72,0.10);
  --warn: #8A6642; --warn-soft: rgba(138,102,66,0.10);
  --bad: #D70015; --bad-soft: rgba(215,0,21,0.09);
  --info: #0066CC; --info-soft: rgba(0,102,204,0.10);
}
*, *::before, *::after { box-sizing: border-box; }
body {
  margin: 0; min-height: 100vh; background: var(--bg); color: var(--ink);
  font-family: var(--font-sans); line-height: 1.55; -webkit-font-smoothing: antialiased;
}
.sr-only {
  position: absolute; width: 1px; height: 1px; margin: -1px; padding: 0;
  overflow: hidden; clip: rect(0,0,0,0); white-space: nowrap; border: 0;
}
.site-header {
  position: sticky; top: 0; z-index: 40; border-bottom: 1px solid var(--border);
  background: var(--panel); -webkit-backdrop-filter: blur(16px); backdrop-filter: blur(16px);
}
.header-inner, .wrap { max-width: 1120px; margin: 0 auto; padding: 0 20px; }
.header-inner { display: flex; align-items: center; justify-content: space-between; min-height: 60px; gap: 0.75rem; }
.brand { display: inline-flex; align-items: center; gap: 0.6rem; font-weight: 800; letter-spacing: 0.08em; font-size: 0.92rem; color: var(--ink); text-decoration: none; }
.badge {
  display: inline-flex; align-items: center; gap: 0.35rem; padding: 0.18rem 0.6rem;
  border-radius: 999px; border: 1px solid var(--border); background: var(--elev);
  font-family: var(--font-mono); font-size: 0.72rem; font-weight: 700; color: var(--prose); white-space: nowrap;
}
.badge-ok { border-color: var(--ok); background: var(--ok-soft); color: var(--ok); }
.badge-warn { border-color: var(--warn); background: var(--warn-soft); color: var(--warn); }
.badge-bad { border-color: var(--bad); background: var(--bad-soft); color: var(--bad); }
.badge-info { border-color: var(--info); background: var(--info-soft); color: var(--info); }
.mode-switch {
  display: inline-flex; align-items: center; gap: 2px; height: 32px; padding: 2px;
  border-radius: 999px; border: 1px solid var(--border); background: var(--elev);
}
.mode-opt {
  display: inline-flex; align-items: center; justify-content: center; height: 26px; padding: 0 0.62rem;
  border-radius: 999px; font-size: 0.76rem; font-weight: 650; color: var(--muted); cursor: pointer;
}
:root:has(#mode-day:checked) .mode-opt[for="mode-day"],
:root:has(#mode-auto:checked) .mode-opt[for="mode-auto"],
:root:has(#mode-night:checked) .mode-opt[for="mode-night"] { background: var(--cta-bg); color: var(--cta-ink); }
.wrap { padding: 2rem 20px 4rem; }
.hero { margin-bottom: 1.8rem; }
h1 { font-size: clamp(1.9rem, 4vw, 2.75rem); letter-spacing: -0.03em; margin: 0.45rem 0 0.55rem; line-height: 1.1; }
h2 { font-size: 1.18rem; margin: 0 0 0.6rem; letter-spacing: -0.015em; }
p { margin: 0 0 0.8rem; color: var(--prose); }
.grid { display: grid; gap: 1rem; grid-template-columns: 1fr; }
@media (min-width: 820px) { .grid-2 { grid-template-columns: repeat(2, minmax(0, 1fr)); } }
.card {
  background: var(--panel); border: 1px solid var(--border); border-radius: 16px; padding: 1.25rem 1.35rem;
}
.card-hi { border-color: var(--border-hi); }
.pills { display: flex; flex-wrap: wrap; gap: 0.45rem; margin: 0.7rem 0; }
label.field-lbl { display: block; font-size: 0.78rem; font-weight: 700; color: var(--ink); margin: 0.75rem 0 0.3rem; }
input[type="text"], select, textarea {
  width: 100%; border-radius: 10px; border: 1px solid var(--border); background: var(--bg);
  color: var(--ink); padding: 0.6rem 0.75rem; font-family: var(--font-mono); font-size: 0.84rem;
}
textarea { min-height: 120px; resize: vertical; }
.row { display: grid; gap: 0.75rem; grid-template-columns: repeat(auto-fit, minmax(170px, 1fr)); }
.check-row { display: flex; flex-wrap: wrap; gap: 1rem; margin: 0.8rem 0; font-size: 0.84rem; color: var(--prose); }
.btn {
  display: inline-flex; align-items: center; justify-content: center; gap: 0.4rem;
  padding: 0.62rem 1.2rem; border-radius: 999px; border: 1px solid var(--border);
  background: var(--elev); color: var(--ink); font-weight: 660; font-size: 0.88rem; cursor: pointer;
  text-decoration: none; font-family: var(--font-sans);
}
.btn-primary { background: var(--cta-bg); color: var(--cta-ink); border-color: transparent; }
.btn-danger { border-color: var(--bad); background: var(--bad-soft); color: var(--bad); }
.btn-row { display: flex; flex-wrap: wrap; gap: 0.65rem; margin-top: 1rem; align-items: center; }
.alert {
  padding: 0.85rem 1rem; border-radius: 12px; border: 1px solid var(--border);
  background: var(--info-soft); color: var(--ink); margin-bottom: 1rem; font-size: 0.9rem;
}
.alert-ok { border-color: var(--ok); background: var(--ok-soft); }
.alert-bad { border-color: var(--bad); background: var(--bad-soft); }
.alert-warn { border-color: var(--warn); background: var(--warn-soft); }
.kv { display: grid; grid-template-columns: 150px minmax(0, 1fr); gap: 0.38rem 0.75rem; font-size: 0.84rem; }
.kv dt { color: var(--muted); font-family: var(--font-mono); }
.kv dd { margin: 0; color: var(--ink); font-family: var(--font-mono); word-break: break-all; }
.footer { border-top: 1px solid var(--border); padding: 1.2rem 20px; text-align: center; font-size: 0.8rem; color: var(--muted); }
"#;

/// Escapes HTML special characters.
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

fn page_shell(title: &str, egress: EgressTier, body: &str) -> String {
    let egress_label = format!("{egress:?}");
    format!(
        "<!doctype html>\n\
<html lang=\"en\">\n\
<head>\n\
<meta charset=\"utf-8\">\n\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
<title>{} — Sharbh Web</title>\n\
<link rel=\"stylesheet\" href=\"/assets/app.css\">\n\
</head>\n\
<body>\n\
<input class=\"sr-only\" type=\"radio\" name=\"srx-mode\" id=\"mode-auto\" checked>\n\
<input class=\"sr-only\" type=\"radio\" name=\"srx-mode\" id=\"mode-day\">\n\
<input class=\"sr-only\" type=\"radio\" name=\"srx-mode\" id=\"mode-night\">\n\
<header class=\"site-header\"><div class=\"header-inner\">\n\
<a class=\"brand\" href=\"/\">SHARBH WEB <span class=\"badge badge-ok\">COOP/COEP</span><span class=\"badge badge-info\">{}</span></a>\n\
<div class=\"mode-switch\" role=\"group\" aria-label=\"Color mode\">\
<label class=\"mode-opt\" for=\"mode-day\">Day</label>\
<label class=\"mode-opt\" for=\"mode-auto\">Auto</label>\
<label class=\"mode-opt\" for=\"mode-night\">Night</label>\
</div>\n\
</div></header>\n\
<main class=\"wrap\">{body}</main>\n\
<footer class=\"footer\">Origin-isolated workspace (app.sharbh.dev / loopback srx web serve) &middot; 0 Cookies &middot; 0 Web Storage &middot; 0 B JS</footer>\n\
</body>\n\
</html>\n",
        html_escape(title),
        html_escape(&egress_label),
    )
}

/// Renders the unauthenticated origin-isolated pairing screen (`GET /`).
pub fn render_pairing_page(
    egress: EgressTier,
    is_loopback: bool,
    host_node_id_hex: &str,
    notice: Option<(&str, &str)>,
    relay_count: usize,
) -> String {
    let notice_html = match notice {
        Some((cls, msg)) => format!(
            "<div class=\"alert {}\"><strong>{}</strong></div>\n",
            html_escape(cls),
            html_escape(msg)
        ),
        None => String::new(),
    };
    let loopback_card = if is_loopback {
        "<div class=\"card card-hi\">\
<h2>Local Loopback Pairing</h2>\
<p>Mint a single-use Ed25519 PairingTicket (&lt;= 120 s TTL) and open an isolated in-memory session bound to this loopback server.</p>\
<form method=\"post\" action=\"/pair/local\">\
<div class=\"btn-row\"><button class=\"btn btn-primary\" type=\"submit\">Mint &amp; Pair Local Loopback Session</button></div>\
</form>\
</div>\n"
    } else {
        "<div class=\"card\">\
<h2>Remote Host Mode</h2>\
<p>One-click loopback pairing is disabled on non-loopback binds. Paste a signed PairingTicket JSON from <code>srx web pair-ticket</code>.</p>\
</div>\n"
    };

    let body = format!(
        "<section class=\"hero\">\
<span class=\"badge badge-ok\">Origin Isolated · Strict CSP</span>\
<h1>Sharbh Live Web Workspace</h1>\
<p>Zero cookies, zero Web Storage, zero ServiceWorker. Top-level documents lock <code>connect-src 'self'</code>; only the Dedicated Worker may dial pinned relays.</p>\
<div class=\"pills\">\
<span class=\"badge\">COOP: same-origin</span>\
<span class=\"badge\">COEP: require-corp</span>\
<span class=\"badge\">X-Frame-Options: DENY</span>\
<span class=\"badge\">Pinned Relays: {relay_count}</span>\
</div>\
</section>\n\
{notice_html}\
<div class=\"grid grid-2\">\n\
{loopback_card}\
<div class=\"card\">\
<h2>Manual PairingTicket Login</h2>\
<p>If QR camera access aborts (<code>SRX-WEB-E05</code>), paste the signed ticket JSON below.</p>\
<form method=\"post\" action=\"/pair/claim\">\
<label class=\"field-lbl\" for=\"ticket_json\">PairingTicket JSON</label>\
<textarea id=\"ticket_json\" name=\"ticket_json\" placeholder=\"{{\"ticket_id\":...}}\" required></textarea>\
<label class=\"field-lbl\" for=\"expected_sas\">Optional SAS Confirmation (NNN-NNN)</label>\
<input id=\"expected_sas\" type=\"text\" name=\"expected_sas\" placeholder=\"123-456\">\
<div class=\"btn-row\"><button class=\"btn\" type=\"submit\">Verify Ticket &amp; Open Workspace</button></div>\
</form>\
</div>\n\
</div>\n\
<div class=\"card\" >\
<h2>Host Node Identity</h2>\
<dl class=\"kv\"><dt>host_node_id</dt><dd>{}</dd><dt>egress_tier</dt><dd>{:?}</dd><dt>document_csp</dt><dd>connect-src 'self'</dd></dl>\
</div>\n",
        html_escape(host_node_id_hex),
        egress
    );
    page_shell("Pairing", egress, &body)
}

/// Renders a single-use `/r/<slug>` handoff confirmation page.
pub fn render_slug_page(egress: EgressTier, slug: &str) -> String {
    let body = format!(
        "<section class=\"hero\">\
<span class=\"badge badge-warn\">Single-Use Handoff</span>\
<h1>Claim Pairing Link</h1>\
<p>This opaque link expires within 120 seconds and consumes once upon claim (<code>INV-SURF-07</code>).</p>\
</section>\n\
<div class=\"card card-hi\">\
<dl class=\"kv\"><dt>slug</dt><dd>{}</dd></dl>\
<form method=\"post\" action=\"/r/{}\">\
<div class=\"btn-row\"><button class=\"btn btn-primary\" type=\"submit\">Claim &amp; Open Workspace</button><a class=\"btn\" href=\"/\">Cancel</a></div>\
</form>\
</div>\n",
        html_escape(slug),
        html_escape(slug)
    );
    page_shell("Claim Link", egress, &body)
}

/// Renders the authenticated workspace with live Cedar policy evaluator and `ZeroizeOnDrop` logout.
pub fn render_workspace_page(
    egress: EgressTier,
    session: &WebSessionSummary,
    decision: Option<(&str, &PolicyDecision)>,
) -> String {
    let decision_html = match decision {
        Some((summary, dec)) => {
            let (cls, label) = if dec.cedar_allow && !dec.cedar_forbid {
                ("alert-ok", "PERMIT")
            } else {
                ("alert-bad", "FORBID / APPROVAL REQUIRED")
            };
            let reason = dec.deny_reason.as_deref().unwrap_or("Allowed by policy.");
            let ids = if dec.determining_policy_ids.is_empty() {
                "none".to_owned()
            } else {
                dec.determining_policy_ids.join(", ")
            };
            format!(
                "<div class=\"alert {cls}\">\
<strong>{label}</strong> — {}<br>\
<small>Verdict: <code>{:?}</code> · Reason: {} · Policies: <code>{}</code></small>\
</div>\n",
                html_escape(summary),
                dec.verdict,
                html_escape(reason),
                html_escape(&ids)
            )
        }
        None => String::new(),
    };

    let tok = html_escape(&session.session_token);
    let body = format!(
        "<section class=\"hero\">\
<div class=\"pills\">\
<span class=\"badge badge-ok\">Session Active</span>\
<span class=\"badge badge-info\">SAS: {}</span>\
<span class=\"badge\">Role: {}</span>\
<span class=\"badge\">GPU: {}</span>\
<span class=\"badge\">Theme: {}</span>\
</div>\
<h1>Sharbh Web Workspace</h1>\
<p>Ephemeral session key resides strictly in server memory (<code>ZeroizeOnDrop</code>). No cookie or Web Storage secret exists.</p>\
<form method=\"post\" action=\"/logout\">\
<input type=\"hidden\" name=\"session_token\" value=\"{tok}\">\
<div class=\"btn-row\"><button class=\"btn btn-danger\" type=\"submit\">Zeroize &amp; Log Out</button></div>\
</form>\
</section>\n\
{decision_html}\
<div class=\"grid grid-2\">\n\
<div class=\"card card-hi\">\
<h2>Live Cedar Policy Evaluator</h2>\
<p>Evaluate real <code>srx-policy::CedarPolicyEngine</code> rules against this session posture.</p>\
<form method=\"post\" action=\"/workspace/policy\">\
<input type=\"hidden\" name=\"session_token\" value=\"{tok}\">\
<div class=\"row\">\
<div><label class=\"field-lbl\" for=\"action\">Action</label>\
<select id=\"action\" name=\"action\">\
<option value=\"ReadFile\">ReadFile</option>\
<option value=\"WriteFile\">WriteFile</option>\
<option value=\"ForcePush\">ForcePush</option>\
<option value=\"EgressHttp\">EgressHttp</option>\
<option value=\"InjectSecret\">InjectSecret</option>\
</select></div>\
<div><label class=\"field-lbl\" for=\"resource_id\">Resource Path / Target</label>\
<input id=\"resource_id\" type=\"text\" name=\"resource_id\" value=\".git/config\"></div>\
</div>\
<div class=\"row\">\
<div><label class=\"field-lbl\" for=\"autonomy\">AutonomyMode</label>\
<select id=\"autonomy\" name=\"autonomy\">\
<option value=\"PairXp\">PairXp</option>\
<option value=\"Manual\">Manual</option>\
<option value=\"SupervisedWave\">SupervisedWave</option>\
<option value=\"DarkFactory\">DarkFactory</option>\
</select></div>\
<div><label class=\"field-lbl\" for=\"sandbox\">SandboxTier</label>\
<select id=\"sandbox\" name=\"sandbox\">\
<option value=\"Tier2OsSandbox\">Tier2OsSandbox</option>\
<option value=\"Tier1MicroVm\">Tier1MicroVm</option>\
<option value=\"Tier3WorktreeOnly\">Tier3WorktreeOnly</option>\
</select></div>\
</div>\
<div class=\"check-row\">\
<label><input type=\"checkbox\" name=\"tainted\" value=\"1\"> Tainted untrusted input</label>\
<label><input type=\"checkbox\" name=\"human_approved\" value=\"1\"> Human approved</label>\
</div>\
<div class=\"btn-row\"><button class=\"btn btn-primary\" type=\"submit\">Evaluate Cedar Policy</button></div>\
</form>\
</div>\n\
<div class=\"card\">\
<h2>Session Security Posture</h2>\
<dl class=\"kv\">\
<dt>sas_code</dt><dd>{}</dd>\
<dt>role</dt><dd>{}</dd>\
<dt>egress_tier</dt><dd>{egress:?}</dd>\
<dt>gpu_backend</dt><dd>{}</dd>\
<dt>theme_family</dt><dd>{}</dd>\
<dt>storage_secrets</dt><dd>0 (cookies=0, web_storage=0)</dd>\
<dt>expires_ns</dt><dd>{}</dd>\
</dl>\
</div>\n\
</div>\n",
        html_escape(&session.sas_code),
        html_escape(&session.role),
        html_escape(&session.gpu_backend),
        html_escape(&session.theme_family),
        html_escape(&session.sas_code),
        html_escape(&session.role),
        html_escape(&session.gpu_backend),
        html_escape(&session.theme_family),
        session.expires_ns,
    );
    page_shell("Workspace", egress, &body)
}

/// Renders a fail-closed error page carrying the exact `SRX-WEB-E0*` code.
pub fn render_error_page(egress: EgressTier, code: &str, message: &str) -> String {
    let body = format!(
        "<div class=\"alert alert-bad\">\
<h1>{}</h1>\
<p>{}</p>\
<div class=\"btn-row\"><a class=\"btn\" href=\"/\">Return to Pairing</a></div>\
</div>\n",
        html_escape(code),
        html_escape(message)
    );
    page_shell(code, egress, &body)
}
