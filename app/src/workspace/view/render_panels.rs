//! Panels, status bar and activity bar rendering.

use super::*;

impl Workspace {
    pub(super) fn render_agent_management_view_button(
        &self,
        _appearance: &Appearance,
        _ctx: &AppContext,
    ) -> Box<dyn Element> {
        warpui::elements::Empty::new().finish()
    }

    /// Như VS Code: khi đang mở một tab file, terminal chính hiện ở dưới file trong một panel kéo
    /// đổi cỡ được. Tab terminal vẫn là tab thường để xem toàn màn hình.
    pub(super) fn with_bottom_terminal(
        &self,
        content: Box<dyn Element>,
        app: &AppContext,
        appearance: &Appearance,
    ) -> Box<dyn Element> {
        let is_file_tab = !self
            .active_tab_pane_group()
            .as_ref(app)
            .focused_pane_id(app)
            .is_terminal_pane();
        if !is_file_tab {
            return content;
        }
        let dock = self.tabs.iter().enumerate().find(|(index, tab)| {
            *index != self.active_tab_index
                && tab
                    .pane_group
                    .as_ref(app)
                    .focused_pane_id(app)
                    .is_terminal_pane()
        });
        let Some((_, dock_tab)) = dock else {
            return content;
        };
        let terminal = Container::new(ChildView::new(&dock_tab.pane_group).finish())
            .with_background(appearance.theme().panel_background())
            .with_border(Border::top(1.).with_border_fill(appearance.theme().outline()))
            .finish();
        let terminal = Resizable::new(self.bottom_terminal_height.clone(), terminal)
            .with_dragbar_side(DragBarSide::Top)
            .on_resize(|ctx, _| ctx.notify())
            .with_bounds_callback(Box::new(|window_size| {
                (
                    BOTTOM_TERMINAL_MIN_HEIGHT,
                    (window_size.y() * 0.8).max(BOTTOM_TERMINAL_MIN_HEIGHT),
                )
            }))
            .finish();
        Flex::column()
            .with_child(Shrinkable::new(1., content).finish())
            .with_child(terminal)
            .finish()
    }

    pub(super) fn render_theme_chooser(&self) -> Box<dyn Element> {
        let theme_chooser = ChildView::new(&self.theme_chooser_view).finish();
        ConstrainedBox::new(theme_chooser)
            .with_max_width(240.0)
            .finish()
    }

    #[cfg(not(target_family = "wasm"))]
    pub(super) fn render_resource_center(&self) -> Box<dyn Element> {
        ConstrainedBox::new(ChildView::new(&self.resource_center_view).finish())
            .with_width(RESOURCE_CENTER_WIDTH)
            .finish()
    }

    pub(super) fn render_panel(
        &self,
        app: &AppContext,
        contents: Box<dyn Element>,
        side: &PanelPosition,
    ) -> Box<dyn Element> {
        let appearance = Appearance::as_ref(app);

        let mut col = Flex::column().with_main_axis_size(MainAxisSize::Max);
        let mut contents = contents;

        let traffic_light_data = traffic_light_data(app, self.window_id);
        let vertical_tabs_active =
            FeatureFlag::VerticalTabs.is_enabled() && *TabSettings::as_ref(app).use_vertical_tabs;
        // Add a spacer for the traffic light buttons on Windows/Linux.
        if traffic_light_data.is_some_and(|data| data.side == TrafficLightSide::Right)
            && *side == PanelPosition::Right
            && !vertical_tabs_active
        {
            col.add_child(
                ConstrainedBox::new(Empty::new().finish())
                    .with_height(TAB_BAR_HEIGHT)
                    .finish(),
            );
            contents = Container::new(contents)
                .with_border(Border::top(1.).with_border_fill(appearance.theme().surface_2()))
                .finish();
        }
        col.add_child(Shrinkable::new(1.0, contents).finish());

        self.wrap_in_panel_surface(appearance, side, col.finish(), *PANEL_CORNER_RADIUS)
    }

    pub(super) fn wrap_in_panel_surface(
        &self,
        appearance: &Appearance,
        side: &PanelPosition,
        contents: Box<dyn Element>,
        corner_radius: CornerRadius,
    ) -> Box<dyn Element> {
        // Themes that define a side bar color (e.g. Dark Modern) get a flat, borderless panel
        // like VS Code; the separator line is drawn by `render_panel_separator`.
        if let Some(side_bar) = appearance.theme().surfaces().side_bar {
            return Container::new(contents)
                .with_background(Fill::Solid(side_bar))
                .finish();
        }

        let mut container = Container::new(contents)
            .with_background(appearance.theme().surface_1().with_opacity(90))
            .with_corner_radius(corner_radius);

        match side {
            PanelPosition::Left => container = container.with_margin_right(2.0),
            PanelPosition::Right => container = container.with_margin_left(2.0),
        };

        container.finish()
    }

