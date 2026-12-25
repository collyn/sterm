//! Saving and restoring workspace state.

use super::*;

impl Workspace {
    pub(super) fn configure_new_workspace(
        &mut self,
        workspace_setting: NewWorkspaceSource,
        ctx: &mut ViewContext<Self>,
    ) {
        self.vertical_tabs_panel_open =
            Self::initial_vertical_tabs_panel_open(&workspace_setting, ctx);
        match workspace_setting {
            NewWorkspaceSource::Empty {
                previous_active_window,
                shell,
            } => {
                self.configure_empty_workspace(previous_active_window, shell, ctx);
            }
            NewWorkspaceSource::Restored {
                window_snapshot,
                block_lists,
            } => {
                let active_tab_index = window_snapshot.active_tab_index;
                let restored_left_panel_open = window_snapshot.left_panel_open;

                window_snapshot
                    .tabs
                    .iter()
                    .enumerate()
                    .for_each(|(tab_index, saved_tab)| {
                        let custom_title = saved_tab.custom_title.clone();
                        self.add_tab_with_pane_layout(
                            PanesLayout::Snapshot(Box::new(saved_tab.root.clone())),
                            block_lists.clone(),
                            custom_title,
                            ctx,
                        );
                        self.tabs[tab_index].default_directory_color =
                            saved_tab.default_directory_color;
                        self.tabs[tab_index].selected_color = saved_tab.selected_color;

                        let pane_group = self.tabs[tab_index].pane_group.clone();

                        if let Some(left_panel_snapshot) = &saved_tab.left_panel {
                            self.restore_left_panel_for_tab(&pane_group, left_panel_snapshot, ctx);
                        }

                        if let Some(right_panel_snapshot) = &saved_tab.right_panel {
                            self.restore_right_panel_for_tab(
                                &pane_group,
                                right_panel_snapshot,
                                ctx,
                            );
                        }
                    });

                if self.tab_count() == 0 {
                    // If we still haven't created any tabs after attempting to restore, create a new tab
                    // with sensible defaults.
                    self.add_new_session_tab_with_default_mode(
                        NewSessionSource::Window,
                        None,  /* previous_active_window */
                        None,  /* ai_conversation */
                        false, /* hide_homepage */
                        ctx,
                    );
                } else if self.left_panel_visibility_across_tabs_enabled(ctx) {
                    self.left_panel_open = restored_left_panel_open;
                }

                self.activate_tab_internal(active_tab_index, ctx);
                self.check_and_trigger_onboarding(ctx);
            }
            NewWorkspaceSource::Session { options } => {
                self.add_tab_with_pane_layout(
                    PanesLayout::SingleTerminal(options),
                    Arc::new(HashMap::new()),
                    None,
                    ctx,
                );
                self.check_and_trigger_onboarding(ctx);
            }
            NewWorkspaceSource::NotebookFromFilePath { file_path } => {
                self.add_tab_for_file_notebook(file_path, ctx);
            }
            #[cfg(feature = "local_fs")]
            NewWorkspaceSource::TransferredTab {
                tab_color,
                custom_title,
                left_panel_open,
                right_panel_open,
                is_right_panel_maximized,
                is_tab_drag_preview,
                ..
            } => {
                self.set_is_tab_drag_preview(is_tab_drag_preview);
                self.add_tab_with_pane_layout(
                    Default::default(),
                    Arc::new(HashMap::new()),
                    custom_title,
                    ctx,
                );
                if let (Some(color), Some(tab)) = (tab_color, self.tabs.last_mut()) {
                    tab.selected_color = SelectedTabColor::Color(color);
                }
                if self.left_panel_visibility_across_tabs_enabled(ctx) {
                    self.left_panel_open = left_panel_open;
                }
                if right_panel_open {
                    self.right_panel_view.update(ctx, |rp, ctx| {
                        rp.set_maximized(is_right_panel_maximized, ctx);
                    });
                    self.setup_code_review_panel(None, ctx);
                }
                self.pending_pane_group_transfer = true;
            }
            #[cfg(not(feature = "local_fs"))]
            NewWorkspaceSource::TransferredTab {
                tab_color,
                custom_title,
                left_panel_open,
                is_tab_drag_preview,
                ..
            } => {
                self.set_is_tab_drag_preview(is_tab_drag_preview);
                self.add_tab_with_pane_layout(
                    Default::default(),
                    Arc::new(HashMap::new()),
                    custom_title,
                    ctx,
                );
                if let (Some(color), Some(tab)) = (tab_color, self.tabs.last_mut()) {
                    tab.selected_color = SelectedTabColor::Color(color);
                }
                if self.left_panel_visibility_across_tabs_enabled(ctx) {
                    self.left_panel_open = left_panel_open;
                }
                self.pending_pane_group_transfer = true;
            }
        };

        debug_assert!(
            self.tab_count() > 0,
            "Workspace should have at least one tab upon configuration"
        );

        if self.left_panel_visibility_across_tabs_enabled(ctx) {
            self.reconcile_left_panel_open_for_active_tab(ctx);
        }

        let active_pane_group = self.active_tab_pane_group().clone();
        let working_directories_model = self.working_directories_model.clone();
        self.left_panel_view.update(ctx, |left_panel, ctx| {
            left_panel.set_active_pane_group(active_pane_group, &working_directories_model, ctx);
        });
    }

