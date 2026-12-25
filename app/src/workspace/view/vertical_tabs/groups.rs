//! Panel layout, tab groups and drag targets.

use super::*;

pub(super) const GROUP_HEADER_VERTICAL_PADDING: f32 = 4.;

pub(super) const GROUP_HORIZONTAL_PADDING: f32 = 8.;

pub(super) const GROUP_BODY_BOTTOM_PADDING: f32 = 8.;

pub(super) const GROUP_ITEM_SPACING: f32 = 4.;

pub(super) const GROUP_ACTION_BUTTON_ICON_SIZE: f32 = 12.;

pub(super) const GROUP_ACTION_BUTTON_PADDING: f32 = 2.;

pub(super) const GROUP_ACTION_BUTTON_GAP: f32 = 2.;

#[derive(Clone, Default)]
pub(super) struct PaneGroupStateHandles {
    pub(super) group: MouseStateHandle,
    pub(super) header: MouseStateHandle,
    pub(super) kebab: MouseStateHandle,
    pub(super) close: MouseStateHandle,
    pub(super) action_buttons: MouseStateHandle,
}

pub(super) enum TabGroupColorMode {
    Uniform(ThemeFill),
    PerPane(HashMap<PaneId, Option<ThemeFill>>),
    None,
}

impl TabGroupColorMode {
    pub(super) fn into_per_pane_colors(
        self,
        visible_pane_ids: &[PaneId],
    ) -> Option<HashMap<PaneId, Option<ThemeFill>>> {
        match self {
            TabGroupColorMode::PerPane(map) => Some(map),
            TabGroupColorMode::Uniform(fill) => Some(
                visible_pane_ids
                    .iter()
                    .map(|&id| (id, Some(fill)))
                    .collect(),
            ),
            TabGroupColorMode::None => None,
        }
    }
}

pub(super) struct GroupHeaderProps<'a> {
    pub(super) tab_index: usize,
    pub(super) pane_group: &'a PaneGroup,
    pub(super) is_being_renamed: bool,
    pub(super) rename_editor: ViewHandle<EditorView>,
    pub(super) header_mouse_state: MouseStateHandle,
}

#[derive(Clone, Copy)]
pub(super) struct TabGroupDragState {
    pub(super) is_any_pane_dragging: bool,
    pub(super) insert_before_index: usize,
    pub(super) insert_after_index: Option<usize>,
}

pub(super) const CONTROL_BAR_VERTICAL_PADDING: f32 = 4.;

pub(super) const CONTROL_BAR_SPACING: f32 = 4.;

pub(super) const CONTROL_BAR_BUTTON_RADIUS: Radius = Radius::Pixels(4.);

pub(in crate::workspace::view) const VERTICAL_TABS_SETTINGS_BUTTON_POSITION_ID: &str =
    "vertical_tabs_settings_button";

pub(super) const GROUP_INSERTION_TARGET_HEIGHT: f32 = 6.;

pub(super) const GROUP_INSERTION_INDICATOR_HEIGHT: f32 = 3.;

/// Renders an empty insertion slot for a cross-window ghost drag in the
/// vertical tabs panel. Shows a plain `fg_overlay_1` rectangle the same
/// height as a real tab row — the floating chip at the cursor carries all
/// visual content.
pub(super) fn render_ghost_vertical_tab_slot(
    workspace: &Workspace,
    app: &AppContext,
) -> Box<dyn Element> {
    let appearance = Appearance::as_ref(app);
    let theme = appearance.theme();
    // Match the height of a real tab group row from the last rendered frame.
    // Falls back to 40px if no frame data is available yet.
    let height = workspace
        .tabs
        .first()
        .and_then(|_| {
            app.element_position_by_id_at_last_frame(workspace.window_id, tab_position_id(0))
        })
        .map(|rect| rect.height())
        .unwrap_or(40.);
    ConstrainedBox::new(
        Container::new(Empty::new().finish())
            .with_background(internal_colors::fg_overlay_1(theme))
            .with_corner_radius(CornerRadius::with_all(Radius::Pixels(ROW_CORNER_RADIUS)))
            .finish(),
    )
    .with_height(height)
    .finish()
}

pub(super) fn vertical_tabs_tab_bar_location(
    insert_index: usize,
    tab_count: usize,
) -> TabBarLocation {
    if insert_index == tab_count {
        TabBarLocation::AfterTabIndex(tab_count)
    } else {
        TabBarLocation::TabIndex(insert_index)
    }
}

pub(super) fn render_vertical_tab_hover_indicator(theme: &WarpTheme) -> Box<dyn Element> {
    ConstrainedBox::new(
        Container::new(Empty::new().finish())
            .with_background(ThemeFill::Solid(theme.accent().into()))
            .with_corner_radius(CornerRadius::with_all(Radius::Pixels(
                GROUP_INSERTION_INDICATOR_HEIGHT / 2.,
            )))
            .finish(),
    )
    .with_height(GROUP_INSERTION_INDICATOR_HEIGHT)
    .finish()
}

pub(super) fn render_vertical_tab_insertion_target_content(
    content: Box<dyn Element>,
) -> Box<dyn Element> {
    ConstrainedBox::new(
        Container::new(content)
            .with_padding(
                Padding::uniform(0.)
                    .with_left(GROUP_HORIZONTAL_PADDING)
                    .with_right(GROUP_HORIZONTAL_PADDING),
            )
            .finish(),
    )
    .with_height(GROUP_INSERTION_TARGET_HEIGHT)
    .finish()
}

pub(super) fn render_vertical_tab_insertion_target(
    insert_index: usize,
    tab_count: usize,
    is_drag_target: bool,
    theme: &WarpTheme,
) -> Box<dyn Element> {
    let content = if is_drag_target {
        render_vertical_tab_hover_indicator(theme)
    } else {
        Empty::new().finish()
    };

    DropTarget::new(
        render_vertical_tab_insertion_target_content(content),
        VerticalTabsPaneDropTargetData {
            tab_bar_location: vertical_tabs_tab_bar_location(insert_index, tab_count),
            tab_hover_index: TabBarHoverIndex::BeforeTab(insert_index),
        },
    )
    .finish()
}

