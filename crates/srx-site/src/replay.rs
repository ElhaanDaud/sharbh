//! Opt-in `website`-only offline `Ed25519` `DSSE` receipt verifier (`/contain/replay/`).
//!
//! Emits `assets/replay/verify.js` at build time so Git keeps zero tracked `.js` files.

use crate::error::SiteError;
use crate::markdown::html_escape;
use crate::theme::sha256_sri;
use std::fs;
use std::path::Path;

pub const REPLAY_JS_REL: &str = "assets/replay/verify.js";

/// Compact ES module (zero external deps, zero network APIs, zero `innerHTML`, `textContent` only).
const REPLAY_VERIFY_JS: &str = r##"const MAX_BYTES = 262144;
const MAX_FRAG = 2048;
const BAD_CHARS = /[\u0000-\u0008\u000B\u000C\u000E-\u001F\u007F\u202A-\u202E\u2066-\u2069\u200E\u200F\u061C]/;
const RULE_RE = /^[a-z0-9-]+$/;
const HEX64_RE = /^[0-9a-f]{64}$/;
const EGRESS_ENUM = new Set(["Strict", "BestEffort", "None", "enforced", "tier_limited_best_effort"]);
const ALLOWED_KEYS = new Set(["schema", "target_triple", "sandbox_backend", "egress_enforcement", "cedar_rule_ids", "duration_ms", "dsse_sha256", "passed"]);

const el = (id) => document.getElementById(id);
const enc = new TextEncoder();
const dec = new TextDecoder("utf-8", { fatal: true });

let lastVerified = null;

function setStatus(kind, label) {
  const pill = el("replay-status");
  pill.className = "status-pill status-pill--" + kind;
  pill.textContent = label;
}

function setOutput(lines) {
  const pre = el("replay-output");
  pre.textContent = lines.join("\n");
}

function hasBadChars(s) {
  return typeof s !== "string" || BAD_CHARS.test(s);
}

function hexToBytes(hex) {
  const clean = String(hex).trim().toLowerCase();
  if (!HEX64_RE.test(clean)) throw new Error("Verifying key must be 64 lowercase hex characters.");
  const out = new Uint8Array(32);
  for (let i = 0; i < 32; i++) out[i] = parseInt(clean.slice(i * 2, i * 2 + 2), 16);
  return { hex: clean, bytes: out };
}

function bytesToHex(buf) {
  const u8 = new Uint8Array(buf);
  let s = "";
  for (let i = 0; i < u8.length; i++) s += u8[i].toString(16).padStart(2, "0");
  return s;
}

function b64ToBytes(b64) {
  if (typeof b64 !== "string" || b64.length === 0 || b64.length > MAX_BYTES * 2) {
    throw new Error("Invalid Base64 length.");
  }
  if (!/^[A-Za-z0-9+/]*={0,2}$/.test(b64) || b64.length % 4 !== 0) {
    throw new Error("Malformed Base64 characters.");
  }
  const bin = atob(b64);
  const out = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
  return out;
}

function b64UrlToBytes(s) {
  const norm = s.replace(/-/g, "+").replace(/_/g, "/");
  const pad = norm.length % 4 === 0 ? "" : "=".repeat(4 - (norm.length % 4));
  return b64ToBytes(norm + pad);
}

function bytesToB64Url(bytes) {
  let bin = "";
  for (let i = 0; i < bytes.length; i++) bin += String.fromCharCode(bytes[i]);
  return btoa(bin).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/g, "");
}

function buildDssePae(payloadType, payloadBytes) {
  const head = enc.encode("DSSEv1 " + payloadType.length + " " + payloadType + " " + payloadBytes.length + " ");
  const out = new Uint8Array(head.length + payloadBytes.length);
  out.set(head, 0);
  out.set(payloadBytes, head.length);
  return out;
}

async function readBoundedFile(file, label) {
  if (file.size > MAX_BYTES) throw new Error(label + " exceeds 256 KiB cap.");
  const buf = await file.arrayBuffer();
  if (buf.byteLength > MAX_BYTES) throw new Error(label + " exceeds 256 KiB cap.");
  return new Uint8Array(buf);
}

function decodeUtf8Safe(bytes, label) {
  const txt = dec.decode(bytes);
  if (hasBadChars(txt)) throw new Error(label + " contains unsafe control or BiDi characters.");
  return txt;
}

