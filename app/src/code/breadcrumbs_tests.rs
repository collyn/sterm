use std::path::Path;

use super::breadcrumb_segments;

#[test]
fn segments_are_relative_to_the_project_root() {
    assert_eq!(
        breadcrumb_segments(Path::new("/p/app/src/lib.rs"), Some(Path::new("/p"))),
        ["app", "src", "lib.rs"]
    );
}

#[test]
fn without_a_root_the_last_three_components_are_used() {
    assert_eq!(
        breadcrumb_segments(Path::new("/a/b/c/d/e.rs"), None),
        ["c", "d", "e.rs"]
    );
}

#[test]
fn a_path_outside_the_root_falls_back_to_the_last_three_components() {
    assert_eq!(
        breadcrumb_segments(Path::new("/other/x/y/z.rs"), Some(Path::new("/p"))),
        ["x", "y", "z.rs"]
    );
}

#[test]
fn short_paths_are_not_padded() {
    assert_eq!(breadcrumb_segments(Path::new("/a.rs"), None), ["a.rs"]);
}
