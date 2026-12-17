use super::*;

fn apply(text: &str, edit: &LineEdit) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out: String = chars[..edit.range.start].iter().collect();
    out.push_str(&edit.text);
    out.extend(chars[edit.range.end..].iter());
    out
}

#[test]
fn move_line_down_swaps_with_next_line() {
    let text = "a\nb\nc";
    let edit = move_lines(text, &[Sel::cursor(0)], true).unwrap();
    assert_eq!(apply(text, &edit), "b\na\nc");
    assert_eq!(edit.selections, vec![Sel::cursor(2)]);
}

#[test]
fn move_line_up_swaps_with_previous_line() {
    let text = "a\nb\nc";
    let edit = move_lines(text, &[Sel::cursor(4)], false).unwrap();
    assert_eq!(apply(text, &edit), "a\nc\nb");
    assert_eq!(edit.selections, vec![Sel::cursor(2)]);
}

#[test]
fn move_stops_at_buffer_edges() {
    assert!(move_lines("a\nb", &[Sel::cursor(0)], false).is_none());
    assert!(move_lines("a\nb", &[Sel::cursor(2)], true).is_none());
}

#[test]
fn move_multi_line_selection_ignores_trailing_line_start() {
    // Chọn "a\nb\n" (kết thúc ở đầu dòng c): chỉ dời hai dòng a, b.
    let text = "a\nb\nc\nd";
    let edit = move_lines(text, &[Sel { head: 4, tail: 0 }], true).unwrap();
    assert_eq!(apply(text, &edit), "c\na\nb\nd");
}

#[test]
fn copy_line_down_duplicates_and_follows_copy() {
    let text = "ab\ncd";
    let edit = copy_lines(text, &[Sel::cursor(1)], true);
    assert_eq!(apply(text, &edit), "ab\nab\ncd");
    assert_eq!(edit.selections, vec![Sel::cursor(4)]);
}

#[test]
fn copy_line_up_keeps_selection_in_place() {
    let text = "ab\ncd";
    let edit = copy_lines(text, &[Sel::cursor(4)], false);
    assert_eq!(apply(text, &edit), "ab\ncd\ncd");
    assert_eq!(edit.selections, vec![Sel::cursor(4)]);
}

#[test]
fn delete_middle_line_keeps_column_on_next_line() {
    let text = "aaa\nbbb\nccc";
    let edit = delete_lines(text, &[Sel::cursor(5)]);
    assert_eq!(apply(text, &edit), "aaa\nccc");
    assert_eq!(edit.selections, vec![Sel::cursor(5)]);
}

#[test]
fn delete_last_line_removes_preceding_newline() {
    let text = "aaa\nbbb";
    let edit = delete_lines(text, &[Sel::cursor(5)]);
    assert_eq!(apply(text, &edit), "aaa");
    assert_eq!(edit.selections, vec![Sel::cursor(1)]);
}

#[test]
fn delete_only_line_empties_buffer() {
    let edit = delete_lines("abc", &[Sel::cursor(1)]);
    assert_eq!(apply("abc", &edit), "");
    assert_eq!(edit.selections, vec![Sel::cursor(0)]);
}

#[test]
fn insert_line_below_keeps_indent() {
    let text = "  foo\nbar";
    let edit = insert_line(text, &[Sel::cursor(3)], true);
    assert_eq!(apply(text, &edit), "  foo\n  \nbar");
    assert_eq!(edit.selections, vec![Sel::cursor(8)]);
}

#[test]
fn insert_line_above_keeps_indent() {
    let text = "x\n  foo";
    let edit = insert_line(text, &[Sel::cursor(4)], false);
    assert_eq!(apply(text, &edit), "x\n  \n  foo");
    assert_eq!(edit.selections, vec![Sel::cursor(4)]);
}

#[test]
fn select_line_selects_whole_line_with_newline() {
    let sel = select_line("ab\ncd", &[Sel::cursor(1)]);
    assert_eq!(sel, vec![Sel { head: 3, tail: 0 }]);
}

#[test]
fn select_line_twice_extends_to_next_line() {
    let first = select_line("ab\ncd\nef", &[Sel::cursor(1)]);
    let second = select_line("ab\ncd\nef", &first);
    assert_eq!(second, vec![Sel { head: 6, tail: 0 }]);
}

#[test]
fn current_line_text_appends_newline_on_last_line() {
    let (text, range) = current_line_text("ab\ncd", &[Sel::cursor(4)]);
    assert_eq!(text, "cd\n");
    assert_eq!(range, 3..5);
}

#[test]
fn add_next_occurrence_selects_word_first_then_next_match() {
    let text = "foo bar foo foo";
    let first = add_next_occurrence(text, &[Sel::cursor(1)]).unwrap();
    assert_eq!(first, vec![Sel { head: 3, tail: 0 }]);
    let second = add_next_occurrence(text, &first).unwrap();
    assert_eq!(second.last(), Some(&Sel { head: 11, tail: 8 }));
    let third = add_next_occurrence(text, &second).unwrap();
    assert_eq!(third.last(), Some(&Sel { head: 15, tail: 12 }));
}

#[test]
fn add_next_occurrence_wraps_and_stops_when_all_taken() {
    let text = "ab ab";
    let first = add_next_occurrence(text, &[Sel::cursor(0)]).unwrap();
    let second = add_next_occurrence(text, &first).unwrap();
    assert_eq!(second.len(), 2);
    assert!(add_next_occurrence(text, &second).is_none());
}

#[test]
fn select_all_occurrences_finds_every_match() {
    let sels = select_all_occurrences("x foo foo y foo", &[Sel::cursor(3)]).unwrap();
    assert_eq!(sels.len(), 3);
    assert_eq!(sels[2], Sel { head: 15, tail: 12 });
}

#[test]
fn join_lines_merges_with_next_line_and_drops_indent() {
    let text = "foo\n    bar\nbaz";
    let edit = join_lines(text, &[Sel::cursor(1)]).unwrap();
    assert_eq!(apply(text, &edit), "foo bar\nbaz");
    assert_eq!(edit.selections, vec![Sel::cursor(3)]);
}

#[test]
fn join_lines_on_last_line_does_nothing() {
    assert!(join_lines("a\nb", &[Sel::cursor(2)]).is_none());
}

#[test]
fn join_selected_lines_merges_all_of_them() {
    let text = "a\nb\nc\nd";
    let edit = join_lines(text, &[Sel { head: 5, tail: 0 }]).unwrap();
    assert_eq!(apply(text, &edit), "a b c\nd");
}

#[test]
fn matching_bracket_jumps_forward_and_back_over_nesting() {
    let text = "f(a(b)c)";
    assert_eq!(matching_bracket(text, 1), Some(8));
    assert_eq!(matching_bracket(text, 8), Some(1));
    assert_eq!(matching_bracket(text, 3), Some(6));
}

#[test]
fn matching_bracket_is_none_without_pair() {
    assert_eq!(matching_bracket("f(a", 1), None);
    assert_eq!(matching_bracket("abc", 1), None);
}
