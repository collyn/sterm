use std::path::PathBuf;

use warpui::{EntityId, WindowId};

use super::*;
use crate::pane_group::PaneId;

#[test]
fn locator_for_location_is_found_in_any_tab() {
    let mut manager = CodeManager::default();
    let first_pane_group = EntityId::new();
    let second_pane_group = EntityId::new();
    let first_path = PathBuf::from("/tmp/a.rs");
    let second_path = PathBuf::from("/tmp/b.rs");
    manager.register_pane(
        first_pane_group,
        WindowId::new(),
        PaneId::dummy_pane_id(),
        CodeSource::FileTree {
            path: first_path.clone(),
        },
    );
    manager.register_pane(
        second_pane_group,
        WindowId::new(),
        PaneId::dummy_pane_id(),
        CodeSource::Link {
            path: second_path.clone(),
            range_start: None,
            range_end: None,
        },
    );

    let found = manager.get_locator_for_location(&BufferLocation::Local(first_path));
    assert_eq!(
        found.map(|locator| locator.pane_group_id),
        Some(first_pane_group)
    );
    let found = manager.get_locator_for_location(&BufferLocation::Local(second_path));
    assert_eq!(
        found.map(|locator| locator.pane_group_id),
        Some(second_pane_group)
    );
    assert!(manager
        .get_locator_for_location(&BufferLocation::Local(PathBuf::from("/tmp/c.rs")))
        .is_none());
}
