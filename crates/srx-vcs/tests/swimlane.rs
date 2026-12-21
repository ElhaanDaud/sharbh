//! Unit tests for SCM swimlane graph and interactive 3-way merge view (`FF-046`).

use srx_vcs::{
    ConflictChoice, MergeViewError, SwimlaneCommit, SwimlaneEdgeKind, SwimlaneGraph,
    ThreeWayMergeView,
};

#[test]
fn swimlane_graph_assigns_lanes_and_disables_hooks() {
    let commits = vec![
        SwimlaneCommit {
            oid: "c4".to_owned(),
            parents: vec!["c3".to_owned(), "c2".to_owned()],
            branch_labels: vec!["main".to_owned()],
            summary: "merge feat".to_owned(),
            author: "dev".to_owned(),
            timestamp_secs: 4,
        },
        SwimlaneCommit {
            oid: "c3".to_owned(),
            parents: vec!["c1".to_owned()],
            branch_labels: vec![],
            summary: "main work".to_owned(),
            author: "dev".to_owned(),
            timestamp_secs: 3,
        },
        SwimlaneCommit {
            oid: "c2".to_owned(),
            parents: vec!["c1".to_owned()],
            branch_labels: vec!["feat".to_owned()],
            summary: "feat work".to_owned(),
            author: "dev".to_owned(),
            timestamp_secs: 2,
        },
        SwimlaneCommit {
            oid: "c1".to_owned(),
            parents: vec![],
            branch_labels: vec![],
            summary: "init".to_owned(),
            author: "dev".to_owned(),
            timestamp_secs: 1,
        },
    ];
    let graph = SwimlaneGraph::build(&commits);
    assert!(graph.hooks_disabled);
    assert_eq!(graph.rows.len(), 4);
    assert!(graph.max_lanes >= 2);
    assert!(
        graph.rows[0]
            .edges
            .iter()
            .any(|e| e.kind == SwimlaneEdgeKind::BranchOut)
    );
    assert_eq!(graph.rows[3].lane, 0);
}

#[test]
fn three_way_merge_view_fails_closed_until_resolved() {
    let base = "alpha\nbeta\ngamma\n";
    let ours = "alpha\nbeta-ours\ngamma\n";
    let theirs = "alpha\nbeta-theirs\ngamma\n";

    let mut view = ThreeWayMergeView::compute(base, ours, theirs);
    assert_eq!(view.unresolved_conflicts(), 1);
    assert!(matches!(
        view.finalize(),
        Err(MergeViewError::UnresolvedConflicts { remaining: 1 })
    ));

    view.resolve(0, ConflictChoice::Both)
        .unwrap_or_else(|e| panic!("resolve failed: {e}"));
    assert_eq!(view.unresolved_conflicts(), 0);
    let merged = view
        .finalize()
        .unwrap_or_else(|e| panic!("finalize failed: {e}"));
    assert_eq!(merged, "alpha\nbeta-ours\nbeta-theirs\ngamma");

    let auto = ThreeWayMergeView::compute("a\nb\n", "a-o\nb\n", "a\nb-t\n");
    assert_eq!(auto.unresolved_conflicts(), 0);
    assert_eq!(
        auto.finalize()
            .unwrap_or_else(|e| panic!("auto failed: {e}")),
        "a-o\nb-t"
    );
}
