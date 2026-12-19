use std::path::PathBuf;

use super::tab_titles;

fn file(name: &str, path: &str) -> (String, Option<PathBuf>) {
    (name.to_string(), Some(PathBuf::from(path)))
}

#[test]
fn unique_titles_are_unchanged() {
    let tabs = [file("a.rs", "/p/src/a.rs"), file("b.rs", "/p/src/b.rs")];
    assert_eq!(tab_titles(&tabs), ["a.rs", "b.rs"]);
}

#[test]
fn duplicate_file_names_get_enough_folders_to_differ() {
    let tabs = [
        file("lib.rs", "/p/app/src/lib.rs"),
        file("main.rs", "/p/app/src/main.rs"),
        file("lib.rs", "/p/crates/foo/src/lib.rs"),
    ];
    assert_eq!(
        tab_titles(&tabs),
        ["lib.rs — app/src", "main.rs", "lib.rs — foo/src"]
    );
}

#[test]
fn a_single_parent_folder_is_enough_when_it_differs() {
    let tabs = [
        file("mod.rs", "/p/ui/mod.rs"),
        file("mod.rs", "/p/db/mod.rs"),
    ];
    assert_eq!(tab_titles(&tabs), ["mod.rs — ui", "mod.rs — db"]);
}

#[test]
fn terminal_tabs_keep_their_title() {
    let tabs = [
        ("zsh".to_string(), None),
        ("zsh".to_string(), None),
        file("a.rs", "/p/a.rs"),
    ];
    assert_eq!(tab_titles(&tabs), ["zsh", "zsh", "a.rs"]);
}
