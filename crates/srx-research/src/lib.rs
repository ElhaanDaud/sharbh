pub mod check;
pub mod fetch;
pub mod json;
pub mod model;
pub mod policy;
pub mod query;
pub mod render;
pub mod sha256;
pub mod stopping;
pub mod yaml;

pub use check::{
    CoverageCheckOptions, CoverageReport, DomainCoverage, ResearchCheckOptions, Violation,
    audit_repo_citations, audit_repo_coverage, audit_repo_coverage_with_options, check_repo,
    check_repo_with_options, read_version,
};
pub use fetch::{FetchOutcome, fetch_paper, read_bounded_utf8_file, sanitize_terminal_text};
pub use model::{
    CATALOG_REL_PATH, Catalog, ClaimCard, PaperRecord, RECEIPTS_REL_PATH, RejectedRecord,
    SweptWindow, today_utc,
};
pub use policy::{DueStatus, check_ledger_due};
pub use query::{
    query_arxiv, query_openalex, resolve_arxiv_ids, resolve_crossref_doi, resolve_rfc,
};
pub use render::{render_all, write_rendered_views};
pub use stopping::{
    BatchObservation, StoppingDecision, StoppingRuleConfig, evaluate_stopping_rule,
};