    pub(super) fn render_panel_separator(app: &AppContext) -> Box<dyn Element> {
        let appearance = Appearance::as_ref(app);
        ConstrainedBox::new(
            Rect::new()
                .with_background_color(
                    appearance
                        .theme()
                        .surfaces()
                        .border
                        .unwrap_or_else(|| appearance.theme().outline().into_solid()),
                )
                .finish(),
        )
        .with_width(1.0)
        .finish()
    }

    pub(super) fn add_panel_with_separator(
        panels_view: &mut Flex,
        prev_panel_added: &mut bool,
        panel: Option<Box<dyn Element>>,
        app: &AppContext,
    ) {
        if let Some(panel) = panel {
            if *prev_panel_added {
                panels_view.add_child(Self::render_panel_separator(app));
            }
            panels_view.add_child(panel);
            *prev_panel_added = true;
        }
    }

    pub(super) fn render_status_bar(&self, app: &AppContext) -> Box<dyn Element> {
        let pane_group = self.active_tab_pane_group().as_ref(app);
        let file_path = pane_group.focused_code_file_path(app);
        // A file tab has no shell of its own, so fall back to the nearest tab that does.
        let terminal = pane_group.active_session_view(app).or_else(|| {
            self.tabs
                .iter()
                .find_map(|tab| tab.pane_group.as_ref(app).active_session_view(app))
        });
        let context = StatusContext {
            git_branch: terminal
                .as_ref()
                .and_then(|terminal| terminal.as_ref(app).current_git_branch(app)),
            git_changes: terminal
                .as_ref()
                .and_then(|terminal| terminal.as_ref(app).current_git_files_changed(app)),
            language: file_path
                .as_deref()
                .and_then(languages::language_by_filename)
                .map(|language| language.display_name().to_string()),
            is_terminal: file_path.is_none(),
            cursor: pane_group.focused_code_cursor_status(app),
            syntax_errors: pane_group.focused_code_syntax_errors(app),
        };
        render_status_bar(
            build_items(context),
            &self.status_bar_mouse_states,
            Appearance::as_ref(app),
        )
    }

    pub(super) fn render_activity_bar(&self, app: &AppContext) -> Box<dyn Element> {
        let left_panel_open = self.active_tab_pane_group().as_ref(app).left_panel_open;
        let active_view = self.left_panel_view.as_ref(app).active_view();
        let explorer_active = left_panel_open && active_view == ToolPanelView::ProjectExplorer;
        let search_active =
            left_panel_open && matches!(active_view, ToolPanelView::GlobalSearch { .. });
        let source_control_active = left_panel_open && active_view == ToolPanelView::SourceControl;
        let [explorer_state, search_state, review_state, folder_state, source_control_state] =
            self.activity_bar_mouse_states.clone();

        let mut items = vec![];
        if self
            .left_panel_views
            .contains(&ToolPanelView::ProjectExplorer)
        {
            items.push(ActivityBarItem {
                icon: Icon::FileCopy,
                tooltip: crate::t!("workspace-left-panel-project-explorer"),
                action: WorkspaceAction::ToggleProjectExplorer,
                is_active: explorer_active,
                mouse_state: explorer_state,
            });
        }
        if self
            .left_panel_views
            .iter()
            .any(|view| matches!(view, ToolPanelView::GlobalSearch { .. }))
        {
            items.push(ActivityBarItem {
                icon: Icon::Search,
                tooltip: crate::t!("workspace-left-panel-global-search"),
                action: WorkspaceAction::ToggleGlobalSearch,
                is_active: search_active,
                mouse_state: search_state,
            });
        }
        if self
            .left_panel_views
            .contains(&ToolPanelView::SourceControl)
        {
            items.push(ActivityBarItem {
                icon: Icon::GitBranch,
                tooltip: crate::t!("workspace-activity-bar-source-control"),
                action: WorkspaceAction::ToggleSourceControl,
                is_active: source_control_active,
                mouse_state: source_control_state,
            });
        }
        items.push(ActivityBarItem {
            icon: Icon::Diff,
            tooltip: crate::t!("workspace-right-panel-code-review"),
            action: WorkspaceAction::ToggleRightPanel,
            is_active: self.current_workspace_state.is_right_panel_open(),
            mouse_state: review_state,
        });
        items.push(ActivityBarItem {
            icon: Icon::Folder,
            tooltip: crate::t!("workspace-activity-bar-open-folder"),
            action: WorkspaceAction::OpenRepository { path: None },
            is_active: false,
            mouse_state: folder_state,
        });
        render_activity_bar(items, Appearance::as_ref(app))
    }

