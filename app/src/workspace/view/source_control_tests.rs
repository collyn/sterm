use super::{layout_graph, parse_log, parse_status, ChangedFile, GraphCommit, Group};

#[test]
fn status_splits_staged_and_unstaged() {
    let files = parse_status("M  staged.rs\0 M edited.rs\0MM both.rs\0?? new.rs\0");
    assert_eq!(files.len(), 4);
    assert!(files[0].is_staged() && !files[0].is_unstaged());
    assert!(!files[1].is_staged() && files[1].is_unstaged());
    assert!(files[2].is_staged() && files[2].is_unstaged());
    assert!(!files[3].is_staged() && files[3].is_unstaged());
    assert_eq!(files[3].letter(Group::Changes), 'U');
    assert_eq!(files[2].letter(Group::Staged), 'M');
}

#[test]
fn status_rename_skips_the_original_path() {
    let files = parse_status("R  new.rs\0old.rs\0 M other.rs\0");
    assert_eq!(
        files,
        vec![
            ChangedFile {
                path: "new.rs".into(),
                index: 'R',
                worktree: ' '
            },
            ChangedFile {
                path: "other.rs".into(),
                index: ' ',
                worktree: 'M'
            },
        ]
    );
}

#[test]
fn log_records_are_parsed() {
    let output = "aaa\x1fbbb ccc\x1falice\x1f2 days ago\x1fHEAD -> main, origin/main\x1fmerge\x1e\nbbb\x1f\x1fbob\x1f3 days ago\x1f\x1froot\x1e";
    let commits = parse_log(output);
    assert_eq!(commits.len(), 2);
    assert_eq!(commits[0].parents, ["bbb", "ccc"]);
    assert_eq!(commits[0].refs, ["HEAD -> main", "origin/main"]);
    assert_eq!(commits[0].subject, "merge");
    assert!(commits[1].parents.is_empty());
}

fn commit(hash: &str, parents: &[&str]) -> GraphCommit {
    GraphCommit {
        hash: hash.into(),
        parents: parents.iter().map(|parent| parent.to_string()).collect(),
        author: String::new(),
        when: String::new(),
        refs: Vec::new(),
        subject: String::new(),
    }
}

#[test]
fn linear_history_stays_in_one_lane() {
    let rows = layout_graph(&[commit("c", &["b"]), commit("b", &["a"]), commit("a", &[])]);
    assert!(rows.iter().all(|row| row.lane == 0));
    assert_eq!(rows[0].above, [false]);
    assert_eq!(rows[0].below, [true]);
    assert_eq!(rows[2].below, Vec::<bool>::new());
}

#[test]
fn merge_opens_a_second_lane_that_closes_at_the_fork() {
    // m merges b (second parent) into a-line; both b and a descend from root r.
    let rows = layout_graph(&[
        commit("m", &["a", "b"]),
        commit("b", &["r"]),
        commit("a", &["r"]),
        commit("r", &[]),
    ]);
    assert_eq!(rows[0].below, [true, true]);
    assert_eq!(rows[1].lane, 1);
    assert_eq!(rows[2].lane, 0);
    // r is waited for by both lanes and ends them both.
    assert_eq!(rows[3].lane, 0);
    assert_eq!(rows[3].above, [true, true]);
    assert!(rows[3].below.iter().all(|open| !open));
}
