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