    pub(super) fn render_panels(
        &self,
        app: &AppContext,
        terminal_view: Box<dyn Element>,
        hide_vertical_tabs: bool,
    ) -> Box<dyn Element> {
        let mut panels_view = Flex::row();
        let mut prev_panel_added = false;

        if *TabSettings::as_ref(app).show_activity_bar {
            panels_view.add_child(self.render_activity_bar(app));
        }

        // Config-driven vertical-tabs-era panels (left side).
        // Hidden for simplified WASM views (notebooks, shared sessions, etc.)
        // where these panels are unnecessary.
        let vertical_tabs_active = !hide_vertical_tabs
            && FeatureFlag::VerticalTabs.is_enabled()
            && *TabSettings::as_ref(app).use_vertical_tabs;

        // In vertical tabs mode, config-driven panels are rendered here.
        // In horizontal tabs mode, they're rendered inside render_banner_and_active_tab.
        if vertical_tabs_active {
            let config = TabSettings::as_ref(app)
                .header_toolbar_chip_selection
                .clone();
            let pane_group = self.active_tab_pane_group().as_ref(app);
            // Tabs list on top, file explorer below, sharing one column.
            let stacked = self.vertical_tabs_panel_open
                && pane_group.left_panel_open
                && HeaderToolbarItemKind::TabsPanel.is_available(app)
                && HeaderToolbarItemKind::ToolsPanel.is_available(app)
                && !warpui::platform::is_mobile_device();

            for item in config.left_items() {
                let panel = match item {
                    HeaderToolbarItemKind::TabsPanel if stacked => {
                        Some(self.render_tabs_and_tools_stacked(&config, app))
                    }
                    HeaderToolbarItemKind::ToolsPanel if stacked => None,
                    _ => self.render_config_panel(&item, pane_group, &config, app),
                };
                Self::add_panel_with_separator(&mut panels_view, &mut prev_panel_added, panel, app);
            }
        }

        // Theme chooser (workspace-level, not configurable).
        // Uses wrap_in_panel_surface which adds margin for its own visual separation,
        // so we add a separator before it only if a config panel is to its left, then
        // reset the flag so no separator is added between the theme chooser and the terminal.
        if self.current_workspace_state.is_theme_chooser_open {
            if prev_panel_added {
                panels_view.add_child(Self::render_panel_separator(app));
            }
            panels_view.add_child(self.render_panel(
                app,
                self.render_theme_chooser(),
                &PanelPosition::Left,
            ));
            prev_panel_added = false;
        }

        if prev_panel_added {
            panels_view.add_child(Self::render_panel_separator(app));
        }
        // The outer workspace container in `render` already paints the terminal
        // background fill, so don't paint it again here (see APP-4328).
        panels_view = panels_view.with_child(Shrinkable::new(1.0, terminal_view).finish());
        prev_panel_added = true;

        if vertical_tabs_active {
            let config = TabSettings::as_ref(app)
                .header_toolbar_chip_selection
                .clone();
            let pane_group = self.active_tab_pane_group().as_ref(app);

            for item in config.right_items() {
                Self::add_panel_with_separator(
                    &mut panels_view,
                    &mut prev_panel_added,
                    self.render_config_panel(&item, pane_group, &config, app),
                    app,
                );
            }

            if pane_group.right_panel_open && pane_group.is_right_panel_maximized {
                Self::add_panel_with_separator(
                    &mut panels_view,
                    &mut prev_panel_added,
                    self.render_config_panel_maximized(pane_group, &config, app),
                    app,
                );
            }
        }

        #[cfg(target_family = "wasm")]
        if !warpui::platform::wasm::is_mobile_device()
            && self
                .current_workspace_state
                .is_transcript_details_panel_open
        {
            if let Some(panel_content) = self.render_transcript_details_panel(app) {
                panels_view = panels_view.with_child(panel_content);
            }
        }

        // Resource center and AI assistant are workspace-level panels, not configurable.
        #[cfg(not(target_family = "wasm"))]
        if self.current_workspace_state.is_right_panel_open() {
            let right_panel_content = if self.current_workspace_state.is_resource_center_open {
                Some(self.render_panel(app, self.render_resource_center(), &PanelPosition::Right))
            } else {
                log::warn!(
                    "is_right_panel_open() returned true, but the resource center is not open"
                );
                None
            };

            if let Some(right_panel_content) = right_panel_content {
                panels_view = panels_view.with_child(right_panel_content);
            }
        }

        panels_view.finish()
    }

