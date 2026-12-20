//! Deterministic bounded stopping rule (`research_stop/v1`), inspired by Trinity.

use crate::json::JsonValue;
use std::collections::BTreeMap;

pub const EVALUATOR_VERSION: &str = "research_stop/v1";
pub const DEFAULT_MIN_QUERIES: usize = 3;
pub const DEFAULT_MAX_QUERIES: usize = 25;
pub const DEFAULT_MAX_CITATION_HOPS: usize = 1;
pub const DEFAULT_WINDOW_K: usize = 2;
pub const DEFAULT_MARGINAL_YIELD_THRESHOLD: f64 = 0.10;
pub const DEFERRED_STOP_REASONS: &[&str] = &["anti-bot-deferred", "rate-limited"];

#[derive(Debug, Clone, PartialEq)]
pub struct StoppingRuleConfig {
    pub min_queries: usize,
    pub max_queries: usize,
    pub max_citation_hops: usize,
    pub window_k: usize,
    pub marginal_yield_threshold: f64,
    pub scoped_axes: Vec<String>,
}

impl Default for StoppingRuleConfig {
    fn default() -> Self {
        Self {
            min_queries: DEFAULT_MIN_QUERIES,
            max_queries: DEFAULT_MAX_QUERIES,
            max_citation_hops: DEFAULT_MAX_CITATION_HOPS,
            window_k: DEFAULT_WINDOW_K,
            marginal_yield_threshold: DEFAULT_MARGINAL_YIELD_THRESHOLD,
            scoped_axes: vec![
                "foundational".to_owned(),
                "recent".to_owned(),
                "threat".to_owned(),
            ],
        }
    }
}

impl StoppingRuleConfig {
    pub fn validate(&self) -> Result<(), String> {
        if self.min_queries < 1 {
            return Err("min_queries must be >= 1".to_owned());
        }
        if self.max_queries < self.min_queries {
            return Err("max_queries must be >= min_queries".to_owned());
        }
        if self.window_k < 1 {
            return Err("window_k must be >= 1".to_owned());
        }
        if !(0.0..=1.0).contains(&self.marginal_yield_threshold) {
            return Err("marginal_yield_threshold must be in [0.0, 1.0]".to_owned());
        }
        if self.scoped_axes.is_empty() || self.scoped_axes.iter().any(|a| a.trim().is_empty()) {
            return Err("scoped_axes must contain non-empty axis names".to_owned());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatchObservation {
    pub candidates_evaluated: u64,
    pub novel_claims_admitted: u64,
}

impl BatchObservation {
    pub fn validate(self) -> Result<(), String> {
        if self.novel_claims_admitted > self.candidates_evaluated {
            return Err("novel_claims_admitted cannot exceed candidates_evaluated".to_owned());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct StoppingDecision {
    pub exhaustion: &'static str,
    pub stop_reason: Option<String>,
    pub observed_marginal_yield: f64,
    pub should_stop: bool,
    pub axis_coverage: BTreeMap<String, u64>,
    pub config: StoppingRuleConfig,
}

impl StoppingDecision {
    pub fn to_json(&self) -> JsonValue {
        let mut obj = JsonValue::empty_object();
        obj.set(
            "evaluator_version",
            JsonValue::String(EVALUATOR_VERSION.to_owned()),
        );
        obj.set("exhaustion", JsonValue::String(self.exhaustion.to_owned()));
        obj.set("should_stop", JsonValue::Bool(self.should_stop));
        obj.set(
            "min_queries",
            JsonValue::Int(self.config.min_queries as i64),
        );
        obj.set(
            "max_queries",
            JsonValue::Int(self.config.max_queries as i64),
        );
        obj.set(
            "max_citation_hops",
            JsonValue::Int(self.config.max_citation_hops as i64),
        );
        obj.set("window_k", JsonValue::Int(self.config.window_k as i64));
        obj.set(
            "marginal_yield_threshold",
            JsonValue::Number(self.config.marginal_yield_threshold),
        );
        obj.set(
            "observed_marginal_yield",
            JsonValue::Number(self.observed_marginal_yield),
        );
        let mut cov = JsonValue::empty_object();
        for (k, v) in &self.axis_coverage {
            cov.set(k, JsonValue::Int(*v as i64));
        }
        obj.set("axis_coverage", cov);
        obj.set(
            "stop_reason",
            JsonValue::opt_string(self.stop_reason.as_deref()),
        );
        obj
    }
}

/// Compute novel claims admitted per candidate evaluated across the last `window_k` batches.
pub fn compute_marginal_yield(batches: &[BatchObservation], window_k: usize) -> f64 {
    if window_k == 0 || batches.is_empty() {
        return 0.0;
    }
    let start = batches.len().saturating_sub(window_k);
    let slice = &batches[start..];
    let evaluated: u64 = slice.iter().map(|b| b.candidates_evaluated).sum();
    if evaluated == 0 {
        return 0.0;
    }
    let admitted: u64 = slice.iter().map(|b| b.novel_claims_admitted).sum();
    let ratio = (admitted as f64 / evaluated as f64).clamp(0.0, 1.0);
    (ratio * 1_000_000.0).round() / 1_000_000.0
}

pub fn evaluate_stopping_rule(
    batches: &[BatchObservation],
    axis_coverage_input: &BTreeMap<String, u64>,
    config: &StoppingRuleConfig,
    deferred_reason: Option<&str>,
    substrate_exhausted: bool,
) -> Result<StoppingDecision, String> {
    config.validate()?;
    for batch in batches {
        batch.validate()?;
    }

    let mut coverage = BTreeMap::new();
    for axis in &config.scoped_axes {
        coverage.insert(axis.clone(), 0);
    }
    for (k, v) in axis_coverage_input {
        coverage.insert(k.clone(), *v);
    }
    let all_axes_covered = config
        .scoped_axes
        .iter()
        .all(|axis| coverage.get(axis).copied().unwrap_or(0) >= 1);
    let queries_run = batches.len();
    let observed = compute_marginal_yield(batches, config.window_k);

    let mut exhaustion = "unexhausted";
    let mut stop_reason: Option<String> = None;
    let mut should_stop = false;

    if let Some(reason) = deferred_reason {
        if !DEFERRED_STOP_REASONS.contains(&reason) {
            return Err(format!("unsupported deferred_reason `{reason}`"));
        }
        stop_reason = Some(reason.to_owned());
        should_stop = true;
    } else if queries_run >= config.max_queries {
        exhaustion = if all_axes_covered {
            "saturated-by-rule"
        } else {
            "unexhausted"
        };
        stop_reason = Some("max_queries_reached".to_owned());
        should_stop = true;
    } else if queries_run >= config.min_queries
        && queries_run >= config.window_k
        && all_axes_covered
        && observed < config.marginal_yield_threshold
    {
        exhaustion = "saturated-by-rule";
        stop_reason = Some("marginal_yield_below_threshold".to_owned());
        should_stop = true;
    } else if substrate_exhausted && queries_run >= config.min_queries && all_axes_covered {
        exhaustion = "exhausted";
        stop_reason = None;
        should_stop = true;
    }

    Ok(StoppingDecision {
        exhaustion,
        stop_reason,
        observed_marginal_yield: observed,
        should_stop,
        axis_coverage: coverage,
        config: config.clone(),
    })
}
