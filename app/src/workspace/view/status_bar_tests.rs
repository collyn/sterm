use super::{build_items, StatusContext};

fn init_i18n() {
    crate::i18n::init(Some("en"));
}

fn texts(items: &[super::StatusItem]) -> Vec<&str> {
    items.iter().map(|item| item.text.as_str()).collect()
}

#[test]
fn terminal_tab_shows_branch_and_changes_only() {
    init_i18n();
    let items = build_items(StatusContext {
        git_branch: Some("main".into()),
        git_changes: Some(3),
        language: Some("Rust".into()),
        is_terminal: true,
        cursor: Some((1, 1, false)),
    });
    assert_eq!(texts(&items.left), ["main", "3 changed"]);
    assert!(items.right.is_empty());
}

#[test]
fn file_tab_adds_the_language_on_the_right() {
    let items = build_items(StatusContext {
        git_branch: Some("dev".into()),
        git_changes: None,
        language: Some("Rust".into()),
        is_terminal: false,
        cursor: None,
    });
    assert_eq!(texts(&items.left), ["dev"]);
    assert_eq!(texts(&items.right), ["Rust"]);
}

#[test]
fn file_tab_shows_cursor_encoding_and_line_ending() {
    let items = build_items(StatusContext {
        language: Some("Rust".into()),
        cursor: Some((12, 5, true)),
        ..Default::default()
    });
    assert_eq!(
        texts(&items.right),
        ["Ln 12, Col 5", "UTF-8", "CRLF", "Rust"]
    );
}

#[test]
fn missing_data_hides_items() {
    let items = build_items(StatusContext::default());
    assert!(items.left.is_empty());
    assert!(items.right.is_empty());
}

#[test]
fn zero_changes_are_not_shown() {
    init_i18n();
    let items = build_items(StatusContext {
        git_branch: Some("main".into()),
        git_changes: Some(0),
        ..Default::default()
    });
    assert_eq!(texts(&items.left), ["main"]);
}
