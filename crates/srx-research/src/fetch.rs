//! Clean-room local full-text cache under `.srx/research-cache/` (gitignored; zero PDFs in Git).

use crate::json::JsonValue;
use crate::model::{CACHE_DIR_REL_PATH, CACHE_INDEX_REL_PATH, PaperRecord, now_utc_iso, safe_slug};
use crate::sha256::sha256_hex;
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::net::IpAddr;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

const USER_AGENT: &str = concat!(
    "SharbhResearch/",
    env!("CARGO_PKG_VERSION"),
    " (mailto:sarvex.jatasra@gmail.com)"
);
/// Maximum allowed byte length for outbound research URLs.
pub const MAX_FETCH_URL_BYTES: usize = 2_048;
/// Maximum allowed cached PDF file size (`50 MiB`).
pub const MAX_CACHE_PDF_BYTES: u64 = 50 * 1024 * 1024;
/// Maximum allowed cached extracted text size (`16 MiB`).
pub const MAX_CACHE_TEXT_BYTES: u64 = 16 * 1024 * 1024;
/// Maximum allowed cache index JSON size (`8 MiB`).
pub const MAX_CACHE_INDEX_BYTES: u64 = 8 * 1024 * 1024;
/// Maximum allowed committed research document/ledger size (`16 MiB`).
pub(crate) const MAX_RESEARCH_DOC_BYTES: u64 = 16 * 1024 * 1024;
const MAX_DOMAIN_SLUG_BYTES: usize = 128;
static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[cfg(any(
    target_os = "macos",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
pub(crate) const UNIX_O_NOFOLLOW: i32 = 0x0100;
#[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
pub(crate) const UNIX_O_NOFOLLOW: i32 = 0o100000;
#[cfg(all(
    target_os = "linux",
    not(any(target_arch = "aarch64", target_arch = "arm"))
))]
pub(crate) const UNIX_O_NOFOLLOW: i32 = 0o400000;
#[cfg(all(
    unix,
    not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    ))
))]
pub(crate) const UNIX_O_NOFOLLOW: i32 = 0;

fn is_bidi_override(c: char) -> bool {
    matches!(
        c,
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    )
}

fn is_blocked_ipv4(ip: std::net::Ipv4Addr) -> bool {
    let oct = ip.octets();
    ip.is_loopback()
        || ip.is_unspecified()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_multicast()
        || ip.is_broadcast()
        || ip.is_documentation()
        // RFC 6598 CGNAT 100.64.0.0/10
        || (oct[0] == 100 && (64..=127).contains(&oct[1]))
}

fn is_blocked_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_blocked_ipv4(v4),
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return is_blocked_ipv4(v4);
            }
            let seg0 = v6.segments()[0];
            v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                // Unique local fc00::/7
                || (seg0 & 0xfe00) == 0xfc00
                // Link-local fe80::/10
                || (seg0 & 0xffc0) == 0xfe80
        }
    }
}

/// Validates that an outbound research URL uses `https://` with a non-SSRF public host.
pub fn validate_fetch_url(url: &str) -> Result<(), String> {
    if url.is_empty()
        || url.len() > MAX_FETCH_URL_BYTES
        || url.starts_with('-')
        || url.contains('\\')
        || url
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || is_bidi_override(c))
    {
        return Err(format!("invalid or unsafe fetch URL: {url}"));
    }
    let Some(rest) = url
        .get(..8)
        .and_then(|scheme| scheme.eq_ignore_ascii_case("https://").then(|| &url[8..]))
    else {
        return Err(format!("fetch URL must use https://: {url}"));
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') {
        return Err(format!("fetch URL has empty authority or userinfo: {url}"));
    }
    let host = if let Some(after_open) = authority.strip_prefix('[') {
        let Some((ipv6_str, tail)) = after_open.split_once(']') else {
            return Err(format!("fetch URL has malformed IPv6 host: {url}"));
        };
        if !tail.is_empty() && !tail.starts_with(':') {
            return Err(format!("fetch URL has malformed IPv6 authority: {url}"));
        }
        ipv6_str
    } else {
        authority.split(':').next().unwrap_or("")
    };
    let host_lower = host.trim_end_matches('.').to_ascii_lowercase();
    if host_lower.is_empty()
        || host_lower == "localhost"
        || host_lower.ends_with(".localhost")
        || host_lower.ends_with(".local")
        || host_lower.ends_with(".internal")
    {
        return Err(format!("fetch URL targets blocked host: {host_lower}"));
    }
    if let Ok(ip) = host_lower.parse::<IpAddr>()
        && is_blocked_ip(ip)
    {
        return Err(format!("fetch URL targets blocked IP literal: {ip}"));
    }
    Ok(())
}

