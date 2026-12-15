use super::{
    layout_graph, parse_ahead_behind, parse_log, parse_name_status, parse_status, ChangedFile,
    CommitStat, GraphCommit, Group,
};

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
    let output = "\x1eaaa\x1fbbb ccc\x1falice\x1f2 days ago\x1fHEAD -> main, origin/main\x1fmerge\x1fDecember 15, 2026 at 6:26 PM\x1f- one\n- two\x1f\n\n 20 files changed, 14 insertions(+), 618 deletions(-)\n\x1ebbb\x1f\x1fbob\x1f3 days ago\x1f\x1froot\x1fDecember 1, 2026 at 1:00 AM\x1f\x1f\n\n 1 file changed, 1 insertion(+)\n";
    let commits = parse_log(output);
    assert_eq!(commits.len(), 2);
    assert_eq!(commits[0].parents, ["bbb", "ccc"]);
    assert_eq!(commits[0].refs, ["HEAD -> main", "origin/main"]);
    assert_eq!(commits[0].subject, "merge");
    assert_eq!(commits[0].date, "December 15, 2026 at 6:26 PM");
    assert_eq!(commits[0].body, "- one\n- two");
    assert_eq!(
        commits[0].stat,
        Some(CommitStat {
            files: 20,
            insertions: 14,
            deletions: 618
        })
    );
    assert!(commits[1].parents.is_empty());
    assert_eq!(
        commits[1].stat,
        Some(CommitStat {
            files: 1,
            insertions: 1,
            deletions: 0
        })
    );
}

#[test]
fn name_status_keeps_the_new_path_of_renames() {
    let files = parse_name_status("M\tb.rs\nR100\told.rs\tnew.rs\nD\ta.rs\n");
    assert_eq!(
        files,
        vec![
            ('D', "a.rs".to_string()),
            ('M', "b.rs".to_string()),
            ('R', "new.rs".to_string())
        ]
    );
}

fn commit(hash: &str, parents: &[&str]) -> GraphCommit {
    GraphCommit {
        hash: hash.into(),
        parents: parents.iter().map(|parent| parent.to_string()).collect(),
        author: String::new(),
        when: String::new(),
        refs: Vec::new(),
        subject: String::new(),
        date: String::new(),
        body: String::new(),
        stat: None,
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

#[test]
fn ahead_behind_reads_both_counts() {
    assert_eq!(parse_ahead_behind("2\t5\n"), Some((2, 5)));
    assert_eq!(parse_ahead_behind(""), None);
}
