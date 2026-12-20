use crate::json::JsonValue;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub const CATALOG_SCHEMA: &str = "sharbh.research-catalog/v1";
pub const RECEIPT_SCHEMA: &str = "sharbh.research-receipt/v1";
pub const CATALOG_REL_PATH: &str = "research/catalog.json";
pub const RECEIPTS_REL_PATH: &str = "research/receipts.jsonl";
pub const PAPERS_JSON_REL_PATH: &str = "research/papers.json";
pub const BIBTEX_REL_PATH: &str = "research/references.bib";
pub const README_REL_PATH: &str = "research/README.md";
pub const PROTOCOL_REL_PATH: &str = "research/protocol.md";
pub const CACHE_DIR_REL_PATH: &str = ".srx/research-cache";
pub const CACHE_INDEX_REL_PATH: &str = ".srx/research-cache/index.json";
pub const LEDGER_REL_PATH: &str = ".srx/research-ledger.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrustTier {
    T1,
    T2,
    T3,
    T4,
    T5,
    T6,
    T7,
    T0,
}

impl TrustTier {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::T1 => "T1",
            Self::T2 => "T2",
            Self::T3 => "T3",
            Self::T4 => "T4",
            Self::T5 => "T5",
            Self::T6 => "T6",
            Self::T7 => "T7",
            Self::T0 => "T0",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim() {
            "T1" => Ok(Self::T1),
            "T2" => Ok(Self::T2),
            "T3" => Ok(Self::T3),
            "T4" => Ok(Self::T4),
            "T5" => Ok(Self::T5),
            "T6" => Ok(Self::T6),
            "T7" => Ok(Self::T7),
            "T0" => Ok(Self::T0),
            other => Err(format!("invalid trust_tier: {other}")),
        }
    }

    pub fn default_grade(self) -> Option<GradeConfidence> {
        match self {
            Self::T1 => Some(GradeConfidence::High),
            Self::T2 => Some(GradeConfidence::Moderate),
            Self::T3 | Self::T4 | Self::T5 => Some(GradeConfidence::Low),
            Self::T6 => Some(GradeConfidence::VeryLow),
            Self::T7 | Self::T0 => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adjudication {
    PeerReviewed,
    Preprint,
    StandardsRfc,
    MaintainerAdjudicated,
    ReproducedThirdParty,
    OpenWithReproduction,
    Disputed,
    Withdrawn,
}

impl Adjudication {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PeerReviewed => "peer-reviewed",
            Self::Preprint => "preprint",
            Self::StandardsRfc => "standards-rfc",
            Self::MaintainerAdjudicated => "maintainer-adjudicated",
            Self::ReproducedThirdParty => "reproduced-third-party",
            Self::OpenWithReproduction => "open-with-reproduction",
            Self::Disputed => "disputed",
            Self::Withdrawn => "withdrawn",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim() {
            "peer-reviewed" => Ok(Self::PeerReviewed),
            "preprint" => Ok(Self::Preprint),
            "standards-rfc" => Ok(Self::StandardsRfc),
            "maintainer-adjudicated" => Ok(Self::MaintainerAdjudicated),
            "reproduced-third-party" => Ok(Self::ReproducedThirdParty),
            "open-with-reproduction" => Ok(Self::OpenWithReproduction),
            "disputed" => Ok(Self::Disputed),
            "withdrawn" => Ok(Self::Withdrawn),
            other => Err(format!("invalid adjudication: {other}")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Liveness {
    Active,
    Superseded,
    Frozen,
    Retired,
    Retracted,
}

impl Liveness {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Superseded => "superseded",
            Self::Frozen => "frozen",
            Self::Retired => "retired",
            Self::Retracted => "retracted",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim() {
            "active" => Ok(Self::Active),
            "superseded" => Ok(Self::Superseded),
            "frozen" => Ok(Self::Frozen),
            "retired" => Ok(Self::Retired),
            "retracted" => Ok(Self::Retracted),
            other => Err(format!("invalid liveness: {other}")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum GradeConfidence {
    VeryLow,
    Low,
    Moderate,
    High,
}

impl GradeConfidence {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::High => "high",
            Self::Moderate => "moderate",
            Self::Low => "low",
            Self::VeryLow => "very-low",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim() {
            "high" => Ok(Self::High),
            "moderate" => Ok(Self::Moderate),
            "low" => Ok(Self::Low),
            "very-low" => Ok(Self::VeryLow),
            other => Err(format!("invalid grade_confidence: {other}")),
        }
    }

    pub fn rank(self) -> u8 {
        match self {
            Self::VeryLow => 0,
            Self::Low => 1,
            Self::Moderate => 2,
            Self::High => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SharbhRelation {
    Adopt,
    Validate,
    Threat,
    Counterpoint,
    Baseline,
}

impl SharbhRelation {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Adopt => "adopt",
            Self::Validate => "validate",
            Self::Threat => "threat",
            Self::Counterpoint => "counterpoint",
            Self::Baseline => "baseline",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim() {
            "adopt" => Ok(Self::Adopt),
            "validate" => Ok(Self::Validate),
            "threat" => Ok(Self::Threat),
            "counterpoint" => Ok(Self::Counterpoint),
            "baseline" => Ok(Self::Baseline),
            other => Err(format!("invalid relation: {other}")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceChannel {
    Arxiv,
    Doi,
    OpenReview,
    IetfRfc,
    Proceedings,
    TechReport,
}

impl SourceChannel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Arxiv => "arxiv",
            Self::Doi => "doi",
            Self::OpenReview => "openreview",
            Self::IetfRfc => "ietf-rfc",
            Self::Proceedings => "proceedings",
            Self::TechReport => "techreport",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim() {
            "arxiv" => Ok(Self::Arxiv),
            "doi" => Ok(Self::Doi),
            "openreview" => Ok(Self::OpenReview),
            "ietf-rfc" => Ok(Self::IetfRfc),
            "proceedings" => Ok(Self::Proceedings),
            "techreport" => Ok(Self::TechReport),
            other => Err(format!("invalid channel: {other}")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomainSpec {
    pub slug: String,
    pub title: String,
    pub specs: Vec<String>,
    pub adrs: Vec<String>,
    pub components: Vec<String>,
    pub scope: String,
    pub axes: Vec<String>,
}

impl DomainSpec {
    pub fn from_json(val: &JsonValue) -> Result<Self, String> {
        Ok(Self {
            slug: req_str(val, "slug", "domain")?,
            title: req_str(val, "title", "domain")?,
            specs: val.get_string_vec("specs"),
            adrs: val.get_string_vec("adrs"),
            components: val.get_string_vec("components"),
            scope: req_str(val, "scope", "domain")?,
            axes: val.get_string_vec("axes"),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SweptWindow {
    pub from: String,
    pub to: String,
    pub run: String,
    pub battery: String,
    pub domains: Vec<String>,
    pub hits_evaluated: u64,
    pub admitted: u64,
    pub rejected: u64,
    pub notes: String,
}

impl SweptWindow {
    pub fn from_json(val: &JsonValue) -> Result<Self, String> {
        Ok(Self {
            from: req_str(val, "from", "swept")?,
            to: req_str(val, "to", "swept")?,
            run: req_str(val, "run", "swept")?,
            battery: req_str(val, "battery", "swept")?,
            domains: val.get_string_vec("domains"),
            hits_evaluated: val.get_u64("hits_evaluated").unwrap_or(0),
            admitted: val.get_u64("admitted").unwrap_or(0),
            rejected: val.get_u64("rejected").unwrap_or(0),
            notes: val.get_str("notes").unwrap_or("").to_owned(),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimCard {
    pub id: String,
    pub claim: String,
    pub evidence: String,
    pub sharbh_implication: String,
    pub target_artifact: String,
}

impl ClaimCard {
    pub fn from_json(val: &JsonValue) -> Result<Self, String> {
        Ok(Self {
            id: req_str(val, "id", "claim")?,
            claim: req_str(val, "claim", "claim")?,
            evidence: req_str(val, "evidence", "claim")?,
            sharbh_implication: req_str(val, "sharbh_implication", "claim")?,
            target_artifact: req_str(val, "target_artifact", "claim")?,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaperRecord {
    pub canonical_id: String,
    pub pinned_id: String,
    pub channel: SourceChannel,
    pub title: String,
    pub authors: Vec<String>,
    pub published: String,
    pub venue: String,
    pub peer_reviewed: bool,
    pub primary_category: String,
    pub abs_url: String,
    pub pdf_url: Option<String>,
    pub doi: Option<String>,
    pub code_url: Option<String>,
    pub domain: String,
    pub subdomain: String,
    pub sharbh_components: Vec<String>,
    pub target_artifacts: Vec<String>,
    pub relation: SharbhRelation,
    pub trust_tier: TrustTier,
    pub adjudication: Adjudication,
    pub liveness: Liveness,
    pub grade_confidence: GradeConfidence,
    pub confidence_domains: Vec<String>,
    pub summary: String,
    pub claims: Vec<ClaimCard>,
    pub limitations: String,
    pub cache_pdf_sha256: Option<String>,
    pub cache_text_sha256: Option<String>,
    pub admitted_on: String,
}

impl PaperRecord {
    pub fn from_json(val: &JsonValue) -> Result<Self, String> {
        let canonical_id = req_str(val, "canonical_id", "paper")?;
        let ctx = format!("paper({canonical_id})");
        let claims_raw = val.get_array("claims").unwrap_or(&[]);
        let mut claims = Vec::with_capacity(claims_raw.len());
        for c in claims_raw {
            claims.push(ClaimCard::from_json(c)?);
        }

        Ok(Self {
            canonical_id,
            pinned_id: req_str(val, "pinned_id", &ctx)?,
            channel: SourceChannel::parse(&req_str(val, "channel", &ctx)?)?,
            title: req_str(val, "title", &ctx)?,
            authors: val.get_string_vec("authors"),
            published: req_str(val, "published", &ctx)?,
            venue: req_str(val, "venue", &ctx)?,
            peer_reviewed: val.get_bool("peer_reviewed").unwrap_or(false),
            primary_category: val.get_str("primary_category").unwrap_or("").to_owned(),
            abs_url: req_str(val, "abs_url", &ctx)?,
            pdf_url: val.get_opt_str("pdf_url"),
            doi: val.get_opt_str("doi"),
            code_url: val.get_opt_str("code_url"),
            domain: req_str(val, "domain", &ctx)?,
            subdomain: val.get_str("subdomain").unwrap_or("general").to_owned(),
            sharbh_components: val.get_string_vec("sharbh_components"),
            target_artifacts: val.get_string_vec("target_artifacts"),
            relation: SharbhRelation::parse(&req_str(val, "relation", &ctx)?)?,
            trust_tier: TrustTier::parse(&req_str(val, "trust_tier", &ctx)?)?,
            adjudication: Adjudication::parse(&req_str(val, "adjudication", &ctx)?)?,
            liveness: Liveness::parse(&req_str(val, "liveness", &ctx)?)?,
            grade_confidence: GradeConfidence::parse(&req_str(val, "grade_confidence", &ctx)?)?,
            confidence_domains: val.get_string_vec("confidence_domains"),
            summary: req_str(val, "summary", &ctx)?,
            claims,
            limitations: val.get_str("limitations").unwrap_or("").to_owned(),
            cache_pdf_sha256: val.get_opt_str("cache_pdf_sha256"),
            cache_text_sha256: val.get_opt_str("cache_text_sha256"),
            admitted_on: req_str(val, "admitted_on", &ctx)?,
        })
    }

    pub fn bibtex_key(&self) -> String {
        let mut raw = String::new();
        for ch in self.canonical_id.chars() {
            if ch.is_ascii_alphanumeric() {
                raw.push(ch.to_ascii_lowercase());
            } else {
                raw.push('_');
            }
        }
        format!("srx_{}", raw.trim_matches('_'))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RejectedRecord {
    pub canonical_id: String,
    pub title: String,
    pub url: String,
    pub source_domain: String,
    pub reason_code: String,
    pub reason: String,
    pub evaluated_on: String,
}

impl RejectedRecord {
    pub fn from_json(val: &JsonValue) -> Result<Self, String> {
        Ok(Self {
            canonical_id: req_str(val, "canonical_id", "rejected")?,
            title: req_str(val, "title", "rejected")?,
            url: req_str(val, "url", "rejected")?,
            source_domain: req_str(val, "source_domain", "rejected")?,
            reason_code: req_str(val, "reason_code", "rejected")?,
            reason: req_str(val, "reason", "rejected")?,
            evaluated_on: req_str(val, "evaluated_on", "rejected")?,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Catalog {
    pub schema: String,
    pub updated: String,
    pub domains: Vec<DomainSpec>,
    pub swept: Vec<SweptWindow>,
    pub papers: Vec<PaperRecord>,
    pub rejected: Vec<RejectedRecord>,
}

impl Catalog {
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        let val = JsonValue::parse(&text)
            .map_err(|e| format!("failed to parse {}: {e}", path.display()))?;
        Self::from_json(&val)
    }

    pub fn from_json(val: &JsonValue) -> Result<Self, String> {
        let schema = req_str(val, "schema", "catalog")?;
        let updated = req_str(val, "updated", "catalog")?;

        let mut domains = Vec::new();
        for item in val.get_array("domains").unwrap_or(&[]) {
            domains.push(DomainSpec::from_json(item)?);
        }

        let mut swept = Vec::new();
        for item in val.get_array("swept").unwrap_or(&[]) {
            swept.push(SweptWindow::from_json(item)?);
        }

        let mut papers = Vec::new();
        for item in val.get_array("papers").unwrap_or(&[]) {
            papers.push(PaperRecord::from_json(item)?);
        }

        let mut rejected = Vec::new();
        for item in val.get_array("rejected").unwrap_or(&[]) {
            rejected.push(RejectedRecord::from_json(item)?);
        }

        Ok(Self {
            schema,
            updated,
            domains,
            swept,
            papers,
            rejected,
        })
    }
}

fn req_str(val: &JsonValue, key: &str, ctx: &str) -> Result<String, String> {
    val.get_str(key)
        .map(str::to_owned)
        .ok_or_else(|| format!("{ctx}: missing string field `{key}`"))
}

pub fn current_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Format current UTC timestamp as `YYYY-MM-DDTHH:MM:SSZ` without external crates.
pub fn now_utc_iso() -> String {
    let secs = current_epoch_secs();
    let days = secs / 86_400;
    let rem = secs % 86_400;
    let hour = rem / 3_600;
    let minute = (rem % 3_600) / 60;
    let second = rem % 60;
    let (year, month, day) = civil_from_days(days as i64);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

/// Format current UTC date as `YYYY-MM-DD`.
pub fn today_utc() -> String {
    let secs = current_epoch_secs();
    let (year, month, day) = civil_from_days((secs / 86_400) as i64);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Howard Hinnant's civil-from-days algorithm (UTC proleptic Gregorian calendar).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    (year, m as u32, d as u32)
}

/// Convert a paper ID into a filesystem-safe lowercase stem.
pub fn safe_slug(input: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() || ch == '.' {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    out.trim_end_matches('-').to_owned()
}