pub(super) fn add_vertical_tab_insertion_target_overlay(
    stack: &mut Stack,
    insert_index: usize,
    tab_count: usize,
    is_drag_target: bool,
    parent_anchor: ParentAnchor,
    child_anchor: ChildAnchor,
    theme: &WarpTheme,
) {
    stack.add_positioned_overlay_child(
        render_vertical_tab_insertion_target(insert_index, tab_count, is_drag_target, theme),
        OffsetPositioning::offset_from_parent(
            vec2f(0., 0.),
            ParentOffsetBounds::ParentBySize,
            parent_anchor,
            child_anchor,
        ),
    );
}

pub(super) fn render_control_bar(
    state: &VerticalTabsPanelState,
    workspace: &Workspace,
    search_editor: &ViewHandle<EditorView>,
    app: &AppContext,
) -> Box<dyn Element> {
    let appearance = Appearance::as_ref(app);
    let theme = appearance.theme();
    let sub_text = theme.sub_text_color(theme.background());

    let search_icon = ConstrainedBox::new(WarpIcon::Search.to_warpui_icon(sub_text).finish())
        .with_width(SEARCH_ICON_SIZE)
        .with_height(SEARCH_ICON_SIZE)
        .finish();

    let text_input = TextInput::new(
        search_editor.clone(),
        UiComponentStyles::default()
            .set_background(ElementFill::None)
            .set_border_radius(CornerRadius::with_all(Radius::Pixels(0.)))
            .set_border_width(0.),
    )
    .build()
    .finish();

    let search_bar = Flex::row()
        .with_main_axis_size(MainAxisSize::Max)
        .with_cross_axis_alignment(CrossAxisAlignment::Center)
        .with_spacing(6.)
        .with_child(search_icon)
        .with_child(Shrinkable::new(1., text_input).finish())
        .finish();

    let settings_button = render_settings_button(state, appearance);
    let new_tab_button = render_new_tab_button(state, workspace, appearance);

    Container::new(
        Flex::row()
            .with_main_axis_size(MainAxisSize::Max)
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_spacing(CONTROL_BAR_SPACING)
            .with_child(Shrinkable::new(1., search_bar).finish())
            .with_child(settings_button)
            .with_child(new_tab_button)
            .finish(),
    )
    .with_padding(
        Padding::uniform(CONTROL_BAR_VERTICAL_PADDING)
            .with_left(GROUP_HORIZONTAL_PADDING)
            .with_right(GROUP_HORIZONTAL_PADDING),
    )
    .finish()
}

pub(super) fn render_settings_button(
    state: &VerticalTabsPanelState,
    appearance: &Appearance,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    let sub_text = theme.sub_text_color(theme.background());
    let main_text = theme.main_text_color(theme.background());
    let is_popup_open = state.show_settings_popup;
    let ui_builder = appearance.ui_builder().clone();

    let button = Hoverable::new(
        state.settings_button_mouse_state.clone(),
        move |hover_state| {
            let icon = ConstrainedBox::new(
                WarpIcon::Settings
                    .to_warpui_icon(if is_popup_open { main_text } else { sub_text })
                    .finish(),
            )
            .with_width(16.)
            .with_height(16.)
            .finish();

            let background = if is_popup_open {
                internal_colors::fg_overlay_3(theme)
            } else if hover_state.is_hovered() {
                internal_colors::fg_overlay_2(theme)
            } else {
                ThemeFill::Solid(ColorU::transparent_black())
            };

            let button_container = Container::new(icon)
                .with_padding(Padding::uniform(2.))
                .with_background(background)
                .with_corner_radius(CornerRadius::with_all(CONTROL_BAR_BUTTON_RADIUS))
                .finish();

            if hover_state.is_hovered() && !is_popup_open {
                let tooltip = ui_builder
                    .tool_tip(crate::t!("vertical-tabs-view-options-tooltip"))
                    .build()
                    .finish();
                let mut stack = Stack::new().with_child(button_container);
                stack.add_positioned_overlay_child(
                    tooltip,
                    OffsetPositioning::offset_from_parent(
                        vec2f(0., 4.),
                        ParentOffsetBounds::WindowByPosition,
                        ParentAnchor::BottomMiddle,
                        ChildAnchor::TopMiddle,
                    ),
                );
                stack.finish()
            } else {
                button_container
            }
        },
    )
    .on_click(|ctx, _, _| {
        ctx.dispatch_typed_action(WorkspaceAction::ToggleVerticalTabsSettingsPopup);
    })
    .with_cursor(Cursor::PointingHand)
    .finish();

    SavePosition::new(button, VERTICAL_TABS_SETTINGS_BUTTON_POSITION_ID).finish()
}