    pub(super) fn is_mailbox_on_left(config: &HeaderToolbarChipSelection) -> bool {
        config
            .left_items()
            .contains(&HeaderToolbarItemKind::NotificationsMailbox)
    }

    pub(super) fn tabs_panel_side(config: &HeaderToolbarChipSelection) -> PanelPosition {
        if config
            .left_items()
            .contains(&HeaderToolbarItemKind::TabsPanel)
        {
            PanelPosition::Left
        } else {
            PanelPosition::Right
        }
    }

    /// Renders a configurable panel for the given toolbar item, if it is open.
    /// Returns `None` if the panel should not be rendered (item not available,
    /// panel not open, or item is not a panel type).
    pub(super) fn render_config_panel(
        &self,
        item: &HeaderToolbarItemKind,
        pane_group: &PaneGroup,
        config: &HeaderToolbarChipSelection,
        app: &AppContext,
    ) -> Option<Box<dyn Element>> {
        if !item.is_available(app) || !item.is_panel() {
            return None;
        }
        match item {
            HeaderToolbarItemKind::TabsPanel => {
                if !self.vertical_tabs_panel_open {
                    return None;
                }
                Some(
                    SavePosition::new(
                        self.render_vertical_tabs_panel(Self::tabs_panel_side(config), app),
                        VERTICAL_TABS_PANEL_POSITION_ID,
                    )
                    .finish(),
                )
            }
            HeaderToolbarItemKind::ToolsPanel => {
                if !pane_group.left_panel_open || warpui::platform::is_mobile_device() {
                    return None;
                }
                self.left_panel_view.as_ref(app).set_embedded(false);
                Some(ChildView::new(&self.left_panel_view).finish())
            }
            HeaderToolbarItemKind::CodeReview => {
                if !pane_group.right_panel_open {
                    return None;
                }
                if pane_group.is_right_panel_maximized {
                    return None;
                }
                Some(ChildView::new(&self.right_panel_view).finish())
            }
            HeaderToolbarItemKind::AgentManagement
            | HeaderToolbarItemKind::NotificationsMailbox => None,
        }
    }

    /// Renders the maximized code review panel if it is configured and maximized.
    pub(super) fn render_config_panel_maximized(
        &self,
        pane_group: &PaneGroup,
        _config: &HeaderToolbarChipSelection,
        app: &AppContext,
    ) -> Option<Box<dyn Element>> {
        if !pane_group.right_panel_open || !pane_group.is_right_panel_maximized {
            return None;
        }
        if !HeaderToolbarItemKind::CodeReview.is_available(app) {
            return None;
        }
        Some(Shrinkable::new(1.0, ChildView::new(&self.right_panel_view).finish()).finish())
    }

    /// Offset positioning for global toasts.
    // TODO: update positioning based on input mode.
    pub(super) fn global_toast_positioning(&self) -> OffsetPositioning {
        OffsetPositioning::offset_from_save_position_element(
            TAB_CONTENT_POSITION_ID,
            vec2f(0., 16.),
            PositionedElementOffsetBounds::WindowByPosition,
            PositionedElementAnchor::TopMiddle,
            ChildAnchor::TopMiddle,
        )
    }

    /// Offset positioning for the update toast.
    pub(super) fn update_toast_positioning(
        &self,
        input_position_id: String,
        app: &AppContext,
    ) -> OffsetPositioning {
        let input_mode = InputModeSettings::as_ref(app).input_mode.value();

        match input_mode {
            InputMode::PinnedToBottom => OffsetPositioning::offset_from_save_position_element(
                input_position_id,
                vec2f(-16., -16.),
                PositionedElementOffsetBounds::WindowByPosition,
                PositionedElementAnchor::TopRight,
                ChildAnchor::BottomRight,
            ),
            InputMode::PinnedToTop => OffsetPositioning::offset_from_save_position_element(
                input_position_id,
                vec2f(-16., 16.),
                PositionedElementOffsetBounds::WindowByPosition,
                PositionedElementAnchor::BottomRight,
                ChildAnchor::TopRight,
            ),
            InputMode::Waterfall => OffsetPositioning::offset_from_parent(
                vec2f(-16., -16.),
                ParentOffsetBounds::WindowByPosition,
                ParentAnchor::BottomRight,
                ChildAnchor::BottomRight,
            ),
        }
    }
}
