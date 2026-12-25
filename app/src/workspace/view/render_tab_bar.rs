//! Tab bar and title bar rendering.

use super::*;

impl Workspace {
    /// Returns the type of simplified WASM tab bar content to display, if any.
    /// Used to determine whether to show the simplified tab bar layout on WASM.
    #[cfg(target_family = "wasm")]
    pub(super) fn get_simplified_wasm_tab_bar_content(
        &self,
        ctx: &AppContext,
    ) -> Option<SimplifiedWasmTabBarContent> {
        let pane_group = self.active_tab_pane_group().as_ref(ctx);

        // Check if focused pane is a terminal with special state
        if let Some(terminal_view) = pane_group.focused_session_view(ctx) {
            let model = terminal_view.as_ref(ctx).model.lock();

            // Conversation transcript viewer takes priority
            if model.is_conversation_transcript_viewer() {
                return Some(SimplifiedWasmTabBarContent::ConversationTranscript {
                    task_id: model.ambient_agent_task_id(),
                });
            }
        }

        // Check if focused pane is a Zap Drive object
        let focused_pane_id = pane_group.focused_pane_id(ctx);
        if focused_pane_id.is_warp_drive_object_pane() {
            return Some(SimplifiedWasmTabBarContent::WarpDriveObject);
        }

        None
    }

    // Zap:删除 open_shared_objects_creation_denied_modal(云端 Drive 配额拒绝弹窗)

    pub(super) fn render_tab_in_tab_bar(
        &self,
        tab_index: usize,
        tab_bar_state: TabBarState,
        ctx: &AppContext,
    ) -> Box<dyn Element> {
        let tab = &self.tabs[tab_index];
        let close_button_position = if FeatureFlag::TabCloseButtonOnLeft.is_enabled() {
            TabSettings::as_ref(ctx).close_button_position
        } else {
            TabCloseButtonPosition::default()
        };

        let is_drag_target = self
            .hovered_tab_index
            .as_ref()
            .is_some_and(|hovered_index| match hovered_index {
                TabBarHoverIndex::OverTab(idx) => *idx == tab_index,
                TabBarHoverIndex::BeforeTab(_) => false,
            });

        TabComponent::new(
            tab_index,
            tab_bar_state,
            tab,
            self.tab_rename_editor.clone(),
            close_button_position,
            is_drag_target,
            ctx,
        )
        .with_title(self.disambiguated_tab_titles(ctx).swap_remove(tab_index))
        .build()
        .finish()
    }

    /// Tab titles where file tabs sharing a name get a folder suffix.
    pub(super) fn disambiguated_tab_titles(&self, ctx: &AppContext) -> Vec<String> {
        let entries: Vec<_> = self
            .tabs
            .iter()
            .map(|tab| {
                let pane_group = tab.pane_group.as_ref(ctx);
                (
                    pane_group.display_title(ctx),
                    pane_group.focused_code_file_path(ctx),
                )
            })
            .collect();
        crate::tab::tab_titles(&entries)
    }

    /// Renders the tab at `tab_index` using the same render code path the live
    /// tab bar uses, so the floating chip during a cross-window tab drag
    /// matches the source tab exactly. Dispatches to the vertical tab group
    /// renderer when the source layout was vertical, and to `TabComponent`
    /// (via `render_tab_in_tab_bar`) when it was horizontal. Constructed with
    /// neutral `TabBarState` so the snapshot doesn't carry over local-drag or
    /// rename state.
    pub(crate) fn render_tab_for_drag_ghost(
        &self,
        tab_index: usize,
        was_vertical: bool,
        ctx: &AppContext,
    ) -> Box<dyn Element> {
        if tab_index >= self.tabs.len() {
            return Empty::new().finish();
        }
        if was_vertical {
            vertical_tabs::render_tab_group_for_drag_ghost(self, tab_index, ctx)
        } else {
            let tab = &self.tabs[tab_index];
            let close_button_position = if FeatureFlag::TabCloseButtonOnLeft.is_enabled() {
                TabSettings::as_ref(ctx).close_button_position
            } else {
                TabCloseButtonPosition::default()
            };
            let tab_bar_state = TabBarState {
                tab_count: self.tabs.len(),
                active_tab_index: Some(tab_index),
                is_any_tab_renaming: false,
                is_any_tab_dragging: false,
                hover_fixed_width: None,
            };
            // `.for_drag_ghost()` makes the resulting element skip the
            // outer `SavePosition`, `Draggable`, and `DropTarget` wrappers
            // so the chip overlay doesn't pollute the target window's
            // position cache (see `TabComponent::for_drag_ghost`).
            TabComponent::new(
                tab_index,
                tab_bar_state,
                tab,
                self.tab_rename_editor.clone(),
                close_button_position,
                false,
                ctx,
            )
            .for_drag_ghost()
            .build()
            .finish()
        }
    }

    pub(super) fn render_left_toggle_button(
        &self,
        appearance: &Appearance,
        ctx: &AppContext,
    ) -> Box<dyn Element> {
        let vertical_tabs_active =
            FeatureFlag::VerticalTabs.is_enabled() && *TabSettings::as_ref(ctx).use_vertical_tabs;

        let (is_active, tooltip_text, action, keybinding_name, save_position_id) =
            if vertical_tabs_active {
                (
                    self.vertical_tabs_panel_open,
                    crate::t!("workspace-tabs-panel-tooltip"),
                    WorkspaceAction::ToggleVerticalTabsPanel,
                    "workspace:toggle_vertical_tabs_panel",
                    "workspace:toggle_vertical_tabs_panel",
                )
            } else {
                let tooltip = if self.left_panel_views.len() <= 1 {
                    match self
                        .left_panel_views
                        .first()
                        .copied()
                        .unwrap_or(ToolPanelView::ProjectExplorer)
                    {
                        ToolPanelView::ProjectExplorer => {
                            crate::t!("workspace-left-panel-project-explorer")
                        }
                        ToolPanelView::GlobalSearch { .. } => {
                            crate::t!("workspace-left-panel-global-search")
                        }
                        ToolPanelView::SourceControl => {
                            crate::t!("workspace-activity-bar-source-control")
                        }
                    }
                } else {
                    crate::t!("workspace-tools-panel-tooltip")
                };
                (
                    self.active_tab_pane_group().as_ref(ctx).left_panel_open,
                    tooltip,
                    WorkspaceAction::ToggleLeftPanel,
                    "workspace:toggle_left_panel",
                    "workspace:toggle_left_panel",
                )
            };

        SavePosition::new(
            Container::new(
                Align::new(
                    self.render_tab_bar_icon_button(
                        appearance,
                        icons::Icon::Menu,
                        &self.mouse_states.left_panel_icon,
                        action,
                        tooltip_text.to_string(),
                        keybinding_name_to_display_string(keybinding_name, ctx),
                        is_active,
                        false,
                    )
                    .finish(),
                )
                .finish(),
            )
            .finish(),
            save_position_id,
        )
        .finish()
    }