pub(super) fn render_new_tab_button(
    state: &VerticalTabsPanelState,
    workspace: &Workspace,
    appearance: &Appearance,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    let sub_text = theme.sub_text_color(theme.background());
    let main_text = theme.main_text_color(theme.background());
    let ui_builder = appearance.ui_builder().clone();
    let is_active = workspace.show_new_session_dropdown_menu.is_some();

    Hoverable::new(state.new_tab_hover_state.clone(), move |hover_state| {
        let plus_button = combo_inner_button(
            appearance,
            UiIcon::Plus,
            is_active,
            state.new_tab_button_state.clone(),
        )
        .with_style(
            UiComponentStyles::default()
                .set_border_radius(CornerRadius::with_all(CONTROL_BAR_BUTTON_RADIUS))
                .set_font_color(if is_active { main_text } else { sub_text }.into()),
        )
        .with_active_styles(
            UiComponentStyles::default()
                .set_background(internal_colors::fg_overlay_3(theme).into()),
        )
        .build()
        .on_click(|ctx, _, position| {
            ctx.dispatch_typed_action(WorkspaceAction::ToggleNewSessionMenu {
                position,
                is_vertical_tabs: true,
            });
        })
        .finish();

        let button = SavePosition::new(plus_button, VERTICAL_TABS_ADD_TAB_POSITION_ID).finish();

        let contents = if hover_state.is_hovered() {
            let tooltip = ui_builder
                .tool_tip(crate::t!("workspace-tab-configs-tooltip"))
                .build()
                .finish();
            let mut stack = Stack::new().with_child(button);
            stack.add_positioned_overlay_child(
                tooltip,
                OffsetPositioning::offset_from_parent(
                    vec2f(0., 4.),
                    ParentOffsetBounds::WindowByPosition,
                    ParentAnchor::BottomMiddle,
                    ChildAnchor::TopMiddle,
                ),
            );
            stack.finish()
        } else {
            button
        };

        let mut container = Container::new(
            ConstrainedBox::new(contents)
                .with_height(SPLIT_BUTTON_HEIGHT)
                .finish(),
        )
        .with_corner_radius(CornerRadius::with_all(CONTROL_BAR_BUTTON_RADIUS));

        if is_active {
            container = container.with_background(internal_colors::fg_overlay_3(theme));
        } else if hover_state.is_hovered() {
            container = container.with_background(internal_colors::neutral_1(theme));
        }
        container.finish()
    })
    .finish()
}

pub(super) fn render_vertical_tabs_panel(
    state: &VerticalTabsPanelState,
    workspace: &Workspace,
    side: super::super::PanelPosition,
    app: &AppContext,
) -> Box<dyn Element> {
    let appearance = Appearance::as_ref(app);
    let theme = appearance.theme();

    let scrollable_groups = ClippedScrollable::vertical(
        state.scroll_state.clone(),
        render_groups(state, workspace, app),
        ScrollbarWidth::Custom(4.),
        theme.nonactive_ui_detail().into(),
        theme.active_ui_detail().into(),
        ElementFill::None,
    )
    .with_overlayed_scrollbar()
    .finish();

    let panel_content = Flex::column()
        .with_main_axis_size(MainAxisSize::Max)
        .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with_child(render_control_bar(
            state,
            workspace,
            &workspace.vertical_tabs_search_input,
            app,
        ))
        .with_child(Shrinkable::new(1., scrollable_groups).finish())
        .finish();

    // The settings popup is rendered at the workspace level (with Dismiss for click-outside-
    // to-close). Rendering it here again shares MouseStateHandle instances across two Hoverable
    // trees; click_count.take() is consumed by this copy first, leaving the workspace copy
    // with None and silently dropping all clicks on the popup items.
    let panel_with_popup: Box<dyn Element> = panel_content;

    let drag_side = match side {
        super::super::PanelPosition::Left => DragBarSide::Right,
        super::super::PanelPosition::Right => DragBarSide::Left,
    };
    let inner = Container::new(panel_with_popup)
        .with_background(internal_colors::fg_overlay_1(theme))
        .finish();

    Resizable::new(state.resizable_state.clone(), inner)
        .with_dragbar_side(drag_side)
        .on_resize(|ctx, _| {
            ctx.notify();
        })
        .with_bounds_callback(Box::new(|window_size| {
            let max_width = window_size.x() * MAX_PANEL_WIDTH_RATIO;
            (MIN_PANEL_WIDTH, max_width.max(MIN_PANEL_WIDTH))
        }))
        .finish()
}

