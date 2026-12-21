//! Paired liveness fixtures for the `two-halves` self-test across `STE-001..STE-008` (`V-INV-04`).

use crate::{
    DictSourceOrigin, ExternalDictPolicy, LintError, LintSeverity, SteGlossary, SteLinter,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Paired planted-positive and clean-twin prose fixture for one rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SteSelfTestFixture {
    pub rule_id: &'static str,
    pub planted_positive: &'static str,
    pub clean_twin: &'static str,
}

/// Built-in paired fixtures that test every rule `STE-001..STE-008` with zero ASD text.
pub const STE_SELF_TEST_FIXTURES: &[SteSelfTestFixture] = &[
    SteSelfTestFixture {
        rule_id: "STE-001",
        planted_positive: "Do not skip checks; don't edit the lock file.",
        clean_twin: "Do not skip checks. Do not edit the lock file.",
    },
    SteSelfTestFixture {
        rule_id: "STE-002",
        planted_positive: "We utilize the daemon for local checks.",
        clean_twin: "We use the daemon for local checks.",
    },
    SteSelfTestFixture {
        rule_id: "STE-003",
        planted_positive: "The worker is compiling the module now.",
        clean_twin: "The worker compiles the module now.",
    },
    SteSelfTestFixture {
        rule_id: "STE-004",
        planted_positive: "This long descriptive sentence adds extra words one after another until the total word count grows well beyond the twenty-five word limit set for plain prose.",
        clean_twin: "This short sentence stays under the word limit. Split long text into clear sentences.",
    },
    SteSelfTestFixture {
        rule_id: "STE-005",
        planted_positive: "1. Open the config file, inspect each field carefully, verify every digest value, save the updated output, and run all local unit checks now.",
        clean_twin: "1. Open the config file and verify each digest value.",
    },
    SteSelfTestFixture {
        rule_id: "STE-006",
        planted_positive: "Update the daemon queue buffer pool counter now.",
        clean_twin: "Update the counter for the daemon queue now.",
    },
    SteSelfTestFixture {
        rule_id: "STE-007",
        planted_positive: "The file was written by the worker.",
        clean_twin: "The worker wrote the file.",
    },
    SteSelfTestFixture {
        rule_id: "STE-008",
        planted_positive: "This tool is blazingly fast for checks.",
        clean_twin: "This tool is fast for checks.",
    },
];

/// Self-test outcome for one `STE-*` rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleSelfTestOutcome {
    pub rule_id: String,
    pub planted_positive_caught: bool,
    pub clean_twin_passed: bool,
    pub offsets_exact: bool,
    pub passed: bool,
}

/// Aggregate result that [`run_two_halves_self_test`] returns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SelfTestReport {
    pub passed: bool,
    pub inert_code: Option<String>,
    pub rules: Vec<RuleSelfTestOutcome>,
}

/// Runs paired clean-twin and planted-positive fixtures for all `STE-001..STE-008` rules.
pub fn run_two_halves_self_test<L: SteLinter>(linter: &L) -> Result<SelfTestReport, LintError> {
    let glossary = SteGlossary::default();
    let ext = ExternalDictPolicy::default();
    let mut outcomes = Vec::with_capacity(STE_SELF_TEST_FIXTURES.len());
    let mut all_passed = true;

    for fixture in STE_SELF_TEST_FIXTURES {
        let planted =
            linter.lint_document("planted.md", fixture.planted_positive, &glossary, &ext)?;
        let clean = linter.lint_document("clean.md", fixture.clean_twin, &glossary, &ext)?;

        let planted_positive_caught = planted.iter().any(|d| d.rule_id == fixture.rule_id);
        let offsets_exact = planted.iter().all(|d| {
            let (Ok(s), Ok(e)) = (usize::try_from(d.start.0), usize::try_from(d.end.0)) else {
                return false;
            };
            fixture
                .planted_positive
                .get(s..e)
                .is_some_and(|slice| slice == d.excerpt)
        });
        let clean_twin_passed = clean
            .iter()
            .all(|d| d.rule_id != fixture.rule_id && d.severity != LintSeverity::Error);

        let passed = planted_positive_caught && clean_twin_passed && offsets_exact;
        if !passed {
            all_passed = false;
        }
        outcomes.push(RuleSelfTestOutcome {
            rule_id: fixture.rule_id.to_owned(),
            planted_positive_caught,
            clean_twin_passed,
            offsets_exact,
            passed,
        });
    }

    // Confirm untrusted dictionary origins fail closed during self-test.
    let untrusted = ExternalDictPolicy {
        dict_path: Some(PathBuf::from("/tmp/untrusted-self-test.dict")),
        expected_sha256: None,
        source_origin: DictSourceOrigin::None,
    };
    let origin_rejected = matches!(
        linter.lint_document("origin.md", "Run tests.", &glossary, &untrusted),
        Err(LintError::UntrustedDictPath(_))
    );
    if !origin_rejected {
        all_passed = false;
    }

    Ok(SelfTestReport {
        passed: all_passed,
        inert_code: if all_passed {
            None
        } else {
            Some("STANDALONE_INSTRUMENT_INERT".to_owned())
        },
        rules: outcomes,
    })
}