/// Validates that a research cache domain directory slug is strictly single-segment safe ASCII.
pub fn validate_domain_slug(domain: &str) -> Result<(), String> {
    if domain.is_empty()
        || domain.len() > MAX_DOMAIN_SLUG_BYTES
        || domain.contains("..")
        || domain.contains('/')
        || domain.contains('\\')
        || !domain
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_'))
    {
        return Err(format!("invalid research domain slug: `{domain}`"));
    }
    Ok(())
}

pub(crate) fn reject_if_symlink(path: &Path) -> Result<(), String> {
    if let Ok(meta) = fs::symlink_metadata(path)
        && meta.file_type().is_symlink()
    {
        return Err(format!("refusing symlink path: {}", path.display()));
    }
    Ok(())
}

pub(crate) fn read_bounded_regular_nofollow(
    path: &Path,
    max_bytes: u64,
) -> Result<Vec<u8>, String> {
    reject_if_symlink(path)?;
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(UNIX_O_NOFOLLOW);
    }
    let file = opts
        .open(path)
        .map_err(|e| format!("failed to open {}: {e}", path.display()))?;
    let meta = file
        .metadata()
        .map_err(|e| format!("failed to stat {}: {e}", path.display()))?;
    if !meta.file_type().is_file() {
        return Err(format!("path is not a regular file: {}", path.display()));
    }
    if meta.len() > max_bytes {
        return Err(format!(
            "file {} exceeds {max_bytes} B limit ({} B)",
            path.display(),
            meta.len()
        ));
    }
    let mut buf = Vec::with_capacity(meta.len().min(64 * 1024) as usize);
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)
        .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
    if buf.len() as u64 > max_bytes {
        return Err(format!(
            "file {} grew past {max_bytes} B limit while reading",
            path.display()
        ));
    }
    Ok(buf)
}

pub(crate) fn read_bounded_utf8_nofollow(path: &Path, max_bytes: u64) -> Result<String, String> {
    let bytes = read_bounded_regular_nofollow(path, max_bytes)?;
    String::from_utf8(bytes).map_err(|e| format!("invalid UTF-8 in {}: {e}", path.display()))
}

pub(crate) fn write_file_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    write_file_atomic_inner(path, bytes, false)
}

fn write_file_atomic_0600(path: &Path, bytes: &[u8]) -> Result<(), String> {
    write_file_atomic_inner(path, bytes, true)
}

fn write_file_atomic_inner(path: &Path, bytes: &[u8], mode_0600: bool) -> Result<(), String> {
    reject_if_symlink(path)?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    reject_if_symlink(parent)?;
    fs::create_dir_all(parent)
        .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
    reject_if_symlink(parent)?;

    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("non-UTF-8 filename for {}", path.display()))?;
    let tmp_path = parent.join(format!(".{file_name}.tmp.{}.{seq}", std::process::id()));
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(UNIX_O_NOFOLLOW);
        if mode_0600 {
            opts.mode(0o600);
        }
    }
    #[cfg(not(unix))]
    let _ = mode_0600;
    let mut file = opts
        .open(&tmp_path)
        .map_err(|e| format!("failed to create temp file {}: {e}", tmp_path.display()))?;
    if let Err(err) = file.write_all(bytes).and_then(|()| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("failed to write {}: {err}", tmp_path.display()));
    }
    drop(file);
    if let Err(err) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!(
            "failed to rename {} to {}: {err}",
            tmp_path.display(),
            path.display()
        ));
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchOutcome {
    pub canonical_id: String,
    pub pdf_path: String,
    pub pdf_sha256: String,
    pub text_path: Option<String>,
    pub text_sha256: Option<String>,
    pub extractor: Option<String>,
    pub warning: Option<String>,
}