pub(super) fn render_groups(
    state: &VerticalTabsPanelState,
    workspace: &Workspace,
    app: &AppContext,
) -> Box<dyn Element> {
    let appearance = Appearance::as_ref(app);
    let theme = appearance.theme();

    if workspace.tabs.is_empty() {
        return Container::new(
            Text::new_inline(
                crate::t!("vertical-tabs-no-tabs-open"),
                appearance.ui_font_family(),
                12.,
            )
            .with_color(theme.sub_text_color(theme.background()).into())
            .finish(),
        )
        .with_padding(Padding::uniform(12.))
        .finish();
    }

    let resolved_mode = resolve_vertical_tabs_mode(app);
    let display_granularity = match resolved_mode {
        VerticalTabsResolvedMode::Panes => VerticalTabsDisplayGranularity::Panes,
        VerticalTabsResolvedMode::FocusedSession | VerticalTabsResolvedMode::Summary => {
            VerticalTabsDisplayGranularity::Tabs
        }
    };
    let uses_outer_group_container = uses_outer_group_container(display_granularity);
    let query = state.search_query.as_str();
    let visible_tabs: Vec<(usize, Option<Vec<PaneId>>)> = if query.is_empty() {
        workspace
            .tabs
            .iter()
            .enumerate()
            .map(|(tab_index, _)| (tab_index, None))
            .collect()
    } else {
        let query_lower = query.to_lowercase();
        workspace
            .tabs
            .iter()
            .enumerate()
            .filter_map(|(tab_index, tab)| {
                let pane_group = tab.pane_group.as_ref(app);
                let visible_pane_ids = pane_group.visible_pane_ids();
                match resolved_mode {
                    VerticalTabsResolvedMode::Summary => {
                        let summary =
                            build_vertical_tabs_summary_data(pane_group, &visible_pane_ids, app);
                        search_fragments_contain_query(
                            &summary_search_text_fragments(
                                &summary,
                                pane_group.custom_title(app).as_deref(),
                            ),
                            &query_lower,
                        )
                        .then_some((tab_index, None))
                    }
                    VerticalTabsResolvedMode::Panes | VerticalTabsResolvedMode::FocusedSession => {
                        let title_override = (!uses_outer_group_container)
                            .then(|| pane_group.custom_title(app))
                            .flatten();
                        let matching_ids: Vec<PaneId> = pane_ids_for_display_granularity(
                            &visible_pane_ids,
                            pane_group.focused_pane_id(app),
                            display_granularity,
                        )
                        .into_iter()
                        .filter(|&pane_id| {
                            let Some(mouse_state) =
                                state.pane_row_mouse_states.borrow().get(&pane_id).cloned()
                            else {
                                let ms = MouseStateHandle::default();
                                return PaneProps::new(
                                    pane_group,
                                    pane_id,
                                    tab.pane_group.id(),
                                    tab_index == workspace.active_tab_index,
                                    PaneRowState {
                                        mouse_state: ms,
                                        title_mouse_state: None,
                                        pane_color: None,
                                        badge_mouse_states: PaneRowBadgeMouseStates::default(),
                                    },
                                    state.detail_hover_state(workspace.window_id),
                                    display_granularity,
                                    true,
                                    title_override.clone(),
                                    None,
                                    None,
                                    false,
                                    None,
                                    false,
                                    None,
                                    app,
                                )
                                .is_some_and(|props| {
                                    pane_matches_query(&props, &query_lower, app)
                                });
                            };
                            PaneProps::new(
                                pane_group,
                                pane_id,
                                tab.pane_group.id(),
                                tab_index == workspace.active_tab_index,
                                PaneRowState {
                                    mouse_state,
                                    title_mouse_state: None,
                                    pane_color: None,
                                    badge_mouse_states: PaneRowBadgeMouseStates::default(),
                                },
                                state.detail_hover_state(workspace.window_id),
                                display_granularity,
                                true,
                                title_override.clone(),
                                None,
                                None,
                                false,
                                None,
                                false,
                                None,
                                app,
                            )
                            .is_some_and(|props| pane_matches_query(&props, &query_lower, app))
                        })
                        .collect();

                        (!matching_ids.is_empty()).then_some((tab_index, Some(matching_ids)))
                    }
                }
            })
            .collect()
    };

    if visible_tabs.is_empty() {
        if query.is_empty() {
            return Empty::new().finish();
        } else {
            return Container::new(
                Text::new_inline(
                    "No tabs match your search.",
                    appearance.ui_font_family(),
                    12.,
                )
                .with_color(theme.sub_text_color(theme.background()).into())
                .finish(),
            )
            .with_padding(Padding::uniform(12.))
            .finish();
        }
    }

    let is_any_pane_dragging = any_workspace_pane_being_dragged(workspace, app);
    // Ghost state for cross-window drag hovering over this window's vertical tabs panel.
    let ghost_state = CrossWindowTabDrag::as_ref(app).ghost_state_for_window(workspace.window_id);
    let ghost_insertion_index = ghost_state.as_ref().map(|g| g.insertion_index);
    let mut groups = Flex::column()
        .with_main_axis_size(MainAxisSize::Min)
        .with_cross_axis_alignment(CrossAxisAlignment::Stretch);
    if !uses_outer_group_container {
        groups = groups.with_spacing(TABS_MODE_ITEM_SPACING);
    }

    for (visible_tab_index, (tab_index, filtered_pane_ids)) in visible_tabs.iter().enumerate() {
        // Insert ghost slot before this tab group if the drop would land here.
        if ghost_insertion_index == Some(*tab_index) {
            groups.add_child(render_ghost_vertical_tab_slot(workspace, app));
        }
        let insert_before_index = *tab_index;
        let insert_after_index =
            (visible_tab_index == visible_tabs.len() - 1).then_some(tab_index + 1);
        groups.add_child(render_tab_group(
            state,
            workspace,
            *tab_index,
            &workspace.tabs[*tab_index],
            filtered_pane_ids.as_deref(),
            TabGroupDragState {
                is_any_pane_dragging,
                insert_before_index,
                insert_after_index,
            },
            app,
        ));
    }
    // Ghost after all tab groups (fencepost).
    if ghost_insertion_index == Some(workspace.tabs.len()) {
        groups.add_child(render_ghost_vertical_tab_slot(workspace, app));
    }

    // Prune stale badge mouse states for panes that no longer exist.
    let all_pane_ids: std::collections::HashSet<PaneId> = workspace
        .tabs
        .iter()
        .flat_map(|tab| tab.pane_group.as_ref(app).visible_pane_ids())
        .collect();
    state
        .pane_badge_mouse_states
        .borrow_mut()
        .retain(|id, _| all_pane_ids.contains(id));
    state
        .pane_title_mouse_states
        .borrow_mut()
        .retain(|id, _| all_pane_ids.contains(id));
    state
        .detail_pane_badge_mouse_states
        .borrow_mut()
        .retain(|id, _| all_pane_ids.contains(id));

    let groups = groups.finish();
    if uses_outer_group_container {
        groups
    } else {
        Container::new(groups)
            .with_padding(Padding::uniform(8.).with_top(0.))
            .finish()
    }
}

