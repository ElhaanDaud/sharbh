#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Pure-Rust ASD-STE100 Issue 9 prose linter (`srx-lint`).
//!
//! Ships zero copyrighted ASD dictionary files. Users supply optional runtime
//! dictionary paths strictly through `UserGlobalConfig` or `CliFlag`.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use srx_proto::ByteOffset;
use srx_sys::{ConfinedDir, NativeFs, OsFs};
use std::collections::BTreeSet;
use std::path::PathBuf;
use thiserror::Error;

/// Diagnostic severity emitted by `srx-lint`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum LintSeverity {
    Error,
    Warning,
    Note,
}

/// Parsed `.srx/ste-glossary.toml` project dictionary.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SteGlossary {
    #[serde(default)]
    pub schema_version: u32,
    #[serde(default)]
    pub technical_names: BTreeSet<String>,
    #[serde(default)]
    pub technical_verbs: BTreeSet<String>,
    #[serde(default)]
    pub banned_terms: BTreeSet<String>,
    #[serde(default)]
    pub preferred_replacements: Vec<TermReplacement>,
}

/// Forbidden-to-preferred term mapping from `.srx/ste-glossary.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TermReplacement {
    pub forbidden: String,
    pub replacement: String,
}

/// Origin of a user-supplied runtime ASD dictionary path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum DictSourceOrigin {
    None,
    UserGlobalConfig,
    CliFlag,
}

/// Runtime external ASD dictionary policy (never bundled in repo or crates).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExternalDictPolicy {
    pub dict_path: Option<PathBuf>,
    pub expected_sha256: Option<[u8; 32]>,
    pub source_origin: DictSourceOrigin,
}

impl Default for ExternalDictPolicy {
    fn default() -> Self {
        Self {
            dict_path: None,
            expected_sha256: None,
            source_origin: DictSourceOrigin::None,
        }
    }
}

/// Single ASD-STE100 diagnostic emitted with exact UTF-8 byte offsets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SteDiagnostic {
    pub rule_id: String,
    pub severity: LintSeverity,
    pub rel_path: String,
    pub start: ByteOffset,
    pub end: ByteOffset,
    pub excerpt: String,
    pub message: String,
    pub suggestion: Option<String>,
}

/// Trait wrapping a prose-checking backend behind `srx-lint`.
pub trait HarperBackend: Send + Sync {
    fn harper_version(&self) -> &str;
    fn check_prose(
        &self,
        rel_path: &str,
        prose: &str,
        glossary: &SteGlossary,
    ) -> Result<Vec<SteDiagnostic>, LintError>;
}

/// Public `srx-lint` entry point shared by `srx-verify` and `srx-editor`.
pub trait SteLinter: Send + Sync {
    fn lint_document(
        &self,
        rel_path: &str,
        content: &str,
        glossary: &SteGlossary,
        ext_dict: &ExternalDictPolicy,
    ) -> Result<Vec<SteDiagnostic>, LintError>;
}

/// Structured error returned by `srx-lint`.
#[derive(Debug, Error, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum LintError {
    #[error("untrusted dictionary path rejected: {0}")]
    UntrustedDictPath(String),
    #[error("dictionary SHA-256 digest mismatch")]
    DictDigestMismatch,
    #[error("glossary parse failure: {0}")]
    GlossaryParseError(String),
    #[error("prose engine failure: {0}")]
    EngineFailure(String),
}

const CONTRACTIONS: &[&str] = &[
    "don't",
    "can't",
    "won't",
    "isn't",
    "aren't",
    "wasn't",
    "weren't",
    "doesn't",
    "didn't",
    "haven't",
    "hasn't",
    "hadn't",
    "wouldn't",
    "couldn't",
    "shouldn't",
    "it's",
    "we're",
    "they're",
    "you're",
    "i'm",
    "that's",
    "there's",
    "here's",
    "what's",
    "let's",
];

const BUILTIN_FILLER_VERBS: &[(&str, &str)] = &[
    ("utilize", "use"),
    ("utilizes", "uses"),
    ("utilized", "used"),
    ("leverage", "use"),
    ("leverages", "uses"),
    ("leveraged", "used"),
    ("ensure", "verify"),
    ("ensures", "verifies"),
    ("facilitate", "help"),
    ("synergize", "combine"),
];

