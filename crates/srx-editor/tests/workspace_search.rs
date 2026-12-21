//! Integration tests for `GlobPattern`, `GlobFilterSet`, `GitIgnoreRules`, binary sniffing,
//! bounded previews, and two-pass `WorkspaceSearch` (`FF-043`).

use srx_editor::{
    BINARY_SNIFF_BYTES, GitIgnoreRules, GlobFilterSet, GlobPattern, MAX_SEARCH_PREVIEW_BYTES,
    RopeBuffer, SearchQuery, WorkspaceCandidate, WorkspaceEntry, WorkspaceFileRead,
    WorkspaceSearchConfig, WorkspaceSearchError, WorkspaceSearchSource, WorkspaceWalkResult,
    is_likely_binary, search_buffer, search_workspace_entries, search_workspace_source,
};

#[test]
fn glob_double_star_slash_and_negation_semantics() {
    assert!(GlobPattern::new("crates/**/src/*.rs").matches("crates/src/lib.rs"));
    assert!(GlobPattern::new("crates/**/src/*.rs").matches("crates/a/b/src/lib.rs"));
    assert!(!GlobPattern::new("foo**/bar").matches("foobar"));
    assert!(GlobPattern::new("foo**/bar").matches("foo/bar"));
    assert!(GlobPattern::new("foo**/bar").matches("foo/x/y/bar"));

    let neg = GlobPattern::new("!*.lock");
    assert!(neg.is_negated());
    assert!(neg.matches_raw("Cargo.lock"));
    assert!(!neg.matches("Cargo.lock"));
    assert!(neg.matches("src/lib.rs"));

    let filters = GlobFilterSet::from_patterns(&["*.rs", "!*_test.rs"]);
    assert!(filters.allows("src/main.rs"));
    assert!(!filters.allows("src/foo_test.rs"));
    assert!(!filters.allows("README.md"));
}

#[test]
fn gitignore_ordered_rules_anchoring_escaping_and_dir_only() {
    let mut gi = GitIgnoreRules::new();
    gi.add_gitignore(
        "",
        "\u{FEFF}# comment\r\n*.log\r\n!important.log\r\nbuild/\r\n/root.txt\r\n\\#hash\r\n",
    );
    gi.add_gitignore("sub", "local.tmp\n");

    assert!(gi.is_ignored("debug.log", false));
    assert!(!gi.is_ignored("important.log", false));
    assert!(gi.is_ignored("build", true));
    assert!(gi.is_ignored("build/out.o", false));
    assert!(gi.is_ignored("root.txt", false));
    assert!(!gi.is_ignored("nested/root.txt", false));
    assert!(gi.is_ignored("#hash", false));
    assert!(gi.is_ignored("sub/local.tmp", false));
    assert!(!gi.is_ignored("sub2/local.tmp", false));
}

#[test]
fn preview_is_bounded_and_binary_sniff_detects_nul() {
    let huge_line = format!("{}NEEDLE{}", "x".repeat(500_000), "y".repeat(500_000));
    let buf = RopeBuffer::from_str(&huge_line);
    let hits =
        search_buffer(&buf, &SearchQuery::literal("NEEDLE")).unwrap_or_else(|e| panic!("s: {e}"));
    assert_eq!(hits.len(), 1);
    assert!(hits[0].preview.len() <= MAX_SEARCH_PREVIEW_BYTES);
    assert!(hits[0].preview.contains("NEEDLE"));

    assert!(!is_likely_binary(b""));
    assert!(!is_likely_binary(b"plain utf8 text"));
    assert!(is_likely_binary(b"abc\0def"));

    let mut late_nul = vec![b'a'; BINARY_SNIFF_BYTES + 16];
    late_nul[BINARY_SNIFF_BYTES + 5] = 0;
    assert!(!is_likely_binary(&late_nul));
}