pub fn fetch_paper(root: &Path, paper: &PaperRecord) -> Result<FetchOutcome, String> {
    let pdf_url = paper
        .pdf_url
        .as_deref()
        .ok_or_else(|| format!("paper `{}` has no pdf_url", paper.canonical_id))?;
    validate_fetch_url(pdf_url)?;
    validate_domain_slug(&paper.domain)?;

    let cache_root = root.join(CACHE_DIR_REL_PATH);
    reject_if_symlink(&cache_root)?;
    let cache_dir = cache_root.join(&paper.domain);
    reject_if_symlink(&cache_dir)?;
    fs::create_dir_all(&cache_dir)
        .map_err(|e| format!("failed to create {}: {e}", cache_dir.display()))?;
    reject_if_symlink(&cache_dir)?;

    let stem = safe_slug(&paper.pinned_id);
    let pdf_file = cache_dir.join(format!("{stem}.pdf"));
    let md_file = cache_dir.join(format!("{stem}.md"));
    reject_if_symlink(&pdf_file)?;
    reject_if_symlink(&md_file)?;

    if !pdf_file.is_file() {
        let pdf_str = pdf_file
            .to_str()
            .ok_or_else(|| "non-UTF-8 cache path".to_owned())?;
        let status = Command::new("curl")
            .args([
                "-sS",
                "-L",
                "--fail",
                "--proto",
                "=https",
                "--proto-redir",
                "=https",
                "--max-redirs",
                "5",
                "--max-filesize",
                "52428800",
                "--max-time",
                "60",
                "-A",
                USER_AGENT,
                "-o",
                pdf_str,
                "--",
                pdf_url,
            ])
            .status()
            .map_err(|e| format!("failed to run curl: {e}"))?;
        if !status.success() {
            let _ = fs::remove_file(&pdf_file);
            return Err(format!("curl failed downloading {pdf_url}"));
        }
    }

    let pdf_bytes = read_bounded_regular_nofollow(&pdf_file, MAX_CACHE_PDF_BYTES)?;
    if pdf_bytes.len() < 5 || !pdf_bytes.starts_with(b"%PDF-") {
        let _ = fs::remove_file(&pdf_file);
        return Err(format!(
            "downloaded payload for `{}` is not a valid PDF",
            paper.canonical_id
        ));
    }
    let pdf_sha256 = sha256_hex(&pdf_bytes);

    let (text_path, text_sha256, extractor, warning) = if md_file.is_file() {
        let bytes = read_bounded_regular_nofollow(&md_file, MAX_CACHE_TEXT_BYTES)?;
        (
            Some(rel_to_root(root, &md_file)),
            Some(sha256_hex(&bytes)),
            Some("cached".to_owned()),
            None,
        )
    } else {
        match extract_pdf_text(&pdf_file, &md_file) {
            Ok(tool) => {
                let bytes = read_bounded_regular_nofollow(&md_file, MAX_CACHE_TEXT_BYTES)?;
                (
                    Some(rel_to_root(root, &md_file)),
                    Some(sha256_hex(&bytes)),
                    Some(tool),
                    None,
                )
            }
            Err(warn) => (None, None, None, Some(warn)),
        }
    };

    let outcome = FetchOutcome {
        canonical_id: paper.canonical_id.clone(),
        pdf_path: rel_to_root(root, &pdf_file),
        pdf_sha256,
        text_path,
        text_sha256,
        extractor,
        warning,
    };
    update_cache_index(root, &outcome)?;
    Ok(outcome)
}