const ING_ALLOWLIST: &[&str] = &[
    "thing",
    "string",
    "ring",
    "king",
    "wing",
    "sing",
    "bring",
    "spring",
    "morning",
    "evening",
    "setting",
    "warning",
    "heading",
    "padding",
    "binding",
    "routing",
    "logging",
    "testing",
    "tooling",
    "hosting",
    "pairing",
    "staging",
    "versioning",
    "encoding",
    "decoding",
    "signing",
    "billing",
    "missing",
    "existing",
    "remaining",
    "following",
    "pending",
    "running",
    "nothing",
    "something",
    "anything",
    "everything",
    "during",
    "using",
    "being",
    "having",
    "going",
    "ceiling",
    "sibling",
    "opening",
    "closing",
    "mapping",
    "listing",
    "scaffolding",
    "monitoring",
    "tracking",
    "building",
    "checking",
    "parsing",
    "pinning",
    "masking",
    "framing",
    "streaming",
    "starting",
    "stopping",
    "reading",
    "writing",
    "waiting",
    "sending",
    "working",
    "blocking",
];

/// Parses a `.srx/ste-glossary.toml` string into a [`SteGlossary`].
pub fn parse_glossary_toml(raw: &str) -> Result<SteGlossary, LintError> {
    toml::from_str(raw).map_err(|e| LintError::GlossaryParseError(e.to_string()))
}

const MAX_EXTERNAL_DICT_BYTES: u64 = 16 * 1024 * 1024;

/// Validates a user-supplied runtime ASD dictionary policy with `O_NOFOLLOW` and SHA-256.
pub fn validate_external_dict(policy: &ExternalDictPolicy) -> Result<(), LintError> {
    let Some(path) = &policy.dict_path else {
        return Ok(());
    };
    if policy.source_origin == DictSourceOrigin::None {
        return Err(LintError::UntrustedDictPath(
            "dictionary path requires UserGlobalConfig or CliFlag origin".to_owned(),
        ));
    }
    let meta = std::fs::symlink_metadata(path)
        .map_err(|e| LintError::UntrustedDictPath(format!("{}: {e}", path.display())))?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(LintError::UntrustedDictPath(format!(
            "dictionary path must be a regular non-symlink file: {}",
            path.display()
        )));
    }
    if meta.len() > MAX_EXTERNAL_DICT_BYTES {
        return Err(LintError::UntrustedDictPath(
            "dictionary exceeds 16 MiB cap".to_owned(),
        ));
    }
    let raw_parent = path.parent().unwrap_or_else(|| std::path::Path::new("."));
    let parent = if raw_parent.as_os_str().is_empty() {
        std::path::Path::new(".")
    } else {
        raw_parent
    };
    let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
        return Err(LintError::UntrustedDictPath(
            "dictionary file name must be valid UTF-8".to_owned(),
        ));
    };
    let root = ConfinedDir::open(parent)
        .map_err(|e| LintError::UntrustedDictPath(format!("confined open failed: {e}")))?;
    let bytes = NativeFs
        .read_capped_under(&root, file_name, MAX_EXTERNAL_DICT_BYTES + 1)
        .map_err(|e| LintError::UntrustedDictPath(format!("read rejected: {e}")))?;
    if bytes.len() as u64 > MAX_EXTERNAL_DICT_BYTES {
        return Err(LintError::UntrustedDictPath(
            "dictionary exceeds 16 MiB cap".to_owned(),
        ));
    }

    if let Some(expected) = policy.expected_sha256 {
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        let actual = hasher.finalize();
        if actual.as_slice() != expected.as_slice() {
            return Err(LintError::DictDigestMismatch);
        }
    }
    Ok(())
}

/// Built-in zero-external-dict ASD-STE100 rule checker.
#[derive(Debug, Default, Clone, Copy)]
pub struct BuiltInSteBackend;

impl HarperBackend for BuiltInSteBackend {
    fn harper_version(&self) -> &str {
        "builtin-ste100-0.1"
    }

