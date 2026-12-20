//! Clean-room local full-text cache under `.srx/research-cache/` (gitignored; zero PDFs in Git).

use crate::json::JsonValue;
use crate::model::{CACHE_DIR_REL_PATH, CACHE_INDEX_REL_PATH, PaperRecord, now_utc_iso, safe_slug};
use crate::sha256::sha256_hex;
use std::fs;
use std::path::Path;
use std::process::Command;

const USER_AGENT: &str = concat!(
    "SharbhResearch/",
    env!("CARGO_PKG_VERSION"),
    " (mailto:sarvex.jatasra@gmail.com)"
);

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

    let cache_dir = root.join(CACHE_DIR_REL_PATH).join(&paper.domain);
    fs::create_dir_all(&cache_dir)
        .map_err(|e| format!("failed to create {}: {e}", cache_dir.display()))?;

    let stem = safe_slug(&paper.pinned_id);
    let pdf_file = cache_dir.join(format!("{stem}.pdf"));
    let md_file = cache_dir.join(format!("{stem}.md"));

    if !pdf_file.is_file() {
        let status = Command::new("curl")
            .args([
                "-sS",
                "-L",
                "--fail",
                "--max-time",
                "60",
                "-A",
                USER_AGENT,
                "-o",
                pdf_file
                    .to_str()
                    .ok_or_else(|| "non-UTF-8 cache path".to_owned())?,
                pdf_url,
            ])
            .status()
            .map_err(|e| format!("failed to run curl: {e}"))?;
        if !status.success() {
            let _ = fs::remove_file(&pdf_file);
            return Err(format!("curl failed downloading {pdf_url}"));
        }
    }

    let pdf_bytes =
        fs::read(&pdf_file).map_err(|e| format!("failed to read {}: {e}", pdf_file.display()))?;
    if pdf_bytes.len() < 5 || !pdf_bytes.starts_with(b"%PDF-") {
        let _ = fs::remove_file(&pdf_file);
        return Err(format!(
            "downloaded payload for `{}` is not a valid PDF",
            paper.canonical_id
        ));
    }
    let pdf_sha256 = sha256_hex(&pdf_bytes);

    let (text_path, text_sha256, extractor, warning) = if md_file.is_file() {
        let bytes =
            fs::read(&md_file).map_err(|e| format!("failed to read {}: {e}", md_file.display()))?;
        (
            Some(rel_to_root(root, &md_file)),
            Some(sha256_hex(&bytes)),
            Some("cached".to_owned()),
            None,
        )
    } else {
        match extract_pdf_text(&pdf_file, &md_file) {
            Ok(tool) => {
                let bytes = fs::read(&md_file)
                    .map_err(|e| format!("failed to read {}: {e}", md_file.display()))?;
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
    let pdf_str = pdf_path
        .to_str()
        .ok_or_else(|| "non-UTF-8 pdf path".to_owned())?;
    let md_str = md_path
        .to_str()
        .ok_or_else(|| "non-UTF-8 md path".to_owned())?;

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
    let mut index = if idx_path.is_file() {
        let text = fs::read_to_string(&idx_path)
            .map_err(|e| format!("failed to read {}: {e}", idx_path.display()))?;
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

    if let Some(parent) = idx_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
    }
    fs::write(&idx_path, index.to_pretty_string())
        .map_err(|e| format!("failed to write {}: {e}", idx_path.display()))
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