pub(super) fn render_tab_group(
    state: &VerticalTabsPanelState,
    workspace: &Workspace,
    tab_index: usize,
    tab: &TabData,
    filtered_pane_ids: Option<&[PaneId]>,
    drag_state: TabGroupDragState,
    app: &AppContext,
) -> Box<dyn Element> {
    render_tab_group_internal(
        state,
        workspace,
        tab_index,
        tab,
        filtered_pane_ids,
        drag_state,
        false,
        app,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_tab_group_internal(
    state: &VerticalTabsPanelState,
    workspace: &Workspace,
    tab_index: usize,
    tab: &TabData,
    filtered_pane_ids: Option<&[PaneId]>,
    drag_state: TabGroupDragState,
    for_drag_ghost: bool,
    app: &AppContext,
) -> Box<dyn Element> {
    let appearance = Appearance::as_ref(app);
    let theme = appearance.theme();
    let pane_group = tab.pane_group.as_ref(app);
    let pane_group_id = tab.pane_group.id();
    let visible_pane_ids = pane_group.visible_pane_ids();
    let resolved_mode = resolve_vertical_tabs_mode(app);
    let display_granularity = match resolved_mode {
        VerticalTabsResolvedMode::Panes => VerticalTabsDisplayGranularity::Panes,
        VerticalTabsResolvedMode::FocusedSession | VerticalTabsResolvedMode::Summary => {
            VerticalTabsDisplayGranularity::Tabs
        }
    };
    let uses_outer_group_container = uses_outer_group_container(display_granularity);
    let representative_pane_ids = pane_ids_for_display_granularity(
        &visible_pane_ids,
        pane_group.focused_pane_id(app),
        display_granularity,
    );
    let pane_ids_to_render: &[PaneId] = filtered_pane_ids.unwrap_or(&representative_pane_ids);
    let PaneGroupStateHandles {
        group: group_mouse_state,
        header: group_header_mouse_state,
        kebab: kebab_mouse_state,
        close: close_mouse_state,
        action_buttons: action_buttons_mouse_state,
    } = state
        .group_mouse_states
        .borrow_mut()
        .entry(pane_group_id)
        .or_default()
        .clone();
    let action_buttons_mouse_over = action_buttons_mouse_state
        .lock()
        .expect("action buttons hover state lock poisoned")
        .is_mouse_over_element();
    let row_mouse_states: Vec<(PaneId, MouseStateHandle)> = pane_ids_to_render
        .iter()
        .map(|pane_id| {
            let ms = state
                .pane_row_mouse_states
                .borrow_mut()
                .entry(*pane_id)
                .or_default()
                .clone();
            (*pane_id, ms)
        })
        .collect();
    let title_mouse_states: HashMap<PaneId, MouseStateHandle> = pane_ids_to_render
        .iter()
        .map(|pane_id| {
            let ms = state
                .pane_title_mouse_states
                .borrow_mut()
                .entry(*pane_id)
                .or_default()
                .clone();
            (*pane_id, ms)
        })
        .collect();
    let is_active = tab_index == workspace.active_tab_index
        && !workspace
            .current_workspace_state
            .is_agent_management_view_open;
    let has_top_border = tab_index > 0;
    let is_first_tab = tab_index == 0;
    let is_last_tab = tab_index + 1 == workspace.tabs.len();
    let is_this_tab_dragging = tab.draggable_state.is_dragging();
    let color_mode = compute_tab_group_color_mode(tab, pane_group, &visible_pane_ids, theme, app);
    let per_pane_colors = color_mode.into_per_pane_colors(&visible_pane_ids);
    let is_being_renamed = is_active && workspace.current_workspace_state.is_tab_being_renamed();
    let rename_editor = workspace.tab_rename_editor.clone();
    let has_custom_title = pane_group.custom_title(app).is_some();
    let displayed_tab_title_override = (!uses_outer_group_container)
        .then(|| pane_group.custom_title(app))
        .flatten();
    let is_menu_open_for_tab = workspace
        .show_tab_right_click_menu
        .is_some_and(|(idx, _)| idx == tab_index);
    let is_drag_target = workspace.hovered_tab_index == Some(TabBarHoverIndex::OverTab(tab_index));
    let summary = matches!(resolved_mode, VerticalTabsResolvedMode::Summary)
        .then(|| build_vertical_tabs_summary_data(pane_group, &visible_pane_ids, app));
    let summary_pane_kind_icons = matches!(resolved_mode, VerticalTabsResolvedMode::Summary)
        .then(|| resolve_summary_pane_kind_icons(pane_group, &visible_pane_ids, app))
        .flatten();
    let active_pane_context_menu_target = PaneViewLocator {
        pane_group_id,
        pane_id: pane_group.focused_pane_id(app),
    };

    let mut group_element = Hoverable::new(group_mouse_state, move |group_state| {
        let build_rows = || {
            let mut rows = Flex::column()
                .with_main_axis_size(MainAxisSize::Min)
                .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
                .with_spacing(GROUP_ITEM_SPACING);
            if matches!(resolved_mode, VerticalTabsResolvedMode::Summary) {
                let Some((pane_id, row_mouse_state)) = row_mouse_states.first() else {
                    return Empty::new().finish();
                };
                let pane_color = per_pane_colors
                    .as_ref()
                    .and_then(|map| map.get(pane_id).copied())
                    .flatten();
                let badge_mouse_states = state
                    .pane_badge_mouse_states
                    .borrow_mut()
                    .entry(*pane_id)
                    .or_default()
                    .clone();
                let Some(pane_props) = PaneProps::new(
                    pane_group,
                    *pane_id,
                    pane_group_id,
                    is_active,
                    PaneRowState {
                        mouse_state: row_mouse_state.clone(),
                        title_mouse_state: None,
                        pane_color,
                        badge_mouse_states,
                    },
                    state.detail_hover_state(workspace.window_id),
                    display_granularity,
                    false,
                    displayed_tab_title_override.clone(),
                    (!uses_outer_group_container).then_some(tab_index),
                    None,
                    !uses_outer_group_container && is_being_renamed,
                    (!uses_outer_group_container).then_some(rename_editor.clone()),
                    false,
                    None,
                    app,
                ) else {
                    return Empty::new().finish();
                };
                rows.add_child(render_summary_tab_item(
                    pane_props,
                    summary
                        .as_ref()
                        .expect("summary data must exist in summary mode"),
                    summary_pane_kind_icons,
                    app,
                ));
                return rows.finish();
            }
            for (pane_id, row_mouse_state) in &row_mouse_states {
                let pane_color = per_pane_colors
                    .as_ref()
                    .and_then(|map| map.get(pane_id).copied())
                    .flatten();
                let badge_mouse_states = state
                    .pane_badge_mouse_states
                    .borrow_mut()
                    .entry(*pane_id)
                    .or_default()
                    .clone();
                let locator = PaneViewLocator {
                    pane_group_id,
                    pane_id: *pane_id,
                };
                let is_pane_being_renamed = workspace
                    .current_workspace_state
                    .is_pane_being_renamed(locator);
                let Some(pane_props) = PaneProps::new(
                    pane_group,
                    *pane_id,
                    pane_group_id,
                    is_active,
                    PaneRowState {
                        mouse_state: row_mouse_state.clone(),
                        title_mouse_state: title_mouse_states.get(pane_id).cloned(),
                        pane_color,
                        badge_mouse_states,
                    },
                    state.detail_hover_state(workspace.window_id),
                    display_granularity,
                    true,
                    displayed_tab_title_override.clone(),
                    (!uses_outer_group_container).then_some(tab_index),
                    uses_outer_group_container.then_some(tab_index),
                    !uses_outer_group_container && is_being_renamed,
                    (!uses_outer_group_container).then_some(rename_editor.clone()),
                    is_pane_being_renamed,
                    is_pane_being_renamed.then_some(workspace.pane_rename_editor.clone()),
                    app,
                ) else {
                    continue;
                };
                let view_mode = *TabSettings::as_ref(app).vertical_tabs_view_mode.value();
                let row = match view_mode {
                    VerticalTabsViewMode::Compact => render_compact_pane_row(pane_props, app),
                    VerticalTabsViewMode::Expanded => render_pane_row(pane_props, app),
                };
                rows.add_child(row);
            }
            rows.finish()
        };

        let group_content = if uses_outer_group_container {
            let mut group = Flex::column()
                .with_main_axis_size(MainAxisSize::Min)
                .with_cross_axis_alignment(CrossAxisAlignment::Stretch);
            if has_custom_title || is_being_renamed {
                group.add_child(render_group_header(
                    GroupHeaderProps {
                        tab_index,
                        pane_group,
                        is_being_renamed,
                        rename_editor: rename_editor.clone(),
                        header_mouse_state: group_header_mouse_state.clone(),
                    },
                    app,
                ));
            }

            let show_header = has_custom_title || is_being_renamed;
            let mut body_padding = Padding::uniform(0.)
                .with_left(GROUP_HORIZONTAL_PADDING)
                .with_right(GROUP_HORIZONTAL_PADDING)
                .with_bottom(GROUP_BODY_BOTTOM_PADDING);
            if !show_header {
                body_padding = body_padding.with_top(GROUP_BODY_BOTTOM_PADDING);
            }
            group.add_child(
                Container::new(build_rows())
                    .with_padding(body_padding)
                    .finish(),
            );
            let background = if is_drag_target {
                internal_colors::fg_overlay_2(theme)
            } else if is_active || group_state.is_hovered() {
                internal_colors::fg_overlay_1(theme)
            } else {
                ThemeFill::Solid(ColorU::transparent_black())
            };
            let mut container = Container::new(group.finish()).with_background(background);
            if is_drag_target {
                container = container.with_border(
                    Border::all(1.).with_border_fill(ThemeFill::Solid(theme.accent().into())),
                );
            } else if has_top_border || is_first_tab || is_last_tab {
                container = container.with_border(
                    Border::new(1.)
                        .with_sides(has_top_border || is_first_tab, false, is_last_tab, false)
                        .with_border_fill(internal_colors::fg_overlay_1(theme)),
                );
            }
            container.finish()
        } else {
            let background = if is_drag_target {
                internal_colors::fg_overlay_2(theme)
            } else if is_active || group_state.is_hovered() {
                internal_colors::fg_overlay_1(theme)
            } else {
                ThemeFill::Solid(ColorU::transparent_black())
            };
            let mut container = Container::new(build_rows()).with_background(background);
            if is_drag_target {
                container = container.with_border(
                    Border::all(1.).with_border_fill(ThemeFill::Solid(theme.accent().into())),
                );
            }
            container.finish()
        };

        // Show the action buttons when the group OR the buttons themselves
        // are hovered.
        // This prevents flickering when the mouse moves from the group
        // to the overlay buttons (which may sit outside the group bounds).
        let should_show_action_buttons = !drag_state.is_any_pane_dragging
            && (group_state.is_hovered() || action_buttons_mouse_over || is_menu_open_for_tab);

        let action_buttons = if should_show_action_buttons {
            render_group_action_buttons(
                tab_index,
                is_menu_open_for_tab,
                action_buttons_mouse_state.clone(),
                kebab_mouse_state.clone(),
                close_mouse_state.clone(),
                theme,
            )
        } else {
            Empty::new().finish()
        };
        let mut stack = Stack::new().with_child(group_content);
        if drag_state.is_any_pane_dragging {
            add_vertical_tab_insertion_target_overlay(
                &mut stack,
                drag_state.insert_before_index,
                workspace.tabs.len(),
                workspace.hovered_tab_index
                    == Some(TabBarHoverIndex::BeforeTab(drag_state.insert_before_index)),
                ParentAnchor::TopLeft,
                ChildAnchor::TopLeft,
                theme,
            );
            if let Some(insert_after_index) = drag_state.insert_after_index {
                add_vertical_tab_insertion_target_overlay(
                    &mut stack,
                    insert_after_index,
                    workspace.tabs.len(),
                    workspace.hovered_tab_index
                        == Some(TabBarHoverIndex::BeforeTab(insert_after_index)),
                    ParentAnchor::BottomLeft,
                    ChildAnchor::BottomLeft,
                    theme,
                );
            }
        }
        stack.add_positioned_overlay_child(
            action_buttons,
            OffsetPositioning::offset_from_parent(
                vec2f(-4., GROUP_HEADER_VERTICAL_PADDING),
                ParentOffsetBounds::WindowByPosition,
                ParentAnchor::TopRight,
                ChildAnchor::TopRight,
            ),
        );
        stack.finish()
    })
    .on_right_click(move |ctx, _, position| {
        ctx.dispatch_typed_action(WorkspaceAction::ToggleVerticalTabsPaneContextMenu {
            tab_index,
            target: VerticalTabsPaneContextMenuTarget::ActivePane(active_pane_context_menu_target),
            position,
        });
    });

    // Mirror the horizontal-tab behavior: middle-click closes the tab, except when it would
    // close the last tab in a context that doesn't allow closing the window.
    if ContextFlag::CloseWindow.is_enabled() || !is_last_tab {
        group_element = group_element.on_middle_click(move |ctx, _, _| {
            ctx.dispatch_typed_action(WorkspaceAction::CloseTab(tab_index));
        });
    }

    let group_element = group_element.with_defer_events_to_children().finish();

    let draggable = Draggable::new(tab.draggable_state.clone(), group_element)
        .on_drag_start(|ctx, _, _| {
            ctx.dispatch_typed_action(WorkspaceAction::StartTabDrag);
        })
        .on_drag(move |ctx, _, rect, _| {
            ctx.dispatch_typed_action(WorkspaceAction::DragTab {
                tab_index,
                tab_position: rect,
            });
        })
        .on_drop(|ctx, _, _, _| {
            ctx.dispatch_typed_action(WorkspaceAction::DropTab);
        });
    // Only lock the drag to the vertical axis when cross-window tab drag is
    // disabled. When it is enabled, the user needs to be able to drag
    // horizontally out of the panel to detach the tab into a new window.
    let draggable = if FeatureFlag::DragTabsToWindows.is_enabled() {
        draggable
    } else {
        draggable.with_drag_axis(DragAxis::VerticalOnly)
    };
    let draggable = draggable.finish();

    let draggable: Box<dyn Element> = if is_this_tab_dragging {
        Container::new(draggable)
            .with_background(internal_colors::fg_overlay_1(theme))
            .finish()
    } else {
        draggable
    };
    // When rendering inside the cross-window drag chip overlay, skip the
    // outer `SavePosition` (it would clobber the target window's
    // `tab_position_<index>` cache entry and break
    // `tab_insertion_index_for_cursor`) and the `DropTarget` (the chip
    // shouldn't be a drop target since it follows the cursor).
    if for_drag_ghost {
        return draggable;
    }
    let draggable = SavePosition::new(draggable, &tab_position_id(tab_index)).finish();

    if is_this_tab_dragging {
        draggable
    } else {
        DropTarget::new(
            draggable,
            VerticalTabsPaneDropTargetData {
                tab_bar_location: TabBarLocation::TabIndex(tab_index),
                tab_hover_index: TabBarHoverIndex::OverTab(tab_index),
            },
        )
        .finish()
    }
}

pub(super) fn render_group_action_buttons(
    tab_index: usize,
    is_menu_open: bool,
    action_buttons_mouse_state: MouseStateHandle,
    kebab_mouse_state: MouseStateHandle,
    close_mouse_state: MouseStateHandle,
    theme: &WarpTheme,
) -> Box<dyn Element> {
    let meta_color = theme.sub_text_color(theme.background());

    let kebab_button = Hoverable::new(kebab_mouse_state, move |button_state| {
        let mut container = Container::new(
            ConstrainedBox::new(WarpIcon::DotsVertical.to_warpui_icon(meta_color).finish())
                .with_width(GROUP_ACTION_BUTTON_ICON_SIZE)
                .with_height(GROUP_ACTION_BUTTON_ICON_SIZE)
                .finish(),
        )
        .with_padding(Padding::uniform(GROUP_ACTION_BUTTON_PADDING))
        .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.)));
        if is_menu_open || button_state.is_hovered() {
            container = container.with_background(internal_colors::fg_overlay_2(theme));
        }
        container.finish()
    })
    .with_cursor(Cursor::PointingHand)
    .on_mouse_down(move |ctx, _, _| {
        ctx.dispatch_typed_action(WorkspaceAction::ToggleTabRightClickMenu {
            tab_index,
            anchor: TabContextMenuAnchor::VerticalTabsKebab,
        });
    })
    .finish();

    let close_button = Hoverable::new(close_mouse_state, move |button_state| {
        let mut container = Container::new(
            ConstrainedBox::new(WarpIcon::X.to_warpui_icon(meta_color).finish())
                .with_width(GROUP_ACTION_BUTTON_ICON_SIZE)
                .with_height(GROUP_ACTION_BUTTON_ICON_SIZE)
                .finish(),
        )
        .with_padding(Padding::uniform(GROUP_ACTION_BUTTON_PADDING))
        .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.)));
        if button_state.is_hovered() {
            container = container.with_background(internal_colors::fg_overlay_3(theme));
        }
        container.finish()
    })
    .with_cursor(Cursor::PointingHand)
    .on_click(move |ctx, _, _| {
        ctx.dispatch_typed_action(WorkspaceAction::CloseTab(tab_index));
    })
    .finish();

    let button_row = Flex::row()
        .with_main_axis_size(MainAxisSize::Min)
        .with_cross_axis_alignment(CrossAxisAlignment::Center)
        .with_spacing(GROUP_ACTION_BUTTON_GAP)
        .with_child(kebab_button)
        .with_child(close_button)
        .finish();

    let belt_border_color = internal_colors::neutral_4(theme);
    let belt = Hoverable::new(action_buttons_mouse_state, move |_| {
        Container::new(button_row)
            .with_background(ThemeFill::Solid(internal_colors::neutral_3(theme)))
            .with_border(Border::all(1.).with_border_fill(ThemeFill::Solid(belt_border_color)))
            .with_padding(Padding::uniform(GROUP_ACTION_BUTTON_PADDING))
            .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.)))
            .finish()
    })
    .with_defer_events_to_children()
    .finish();

    SavePosition::new(belt, &vtab_action_buttons_position_id(tab_index)).finish()
}