    fn check_prose(
        &self,
        rel_path: &str,
        prose: &str,
        glossary: &SteGlossary,
    ) -> Result<Vec<SteDiagnostic>, LintError> {
        let mut diagnostics = Vec::new();
        let tn_lower: BTreeSet<String> = glossary
            .technical_names
            .iter()
            .map(|t| t.to_ascii_lowercase())
            .collect();
        let banned_lower: BTreeSet<String> = glossary
            .banned_terms
            .iter()
            .map(|t| t.to_ascii_lowercase())
            .collect();

        let mut in_fence = false;
        let mut line_start_byte = 0usize;
        for line in prose.split('\n') {
            let trimmed = line.trim_start();
            if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
                in_fence = !in_fence;
                line_start_byte += line.len() + 1;
                continue;
            }
            if !in_fence && !trimmed.starts_with('#') && !trimmed.starts_with('|') {
                let masked = mask_markdown_syntax(line);
                check_line_words(
                    rel_path,
                    line,
                    &masked,
                    line_start_byte,
                    &tn_lower,
                    &banned_lower,
                    glossary,
                    &mut diagnostics,
                );
                check_sentence_lengths(
                    rel_path,
                    line,
                    &masked,
                    line_start_byte,
                    trimmed.starts_with("- ") || trimmed.starts_with("* "),
                    &mut diagnostics,
                );
            }
            line_start_byte += line.len() + 1;
        }
        Ok(diagnostics)
    }
}

/// Default linter combining external dictionary custody checks and a [`HarperBackend`].
pub struct DefaultSteLinter<B: HarperBackend = BuiltInSteBackend> {
    backend: B,
}

impl Default for DefaultSteLinter<BuiltInSteBackend> {
    fn default() -> Self {
        Self::new(BuiltInSteBackend)
    }
}

impl<B: HarperBackend> DefaultSteLinter<B> {
    /// Creates a linter using the supplied backend.
    pub fn new(backend: B) -> Self {
        Self { backend }
    }
}

impl<B: HarperBackend> SteLinter for DefaultSteLinter<B> {
    fn lint_document(
        &self,
        rel_path: &str,
        content: &str,
        glossary: &SteGlossary,
        ext_dict: &ExternalDictPolicy,
    ) -> Result<Vec<SteDiagnostic>, LintError> {
        validate_external_dict(ext_dict)?;
        self.backend.check_prose(rel_path, content, glossary)
    }
}

fn mask_markdown_syntax(line: &str) -> String {
    let code_masked = mask_inline_code(line);
    let mut bytes = code_masked.into_bytes();
    let mut i = 0usize;
    while i + 1 < bytes.len() {
        if bytes[i] == b']' && bytes[i + 1] == b'(' {
            let mut j = i + 2;
            let mut depth = 1usize;
            while j < bytes.len() && depth > 0 {
                if bytes[j] == b'(' {
                    depth += 1;
                } else if bytes[j] == b')' {
                    depth -= 1;
                }
                j += 1;
            }
            if depth == 0 {
                for b in &mut bytes[i + 1..j] {
                    *b = b' ';
                }
                i = j;
                continue;
            }
        }
        i += 1;
    }
    String::from_utf8(bytes).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
}

