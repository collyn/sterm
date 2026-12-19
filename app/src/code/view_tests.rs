use super::show_inner_tab_bar;

#[test]
fn inner_tab_bar_only_shows_when_grouping_several_files() {
    assert!(!show_inner_tab_bar(1, false));
    assert!(!show_inner_tab_bar(2, false));
    assert!(!show_inner_tab_bar(1, true));
    assert!(show_inner_tab_bar(2, true));
    assert!(show_inner_tab_bar(3, true));
}
