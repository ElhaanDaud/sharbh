//! Wave 2 Git hunk staging, revert, commit draft, and hosting permalink tests (`FF-161`).

use srx_vcs::{
    GitCommitDraft, GutterHunkKind, VcsError, build_hosting_permalink, build_hunk_stage_patch,
    build_line_stage_patch, compute_gutter_hunks, revert_hunk_in_text,
};

#[test]
fn gutter_hunks_stage_patch_line_patch_and_revert() -> Result<(), VcsError> {
    let base = "a\nb\nc\nd\n";
    let working = "a\nB1\nB2\nc\nd\ne\n";
    let hunks = compute_gutter_hunks(base, working);
    assert_eq!(hunks.len(), 2);
    assert_eq!(hunks[0].kind, GutterHunkKind::Modified);
    assert_eq!(hunks[1].kind, GutterHunkKind::Added);

    let full_patch = build_hunk_stage_patch("src/main.rs", &hunks[0])?;
    assert!(full_patch.contains("@@ -2,1 +2,2 @@"));
    assert!(full_patch.contains("-b\n+B1\n+B2\n"));

    let partial = build_line_stage_patch("src/main.rs", &hunks[0], &[2])?;
    assert!(partial.contains("@@ -2,1 +2,1 @@"));
    assert!(partial.contains("+B1\n"));
    assert!(!partial.contains("+B2\n"));

    let reverted = revert_hunk_in_text(working, &hunks[0])?;
    assert_eq!(reverted, "a\nb\nc\nd\ne\n");

    assert!(build_hunk_stage_patch("../secret", &hunks[0]).is_err());
    assert!(build_hunk_stage_patch("/abs/path.rs", &hunks[0]).is_err());
    Ok(())
}

#[test]
fn commit_draft_defaults_ssh_signed_and_validates() {
    let mut draft = GitCommitDraft::default();
    assert!(draft.sign_ssh);
    assert!(draft.validate().is_err());

    draft.subject = "feat: add hunk stage".to_owned();
    assert!(draft.validate().is_ok());

    draft.subject = "bad\u{202E}subject".to_owned();
    assert!(draft.validate().is_err());
}

#[test]
fn hosting_permalinks_cover_five_providers_and_reject_unsafe_urls() -> Result<(), VcsError> {
    let rev = "abcdef123456";
    assert_eq!(
        build_hosting_permalink(
            "git@github.com:org/repo.git",
            rev,
            "src/lib.rs",
            Some((10, 15))
        )?,
        "https://github.com/org/repo/blob/abcdef123456/src/lib.rs#L10-L15"
    );
    assert_eq!(
        build_hosting_permalink(
            "ssh://git@gitlab.com/org/repo.git",
            rev,
            "src/lib.rs",
            Some((4, 4))
        )?,
        "https://gitlab.com/org/repo/-/blob/abcdef123456/src/lib.rs#L4"
    );
    assert_eq!(
        build_hosting_permalink(
            "https://codeberg.org/org/repo.git",
            rev,
            "src/lib.rs",
            Some((1, 3))
        )?,
        "https://codeberg.org/org/repo/src/commit/abcdef123456/src/lib.rs#L1-L3"
    );
    assert_eq!(
        build_hosting_permalink(
            "https://bitbucket.org/org/repo.git",
            rev,
            "src/lib.rs",
            Some((2, 5))
        )?,
        "https://bitbucket.org/org/repo/src/abcdef123456/src/lib.rs#lines-2:5"
    );
    assert_eq!(
        build_hosting_permalink(
            "https://git.sr.ht/~user/repo",
            rev,
            "src/lib.rs",
            Some((9, 9))
        )?,
        "https://git.sr.ht/~user/repo/tree/abcdef123456/item/src/lib.rs#L9"
    );

    assert!(
        build_hosting_permalink(
            "https://user:pass@github.com/org/repo.git",
            rev,
            "a.rs",
            None
        )
        .is_err()
    );
    assert!(build_hosting_permalink("http://github.com/org/repo.git", rev, "a.rs", None).is_err());
    assert!(
        build_hosting_permalink("https://github.com/org/repo.git", rev, "../a.rs", None).is_err()
    );
    Ok(())
}

#[test]
fn hunk_patch_revert_and_permalink_deep_hardening() {
    use srx_vcs::GutterDiffHunk;

    let valid = GutterDiffHunk {
        old_start: 1,
        old_count: 1,
        new_start: 1,
        new_count: 1,
        kind: GutterHunkKind::Modified,
        old_lines: vec!["old".to_owned()],
        new_lines: vec!["new".to_owned()],
    };
    for bad_path in [".git/hooks/pre-commit", "-flag", "a:stream", "foo."] {
        assert!(
            build_hunk_stage_patch(bad_path, &valid).is_err(),
            "expected path rejection for {bad_path}"
        );
        assert!(build_line_stage_patch(bad_path, &valid, &[1]).is_err());
    }

    let injected = GutterDiffHunk {
        old_start: 1,
        old_count: 1,
        new_start: 1,
        new_count: 1,
        kind: GutterHunkKind::Modified,
        old_lines: vec!["a\n+++ b/evil".to_owned()],
        new_lines: vec!["b\r".to_owned()],
    };
    assert!(build_hunk_stage_patch("src/lib.rs", &injected).is_err());
    assert!(build_line_stage_patch("src/lib.rs", &injected, &[1]).is_err());

    let mismatch = GutterDiffHunk {
        old_count: 2,
        ..valid.clone()
    };
    assert!(build_hunk_stage_patch("src/lib.rs", &mismatch).is_err());

    let empty = GutterDiffHunk {
        old_start: 0,
        old_count: 0,
        new_start: 0,
        new_count: 0,
        kind: GutterHunkKind::Added,
        old_lines: Vec::new(),
        new_lines: Vec::new(),
    };
    assert!(build_hunk_stage_patch("src/lib.rs", &empty).is_err());

    // revert_hunk_in_text rejects stale buffer mismatch and new_start == 0 with non-empty new_count.
    assert!(revert_hunk_in_text("different\n", &valid).is_err());
    let zero_start = GutterDiffHunk {
        new_start: 0,
        ..valid
    };
    assert!(revert_hunk_in_text("new\n", &zero_start).is_err());

    for (remote, rev, path) in [
        (
            "https://github.com/org/repo.git",
            "main/../../settings",
            "a.rs",
        ),
        ("https://localhost/org/repo.git", "main", "a.rs"),
        ("https://127.0.0.1/org/repo.git", "main", "a.rs"),
        ("https://169.254.169.254/org/repo.git", "main", "a.rs"),
        ("git@evil@github.com:org/repo.git", "main", "a.rs"),
        ("https://github.com\\evil/org/repo.git", "main", "a.rs"),
        ("https://github.com/org%2fevil/repo.git", "main", "a.rs"),
        ("https://github.com/org/repo.git", "main\u{200B}", "a.rs"),
        ("https://github.com/org/repo.git", "main", "a\u{E0001}.rs"),
    ] {
        assert!(
            build_hosting_permalink(remote, rev, path, None).is_err(),
            "expected permalink rejection for ({remote:?}, {rev:?}, {path:?})"
        );
    }
}
