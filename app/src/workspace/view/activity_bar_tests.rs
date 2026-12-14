use super::next_left_panel_state;
use crate::workspace::view::global_search::view::GlobalSearchEntryFocus;
use crate::workspace::view::left_panel::ToolPanelView;

const SEARCH: ToolPanelView = ToolPanelView::GlobalSearch {
    entry_focus: GlobalSearchEntryFocus::QueryEditor,
};

#[test]
fn clicking_the_open_view_collapses_the_panel() {
    assert_eq!(
        next_left_panel_state(
            Some(ToolPanelView::ProjectExplorer),
            ToolPanelView::ProjectExplorer
        ),
        None
    );
    assert_eq!(next_left_panel_state(Some(SEARCH), SEARCH), None);
}

#[test]
fn clicking_another_view_switches_to_it() {
    assert_eq!(
        next_left_panel_state(Some(ToolPanelView::ProjectExplorer), SEARCH),
        Some(SEARCH)
    );
    assert_eq!(
        next_left_panel_state(Some(SEARCH), ToolPanelView::ProjectExplorer),
        Some(ToolPanelView::ProjectExplorer)
    );
}

#[test]
fn clicking_while_collapsed_opens_the_view() {
    assert_eq!(
        next_left_panel_state(None, ToolPanelView::ProjectExplorer),
        Some(ToolPanelView::ProjectExplorer)
    );
    assert_eq!(next_left_panel_state(None, SEARCH), Some(SEARCH));
}