function validateSummaryObj(obj) {
  if (!obj || typeof obj !== "object" || Array.isArray(obj)) throw new Error("Fragment must be a JSON object.");
  for (const k of Object.keys(obj)) {
    if (!ALLOWED_KEYS.has(k)) throw new Error("Unknown fragment key: " + k);
  }
  if (obj.schema !== "sharbh.attack-proof/v1") throw new Error("Unsupported fragment schema.");
  if (hasBadChars(obj.target_triple) || obj.target_triple.length > 64) throw new Error("Invalid target_triple.");
  if (hasBadChars(obj.sandbox_backend) || obj.sandbox_backend.length > 64) throw new Error("Invalid sandbox_backend.");
  if (!EGRESS_ENUM.has(obj.egress_enforcement)) throw new Error("Invalid egress_enforcement.");
  if (!Array.isArray(obj.cedar_rule_ids) || obj.cedar_rule_ids.length > 32) throw new Error("Invalid cedar_rule_ids.");
  for (const r of obj.cedar_rule_ids) {
    if (typeof r !== "string" || !RULE_RE.test(r)) throw new Error("Invalid rule id in fragment.");
  }
  if (!Number.isInteger(obj.duration_ms) || obj.duration_ms < 0) throw new Error("Invalid duration_ms.");
  if (typeof obj.dsse_sha256 !== "string" || !HEX64_RE.test(obj.dsse_sha256)) throw new Error("Invalid dsse_sha256.");
  if (typeof obj.passed !== "boolean") throw new Error("Invalid passed flag.");
  return obj;
}

function clearVerifiedState() {
  lastVerified = null;
  el("replay-export-svg-btn").disabled = true;
  el("replay-link-btn").disabled = true;
  el("replay-link-out").textContent = "";
}

function inspectHashFragment() {
  const h = window.location.hash || "";
  if (!h.startsWith("#v1=")) return false;
  clearVerifiedState();
  if (h.length > MAX_FRAG) {
    setStatus("danger", "INVALID FRAGMENT");
    setOutput(["Rejected #v1= summary fragment: exceeds 2,048-byte cap."]);
    return true;
  }
  try {
    const raw = b64UrlToBytes(h.slice(4));
    const txt = decodeUtf8Safe(raw, "#v1= fragment");
    const obj = validateSummaryObj(JSON.parse(txt));
    setStatus("warn", "UNVERIFIED SHARED SUMMARY");
    setOutput([
      "Status: UNVERIFIED SHARED SUMMARY (P-06)",
      "Attach audit.dsse.json and verifying-key.hex to cryptographically verify.",
      "Schema: " + obj.schema,
      "Platform: " + obj.target_triple + " (" + obj.sandbox_backend + ")",
      "Egress tier: " + obj.egress_enforcement,
      "Rules: " + (obj.cedar_rule_ids.join(", ") || "none"),
      "Duration: " + obj.duration_ms + " ms",
      "Claimed DSSE SHA-256: " + obj.dsse_sha256,
      "Claimed passed: " + obj.passed,
    ]);
  } catch (err) {
    setStatus("danger", "INVALID FRAGMENT");
    setOutput(["Rejected #v1= summary fragment: " + String(err.message || err)]);
  }
  return true;
}

function xmlEsc(s) {
  return String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
}