    pub(super) fn render_tools_panel_button(
        &self,
        appearance: &Appearance,
        ctx: &AppContext,
    ) -> Box<dyn Element> {
        let is_active = self.active_tab_pane_group().as_ref(ctx).left_panel_open;

        let tooltip_text = if self.left_panel_views.len() <= 1 {
            match self
                .left_panel_views
                .first()
                .copied()
                .unwrap_or(ToolPanelView::ProjectExplorer)
            {
                ToolPanelView::ProjectExplorer => {
                    crate::t!("workspace-left-panel-project-explorer")
                }
                ToolPanelView::GlobalSearch { .. } => {
                    crate::t!("workspace-left-panel-global-search")
                }
                ToolPanelView::SourceControl => {
                    crate::t!("workspace-activity-bar-source-control")
                }
            }
        } else {
            crate::t!("workspace-tools-panel-tooltip")
        };

        SavePosition::new(
            Container::new(
                Align::new(
                    self.render_tab_bar_icon_button(
                        appearance,
                        icons::Icon::Tool2,
                        &self.mouse_states.tools_panel_icon,
                        WorkspaceAction::ToggleLeftPanel,
                        tooltip_text.to_string(),
                        keybinding_name_to_display_string("workspace:toggle_left_panel", ctx),
                        is_active,
                        false,
                    )
                    .finish(),
                )
                .finish(),
            )
            .finish(),
            "workspace:toggle_left_panel",
        )
        .finish()
    }