#[test]
fn workspace_search_filters_deterministic_parallel_and_caps() {
    let entries = [
        WorkspaceEntry {
            rel_path: "src/b.rs",
            bytes: b"fn beta() {}\n// target here\n",
        },
        WorkspaceEntry {
            rel_path: "src/a.rs",
            bytes: b"// target one\nlet target = 2;\n",
        },
        WorkspaceEntry {
            rel_path: ".git/config",
            bytes: b"target\n",
        },
        WorkspaceEntry {
            rel_path: ".hidden/file.rs",
            bytes: b"target\n",
        },
        WorkspaceEntry {
            rel_path: "ignored.log",
            bytes: b"target\n",
        },
        WorkspaceEntry {
            rel_path: "bin.rs",
            bytes: b"target\0binary",
        },
        WorkspaceEntry {
            rel_path: "bad_utf8.rs",
            bytes: &[0xFF, 0xFE, b't'],
        },
        WorkspaceEntry {
            rel_path: "src/skip_me.rs",
            bytes: b"target\n",
        },
    ];
    let gitignores = [("", "*.log\n")];

    let mut cfg1 = WorkspaceSearchConfig {
        query: SearchQuery::literal("target"),
        filters: GlobFilterSet::from_patterns(&["*.rs", "!*skip_me.rs"]),
        max_concurrency: 1,
        ..WorkspaceSearchConfig::default()
    };
    let r1 = search_workspace_entries(&entries, &gitignores, &cfg1);
    cfg1.max_concurrency = 4;
    let r4 = search_workspace_entries(&entries, &gitignores, &cfg1);

    assert_eq!(r1.matches, r4.matches);
    assert_eq!(r1.matches.len(), 3);
    assert_eq!(r1.matches[0].rel_path, "src/a.rs");
    assert_eq!(r1.matches[0].line, 1);
    assert_eq!(r1.matches[1].rel_path, "src/a.rs");
    assert_eq!(r1.matches[1].line, 2);
    assert_eq!(r1.matches[2].rel_path, "src/b.rs");
    assert_eq!(r1.stats.skipped_binary, 1);
    assert_eq!(r1.stats.skipped_non_utf8, 1);
    assert_eq!(r1.stats.skipped_gitignore, 1);
    assert_eq!(r1.stats.skipped_hidden, 2);

    // Source adapter enforces symlink, non-regular, oversize, and max_total_bytes caps.
    struct FakeSource;
    impl WorkspaceSearchSource for FakeSource {
        fn walk_candidates(
            &self,
            _max_files: usize,
        ) -> Result<WorkspaceWalkResult, WorkspaceSearchError> {
            Ok(WorkspaceWalkResult {
                candidates: vec![
                    WorkspaceCandidate {
                        rel_path: "a.rs".into(),
                        size_bytes: 10,
                        is_symlink: false,
                    },
                    WorkspaceCandidate {
                        rel_path: "sym.rs".into(),
                        size_bytes: 10,
                        is_symlink: true,
                    },
                    WorkspaceCandidate {
                        rel_path: "fifo.rs".into(),
                        size_bytes: 10,
                        is_symlink: false,
                    },
                    WorkspaceCandidate {
                        rel_path: "big.rs".into(),
                        size_bytes: 100,
                        is_symlink: false,
                    },
                ],
                gitignore_files: Vec::new(),
                skipped_symlinks: 0,
                truncated_files: false,
            })
        }

        fn read_file_capped(&self, rel_path: &str, _max_bytes: u64) -> WorkspaceFileRead {
            match rel_path {
                "a.rs" => WorkspaceFileRead::Bytes(b"hit here!!".to_vec()),
                "fifo.rs" => WorkspaceFileRead::SkippedNonRegular,
                _ => WorkspaceFileRead::NotFoundOrDenied,
            }
        }
    }

    let cfg_cap = WorkspaceSearchConfig {
        query: SearchQuery::literal("hit"),
        max_file_bytes: 50,
        max_total_bytes: 20,
        max_concurrency: 4,
        ..WorkspaceSearchConfig::default()
    };
    let report =
        search_workspace_source(&FakeSource, &cfg_cap).unwrap_or_else(|e| panic!("src: {e}"));
    assert_eq!(report.matches.len(), 1);
    assert_eq!(report.stats.skipped_symlinks, 1);
    assert_eq!(report.stats.skipped_non_regular, 1);
    assert_eq!(report.stats.skipped_oversize, 1);
    assert!(report.stats.bytes_read <= 20);

    // Strict max_total_bytes stops before reading a second 10-byte file.
    let two_files = [
        WorkspaceEntry {
            rel_path: "1.rs",
            bytes: b"hit 123456",
        },
        WorkspaceEntry {
            rel_path: "2.rs",
            bytes: b"hit 123456",
        },
    ];
    let strict_cfg = WorkspaceSearchConfig {
        query: SearchQuery::literal("hit"),
        max_total_bytes: 12,
        max_concurrency: 1,
        ..WorkspaceSearchConfig::default()
    };
    let strict = search_workspace_entries(&two_files, &[], &strict_cfg);
    assert_eq!(strict.matches.len(), 1);
    assert!(strict.stats.truncated);
    assert!(strict.stats.bytes_read <= 12);
}

#[test]
fn wave2_gitignore_escapes_base_dir_leading_slash_and_submodule_git() {
    let mut gi = GitIgnoreRules::new();
    gi.add_gitignore("./", "foo\\*bar\nfoo\\?q\nspace\\ \n");
    assert!(gi.is_ignored("foo*bar", false));
    assert!(!gi.is_ignored("fooxxxbar", false));
    assert!(gi.is_ignored("foo?q", false));
    assert!(!gi.is_ignored("fooxq", false));
    assert!(gi.is_ignored("space ", false));
    assert!(!gi.is_ignored("space", false));

    // Empty negated character class `[!]` fails closed as literal.
    assert!(!GlobPattern::new("[!]").matches("a"));

    // Leading `/` entry paths work cleanly in InMemoryWorkspaceSource and sub/.git is skipped.
    let entries = [
        WorkspaceEntry {
            rel_path: "/src/hit.rs",
            bytes: b"needle here\n",
        },
        WorkspaceEntry {
            rel_path: "sub/.git",
            bytes: b"needle here\n",
        },
        WorkspaceEntry {
            rel_path: "bin.rs",
            bytes: b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        },
    ];
    let cfg = WorkspaceSearchConfig {
        query: SearchQuery::literal("needle"),
        include_hidden: true,
        max_total_bytes: 16,
        max_concurrency: 1,
        ..WorkspaceSearchConfig::default()
    };
    let report = search_workspace_entries(&entries, &[], &cfg);
    assert_eq!(report.matches.len(), 1);
    assert_eq!(report.matches[0].rel_path, "src/hit.rs");
    assert_eq!(report.stats.skipped_binary, 1);
    assert_eq!(report.stats.skipped_hidden, 1);
    assert_eq!(report.stats.bytes_read, 12);
}