fn extract_pdf_text(pdf_path: &Path, md_path: &Path) -> Result<String, String> {
    reject_if_symlink(pdf_path)?;
    reject_if_symlink(md_path)?;
    let pdf_str = pdf_path
        .to_str()
        .ok_or_else(|| "non-UTF-8 pdf path".to_owned())?;
    let md_str = md_path
        .to_str()
        .ok_or_else(|| "non-UTF-8 md path".to_owned())?;
    if pdf_str.starts_with('-') || md_str.starts_with('-') {
        return Err("refusing leading-dash cache path".to_owned());
    }

    // Try poppler `pdftotext` first.
    if let Ok(out) = Command::new("pdftotext")
        .args(["-layout", pdf_str, md_str])
        .output()
        && out.status.success()
        && md_path.is_file()
    {
        return Ok("pdftotext".to_owned());
    }

    // Fallback to Python `pypdfium2` or `pypdf` if installed locally.
    let py_script = "\
import sys
pdf_path, md_path = sys.argv[1], sys.argv[2]
try:
    import pypdfium2
    pdf = pypdfium2.PdfDocument(pdf_path)
    pages = [f'<!-- page {i+1} -->\\n' + pdf[i].get_textpage().get_text_bounded() for i in range(len(pdf))]
    open(md_path, 'w', encoding='utf-8').write('\\n\\n'.join(pages))
    print('pypdfium2')
    sys.exit(0)
except Exception:
    pass
try:
    from pypdf import PdfReader
    reader = PdfReader(pdf_path)
    pages = [f'<!-- page {i+1} -->\\n' + (p.extract_text() or '') for i, p in enumerate(reader.pages)]
    open(md_path, 'w', encoding='utf-8').write('\\n\\n'.join(pages))
    print('pypdf')
    sys.exit(0)
except Exception:
    pass
sys.exit(2)
";
    if let Ok(out) = Command::new("python3")
        .args(["-c", py_script, pdf_str, md_str])
        .output()
        && out.status.success()
        && md_path.is_file()
    {
        let tool = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        return Ok(if tool.is_empty() {
            "python3-pdf".to_owned()
        } else {
            tool
        });
    }

    Err("no local PDF text extractor found (install pdftotext, pypdfium2, or pypdf)".to_owned())
}

fn update_cache_index(root: &Path, outcome: &FetchOutcome) -> Result<(), String> {
    let idx_path = root.join(CACHE_INDEX_REL_PATH);
    reject_if_symlink(&idx_path)?;
    let mut index = if idx_path.is_file() {
        let bytes = read_bounded_regular_nofollow(&idx_path, MAX_CACHE_INDEX_BYTES)?;
        let text = String::from_utf8(bytes)
            .map_err(|e| format!("non-UTF-8 cache index {}: {e}", idx_path.display()))?;
        JsonValue::parse(&text).unwrap_or_else(|_| empty_index())
    } else {
        empty_index()
    };

    let mut items_obj = match index.get("items").and_then(JsonValue::as_object) {
        Some(entries) => JsonValue::Object(entries.to_vec()),
        None => JsonValue::empty_object(),
    };

    let mut rec = JsonValue::empty_object();
    rec.set("pdf_path", JsonValue::String(outcome.pdf_path.clone()));
    rec.set("pdf_sha256", JsonValue::String(outcome.pdf_sha256.clone()));
    rec.set(
        "text_path",
        JsonValue::opt_string(outcome.text_path.as_deref()),
    );
    rec.set(
        "text_sha256",
        JsonValue::opt_string(outcome.text_sha256.as_deref()),
    );
    rec.set(
        "extractor",
        JsonValue::opt_string(outcome.extractor.as_deref()),
    );
    rec.set("fetched_utc", JsonValue::String(now_utc_iso()));

    items_obj.set(&outcome.canonical_id, rec);
    index.set(
        "schema",
        JsonValue::String("sharbh.research-cache/v1".to_owned()),
    );
    index.set("items", items_obj);

    write_file_atomic_0600(&idx_path, index.to_pretty_string().as_bytes())
}

fn empty_index() -> JsonValue {
    let mut obj = JsonValue::empty_object();
    obj.set(
        "schema",
        JsonValue::String("sharbh.research-cache/v1".to_owned()),
    );
    obj.set("items", JsonValue::empty_object());
    obj
}

fn rel_to_root(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}