fn mask_inline_code(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_tick = false;
    for ch in line.chars() {
        if ch == '`' {
            in_tick = !in_tick;
            out.push(' ');
        } else if in_tick {
            for _ in 0..ch.len_utf8() {
                out.push(' ');
            }
        } else {
            out.push(ch);
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn check_line_words(
    rel_path: &str,
    orig_line: &str,
    masked: &str,
    line_offset: usize,
    tn_lower: &BTreeSet<String>,
    banned_lower: &BTreeSet<String>,
    glossary: &SteGlossary,
    out: &mut Vec<SteDiagnostic>,
) {
    let mut idx = 0usize;
    let bytes = masked.as_bytes();
    while idx < bytes.len() {
        while idx < bytes.len() && !is_word_byte(bytes[idx]) {
            idx += 1;
        }
        let start = idx;
        while idx < bytes.len() && is_word_byte(bytes[idx]) {
            idx += 1;
        }
        if start == idx {
            continue;
        }
        let word = &masked[start..idx];
        let lower = word.to_ascii_lowercase();
        if tn_lower.contains(&lower) {
            continue;
        }
        let abs_start = ByteOffset((line_offset + start) as u64);
        let abs_end = ByteOffset((line_offset + idx) as u64);
        let excerpt = orig_line.get(start..idx).unwrap_or(word).to_owned();

        // STE-001: Contractions.
        if CONTRACTIONS.contains(&lower.as_str()) {
            out.push(SteDiagnostic {
                rule_id: "STE-001".to_owned(),
                severity: LintSeverity::Error,
                rel_path: rel_path.to_owned(),
                start: abs_start,
                end: abs_end,
                excerpt,
                message: format!("Contraction '{word}' is not allowed in ASD-STE100."),
                suggestion: Some("Write the full uncontracted form.".to_owned()),
            });
            continue;
        }

        // STE-002: Filler verbs and glossary banned terms.
        if let Some((_, repl)) = BUILTIN_FILLER_VERBS.iter().find(|(b, _)| *b == lower) {
            out.push(SteDiagnostic {
                rule_id: "STE-002".to_owned(),
                severity: LintSeverity::Error,
                rel_path: rel_path.to_owned(),
                start: abs_start,
                end: abs_end,
                excerpt,
                message: format!("Filler verb '{word}' violates controlled vocabulary."),
                suggestion: Some(format!("Use '{repl}'.")),
            });
            continue;
        }
        if banned_lower.contains(&lower) {
            let suggestion = glossary
                .preferred_replacements
                .iter()
                .find(|r| r.forbidden.eq_ignore_ascii_case(&lower))
                .map(|r| format!("Use '{}'.", r.replacement));
            out.push(SteDiagnostic {
                rule_id: "STE-002".to_owned(),
                severity: LintSeverity::Error,
                rel_path: rel_path.to_owned(),
                start: abs_start,
                end: abs_end,
                excerpt,
                message: format!("Glossary bans term '{word}'."),
                suggestion,
            });
            continue;
        }

        // STE-003: Progressive -ing verb forms outside declared Technical Names.
        if lower.len() > 5
            && lower.ends_with("ing")
            && lower.bytes().all(|b| b.is_ascii_lowercase())
            && !ING_ALLOWLIST.contains(&lower.as_str())
        {
            out.push(SteDiagnostic {
                rule_id: "STE-003".to_owned(),
                severity: LintSeverity::Warning,
                rel_path: rel_path.to_owned(),
                start: abs_start,
                end: abs_end,
                excerpt,
                message: format!(
                    "Possible progressive -ing verb '{word}' outside Technical Names."
                ),
                suggestion: Some("Use simple tense or declare a Technical Name.".to_owned()),
            });
        }
    }
}

fn check_sentence_lengths(
    rel_path: &str,
    orig_line: &str,
    masked: &str,
    line_offset: usize,
    is_procedural: bool,
    out: &mut Vec<SteDiagnostic>,
) {
    let limit = if is_procedural { 20 } else { 25 };
    let rule_id = if is_procedural { "STE-005" } else { "STE-004" };
    let mut start = 0usize;
    for (idx, ch) in masked.char_indices() {
        let is_end = ch == '.' || ch == '!' || ch == '?';
        if is_end || idx + ch.len_utf8() == masked.len() {
            let end = idx + ch.len_utf8();
            let sentence = &masked[start..end];
            let count = sentence
                .split_whitespace()
                .filter(|w| w.bytes().any(|b| b.is_ascii_alphanumeric()))
                .count();
            if count > limit {
                out.push(SteDiagnostic {
                    rule_id: rule_id.to_owned(),
                    severity: LintSeverity::Warning,
                    rel_path: rel_path.to_owned(),
                    start: ByteOffset((line_offset + start) as u64),
                    end: ByteOffset((line_offset + end) as u64),
                    excerpt: orig_line
                        .get(start..end)
                        .unwrap_or(sentence)
                        .trim()
                        .to_owned(),
                    message: format!("Sentence has {count} words (limit: {limit})."),
                    suggestion: Some("Split into shorter active-voice sentences.".to_owned()),
                });
            }
            start = end;
        }
    }
}

const fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'\'' || b == b'-' || b == b'_'
}