    pub(super) fn render_right_panel_button(
        &self,
        appearance: &Appearance,
        ctx: &AppContext,
    ) -> Box<dyn Element> {
        let is_active = self.active_tab_pane_group().as_ref(ctx).right_panel_open;
        let is_enabled = Self::should_enable_file_tree_and_global_search_for_pane_group(
            self.active_tab_pane_group().as_ref(ctx),
        );
        let disable = !is_enabled;

        let theme = appearance.theme();
        let font_color = if disable {
            theme.disabled_text_color(theme.background())
        } else if is_active {
            theme.main_text_color(theme.background())
        } else {
            theme.sub_text_color(theme.background())
        };

        // Build the button content: Diff icon + optional diff stats
        let icon = ConstrainedBox::new(icons::Icon::Diff.to_warpui_icon(font_color).finish())
            .with_width(16.)
            .with_height(16.)
            .finish();

        let show_diff_stats = *TabSettings::as_ref(ctx).show_code_review_diff_stats;

        let line_changes = if show_diff_stats {
            self.active_tab_pane_group()
                .as_ref(ctx)
                .active_session_view(ctx)
                .and_then(|tv| tv.as_ref(ctx).current_diff_line_changes(ctx))
                .filter(|lc| {
                    // Only show the stat badge when there are actual line-level changes
                    // (files_changed alone, e.g. mode-only changes, is not surfaced here).
                    lc.lines_added > 0 || lc.lines_removed > 0
                })
        } else {
            None
        };

        let has_stats = line_changes.is_some();

        let mut row = Flex::row().with_cross_axis_alignment(CrossAxisAlignment::Center);
        row.add_child(icon);

        if let Some(lc) = line_changes {
            let stat = |value: u32, prefix: &str, color: ColorU| -> Box<dyn Element> {
                Container::new(
                    Text::new_inline(format!("{prefix}{value}"), appearance.ui_font_family(), 12.)
                        .with_color(color)
                        .with_style(Properties::default().weight(Weight::Semibold))
                        .finish(),
                )
                .with_margin_left(4.)
                .finish()
            };
            row.add_child(stat(lc.lines_added, "+", add_color(appearance)));
            row.add_child(stat(lc.lines_removed, "-", remove_color(appearance)));
        }

        let label = row.finish();

        // The diff icon SVG has intrinsic horizontal whitespace in its 14px viewBox: its visible
        // paths start around x=3 and end around x=11. When stats are shown, equal container padding
        // makes the gap between the button edge and the visible icon look wider than the gap after
        // the text. Locally compensate for that artwork padding without changing the shared icon.
        let (header_padding_left, header_padding_right) =
            if has_stats { (5., 8.) } else { (4., 4.) };
        let default_styles = UiComponentStyles {
            font_color: Some(font_color.into()),
            font_size: Some(12.),
            font_weight: Some(Weight::Medium),
            font_family_id: Some(appearance.ui_font_family()),
            height: Some(24.),
            border_radius: Some(CornerRadius::with_all(Radius::Pixels(4.))),
            border_width: Some(0.),
            padding: Some(Coords {
                top: 0.,
                bottom: 0.,
                left: header_padding_left,
                right: header_padding_right,
            }),
            ..Default::default()
        };

        let hover_styles = UiComponentStyles {
            background: Some(theme.surface_2().into()),
            ..default_styles
        };

        let clicked_styles = UiComponentStyles {
            background: Some(theme.background().into()),
            ..default_styles
        };

        let mut button = Button::new(
            self.mouse_states.right_panel_icon.clone(),
            default_styles,
            Some(hover_styles),
            Some(clicked_styles),
            None,
        )
        .with_custom_label(label);

        if is_active {
            button = button.active().with_active_styles(UiComponentStyles {
                background: Some(internal_colors::fg_overlay_3(theme).into()),
                ..UiComponentStyles::default()
            });
        }

        let hoverable = if disable {
            button.build().disable()
        } else {
            button
                .with_tooltip(self.render_tab_bar_icon_button_tooltip(
                    appearance,
                    crate::t!("workspace-code-review-panel-tooltip"),
                    keybinding_name_to_display_string("workspace:toggle_right_panel", ctx),
                ))
                .build()
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(WorkspaceAction::ToggleRightPanel);
                })
        };

        SavePosition::new(
            Container::new(Align::new(hoverable.finish()).finish()).finish(),
            "workspace:right_panel_button",
        )
        .finish()
    }

    /// Renders an invisible rect for detecting hovers over the tab bar.
    pub(super) fn render_tab_bar_hover_area(&self) -> Box<dyn Element> {
        self.render_tab_bar_hoverable(
            ConstrainedBox::new(Empty::new().finish())
                .with_height(TAB_BAR_HOVER_HEIGHT)
                .finish(),
        )
    }

    /// Renders the provided content wrapped in the tab bar hover behavior.
    pub(super) fn render_tab_bar_hoverable(&self, content: Box<dyn Element>) -> Box<dyn Element> {
        Hoverable::new(self.tab_bar_hover_state.clone(), |_| content)
            .with_hover_out_delay(Duration::from_millis(500))
            .on_hover(|_is_hovered, ctx, _app, _position| {
                ctx.dispatch_typed_action(WorkspaceAction::SyncTrafficLights);
            })
            .finish()
    }

    pub(super) fn render_tab_hover_indicator(&self, appearance: &Appearance) -> Box<dyn Element> {
        ConstrainedBox::new(
            Rect::new()
                .with_background(appearance.theme().accent())
                .finish(),
        )
        .with_height(32.)
        .with_width(4.)
        .finish()
    }

    /// Renders the insertion slot for a cross-window ghost drag in the
    /// horizontal tab bar. Shows an empty space with `fg_overlay_1`
    /// background — identical to same-window drag's origin slot.
    pub(super) fn render_ghost_tab_slot(
        &self,
        appearance: &Appearance,
        ctx: &AppContext,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();
        let width = self.tab_fixed_width.or_else(|| {
            self.tabs.first().and_then(|_| {
                ctx.element_position_by_id_at_last_frame(self.window_id, tab_position_id(0))
                    .map(|rect| rect.width())
            })
        });
        let slot = Container::new(Empty::new().finish())
            .with_background(internal_colors::fg_overlay_1(theme))
            .finish();
        let inner = if let Some(w) = width {
            ConstrainedBox::new(slot).with_width(w).finish()
        } else {
            ConstrainedBox::new(slot)
                .with_min_width(80.)
                .with_max_width(200.)
                .finish()
        };
        Shrinkable::new(1.0, inner).finish()
    }

    pub(super) fn render_title_bar_search_bar(&self, appearance: &Appearance) -> Box<dyn Element> {
        let theme = appearance.theme();
        let text_color = theme.sub_text_color(theme.background());

        Hoverable::new(
            self.mouse_states.title_bar_search_bar.clone(),
            |mouse_state| {
                let row = Flex::row()
                    .with_cross_axis_alignment(CrossAxisAlignment::Center)
                    .with_spacing(10.)
                    .with_child(
                        ConstrainedBox::new(
                            icons::Icon::Search.to_warpui_icon(text_color).finish(),
                        )
                        .with_width(16.)
                        .with_height(16.)
                        .finish(),
                    )
                    .with_child(
                        Shrinkable::new(
                            1.,
                            Text::new_inline(
                                crate::t!("workspace-title-bar-search-placeholder"),
                                appearance.ui_font_family(),
                                14.,
                            )
                            .with_color(text_color.into())
                            .with_clip(ClipConfig::ellipsis())
                            .finish(),
                        )
                        .finish(),
                    )
                    .finish();

                ConstrainedBox::new(
                    Container::new(row)
                        .with_background(if mouse_state.is_hovered() {
                            internal_colors::fg_overlay_2(theme)
                        } else {
                            internal_colors::fg_overlay_1(theme)
                        })
                        .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.)))
                        .with_padding_left(16.)
                        .with_padding_right(16.)
                        .with_padding_top(4.)
                        .with_padding_bottom(4.)
                        .finish(),
                )
                .with_width(TITLE_BAR_SEARCH_BAR_MAX_WIDTH)
                .finish()
            },
        )
        .with_cursor(Cursor::PointingHand)
        .on_click(|ctx, _, _| {
            ctx.dispatch_typed_action(WorkspaceAction::OpenPalette {
                mode: PaletteMode::Command,
                source: PaletteSource::TitleBarSearchBar,
                query: None,
            });
        })
        .finish()
    }

    pub(super) fn render_tab_bar_contents(
        &self,
        hover_fixed_width: Option<f32>,
        appearance: &Appearance,
        ctx: &AppContext,
    ) -> Box<dyn Element> {
        let mut tab_bar = Flex::row().with_cross_axis_alignment(CrossAxisAlignment::Center);
        let is_web_anonymous_user = self
            .auth_state
            .is_user_web_anonymous_user()
            .unwrap_or_default();

        // Simplified mode for viewing Zap Drive objects, shared sessions, or conversation transcripts on WASM
        #[cfg(target_family = "wasm")]
        if let Some(content_type) = self.get_simplified_wasm_tab_bar_content(ctx) {
            // Use MainAxisAlignment::SpaceBetween and expand to fill width
            tab_bar = tab_bar
                .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .with_main_axis_size(MainAxisSize::Max);
            let bg_color = blended_colors::neutral_1(appearance.theme());

            // Left: Zap logo - clickable to link to warp.dev
            let warp_logo = Hoverable::new(self.mouse_states.warp_logo.clone(), |_state| {
                ConstrainedBox::new(
                    warp_core::ui::Icon::Zap
                        .to_warpui_icon(appearance.theme().foreground())
                        .finish(),
                )
                .with_height(24.)
                .with_width(24.)
                .finish()
            })
            .on_click(|ctx, _, _| {
                ctx.dispatch_typed_action(WorkspaceAction::OpenLink("https://warp.dev".to_owned()));
            })
            .with_cursor(Cursor::PointingHand)
            .finish();
            tab_bar.add_child(warp_logo);

            // Right: Info button + run history button (for agent sessions) + "Open in Zap" button
            let mut right_row = Flex::row()
                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                .with_main_axis_size(MainAxisSize::Min);

            // Show info button for conversation transcripts and shared sessions (if there's content to display)
            let should_show_info_button =
                !matches!(content_type, SimplifiedWasmTabBarContent::WarpDriveObject)
                    && self
                        .active_tab_pane_group()
                        .as_ref(ctx)
                        .focused_session_view(ctx)
                        .is_some_and(|view| {
                            Self::should_show_conversation_details_panel(&view, ctx)
                        });

            if should_show_info_button {
                right_row.add_child(
                    Container::new(ChildView::new(&self.transcript_info_button).finish())
                        .with_margin_right(8.)
                        .finish(),
                );
            }

            // Hide "Open in Zap" button on mobile devices
            if !warpui::platform::wasm::is_mobile_device() {
                right_row.add_child(ChildView::new(&self.open_in_warp_button).finish());
            }
            tab_bar.add_child(right_row.finish());

            return Container::new(tab_bar.finish())
                .with_background_color(bg_color)
                .with_border(
                    Border::bottom(1.0)
                        .with_border_fill(blended_colors::neutral_2(appearance.theme())),
                )
                .with_padding_left(24.)
                .with_padding_right(24.)
                .with_padding_top(4.)
                .with_padding_bottom(4.)
                .finish();
        }

        // Check if vertical tabs mode is active
        let vertical_tabs_active =
            FeatureFlag::VerticalTabs.is_enabled() && *TabSettings::as_ref(ctx).use_vertical_tabs;

        // Render config-driven left-side toolbar buttons (both horizontal and vertical tabs)
        let knowledge_center_closed = true;
        let config = TabSettings::as_ref(ctx)
            .header_toolbar_chip_selection
            .clone();
        if knowledge_center_closed && !self.is_theme_chooser_open() {
            let left_toolbar_buttons = config
                .left_items()
                .into_iter()
                .filter_map(|item| self.render_header_toolbar_button(&item, appearance, ctx))
                .collect::<Vec<_>>();
            let left_toolbar_button_count = left_toolbar_buttons.len();
            for (index, button) in left_toolbar_buttons.into_iter().enumerate() {
                let is_last_left_toolbar_button = index + 1 == left_toolbar_button_count;
                if !vertical_tabs_active && is_last_left_toolbar_button {
                    tab_bar.add_child(Container::new(button).with_margin_right(8.).finish());
                } else {
                    tab_bar.add_child(button);
                }
            }
        }

        if vertical_tabs_active {
            let mut right_controls = Flex::row()
                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                .with_main_axis_size(MainAxisSize::Min);

            self.add_configurable_right_side_tab_bar_controls(
                &mut right_controls,
                &config,
                is_web_anonymous_user,
                appearance,
                ctx,
            );

            let left_padding = self.compute_tab_bar_left_padding(ctx);

            let show_title_bar_search_bar = *TabSettings::as_ref(ctx).show_title_bar_search_bar;
            let mut tab_bar_row = Flex::row()
                .with_main_axis_size(MainAxisSize::Max)
                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                .with_child(tab_bar.finish());
            if show_title_bar_search_bar {
                tab_bar_row.add_child(
                    Shrinkable::new(
                        1.,
                        Clipped::new(
                            Container::new(
                                Align::new(self.render_title_bar_search_bar(appearance)).finish(),
                            )
                            .with_padding_left(TITLE_BAR_SEARCH_BAR_SLOT_PADDING)
                            .with_padding_right(TITLE_BAR_SEARCH_BAR_SLOT_PADDING)
                            .finish(),
                        )
                        .finish(),
                    )
                    .finish(),
                );
            } else {
                tab_bar_row.add_child(Shrinkable::new(1., Empty::new().finish()).finish());
            }
            tab_bar_row.add_child(right_controls.finish());
            let tab_bar = tab_bar_row.finish();

            return EventHandler::new(
                Container::new(tab_bar)
                    .with_padding_left(left_padding)
                    .with_padding_right(TAB_BAR_PADDING_RIGHT)
                    .finish(),
            )
            .on_right_mouse_down(|ctx, _, position| {
                ctx.dispatch_typed_action(WorkspaceAction::ShowHeaderToolbarContextMenu {
                    position,
                });
                DispatchEventResult::StopPropagation
            })
            .finish();
        } else {
            // Copy from our saved tab_bar_state to ensure all tabs get rendered with the same state
            let active_tab_index = Some(self.active_tab_index);

            let drag_model = CrossWindowTabDrag::as_ref(ctx);
            let tab_bar_state = TabBarState {
                tab_count: self.tabs.len(),
                active_tab_index,
                is_any_tab_renaming: self.current_workspace_state.is_tab_being_renamed(),
                is_any_tab_dragging: self.current_workspace_state.is_tab_being_dragged
                    || drag_model.is_active(),
                hover_fixed_width,
            };
            // Collapse the detached-placeholder slot to 0 width while it
            // exists in this (source) window. After a put-back handoff the
            // placeholder has been removed and the real tab re-inserted at a
            // different index, so `source_placeholder_tab_index()` returns
            // `None` and nothing is hidden — otherwise the stale
            // `source_tab_index` would collapse an unrelated tab (e.g. the
            // first tab shifting into that slot after a leftward put-back).
            let transferred_tab_index = if drag_model.is_active()
                && drag_model.source_window_id() == Some(self.window_id)
            {
                let has_dedicated_preview = drag_model.has_dedicated_preview_window();
                let has_handoff = drag_model.handed_off_target().is_some();
                if has_dedicated_preview || has_handoff {
                    drag_model.source_placeholder_tab_index()
                } else {
                    None
                }
            } else {
                None
            };
            // Ghost state for cross-window drag hovering over this tab bar.
            let ghost = drag_model.ghost_state_for_window(self.window_id);

            for i in 0..self.tabs.len() {
                // Insert ghost slot before tab `i` if the drag would land here.
                if ghost.as_ref().is_some_and(|g| g.insertion_index == i) {
                    tab_bar.add_child(self.render_ghost_tab_slot(appearance, ctx));
                }
                let is_transferred = transferred_tab_index == Some(i);
                if !is_transferred
                    && self
                        .hovered_tab_index
                        .as_ref()
                        .is_some_and(|hovered_index| match hovered_index {
                            TabBarHoverIndex::BeforeTab(idx) => i == *idx,
                            TabBarHoverIndex::OverTab(_) => false,
                        })
                {
                    tab_bar.add_child(self.render_tab_hover_indicator(appearance));
                }
                if is_transferred {
                    tab_bar.add_child(
                        ConstrainedBox::new(self.render_tab_in_tab_bar(i, tab_bar_state, ctx))
                            .with_width(0.)
                            .finish(),
                    );
                } else {
                    tab_bar.add_child(self.render_tab_in_tab_bar(i, tab_bar_state, ctx));
                }
            }

            // Fencepost: ghost slot or hover indicator after all tabs.
            if ghost
                .as_ref()
                .is_some_and(|g| g.insertion_index == self.tabs.len())
            {
                tab_bar.add_child(self.render_ghost_tab_slot(appearance, ctx));
            } else if self
                .hovered_tab_index
                .as_ref()
                .is_some_and(|hovered_index| match hovered_index {
                    TabBarHoverIndex::BeforeTab(idx) => self.tabs.len() == *idx,
                    TabBarHoverIndex::OverTab(_) => false,
                })
            {
                tab_bar.add_child(self.render_tab_hover_indicator(appearance));
            }

            if ContextFlag::CreateNewSession.is_enabled() {
                tab_bar.add_child(self.render_new_session_button(ctx));
            }
        }

        // Placeholder to make sure the flex row expands across the entire width of the app.
        tab_bar.add_child(Shrinkable::new(0.5, Empty::new().finish()).finish());

        self.add_configurable_right_side_tab_bar_controls(
            &mut tab_bar,
            &config,
            is_web_anonymous_user,
            appearance,
            ctx,
        );

        let left_padding = self.compute_tab_bar_left_padding(ctx);

        EventHandler::new(
            Container::new(tab_bar.finish())
                .with_padding_left(left_padding)
                .with_padding_right(TAB_BAR_PADDING_RIGHT)
                .finish(),
        )
        .on_right_mouse_down(|ctx, _, position| {
            ctx.dispatch_typed_action(WorkspaceAction::ShowHeaderToolbarContextMenu { position });
            DispatchEventResult::StopPropagation
        })
        .finish()
    }

    /// Renders a single header toolbar button for the given item kind.
    /// Returns `None` if the item is not currently available.
    /// The button is wrapped with a right-click handler that opens the
    /// toolbar configurator.
    pub(super) fn render_header_toolbar_button(
        &self,
        item: &HeaderToolbarItemKind,
        appearance: &Appearance,
        ctx: &AppContext,
    ) -> Option<Box<dyn Element>> {
        if !item.is_available(ctx) {
            return None;
        }
        let vertical_tabs_active =
            FeatureFlag::VerticalTabs.is_enabled() && *TabSettings::as_ref(ctx).use_vertical_tabs;
        let inner = match item {
            HeaderToolbarItemKind::TabsPanel => self.render_left_toggle_button(appearance, ctx),
            HeaderToolbarItemKind::ToolsPanel => {
                if self.left_panel_views.is_empty() {
                    return None;
                }
                if vertical_tabs_active {
                    self.render_tools_panel_button(appearance, ctx)
                } else {
                    self.render_left_toggle_button(appearance, ctx)
                }
            }
            HeaderToolbarItemKind::AgentManagement => {
                self.render_agent_management_view_button(appearance, ctx)
            }
            HeaderToolbarItemKind::CodeReview => self.render_right_panel_button(appearance, ctx),
            HeaderToolbarItemKind::NotificationsMailbox => {
                self.render_notifications_mailbox_button(appearance, ctx)
            }
        };
        Some(
            Container::new(
                EventHandler::new(inner)
                    .on_right_mouse_down(|ctx, _, position| {
                        ctx.dispatch_typed_action(WorkspaceAction::ShowHeaderToolbarContextMenu {
                            position,
                        });
                        DispatchEventResult::StopPropagation
                    })
                    .finish(),
            )
            .with_margin_left(TAB_BAR_ICON_PADDING)
            .finish(),
        )
    }

    /// Renders the notifications mailbox button (extracted for reuse from
    /// add_right_side_tab_bar_controls).
    pub(super) fn render_notifications_mailbox_button(
        &self,
        appearance: &Appearance,
        ctx: &AppContext,
    ) -> Box<dyn Element> {
        let is_inbox_active = self.current_workspace_state.is_notification_mailbox_open;
        let mailbox_button = self
            .render_tab_bar_icon_button(
                appearance,
                icons::Icon::Inbox,
                &self.mouse_states.notifications_mailbox,
                WorkspaceAction::ToggleNotificationMailbox {
                    select_first: false,
                },
                crate::t!("workspace-notifications-tooltip"),
                keybinding_name_to_display_string(TOGGLE_NOTIFICATION_MAILBOX_BINDING_NAME, ctx),
                is_inbox_active,
                false,
            )
            .finish();

        let unread_count = if FeatureFlag::HOANotifications.is_enabled() {
            NotificationsModel::as_ref(ctx)
                .notifications()
                .filtered_count(NotificationFilter::Unread)
        } else {
            0
        };
        let mailbox_element = if unread_count > 0 {
            let indicator = Container::new(
                ConstrainedBox::new(
                    Rect::new()
                        .with_background(appearance.theme().accent())
                        .with_corner_radius(CornerRadius::with_all(Radius::Percentage(50.)))
                        .finish(),
                )
                .with_width(6.)
                .with_height(6.)
                .finish(),
            )
            .finish();
            let mut stack = Stack::new();
            stack.add_child(mailbox_button);
            stack.add_positioned_child(
                indicator,
                OffsetPositioning::offset_from_parent(
                    Vector2F::zero(),
                    ParentOffsetBounds::WindowByPosition,
                    ParentAnchor::TopRight,
                    ChildAnchor::TopRight,
                ),
            );
            stack.finish()
        } else {
            mailbox_button
        };

        SavePosition::new(
            Container::new(Align::new(mailbox_element).finish()).finish(),
            NOTIFICATIONS_MAILBOX_POSITION_ID,
        )
        .finish()
    }

    /// Adds the configurable right-side toolbar items plus the fixed controls
    /// (update pill, offline indicator, avatar, etc.) that are not configurable.
    pub(super) fn add_configurable_right_side_tab_bar_controls(
        &self,
        target: &mut Flex,
        config: &crate::workspace::tab_settings::HeaderToolbarChipSelection,
        _is_web_anonymous_user: bool,
        appearance: &Appearance,
        ctx: &AppContext,
    ) {
        if let Some(update_pill) = self.render_tab_overflow_menu(ctx, appearance) {
            target.add_child(
                Container::new(update_pill)
                    .with_margin_left(TAB_BAR_PADDING_LEFT)
                    .finish(),
            );
        }

        let is_online = NetworkStatus::as_ref(ctx).is_online();

        if !is_online {
            target.add_child(
                Container::new(self.render_offline_button(appearance))
                    .with_margin_right(4.)
                    .finish(),
            );
        }

        for item in config.right_items() {
            if let Some(button) = self.render_header_toolbar_button(&item, appearance, ctx) {
                target.add_child(button);
            }
        }

        if FeatureFlag::AvatarInTabBar.is_enabled() {
            target.add_child(
                Container::new(self.render_avatar_button(appearance, ctx))
                    .with_margin_left(TAB_BAR_PADDING_LEFT)
                    .finish(),
            );
        } else {
            // 去中心化分支:不再渲染 Zap Essentials(灯泡)按钮,只保留设置齿轮。
            target.add_child(
                Container::new(self.render_settings_button(appearance))
                    .with_margin_left(TAB_BAR_PADDING_LEFT)
                    .finish(),
            );
        }

        let zoom_factor = WindowSettings::as_ref(ctx).zoom_level.as_zoom_factor();
        let traffic_light_data = traffic_light_data(ctx, self.window_id);
        if let Some(traffic_light_data) = traffic_light_data.as_ref() {
            let vertical_tabs_active = FeatureFlag::VerticalTabs.is_enabled()
                && *TabSettings::as_ref(ctx).use_vertical_tabs;
            let right_panel_open = self.current_workspace_state.is_right_panel_open();
            let should_reserve_right_traffic_light_space =
                vertical_tabs_active || !right_panel_open;

            if traffic_light_data.side == TrafficLightSide::Right
                && should_reserve_right_traffic_light_space
            {
                target.add_child(
                    ConstrainedBox::new(Empty::new().finish())
                        .with_width(traffic_light_data.width(zoom_factor))
                        .finish(),
                );
            }
        }
    }

    pub(super) fn compute_tab_bar_left_padding(&self, ctx: &AppContext) -> f32 {
        let zoom_factor = WindowSettings::as_ref(ctx).zoom_level.as_zoom_factor();
        let traffic_light_data = traffic_light_data(ctx, self.window_id);
        let is_window_fullscreen = ctx
            .windows()
            .platform_window(self.window_id)
            .map(|window| window.fullscreen_state() == FullscreenState::Fullscreen)
            .unwrap_or(false);
        if self.current_workspace_state.is_left_panel_open() {
            0.
        } else if is_window_fullscreen && cfg!(target_os = "macos") {
            // Full-screen mode on MacOS does not need as much padding (traffic lights are hidden).
            TAB_BAR_PADDING_LEFT
        } else {
            traffic_light_data
                .as_ref()
                .filter(|data| data.side == TrafficLightSide::Left)
                .map(|data| data.width(zoom_factor))
                .unwrap_or(0.)
                + 16.
        }
    }

    /// Renders the tab bar contents, wrapped in hover and drag-drop behaviors.
    pub(super) fn render_tab_bar(
        &self,
        tab_fixed_width: Option<f32>,
        appearance: &Appearance,
        ctx: &AppContext,
    ) -> Box<dyn Element> {
        let bar_contents = ConstrainedBox::new(
            // We can wrap the whole tab bar in the a drop target with the `AfterTabIndex` drop target data since the API for accepting a drop target with nested
            // drop target elements will default to the inner ones (in this case the tabs or the button before the tabs)
            DropTarget::new(
                self.render_tab_bar_contents(tab_fixed_width, appearance, ctx),
                TabBarDropTargetData {
                    tab_bar_location: TabBarLocation::AfterTabIndex(self.tabs.len()),
                },
            )
            .finish(),
        )
        .with_height(TAB_BAR_HEIGHT)
        .finish();

        let tab_bar_border = Border::bottom(TAB_BAR_BORDER_HEIGHT).with_border_fill(
            appearance
                .theme()
                .surfaces()
                .border
                .map_or_else(|| appearance.theme().outline(), Fill::Solid),
        );

        let mut tab_bar_container = Container::new(
            EventHandler::new(Clipped::new(self.render_tab_bar_hoverable(bar_contents)).finish())
                .on_back_mouse_down(move |ctx, _app, _position| {
                    ctx.dispatch_typed_action(WorkspaceAction::ActivatePrevTab);
                    DispatchEventResult::StopPropagation
                })
                .on_forward_mouse_down(move |ctx, _app, _position| {
                    ctx.dispatch_typed_action(WorkspaceAction::ActivateNextTab);
                    DispatchEventResult::StopPropagation
                })
                .finish(),
        )
        .with_border(tab_bar_border);
        if let Some(tab_bar) = appearance.theme().surfaces().tab_bar {
            tab_bar_container = tab_bar_container.with_background(Fill::Solid(tab_bar));
        } else if FeatureFlag::NewTabStyling.is_enabled() {
            tab_bar_container = tab_bar_container
                .with_background(internal_colors::fg_overlay_1(appearance.theme()));
        }
        let tab_bar_element = tab_bar_container.finish();

        let dimming_color = appearance.theme().background().into();
        SavePosition::new(
            WindowFocusDimming::apply_panel_header_dimming(
                tab_bar_element,
                self.mouse_states.header_dimming.clone(),
                TAB_BAR_HEIGHT,
                dimming_color,
                self.window_id,
                ctx,
            ),
            TAB_BAR_POSITION_ID,
        )
        .finish()
    }

    // Render traffic lights, if appropriate for the current platform.
    pub(super) fn maybe_render_traffic_lights(&self, stack: &mut Stack, app: &AppContext) {
        let Some(traffic_light_data) = traffic_light_data(app, self.window_id) else {
            return;
        };

        let appearance = Appearance::as_ref(app);
        let fullscreen_state = app
            .windows()
            .platform_window(self.window_id)
            .map(|window| window.fullscreen_state())
            .unwrap_or_default();
        stack.add_positioned_child(
            traffic_light_data.render(
                fullscreen_state,
                &self.traffic_light_mouse_states,
                appearance.theme(),
                app,
            ),
            OffsetPositioning::offset_from_parent(
                Vector2F::zero(),
                ParentOffsetBounds::WindowByPosition,
                ParentAnchor::TopRight,
                ChildAnchor::TopRight,
            ),
        );
    }

    pub(super) fn render_new_session_button(&self, ctx: &AppContext) -> Box<dyn Element> {
        const CORNER_RADIUS: Radius = Radius::Pixels(4.);
        const BUTTON_HEIGHT: f32 = 24.;
        const SIDE_MENU_WIDTH: f32 = 16.;
        const BUTTON_WIDTH: f32 = 24. + SIDE_MENU_WIDTH;
        const BUTTON_LEFT_MARGIN: f32 = 4.;

        let new_tab_tool_tip_label_text = crate::t!("workspace-new-tab-tooltip");
        let new_tab_tool_tip_sublabel_text =
            keybinding_name_to_display_string(NEW_TAB_BINDING_NAME, ctx);
        let tab_configs_tool_tip_label_text = crate::t!("workspace-tab-configs-tooltip");
        let appearance = Appearance::as_ref(ctx);

        if !FeatureFlag::ShellSelector.is_enabled() {
            // Legacy new tab button, which shows the menu on right click.
            let new_tab_button = self
                .render_tab_bar_icon_button(
                    appearance,
                    icons::Icon::Plus,
                    &self.mouse_states.new_tab_button.clone(),
                    WorkspaceAction::AddDefaultTab,
                    new_tab_tool_tip_label_text,
                    new_tab_tool_tip_sublabel_text,
                    false,
                    false,
                )
                .on_right_click(move |ctx, _, position| {
                    ctx.dispatch_typed_action(WorkspaceAction::ToggleNewSessionMenu {
                        position,
                        is_vertical_tabs: false,
                    });
                })
                .finish();
            return Container::new(
                SavePosition::new(
                    Align::new(new_tab_button).finish(),
                    NEW_TAB_BUTTON_POSITION_ID,
                )
                .finish(),
            )
            .with_margin_left(BUTTON_LEFT_MARGIN)
            .finish();
        }

        let theme = appearance.theme();

        Hoverable::new(self.mouse_states.new_tab.clone(), |state| {
            let window_id = self.window_id;
            let is_active = self.show_new_session_dropdown_menu.is_some();

            let new_tab_button = combo_inner_button(
                appearance,
                icons::Icon::Plus,
                false,
                self.mouse_states.new_tab_button.clone(),
            )
            .with_style(
                UiComponentStyles::default()
                    .set_border_radius(CornerRadius::with_left(CORNER_RADIUS)),
            )
            .with_tooltip(self.render_tab_bar_icon_button_tooltip(
                appearance,
                new_tab_tool_tip_label_text.clone(),
                new_tab_tool_tip_sublabel_text.clone(),
            ))
            .build()
            .on_click(move |ctx, _, _| {
                ctx.dispatch_typed_action(WorkspaceAction::AddDefaultTab);
            })
            .finish();

            let new_session_menu_button = combo_inner_button(
                appearance,
                icons::Icon::ChevronDown,
                is_active,
                self.mouse_states.new_tab_menu.clone(),
            )
            .with_style(
                UiComponentStyles::default()
                    .set_border_radius(CornerRadius::with_right(CORNER_RADIUS))
                    .set_width(SIDE_MENU_WIDTH),
            )
            .with_active_styles(
                UiComponentStyles::default()
                    .set_background(internal_colors::fg_overlay_3(theme).into()),
            )
            .with_tooltip(self.render_tab_bar_icon_button_tooltip(
                appearance,
                tab_configs_tool_tip_label_text.clone(),
                None,
            ))
            .build()
            .on_click(move |ctx, app, _| {
                // We are positioning the menu to the lower-left corner of the new tab button.
                // This gives the impression that both individual buttons are one big button.
                if let Some(position) =
                    app.element_position_by_id_at_last_frame(window_id, NEW_TAB_BUTTON_POSITION_ID)
                {
                    ctx.dispatch_typed_action(WorkspaceAction::ToggleNewSessionMenu {
                        position: position.lower_left(),
                        is_vertical_tabs: false,
                    });
                }
            })
            .finish();

            let row = Flex::row()
                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                .with_child(
                    SavePosition::new(
                        Align::new(new_tab_button).finish(),
                        NEW_TAB_BUTTON_POSITION_ID,
                    )
                    .finish(),
                )
                .with_child(
                    SavePosition::new(
                        Align::new(new_session_menu_button).finish(),
                        NEW_SESSION_MENU_BUTTON_POSITION_ID,
                    )
                    .finish(),
                )
                .finish();

            let mut ret = Container::new(
                ConstrainedBox::new(row)
                    .with_height(BUTTON_HEIGHT)
                    .with_width(BUTTON_WIDTH)
                    .finish(),
            )
            .with_corner_radius(CornerRadius::with_all(CORNER_RADIUS))
            .with_margin_left(BUTTON_LEFT_MARGIN);

            if state.is_hovered() {
                ret = ret.with_background(internal_colors::neutral_1(theme));
            }
            ret.finish()
        })
        .finish()
    }

    pub(super) fn render_avatar_button(
        &self,
        appearance: &Appearance,
        ctx: &AppContext,
    ) -> Box<dyn Element> {
        let is_anonymous = self.auth_state.is_anonymous_or_logged_out();
        let display_name = self
            .auth_state
            .username_for_display()
            .unwrap_or(DEFAULT_USER_DISPLAY_NAME.to_owned());

        let avatar_content = if self.auth_state.is_anonymous_or_logged_out() {
            AvatarContent::Icon(icons::Icon::Gear)
        } else {
            self.auth_state
                .user_photo_url()
                .map(|url| AvatarContent::Image {
                    url,
                    display_name: display_name.clone(),
                })
                .unwrap_or(AvatarContent::DisplayName(display_name.clone()))
        };

        let mut avatar = Avatar::new(
            avatar_content,
            UiComponentStyles {
                width: Some(20.),
                height: Some(20.),
                border_radius: Some(CornerRadius::with_all(Radius::Percentage(50.))),
                font_family_id: Some(appearance.ui_font_family()),
                font_weight: Some(Weight::Bold),
                background: Some(appearance.theme().accent().into()),
                font_size: Some(12.),
                font_color: Some(ColorU::black()),
                ..Default::default()
            },
        );

        // Render the subtle autoupdate UI if autoupdate is ready and there is no incoming prominent update version.
        let autoupdate_stage = autoupdate::get_update_state(ctx);
        if FeatureFlag::AutoupdateUIRevamp.is_enabled()
            && autoupdate_stage.ready_for_update()
            && autoupdate_stage
                .available_new_version()
                .map(|version| {
                    !is_incoming_version_past_current(version.last_prominent_update.as_deref())
                })
                .unwrap_or(false)
        {
            avatar = avatar.with_status_element(
                StatusElementTypes::Circle,
                RedNotificationDot::default_styles(appearance),
            );
        }

        let button = Hoverable::new(self.mouse_states.avatar_icon.clone(), |state| {
            let mut stack = Stack::new();
            let mut container = Container::new(avatar.build().finish())
                .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.)))
                .with_uniform_padding(2.);

            if state.is_mouse_over_element() {
                if !state.is_clicked() {
                    container = container.with_background(appearance.theme().surface_2());
                }
                // On hover, show tooltip of user's display name (if it exists)
                if !self.is_user_menu_open && !is_anonymous {
                    stack.add_positioned_overlay_child(
                        appearance
                            .ui_builder()
                            .tool_tip(display_name.clone())
                            .with_style(UiComponentStyles {
                                background: Some(appearance.theme().tooltip_background().into()),
                                font_color: Some(appearance.theme().background().into_solid()),
                                ..Default::default()
                            })
                            .build()
                            .finish(),
                        OffsetPositioning::offset_from_parent(
                            vec2f(0., 4.),
                            ParentOffsetBounds::WindowByPosition,
                            ParentAnchor::BottomMiddle,
                            ChildAnchor::TopMiddle,
                        ),
                    );
                }
            }
            stack.add_child(container.finish());
            stack.finish()
        })
        .on_click(move |ctx, _, _| {
            ctx.dispatch_typed_action(WorkspaceAction::ToggleUserMenu);
        })
        .with_cursor(Cursor::PointingHand)
        .finish();

        SavePosition::new(Align::new(button).finish(), USER_AVATAR_BUTTON_POSITION_ID).finish()
    }

    pub(super) fn render_settings_button(&self, appearance: &Appearance) -> Box<dyn Element> {
        Align::new(
            self.render_tab_bar_icon_button(
                appearance,
                icons::Icon::Gear,
                &self.mouse_states.settings_icon,
                WorkspaceAction::ShowSettings,
                crate::t!("settings-title"),
                self.cached_keybindings[SHOW_SETTINGS_KEYBINDING_NAME].clone(),
                false,
                false,
            )
            .finish(),
        )
        .finish()
    }

    pub(super) fn render_offline_button(&self, appearance: &Appearance) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder().clone();

        let tool_tip_label_text = crate::t!("workspace-offline-tooltip");
        let icon = ConstrainedBox::new(
            Container::new(
                icons::Icon::CloudOffline
                    .to_warpui_icon(appearance.theme().foreground())
                    .finish(),
            )
            .with_uniform_padding(3.)
            .finish(),
        )
        .with_width(icons::ICON_DIMENSIONS)
        .with_height(icons::ICON_DIMENSIONS)
        .finish();

        let hoverable = Hoverable::new(self.mouse_states.offline_icon.clone(), |state| {
            let mut stack = Stack::new().with_child(icon);
            if state.is_hovered() {
                let tool_tip = ui_builder.tool_tip(tool_tip_label_text);
                stack.add_positioned_overlay_child(
                    tool_tip.build().finish(),
                    OffsetPositioning::offset_from_parent(
                        vec2f(0., 4.),
                        ParentOffsetBounds::WindowByPosition,
                        ParentAnchor::BottomMiddle,
                        ChildAnchor::TopMiddle,
                    ),
                );
            }
            stack.finish()
        });

        Align::new(hoverable.finish()).finish()
    }

    pub(super) fn render_tab_bar_icon_button_tooltip(
        &self,
        appearance: &Appearance,
        tool_tip_label_text: String,
        tool_tip_sublabel_text: Option<String>,
    ) -> Box<dyn FnOnce() -> Box<dyn Element>> {
        let ui_builder = appearance.ui_builder().clone();

        Box::new(move || {
            if let Some(tool_tip_sublabel_text) = tool_tip_sublabel_text {
                ui_builder
                    .tool_tip_with_sublabel(tool_tip_label_text, tool_tip_sublabel_text)
                    .build()
                    .finish()
            } else {
                ui_builder.tool_tip(tool_tip_label_text).build().finish()
            }
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_tab_bar_icon_button(
        &self,
        appearance: &Appearance,
        icon_type: icons::Icon,
        mouse_state_handle: &MouseStateHandle,
        action: WorkspaceAction,
        tool_tip_label_text: String,
        tool_tip_sublabel_text: Option<String>,
        is_active: bool,
        disable: bool,
    ) -> Hoverable {
        let theme = appearance.theme();
        let icon_color = if is_active {
            theme.main_text_color(theme.background())
        } else {
            theme.sub_text_color(theme.background())
        };
        let mut button = icon_button_with_color(
            appearance,
            icon_type,
            is_active,
            mouse_state_handle.clone(),
            icon_color,
        );
        button = button
            .with_hovered_styles(UiComponentStyles {
                font_color: Some(icon_color.into()),
                background: Some(theme.surface_2().into()),
                ..UiComponentStyles::default()
            })
            .with_clicked_styles(UiComponentStyles {
                font_color: Some(icon_color.into()),
                background: Some(theme.background().into()),
                ..UiComponentStyles::default()
            });

        if is_active {
            button = button.with_active_styles(UiComponentStyles {
                background: Some(internal_colors::fg_overlay_3(theme).into()),
                ..UiComponentStyles::default()
            });
        }

        if disable {
            button = button.with_style(UiComponentStyles {
                font_color: Some(theme.disabled_text_color(theme.background()).into()),
                ..UiComponentStyles::default()
            });
            button.build().disable()
        } else {
            button
                .with_tooltip(self.render_tab_bar_icon_button_tooltip(
                    appearance,
                    tool_tip_label_text,
                    tool_tip_sublabel_text,
                ))
                .build()
                .on_click(move |ctx, _, _| ctx.dispatch_typed_action(action.clone()))
        }
    }

    pub(super) fn render_tab_overflow_menu(
        &self,
        app: &AppContext,
        appearance: &Appearance,
    ) -> Option<Box<dyn Element>> {
        if !ContextFlag::PromptForVersionUpdates.is_enabled() {
            return None;
        }

        let autoupdate_stage = autoupdate::get_update_state(app);
        // Render the prominent autoupdate pill if autoupdate is ready and the current version is behind a prominent update version.
        if autoupdate_stage.ready_for_update()
            && (!FeatureFlag::AutoupdateUIRevamp.is_enabled()
                || autoupdate_stage
                    .available_new_version()
                    .map(|version| {
                        is_incoming_version_past_current(version.last_prominent_update.as_deref())
                    })
                    .unwrap_or(false))
        {
            let pill = ConstrainedBox::new(
                Container::new(
                    Flex::row()
                        .with_child(
                            Text::new_inline(
                                crate::t!("workspace-update-warp"),
                                appearance.ui_font_family(),
                                PILL_FONT_SIZE,
                            )
                            .with_color(Fill::warn().into())
                            .finish(),
                        )
                        .with_main_axis_size(MainAxisSize::Max)
                        .with_main_axis_alignment(MainAxisAlignment::Center)
                        .finish(),
                )
                .with_border(Border::all(1.).with_border_color(Fill::warn().into()))
                .with_corner_radius(CornerRadius::with_all(Radius::Percentage(50.)))
                .with_uniform_margin(4.)
                .with_uniform_padding(4.)
                .with_margin_right(5.)
                .finish(),
            )
            .with_width(TAB_BAR_PILL_WIDTH)
            .finish();

            let button = if self.show_tab_bar_overflow_menu {
                pill
            } else {
                // Only attach the event handler in the case where the menu isn't already showing
                // Otherwise we have a race condition in the case that someone clicks on the button
                // where the menu tries to dismiss itself onclick and the menu gets reshown on mouseup
                Hoverable::new(self.mouse_states.overflow_button.clone(), |_state| pill)
                    .on_click(move |ctx, _, _| {
                        ctx.dispatch_typed_action(WorkspaceAction::ToggleTabBarOverflowMenu);
                    })
                    .with_reset_cursor_after_click()
                    .with_cursor(Cursor::PointingHand)
                    .finish()
            };

            Some(Align::new(SavePosition::new(button, "tab_bar_overflow_button").finish()).finish())
        } else {
            None
        }
    }

    pub(super) fn render_banner_and_active_tab(
        &self,
        app: &AppContext,
        appearance: &Appearance,
    ) -> Box<dyn Element> {
        let active_tab_data = &self.tabs[self.active_tab_index];

        let mut active_content = ChildView::new(&active_tab_data.pane_group).finish();
        if self
            .active_tab_pane_group()
            .as_ref(app)
            .focused_pane_id(app)
            .is_terminal_pane()
        {
            active_content = Container::new(active_content)
                .with_background(appearance.theme().panel_background())
                .finish();
        }

        let active_content = self.with_bottom_terminal(active_content, app, appearance);

        let terminal_content = match self.maybe_render_workspace_banner(app, appearance) {
            Some(banner_element) => Flex::column()
                .with_child(banner_element)
                .with_child(Shrinkable::new(1., active_content).finish())
                .finish(),
            None => active_content,
        };

        let vertical_tabs_active =
            FeatureFlag::VerticalTabs.is_enabled() && *TabSettings::as_ref(app).use_vertical_tabs;
        let pane_group = self.active_tab_pane_group().as_ref(app);
        let is_right_open = pane_group.right_panel_open;
        let is_right_maximized = is_right_open && pane_group.is_right_panel_maximized;

        let mut main_content = Flex::row();

        // In horizontal tabs mode, config-driven panels render inside this row
        // alongside the terminal area.
        // In vertical tabs mode, panels are rendered in render_panels instead.
        if !vertical_tabs_active {
            let config = TabSettings::as_ref(app)
                .header_toolbar_chip_selection
                .clone();
            let mut prev_panel_added = false;
            for item in config.left_items() {
                Self::add_panel_with_separator(
                    &mut main_content,
                    &mut prev_panel_added,
                    self.render_config_panel(&item, pane_group, &config, app),
                    app,
                );
            }

            if !is_right_maximized {
                if prev_panel_added {
                    main_content.add_child(Self::render_panel_separator(app));
                }
                main_content =
                    main_content.with_child(Shrinkable::new(1.0, terminal_content).finish());
                prev_panel_added = true;
            }

            for item in config.right_items() {
                Self::add_panel_with_separator(
                    &mut main_content,
                    &mut prev_panel_added,
                    self.render_config_panel(&item, pane_group, &config, app),
                    app,
                );
            }

            if is_right_maximized {
                Self::add_panel_with_separator(
                    &mut main_content,
                    &mut prev_panel_added,
                    self.render_config_panel_maximized(pane_group, &config, app),
                    app,
                );
            }
        } else if !is_right_maximized {
            main_content = main_content.with_child(Shrinkable::new(1.0, terminal_content).finish());
        }

        let clickable_element = EventHandler::new(main_content.finish())
            .on_back_mouse_down(|ctx, _app, _position| {
                ctx.dispatch_typed_action(WorkspaceAction::ActivatePrevTab);
                DispatchEventResult::StopPropagation
            })
            .on_forward_mouse_down(|ctx, _app, _position| {
                ctx.dispatch_typed_action(WorkspaceAction::ActivateNextTab);
                DispatchEventResult::StopPropagation
            })
            .finish();

        Shrinkable::new(
            THEME_CHOOSER_RATIO,
            SavePosition::new(clickable_element, TAB_CONTENT_POSITION_ID).finish(),
        )
        .finish()
    }

    pub(super) fn render_tabs_and_tools_stacked(
        &self,
        config: &HeaderToolbarChipSelection,
        app: &AppContext,
    ) -> Box<dyn Element> {
        self.left_panel_view.as_ref(app).set_embedded(true);
        let tabs = SavePosition::new(
            self.render_vertical_tabs_panel(Self::tabs_panel_side(config), app),
            VERTICAL_TABS_PANEL_POSITION_ID,
        )
        .finish();
        let tools = ConstrainedBox::new(ChildView::new(&self.left_panel_view).finish())
            .with_width(self.vertical_tabs_panel_width())
            .finish();
        Flex::column()
            .with_main_axis_size(MainAxisSize::Max)
            .with_child(Shrinkable::new(1., tabs).finish())
            .with_child(Shrinkable::new(1., tools).finish())
            .finish()
    }
}
