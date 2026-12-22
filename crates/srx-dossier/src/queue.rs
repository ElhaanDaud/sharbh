use crate::json::JsonValue;
use crate::model::DossierAudit;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TierFilter {
    All,
    Tier1,
    Supersede,
    Foundation,
    Interop,
    Disqualified,
    Clusters,
}

impl TierFilter {
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "all" | "" => Ok(Self::All),
            "tier1" | "t1" => Ok(Self::Tier1),
            "supersede" => Ok(Self::Supersede),
            "foundation" => Ok(Self::Foundation),
            "interop" => Ok(Self::Interop),
            "disqualified" => Ok(Self::Disqualified),
            "clusters" | "cluster" => Ok(Self::Clusters),
            other => Err(format!("unknown tier filter: {other}")),
        }
    }

    pub fn matches(self, a: &DossierAudit) -> bool {
        match self {
            Self::All => true,
            Self::Tier1 => a.is_tier1,
            Self::Supersede => a.verdict == "Supersede",
            Self::Foundation => a.verdict == "Foundation",
            Self::Interop => a.verdict == "Interop",
            Self::Disqualified => a.verdict == "Disqualified",
            Self::Clusters => a.is_cluster,
        }
    }
}

fn verdict_rank(verdict: &str) -> u8 {
    match verdict {
        "Supersede" => 0,
        "Foundation" => 1,
        "Interop" => 2,
        "Disqualified" => 3,
        _ => 4,
    }
}

pub fn build_queue(
    audits: &[DossierAudit],
    tier: TierFilter,
    below: Option<u32>,
    limit: usize,
) -> Vec<&DossierAudit> {
    build_queue_filtered(audits, tier, below, false, limit)
}

pub fn build_queue_filtered(
    audits: &[DossierAudit],
    tier: TierFilter,
    below: Option<u32>,
    missing_product_depth: bool,
    limit: usize,
) -> Vec<&DossierAudit> {
    build_queue_with_filters(audits, tier, below, missing_product_depth, false, limit)
}

pub fn build_queue_with_filters(
    audits: &[DossierAudit],
    tier: TierFilter,
    below: Option<u32>,
    missing_product_depth: bool,
    missing_frameworks: bool,
    limit: usize,
) -> Vec<&DossierAudit> {
    let mut items: Vec<&DossierAudit> = audits
        .iter()
        .filter(|a| tier.matches(a))
        .filter(|a| below.is_none_or(|b| a.score < b))
        .filter(|a| {
            !missing_product_depth
                || !(a.has_release_notes && a.has_settings_schema && a.has_workflow_analysis)
        })
        .filter(|a| !missing_frameworks || a.framework_count() < 6)
        .collect();

    items.sort_by(|a, b| {
        // Prioritize Tier-1 when showing All, then shallowest score, then verdict priority.
        if tier == TierFilter::All {
            b.is_tier1
                .cmp(&a.is_tier1)
                .then_with(|| a.score.cmp(&b.score))
                .then_with(|| verdict_rank(&a.verdict).cmp(&verdict_rank(&b.verdict)))
                .then_with(|| a.slug.cmp(&b.slug))
        } else {
            a.score
                .cmp(&b.score)
                .then_with(|| verdict_rank(&a.verdict).cmp(&verdict_rank(&b.verdict)))
                .then_with(|| a.slug.cmp(&b.slug))
        }
    });

    if limit > 0 && items.len() > limit {
        items.truncate(limit);
    }
    items
}

pub fn queue_to_json(items: &[&DossierAudit]) -> String {
    let arr: Vec<JsonValue> = items
        .iter()
        .map(|a| {
            let mut obj = JsonValue::empty_object();
            obj.set("slug", JsonValue::String(a.slug.clone()));
            obj.set("path", JsonValue::String(a.path.clone()));
            obj.set("verdict", JsonValue::String(a.verdict.clone()));
            obj.set("score", JsonValue::Int(a.score as i64));
            obj.set("grade", JsonValue::String(a.grade.as_str().to_owned()));
            obj.set("tier1", JsonValue::Bool(a.is_tier1));
            obj.set("build_grade", JsonValue::Bool(a.is_build_grade()));
            obj.set("strategic_grade", JsonValue::Bool(a.is_strategic_grade()));
            obj.set(
                "framework_count",
                JsonValue::Int(a.framework_count() as i64),
            );
            obj.set("has_release_notes", JsonValue::Bool(a.has_release_notes));
            obj.set(
                "has_settings_schema",
                JsonValue::Bool(a.has_settings_schema),
            );
            obj.set(
                "has_workflow_analysis",
                JsonValue::Bool(a.has_workflow_analysis),
            );
            obj.set("has_swot", JsonValue::Bool(a.has_swot));
            obj.set("has_stride", JsonValue::Bool(a.has_stride));
            obj.set(
                "has_competitive_tco",
                JsonValue::Bool(a.has_competitive_tco),
            );
            obj.set("has_jtbd_switching", JsonValue::Bool(a.has_jtbd_switching));
            obj.set("has_fmea", JsonValue::Bool(a.has_fmea));
            obj.set("has_gtm_strategy", JsonValue::Bool(a.has_gtm_strategy));
            obj.set("lines", JsonValue::Int(a.lines as i64));
            obj.set(
                "upstream_repo",
                JsonValue::opt_string(a.upstream_repo.as_deref()),
            );
            obj.set(
                "issues",
                JsonValue::Array(
                    a.issues
                        .iter()
                        .map(|s| JsonValue::String(s.clone()))
                        .collect(),
                ),
            );
            obj
        })
        .collect();
    JsonValue::Array(arr).to_pretty_string()
}