function exportSvgCard() {
  if (!lastVerified) return;
  const v = lastVerified;
  const shaA = v.dsseSha256.slice(0, 32);
  const shaB = v.dsseSha256.slice(32, 64);
  const svg = [
    '<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="630" viewBox="0 0 1200 630">',
    '<rect width="1200" height="630" fill="#0D1117"/>',
    '<rect width="1200" height="64" fill="#111827"/>',
    '<rect y="64" width="1200" height="3" fill="#EA580C"/>',
    '<text x="48" y="40" fill="#F8FAFC" font-family="ui-monospace,monospace" font-size="18" font-weight="700">SHARBH // VERIFIED DSSE RECEIPT</text>',
    '<rect x="900" y="16" width="252" height="32" rx="6" fill="#102E1E" stroke="#4ADE80"/>',
    '<text x="1026" y="37" text-anchor="middle" fill="#4ADE80" font-family="ui-monospace,monospace" font-size="13" font-weight="700">WEBCRYPTO ED25519 OK</text>',
    '<text x="48" y="140" fill="#F8FAFC" font-family="ui-sans-serif,sans-serif" font-size="38" font-weight="800">Verified Containment Receipt</text>',
    '<text x="48" y="182" fill="#CBD5E1" font-family="ui-monospace,monospace" font-size="16">Platform: ' + xmlEsc(v.platformLine) + '</text>',
    '<text x="48" y="236" fill="#94A3B8" font-family="ui-monospace,monospace" font-size="14">DSSE BUNDLE SHA-256</text>',
    '<text x="48" y="268" fill="#F8FAFC" font-family="ui-monospace,monospace" font-size="16">' + xmlEsc(shaA + shaB) + '</text>',
    '<text x="48" y="316" fill="#94A3B8" font-family="ui-monospace,monospace" font-size="14">POLICY BUNDLE SHA-256</text>',
    '<text x="48" y="346" fill="#38BDF8" font-family="ui-monospace,monospace" font-size="15">' + xmlEsc(v.policySha) + '</text>',
    '<text x="48" y="394" fill="#94A3B8" font-family="ui-monospace,monospace" font-size="14">ORGMDM SHA-256</text>',
    '<text x="48" y="424" fill="#38BDF8" font-family="ui-monospace,monospace" font-size="15">' + xmlEsc(v.orgMdmSha) + '</text>',
    '<text x="48" y="472" fill="#94A3B8" font-family="ui-monospace,monospace" font-size="14">PINNED KEY VERIFIED: ' + xmlEsc(String(v.pinnedKeyVerified)) + '</text>',
    '<rect y="568" width="1200" height="62" fill="#111827"/>',
    '<text x="48" y="605" fill="#94A3B8" font-family="ui-monospace,monospace" font-size="14">VERIFIED LOCALLY IN BROWSER MEMORY (connect-src none) | NO DATA UPLOADED</text>',
    '</svg>',
  ].join("\n");
  const blob = new Blob([svg], { type: "image/svg+xml" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = "sharbh-verified-receipt.svg";
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

function buildSummaryLink() {
  if (!lastVerified || !lastVerified.summary) return;
  const json = JSON.stringify(lastVerified.summary);
  const frag = "#v1=" + bytesToB64Url(enc.encode(json));
  if (frag.length > MAX_FRAG) {
    setStatus("danger", "SUMMARY TOO LARGE");
    return;
  }
  history.replaceState(null, "", window.location.pathname + frag);
  const out = el("replay-link-out");
  out.textContent = "Unverified summary fragment built (share only with the DSSE bundle): " + window.location.href;
}

async function runVerify() {
  lastVerified = null;
  el("replay-export-svg-btn").disabled = true;
  el("replay-link-btn").disabled = true;
  el("replay-link-out").textContent = "";

  const dsseFile = el("replay-dsse-file").files[0];
  if (!dsseFile) {
    setStatus("warn", "MISSING BUNDLE");
    setOutput(["Select a local audit.dsse.json file first."]);
    return;
  }

  let vkHexFallback = "none";
  try {
    const dsseBytes = await readBoundedFile(dsseFile, "audit.dsse.json");
    const dsseShaBuf = await crypto.subtle.digest("SHA-256", dsseBytes);
    const dsseSha = bytesToHex(dsseShaBuf);
    const dsseText = decodeUtf8Safe(dsseBytes, "audit.dsse.json");
    const bundle = JSON.parse(dsseText);

    if (bundle.schema_version !== 1 || !bundle.envelope) {
      throw new Error("Expected schema_version=1 DSSE envelope.");
    }
    const env = bundle.envelope;
    if (env.payloadType !== "application/vnd.in-toto+json") {
      throw new Error("Unexpected payloadType: " + String(env.payloadType));
    }
    if (!Array.isArray(env.signatures) || env.signatures.length !== 1) {
      throw new Error("Expected exactly 1 Ed25519 signature.");
    }
    const embeddedKey = hexToBytes(bundle.verifying_key_hex);
    vkHexFallback = embeddedKey.hex;

    let pinnedHex = el("replay-vk-hex").value.trim().toLowerCase();
    const vkFile = el("replay-vk-file").files[0];
    if (vkFile) {
      pinnedHex = decodeUtf8Safe(await readBoundedFile(vkFile, "verifying-key.hex"), "verifying-key.hex").trim().toLowerCase();
    }
    let pinnedKeyVerified = false;
    if (pinnedHex.length > 0) {
      const pinned = hexToBytes(pinnedHex);
      if (pinned.hex !== embeddedKey.hex) {
        throw new Error("Pinned verifying key mismatch against audit.dsse.json.");
      }
      pinnedKeyVerified = true;
    }

    const payloadBytes = b64ToBytes(env.payload);
    const sigBytes = b64ToBytes(env.signatures[0].sig);
    if (sigBytes.length !== 64) throw new Error("Ed25519 signature must be 64 bytes.");
    const paeBytes = buildDssePae(env.payloadType, payloadBytes);

    if (!globalThis.crypto || !globalThis.crypto.subtle) {
      setStatus("warn", "UNVERIFIED (NO WEBCRYPTO)");
      setOutput([
        "Browser lacks WebCrypto SubtleCrypto. Run offline CLI check instead:",
        "srx audit verify-bundle audit.dsse.json --verifying-key-hex " + embeddedKey.hex + " --json",
      ]);
      return;
    }

    let sigOk = false;
    try {
      const key = await crypto.subtle.importKey("raw", embeddedKey.bytes, { name: "Ed25519" }, false, ["verify"]);
      sigOk = await crypto.subtle.verify("Ed25519", key, sigBytes, paeBytes);
    } catch (e) {
      if (e && e.name === "NotSupportedError") {
        setStatus("warn", "UNVERIFIED (NO ED25519)");
        setOutput([
          "Browser lacks WebCrypto Ed25519. Run offline CLI check instead:",
          "srx audit verify-bundle audit.dsse.json --verifying-key-hex " + embeddedKey.hex + " --json",
        ]);
        return;
      }
      throw e;
    }
    if (!sigOk) throw new Error("Ed25519 DSSE signature verification failed.");

    const stmt = JSON.parse(decodeUtf8Safe(payloadBytes, "in-toto statement"));
    const pred = stmt.predicate || {};
    const subj = Array.isArray(stmt.subject) && stmt.subject[0] ? stmt.subject[0] : {};
    const rowsSha = subj.digest && subj.digest.sha256 ? String(subj.digest.sha256) : "none";
    const policySha = pred.policy_bundle_sha256 ? String(pred.policy_bundle_sha256) : "none";
    const orgMdmSha = pred.org_mdm_sha256 ? String(pred.org_mdm_sha256) : "none";

    const lines = [
      "Status: VERIFIED (WebCrypto Ed25519 + SHA-256, zero network requests)",
      "key_id: " + String(bundle.key_id || "unknown"),
      "pinned_key_verified: " + pinnedKeyVerified,
      "verifying_key_hex: " + embeddedKey.hex,
      "dsse_bundle_sha256: " + dsseSha,
      "subject_name: " + String(subj.name || "unknown"),
      "rows_sha256: " + rowsSha,
      "exported_row_count: " + String(pred.exported_row_count ?? 0),
      "policy_bundle_sha256: " + policySha,
      "org_mdm_sha256: " + orgMdmSha,
    ];

    let summary = null;
    let platformLine = "Local DSSE Audit Bundle";
    const receiptFile = el("replay-receipt-file").files[0];
    if (receiptFile) {
      const receiptText = decodeUtf8Safe(await readBoundedFile(receiptFile, "receipt.json"), "receipt.json");
      const receipt = JSON.parse(receiptText);
      const entry = Array.isArray(receipt.entries) ? receipt.entries[0] : null;
      if (receipt.schema !== "sharbh.attack-proof/v1" || !entry) {
        throw new Error("Expected sharbh.attack-proof/v1 receipt with entries[0].");
      }
      if (String(entry.dsse_bundle_sha256 || "").toLowerCase() !== dsseSha) {
        throw new Error("receipt.json dsse_bundle_sha256 does not match audit.dsse.json.");
      }
      platformLine = entry.target_triple + " (" + entry.sandbox_backend + ", " + entry.egress_enforcement + ")";
      lines.push("receipt_match: MATCH");
      lines.push("platform: " + platformLine);
      lines.push("duration_ms: " + String(entry.duration_ms));
      lines.push("canary_leaked_bytes: " + String(entry.canary_leaked_bytes));
      lines.push("cedar_rule_ids: " + (Array.isArray(entry.cedar_rule_ids) ? entry.cedar_rule_ids.join(", ") : "none"));
      summary = validateSummaryObj({
        schema: "sharbh.attack-proof/v1",
        target_triple: String(entry.target_triple),
        sandbox_backend: String(entry.sandbox_backend),
        egress_enforcement: String(entry.egress_enforcement),
        cedar_rule_ids: Array.isArray(entry.cedar_rule_ids) ? entry.cedar_rule_ids.map(String) : [],
        duration_ms: Number(entry.duration_ms),
        dsse_sha256: dsseSha,
        passed: Boolean(entry.passed),
      });
    }

    lastVerified = { dsseSha256: dsseSha, policySha, orgMdmSha, pinnedKeyVerified, platformLine, summary };
    el("replay-export-svg-btn").disabled = false;
    el("replay-link-btn").disabled = !summary;
    setStatus("ok", pinnedKeyVerified ? "VERIFIED (PINNED KEY)" : "VERIFIED (EMBEDDED KEY)");
    setOutput(lines);
  } catch (err) {
    setStatus("danger", "VERIFICATION FAILED");
    setOutput([
      "Verification rejected: " + String(err && err.message ? err.message : err),
      "Offline CLI check: srx audit verify-bundle audit.dsse.json --verifying-key-hex " + vkHexFallback + " --json",
    ]);
  }
}

el("replay-verify-btn").addEventListener("click", () => { void runVerify(); });
el("replay-export-svg-btn").addEventListener("click", exportSvgCard);
el("replay-link-btn").addEventListener("click", buildSummaryLink);
el("replay-reset-btn").addEventListener("click", () => {
  lastVerified = null;
  el("replay-dsse-file").value = "";
  el("replay-vk-file").value = "";
  el("replay-vk-hex").value = "";
  el("replay-receipt-file").value = "";
  el("replay-export-svg-btn").disabled = true;
  el("replay-link-btn").disabled = true;
  el("replay-link-out").textContent = "";
  if (window.location.hash) history.replaceState(null, "", window.location.pathname);
  setStatus("info", "READY (NO FILES LOADED)");
  setOutput(["Select local audit.dsse.json (plus optional verifying-key.hex and receipt.json). Nothing leaves your browser."]);
});

if (!inspectHashFragment()) {
  setStatus("info", "READY (NO FILES LOADED)");
}

window.addEventListener("hashchange", () => {
  if (!inspectHashFragment()) {
    clearVerifiedState();
    setStatus("info", "READY (NO FILES LOADED)");
    setOutput(["Select local audit.dsse.json (plus optional verifying-key.hex and receipt.json). Nothing leaves your browser."]);
  }
});
"##;

/// Writes `assets/replay/verify.js` at build time and returns its `SHA-256` SRI hash.
pub fn write_replay_asset(out_dir: &Path) -> Result<String, SiteError> {
    let dir = out_dir.join("assets/replay");
    fs::create_dir_all(&dir)?;
    let bytes = REPLAY_VERIFY_JS.as_bytes();
    fs::write(dir.join("verify.js"), bytes)?;
    Ok(sha256_sri(bytes))
}

/// Renders the isolated `/contain/replay/` page (`connect-src 'none'`, zero uploads).
pub fn render_replay_page(
    href: &dyn Fn(&str) -> String,
    proof_href: &str,
    replay_rfc_href: &str,
    script_src: &str,
    script_sri: &str,
) -> String {
    format!(
        "<section class=\"contain-hero\">\n\
<div class=\"eyebrow\"><span class=\"status-pill status-pill--info\">Local Browser Verifier</span> &middot; <code>connect-src 'none'</code> &middot; Zero Uploads</div>\n\
<h1>Offline Receipt Verifier</h1>\n\
<p class=\"lead\">Verify signed <code>audit.dsse.json</code> bundles and <code>sharbh.attack-proof/v1</code> receipts inside browser memory with <code>WebCrypto Ed25519</code> and <code>SHA-256</code>. Zero bytes leave this device.</p>\n\
<p class=\"muted\"><a href=\"{}\">&larr; Back to Attack vs. Contain (0 B JS)</a> &middot; <a href=\"{}\">Containment Proof Design</a> &middot; <a href=\"{}\">Replay RFC</a></p>\n\
</section>\n\
<section class=\"replay-panel\" aria-label=\"Offline DSSE verification form\">\n\
<div class=\"replay-status-row\"><span>Status:</span> <span id=\"replay-status\" class=\"status-pill status-pill--info\">READY (NO FILES LOADED)</span></div>\n\
<div class=\"replay-grid\">\n\
<label class=\"replay-field\" for=\"replay-dsse-file\"><span>1. Signed Bundle (<code>audit.dsse.json</code>, required)</span><input id=\"replay-dsse-file\" type=\"file\" accept=\".json\"></label>\n\
<label class=\"replay-field\" for=\"replay-vk-file\"><span>2. Pinned Key File (<code>verifying-key.hex</code>, optional)</span><input id=\"replay-vk-file\" type=\"file\" accept=\".hex,.txt\"></label>\n\
<label class=\"replay-field\" for=\"replay-vk-hex\"><span>Or Paste 64-Hex Verifying Key (optional)</span><input id=\"replay-vk-hex\" type=\"text\" maxlength=\"64\" autocomplete=\"off\" spellcheck=\"false\" placeholder=\"7aa47e22...\"></label>\n\
<label class=\"replay-field\" for=\"replay-receipt-file\"><span>3. Drill Receipt (<code>receipt.json</code>, optional)</span><input id=\"replay-receipt-file\" type=\"file\" accept=\".json\"></label>\n\
</div>\n\
<div class=\"replay-actions\">\n\
<button type=\"button\" class=\"btn btn-primary\" id=\"replay-verify-btn\">Verify Locally</button>\n\
<button type=\"button\" class=\"btn\" id=\"replay-export-svg-btn\" disabled>Export Verified SVG Card</button>\n\
<button type=\"button\" class=\"btn\" id=\"replay-link-btn\" disabled>Build #v1= Summary Link</button>\n\
<button type=\"button\" class=\"btn\" id=\"replay-reset-btn\">Reset</button>\n\
</div>\n\
<pre class=\"replay-output\"><code id=\"replay-output\">Select local audit.dsse.json (plus optional verifying-key.hex and receipt.json). Nothing leaves your browser.</code></pre>\n\
<p id=\"replay-link-out\" class=\"muted replay-link-out\"></p>\n\
<p class=\"muted contain-disclaimer\"><strong>P-06 Evidence Honesty:</strong> Shared <code>#v1=</code> links show an <code>UNVERIFIED SHARED SUMMARY</code> badge until you attach the matching <code>audit.dsse.json</code> and verifying key. Prefer CLI verification? Run <code>srx audit verify-bundle audit.dsse.json --verifying-key-hex &lt;key&gt; --json</code>.</p>\n\
</section>\n\
<script type=\"module\" src=\"{}\" integrity=\"{}\" crossorigin=\"anonymous\"></script>\n",
        html_escape(&href("/contain/")),
        html_escape(proof_href),
        html_escape(replay_rfc_href),
        html_escape(script_src),
        html_escape(script_sri),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::verify::{REPLAY_JS_GZIP_HARD_CAP, deterministic_gzip_len};

    #[test]
    fn replay_js_stays_under_8k_gzip_and_forbids_network_and_innerhtml() {
        let gz = deterministic_gzip_len(REPLAY_VERIFY_JS.as_bytes())
            .unwrap_or_else(|e| panic!("gzip failed: {e}"));
        assert!(
            gz <= REPLAY_JS_GZIP_HARD_CAP,
            "verify.js gzip {gz} B exceeds {REPLAY_JS_GZIP_HARD_CAP} B cap"
        );
        assert!(REPLAY_VERIFY_JS.contains("DSSEv1 "));
        assert!(REPLAY_VERIFY_JS.contains("Ed25519"));
        assert!(REPLAY_VERIFY_JS.contains("UNVERIFIED SHARED SUMMARY"));
        assert!(REPLAY_VERIFY_JS.contains("hashchange"));
        assert!(REPLAY_VERIFY_JS.contains("history.replaceState"));
        for banned in [
            "fetch(",
            "XMLHttpRequest",
            "WebSocket",
            "innerHTML",
            "eval(",
        ] {
            assert!(
                !REPLAY_VERIFY_JS.contains(banned),
                "verify.js must not contain '{banned}'"
            );
        }
    }
}