/// Renders the same vertical tab group element used by the live vertical
/// tabs panel, so the floating chip during a cross-window tab drag matches
/// the source vertical-tabs row exactly. Constructed with neutral state
/// (no drag/hover indicators) since the snapshot doesn't represent an
/// in-progress local drag and isn't itself a drop target.
pub(crate) fn render_tab_group_for_drag_ghost(
    workspace: &Workspace,
    tab_index: usize,
    app: &AppContext,
) -> Box<dyn Element> {
    let Some(tab) = workspace.tabs.get(tab_index) else {
        return Empty::new().finish();
    };
    let drag_state = TabGroupDragState {
        is_any_pane_dragging: false,
        insert_before_index: 0,
        insert_after_index: None,
    };
    render_tab_group_internal(
        &workspace.vertical_tabs_panel,
        workspace,
        tab_index,
        tab,
        None,
        drag_state,
        true, // for_drag_ghost
        app,
    )
}

pub(super) fn render_group_header(
    props: GroupHeaderProps<'_>,
    app: &AppContext,
) -> Box<dyn Element> {
    let GroupHeaderProps {
        tab_index,
        pane_group,
        is_being_renamed,
        rename_editor,
        header_mouse_state,
    } = props;
    let appearance = Appearance::as_ref(app);
    let theme = appearance.theme();
    let title = pane_group.display_title(app);
    let title = if title.is_empty() {
        crate::t!("vertical-tabs-untitled-tab")
    } else {
        title
    };
    let font_family = appearance.ui_font_family();
    let title_color = theme.sub_text_color(theme.background());

    Hoverable::new(header_mouse_state, move |_header_state| {
        Container::new(if is_being_renamed {
            TextInput::new(
                rename_editor.clone(),
                UiComponentStyles::default()
                    .set_background(ElementFill::None)
                    .set_border_radius(CornerRadius::with_all(Radius::Pixels(0.)))
                    .set_border_width(0.),
            )
            .build()
            .finish()
        } else {
            Text::new_inline(title.clone(), font_family, 10.)
                .with_clip(ClipConfig::ellipsis())
                .with_color(title_color.into())
                .finish()
        })
        .with_padding(
            Padding::uniform(0.)
                .with_left(GROUP_HORIZONTAL_PADDING)
                .with_right(GROUP_HORIZONTAL_PADDING)
                .with_top(GROUP_HEADER_VERTICAL_PADDING)
                .with_bottom(GROUP_HEADER_VERTICAL_PADDING),
        )
        .finish()
    })
    .on_click(move |ctx, _, _| {
        if !is_being_renamed {
            ctx.dispatch_typed_action(WorkspaceAction::ActivateTab(tab_index));
        }
    })
    .on_double_click(move |ctx, _, _| {
        ctx.dispatch_typed_action(WorkspaceAction::RenameTab(tab_index));
    })
    .with_cursor(Cursor::PointingHand)
    .finish()
}

