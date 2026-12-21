use srx_ui::WorkspaceWorkbenchState;
use srx_ui::workspace::MAX_WORKSPACE_SEARCH_MATCHES;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static DIR_SEQ: AtomicU64 = AtomicU64::new(1);

fn temp_workspace(label: &str) -> PathBuf {
    let seq = DIR_SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("srx-ui-ws-{label}-{}-{seq}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {}: {e}", dir.display()));
    dir
}

#[test]
fn workspace_search_finds_matches_and_respects_case_and_exclusions() {
    let dir = temp_workspace("filters");
    fs::create_dir_all(dir.join("src")).unwrap_or_else(|e| panic!("mkdir src: {e}"));
    fs::create_dir_all(dir.join("ignored")).unwrap_or_else(|e| panic!("mkdir ignored: {e}"));
    fs::create_dir_all(dir.join(".srx")).unwrap_or_else(|e| panic!("mkdir .srx: {e}"));
    fs::create_dir_all(dir.join(".git")).unwrap_or_else(|e| panic!("mkdir .git: {e}"));

    fs::write(dir.join(".gitignore"), "ignored/\n").unwrap_or_else(|e| panic!("gitignore: {e}"));
    fs::write(
        dir.join("src/alpha.rs"),
        "line 1\nlet x = \"TokenOne\";\nline 3\n",
    )
    .unwrap_or_else(|e| panic!("alpha: {e}"));
    fs::write(dir.join("src/beta.rs"), "tokenone appears here\n")
        .unwrap_or_else(|e| panic!("beta: {e}"));
    fs::write(dir.join("ignored/skip.rs"), "tokenone ignored\n")
        .unwrap_or_else(|e| panic!("skip: {e}"));
    fs::write(dir.join(".env"), "API_KEY=tokenone\n").unwrap_or_else(|e| panic!("env: {e}"));
    fs::write(dir.join(".env.local"), "SECRET=tokenone\n")
        .unwrap_or_else(|e| panic!("env.local: {e}"));
    fs::write(dir.join(".srx/state.toml"), "tokenone = true\n")
        .unwrap_or_else(|e| panic!("srx: {e}"));
    fs::write(dir.join(".git/config"), "tokenone = true\n").unwrap_or_else(|e| panic!("git: {e}"));
    fs::write(dir.join("src/bin.dat"), b"tokenone\0\x01\x02")
        .unwrap_or_else(|e| panic!("bin: {e}"));

    #[cfg(unix)]
    {
        let outside = temp_workspace("outside");
        fs::write(outside.join("leak.rs"), "tokenone outside\n")
            .unwrap_or_else(|e| panic!("outside: {e}"));
        let _ = std::os::unix::fs::symlink(outside.join("leak.rs"), dir.join("src/link.rs"));
    }

    let mut state = WorkspaceWorkbenchState::new(Some(dir.clone()));
    state.workspace_search_query = "tokenone".to_owned();
    let count = state
        .search_workspace()
        .unwrap_or_else(|e| panic!("search: {e}"));
    assert_eq!(count, 2);
    assert_eq!(state.workspace_search_matches[0].rel_path, "src/alpha.rs");
    assert_eq!(state.workspace_search_matches[0].line, 2);
    assert!(
        state.workspace_search_matches[0]
            .preview
            .contains("TokenOne")
    );
    assert_eq!(state.workspace_search_matches[1].rel_path, "src/beta.rs");
    assert_eq!(state.workspace_search_matches[1].line, 1);

    state.workspace_search_case_sensitive = true;
    let exact = state
        .search_workspace()
        .unwrap_or_else(|e| panic!("case search: {e}"));
    assert_eq!(exact, 1);
    assert_eq!(state.workspace_search_matches[0].rel_path, "src/beta.rs");

    state.workspace_search_query.clear();
    assert_eq!(state.search_workspace(), Ok(0));
    assert!(state.workspace_search_matches.is_empty());
    assert!(!state.workspace_search_truncated);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn workspace_search_enforces_match_cap() {
    let dir = temp_workspace("cap");
    for f_idx in 0..12 {
        let mut content = String::new();
        for l_idx in 0..30 {
            content.push_str(&format!("needle file {f_idx} line {l_idx}\n"));
        }
        fs::write(dir.join(format!("f{f_idx:02}.txt")), content)
            .unwrap_or_else(|e| panic!("write: {e}"));
    }

    let mut state = WorkspaceWorkbenchState::new(Some(dir.clone()));
    state.workspace_search_query = "needle".to_owned();
    let count = state
        .search_workspace()
        .unwrap_or_else(|e| panic!("search cap: {e}"));
    assert_eq!(count, MAX_WORKSPACE_SEARCH_MATCHES);
    assert!(state.workspace_search_truncated);

    state.clear_workspace_search();
    assert!(state.workspace_search_query.is_empty());
    assert!(state.workspace_search_matches.is_empty());
    assert!(!state.workspace_search_truncated);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn jump_to_next_doc_match_cycles_and_scrolls() {
    let dir = temp_workspace("jump");
    let mut text = String::new();
    for line_no in 1..=100 {
        if line_no == 5 || line_no == 60 || line_no == 95 {
            text.push_str(&format!("hit line {line_no}\n"));
        } else {
            text.push_str(&format!("filler {line_no}\n"));
        }
    }
    fs::write(dir.join("long.rs"), text).unwrap_or_else(|e| panic!("write long.rs: {e}"));

    let mut state = WorkspaceWorkbenchState::new(Some(dir.clone()));
    state
        .open_file("long.rs")
        .unwrap_or_else(|e| panic!("open long.rs: {e}"));
    let doc = state
        .active_doc
        .as_mut()
        .unwrap_or_else(|| panic!("active doc missing"));
    assert_eq!(doc.search("hit line"), 3);

    assert_eq!(state.jump_to_next_doc_match(), Some(4));
    assert_eq!(state.editor_scroll_line, 0);

    assert_eq!(state.jump_to_next_doc_match(), Some(59));
    assert_eq!(state.editor_scroll_line, 39);

    assert_eq!(state.jump_to_next_doc_match(), Some(94));
    assert_eq!(state.editor_scroll_line, 74);

    // Wraps back to the first match.
    assert_eq!(state.jump_to_next_doc_match(), Some(4));

    let _ = fs::remove_dir_all(&dir);
}