    // Configure an empty workspace. The behavior here is platform-specific.
    pub(super) fn configure_empty_workspace(
        &mut self,
        previous_active_window: Option<WindowId>,
        shell: Option<AvailableShell>,
        ctx: &mut ViewContext<Self>,
    ) {
        if ContextFlag::CreateNewSession.is_enabled() {
            if FeatureFlag::WelcomeTab.is_enabled() {
                self.add_welcome_tab(ctx);
            } else {
                self.add_new_session_tab_with_default_mode(
                    NewSessionSource::Window,
                    previous_active_window,
                    shell, /* ai_conversation */
                    false, /* hide_homepage */
                    ctx,
                );
                self.check_and_trigger_onboarding(ctx);
            }
        } else {
            // Không mở được phiên terminal: hiện tạm pane home.
            let home_pane = super::super::home::create_home_pane(ctx);
            self.add_tab_from_existing_pane(home_pane, 0, ctx);
        }
    }

    pub fn snapshot(
        &self,
        window_id: WindowId,
        quake_mode: bool,
        app: &AppContext,
    ) -> WindowSnapshot {
        let window_bounds = app.window_bounds(&window_id);
        let window_fullscreen_state = app
            .windows()
            .platform_window(window_id)
            .map(|window| window.fullscreen_state())
            .unwrap_or_default();
        let active_tab_index = self.active_tab_index();
        let drag_model = CrossWindowTabDrag::as_ref(app);
        // Use the placeholder-aware getter so we don't skip an unrelated
        // tab at a stale `source_tab_index` after a put-back handoff has
        // already removed the real placeholder.
        let transferred_tab_index = if drag_model.is_active()
            && drag_model.source_window_id() == Some(window_id)
        {
            if drag_model.has_dedicated_preview_window() {
                // Multi-tab drag: skip the dedicated-preview placeholder.
                drag_model.source_placeholder_tab_index()
            } else if drag_model.source_was_single_tab() && drag_model.handed_off_target().is_some()
            {
                // Single-tab drag in InsertedInTarget phase: the source's
                // only tab has been transferred to the target window's live
                // view context.  Snapshotting it here would call
                // `terminal_view.as_ref()` while that view is being updated
                // in the target window, triggering a circular view reference
                // panic.  Skip index 0 (the sole tab).
                Some(0)
            } else {
                None
            }
        } else {
            None
        };
        let tabs = self
            .tab_views()
            .enumerate()
            .filter(|(tab_index, _)| Some(*tab_index) != transferred_tab_index)
            .map(|(tab_index, pane_group_view)| {
                let resizable_data = ResizableData::handle(app);
                let modal_sizes = resizable_data.as_ref(app).get_all_handles(window_id);

                let left_panel_width = modal_sizes.map(|ms| {
                    ms.left_panel_width
                        .lock()
                        .expect("should be able to lock left panel handle")
                        .size()
                });

                let right_panel_width = modal_sizes.map(|ms| {
                    ms.right_panel_width
                        .lock()
                        .expect("should be able to lock right panel handle")
                        .size()
                });

                let pane_group = pane_group_view.as_ref(app);
                let root = pane_group.snapshot(app);
                let left_panel =
                    self.compute_left_panel_snapshot(pane_group_view, left_panel_width, app);
                let right_panel =
                    self.compute_right_panel_snapshot(pane_group_view, right_panel_width, app);
                TabSnapshot {
                    root,
                    custom_title: pane_group.custom_title(app),
                    default_directory_color: self
                        .tabs
                        .get(tab_index)
                        .and_then(|tab| tab.default_directory_color),
                    selected_color: self
                        .tabs
                        .get(tab_index)
                        .map(|tab| tab.selected_color)
                        .unwrap_or_default(),
                    left_panel,
                    right_panel,
                }
            })
            .filter(|tab| {
                // Filter out any tab that contains a single, read-only session.
                !matches!(
                    tab.root,
                    PaneNodeSnapshot::Leaf(LeafSnapshot {
                        contents: LeafContents::Terminal(TerminalPaneSnapshot {
                            is_read_only: true,
                            ..
                        }),
                        ..
                    })
                )
            })
            .collect();

        let resizable_data = ResizableData::handle(app);
        let modal_sizes = resizable_data.as_ref(app).get_all_handles(window_id);

        // Reads the current width of the universal search modal, to store with the window snapshot
        let universal_search_width = modal_sizes.map(|ms| {
            ms.universal_search_width
                .lock()
                .expect("should be able to lock universal search resizable state handle")
                .size()
        });

        let warp_ai_width = modal_sizes.map(|ms| {
            ms.warp_ai_width
                .lock()
                .expect("should be able to lock warp_ai resizable state handle")
                .size()
        });

        let voltron_width = modal_sizes.map(|ms| {
            ms.voltron_width
                .lock()
                .expect("should be able to lock voltron resizable state handle")
                .size()
        });

        let warp_drive_index_width = modal_sizes.map(|ms| {
            ms.warp_drive_index_width
                .lock()
                .expect("should be able to lock zap drive resizable state handle")
                .size()
        });

        let left_panel_width = modal_sizes.map(|ms| {
            ms.left_panel_width
                .lock()
                .map(|guard| guard.size())
                .unwrap_or(DEFAULT_LEFT_PANEL_WIDTH)
        });

        let right_panel_width = modal_sizes.map(|ms| {
            ms.right_panel_width
                .lock()
                .map(|guard| guard.size())
                .unwrap_or(DEFAULT_RIGHT_PANEL_WIDTH)
        });

        WindowSnapshot {
            tabs,
            active_tab_index,
            bounds: window_bounds,
            fullscreen_state: window_fullscreen_state,
            quake_mode,
            universal_search_width,
            warp_ai_width,
            voltron_width,
            warp_drive_index_width,
            left_panel_open: self.left_panel_open,
            vertical_tabs_panel_open: self.vertical_tabs_panel_open,
            left_panel_width,
            right_panel_width,
            agent_management_filters: None,
        }
    }