pub(super) fn uses_outer_group_container(
    display_granularity: VerticalTabsDisplayGranularity,
) -> bool {
    matches!(display_granularity, VerticalTabsDisplayGranularity::Panes)
}

impl PaneGroup {
    pub(super) fn resolve_pane_type(&self, pane_id: PaneId, _app: &AppContext) -> TypedPane<'_> {
        match pane_id.pane_type() {
            IPaneType::Terminal => TypedPane::Terminal(
                self.downcast_pane_by_id::<TerminalPane>(pane_id)
                    .expect("IPaneType::Terminal must correspond to a TerminalPane"),
            ),
            IPaneType::Code => TypedPane::Code(
                self.downcast_pane_by_id::<CodePane>(pane_id)
                    .expect("IPaneType::Code must correspond to a CodePane"),
            ),
            IPaneType::File => TypedPane::File,
            IPaneType::Settings => TypedPane::Settings,
            // Zap Wave 7-3:`EnvironmentManagement` arm 随 variant 一同物理删。
            IPaneType::Welcome | IPaneType::DeferredPlaceholder => TypedPane::Other,
            #[cfg(test)]
            IPaneType::Dummy => TypedPane::Other,
        }
    }
}

pub(super) fn compute_tab_group_color_mode(
    tab: &TabData,
    pane_group: &PaneGroup,
    visible_pane_ids: &[PaneId],
    theme: &WarpTheme,
    app: &AppContext,
) -> TabGroupColorMode {
    // Manual override applies to the whole group.
    if !matches!(tab.selected_color, SelectedTabColor::Unset) {
        return match tab.color() {
            Some(color) => TabGroupColorMode::Uniform(
                color.to_ansi_color(&theme.terminal_colors().normal).into(),
            ),
            None => TabGroupColorMode::None,
        };
    }

    let dir_colors = TabSettings::as_ref(app)
        .directory_tab_colors
        .value()
        .clone();
    let per_pane: HashMap<PaneId, Option<AnsiColorIdentifier>> = visible_pane_ids
        .iter()
        .map(|&pane_id| {
            let color = if let Some(tv) = pane_group.terminal_view_from_pane_id(pane_id, app) {
                // Terminal pane: determine color from CWD.
                tv.as_ref(app).pwd_if_local(app).and_then(|cwd| {
                    dir_colors
                        .color_for_directory(Path::new(&cwd))
                        .and_then(|c| c.ansi_color())
                })
            } else if let Some(code_view) = pane_group.code_view_from_pane_id(pane_id, app) {
                // Code pane: determine color from the open file path using longest-prefix
                // matching against configured directories, so e.g. warp-internal/code.rs
                // inherits the color assigned to warp-internal.
                code_view
                    .as_ref(app)
                    .local_path(app)
                    .as_deref()
                    .and_then(|file_path| {
                        dir_colors
                            .color_for_directory(file_path)
                            .and_then(|c| c.ansi_color())
                    })
            } else {
                // Other non-terminal panes (notebook, workflow, etc.): fall back to the
                // cached directory color from the tab's last active terminal.
                tab.default_directory_color
            };
            (pane_id, color)
        })
        .collect();

    let has_uncolored = per_pane.values().any(|c| c.is_none());
    let mut distinct_colors: Vec<AnsiColorIdentifier> = Vec::new();
    for color in per_pane.values().flatten() {
        if !distinct_colors.contains(color) {
            distinct_colors.push(*color);
        }
    }

    // Uniform only when every pane has a color and they all match.
    let is_uniform = !has_uncolored && distinct_colors.len() == 1;

    if distinct_colors.is_empty() {
        TabGroupColorMode::None
    } else if is_uniform {
        let color = distinct_colors[0];
        TabGroupColorMode::Uniform(color.to_ansi_color(&theme.terminal_colors().normal).into())
    } else {
        let theme_map = per_pane
            .into_iter()
            .map(|(id, c)| {
                let fill = c.map(|c| c.to_ansi_color(&theme.terminal_colors().normal).into());
                (id, fill)
            })
            .collect();
        TabGroupColorMode::PerPane(theme_map)
    }
}