    pub(super) fn restore_previous_workspace_state(&mut self, ctx: &mut ViewContext<Self>) {
        if let Some(previous_state) = self.previous_workspace_state.take() {
            self.current_workspace_state = previous_state;

            // Assumption: at most one of the states will be active.
            // If none are, then we focus the terminal view instead.
            if self.current_workspace_state.is_palette_open {
                self.open_command_palette(ctx);
            } else if self.current_workspace_state.is_theme_chooser_open {
                self.focus_theme_chooser(ctx);
            } else if self.current_workspace_state.is_resource_center_open {
                ctx.focus(&self.resource_center_view);
            } else if self
                .current_workspace_state
                .is_close_session_confirmation_dialog_open
            {
                ctx.focus(&self.close_session_confirmation_dialog);
            } else if self.current_workspace_state.is_native_quit_modal_open {
                ctx.focus(&self.native_modal);
            } else {
                ctx.focus_self();
            }

            self.cancel_tab_rename(ctx);
        }
    }

    /// Send SyncEvent to all synced pane groups.
    pub(super) fn process_sync_event_for_all_synced_pane_groups(
        &mut self,
        event: &SyncEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        for tab in self.tab_views() {
            // We have to get the latest SyncInputStatus each iteration because
            // tab.update below could potentially change it.
            let synced_pane_group_ids = SyncedInputState::as_ref(ctx);

            if synced_pane_group_ids.should_sync_this_pane_group(tab.id(), ctx.window_id()) {
                tab.update(ctx, |pane_group, ctx| {
                    pane_group.send_sync_event_to_panes(event, ctx);
                });
            }
        }

        self.update_pane_dimming_for_current_focus_region(ctx);
    }

    /// Sends SyncEvent to all synced terminal views.
    /// The purpose of the event could be match the active terminal input,
    /// expand the terminal input box, or collapse the terminal input box.
    pub(super) fn process_updated_sync_state(&self, ctx: &mut ViewContext<Self>) {
        // If there is an active terminal, return a sync event that all
        // other synced terminals should apply to match it.
        // If there is no active terminal (like when all Zap windows are
        // minimized), return an event to start syncing.
        let sync_event = self
            .active_tab_pane_group()
            .as_ref(ctx)
            .active_session_view(ctx)
            .map_or(
                SyncEvent {
                    source_view_id: ctx.view_id(),
                    data: SyncInputType::StartSyncing,
                },
                |terminal_view_handle| {
                    terminal_view_handle
                        .as_ref(ctx)
                        .create_sync_event_based_on_terminal_state(ctx)
                },
            );

        let stop_syncing_event = SyncEvent {
            source_view_id: ctx.view_id(),
            data: terminal::view::SyncInputType::StopSyncing,
        };

        for tab in self.tab_views() {
            // We have to get the latest SyncInputStatus each iteration because
            // tab.update below could potentially change it.
            let synced_pane_group_ids = SyncedInputState::as_ref(ctx);

            if synced_pane_group_ids.should_sync_this_pane_group(tab.id(), ctx.window_id()) {
                tab.update(ctx, |pane_group, pane_group_ctx| {
                    pane_group.send_sync_event_to_panes(&sync_event, pane_group_ctx);
                });
            } else {
                // Note: we're sending StopSyncing to tabs that could already
                // know they're not syncing. We can optimize this later.
                tab.update(ctx, |pane_group, pane_group_ctx| {
                    pane_group.send_sync_event_to_panes(&stop_syncing_event, pane_group_ctx);
                });
            }
        }

        // Update tab indicators based on the new sync state.
        ctx.notify();
    }
}
