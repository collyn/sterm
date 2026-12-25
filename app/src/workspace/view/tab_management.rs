//! Creating, closing, moving and switching tabs.

use super::*;

impl Workspace {
    /// 新建默认终端标签页，然后执行指定 CLI agent 的启动命令。
    pub(super) fn add_tab_with_specific_agent(
        &mut self,
        agent: CLIAgent,
        ctx: &mut ViewContext<Self>,
    ) {
        self.add_terminal_tab(false, ctx);
        self.active_tab_pane_group().update(ctx, |pane_group, ctx| {
            if let Some(terminal_view) = pane_group.active_session_view(ctx) {
                terminal_view.update(ctx, |view, ctx| {
                    view.execute_command_or_set_pending(agent.command_prefix(), ctx);
                });
            }
        });
    }

    /// This is meant to be dispatched directly by actions.
    pub fn activate_tab(&mut self, index: usize, ctx: &mut ViewContext<Self>) {
        self.activate_tab_internal(index, ctx);
        ctx.notify();
    }

    /// This function is meant to be used by other actions to perform the logic to update the
    /// view's state. It's not meant to be invoked directly by an action.
    pub fn activate_tab_internal(&mut self, index: usize, ctx: &mut ViewContext<Self>) {
        if index < self.tab_count() {
            // If the command palette is open when the tab is switched using a keybinding,
            // we want to close the palette so that we don't get into a state where the palette
            // is open but doesn't have focus.
            if self.is_palette_open() {
                self.close_palette(false, None, ctx);
            }

            self.set_active_tab_index(index, ctx);
            self.focus_active_tab(ctx);
            self.update_window_title(ctx);
        }
    }

    /// Change the active tab index. This must be used instead of setting `self.active_tab_index`
    /// directly, as it updates related state.
    pub(crate) fn set_active_tab_index(&mut self, index: usize, ctx: &mut ViewContext<Self>) {
        let index = if index >= self.tab_count() {
            log::warn!(
                "Attempted to set active tab index {index} but only {} tabs exist, clamping",
                self.tab_count()
            );
            self.tab_count().saturating_sub(1)
        } else {
            index
        };

        self.active_tab_index = index;

        if self.vertical_tabs_panel_open
            && FeatureFlag::VerticalTabs.is_enabled()
            && *TabSettings::as_ref(ctx).use_vertical_tabs
        {
            self.vertical_tabs_panel.scroll_to_tab(index);
        }

        if self.left_panel_visibility_across_tabs_enabled(ctx) {
            self.reconcile_left_panel_open_for_active_tab(ctx);
        }

        let left_active_pane_group = self.active_tab_pane_group().clone();
        let right_active_pane_group = self.active_tab_pane_group().clone();
        let working_directories_model = self.working_directories_model.clone();

        self.left_panel_view.update(ctx, |left_panel, ctx| {
            left_panel.set_active_pane_group(
                left_active_pane_group,
                &working_directories_model,
                ctx,
            );
        });
        self.right_panel_view.update(ctx, |right_pane, ctx| {
            right_pane.set_active_pane_group(
                right_active_pane_group,
                &working_directories_model,
                ctx,
            );
        });

        self.update_active_session(ctx);
    }

    // The workspace manages the close confirmation dialog, so it may need to close a pane after the user confirms in the dialog.
    // The flow is:
    // - User closes pane in pane group, which emits event to workspace
    // - Workspace shows confirmation dialog, and calls back into pane group to close pane here if user confirms
    pub(super) fn close_pane(
        &mut self,
        pane_group_id: EntityId,
        pane_id: PaneId,
        ctx: &mut ViewContext<Self>,
    ) {
        let Some(pane_group_view) = self.get_pane_group_view_with_id(pane_group_id) else {
            log::error!("Could not close pane because pane group doesn't exist");
            return;
        };
        pane_group_view.update(ctx, |pane_group, ctx| {
            pane_group.close_pane(pane_id, ctx);
        });
    }

    pub fn cycle_prev_session(&mut self, ctx: &mut ViewContext<Self>) {
        self.cycle_session(SessionCycleDirection::Previous, ctx);
    }

    pub fn cycle_next_session(&mut self, ctx: &mut ViewContext<Self>) {
        self.cycle_session(SessionCycleDirection::Next, ctx);
    }

    pub(super) fn cycle_session(
        &mut self,
        direction: SessionCycleDirection,
        ctx: &mut ViewContext<Self>,
    ) {
        let keys_settings = KeysSettings::as_ref(ctx);
        match *keys_settings.ctrl_tab_behavior {
            CtrlTabBehavior::ActivatePrevNextTab => match direction {
                SessionCycleDirection::Next => {
                    self.activate_next_tab(ctx);
                }
                SessionCycleDirection::Previous => {
                    self.activate_prev_tab(ctx);
                }
            },
            CtrlTabBehavior::CycleMostRecentSession => {
                self.current_workspace_state.is_palette_open = false;
                if !self.current_workspace_state.is_ctrl_tab_palette_open {
                    self.open_palette_action(
                        PaletteMode::Navigation,
                        PaletteSource::CtrlTab {
                            shift_pressed_initially: matches!(
                                direction,
                                SessionCycleDirection::Previous
                            ),
                        },
                        None,
                        ctx,
                    );
                }
                self.ctrl_tab_palette
                    .update(ctx, |palette, ctx| match direction {
                        SessionCycleDirection::Next => {
                            palette.select_next_item(ctx);
                        }
                        SessionCycleDirection::Previous => {
                            palette.select_prev_item(ctx);
                        }
                    });
                ctx.notify();
            }
        }
    }

    pub fn activate_prev_tab(&mut self, ctx: &mut ViewContext<Self>) {
        let index = if self.vertical_tabs_panel.search_query.is_empty() {
            if self.active_tab_index > 0 {
                self.active_tab_index - 1
            } else {
                self.tabs.len() - 1
            }
        } else {
            let matching = self.vertical_tabs_panel.matching_tab_indices(
                &self.tabs,
                self.active_tab_index,
                ctx,
            );
            matching
                .iter()
                .rev()
                .find(|&&i| i < self.active_tab_index)
                .or_else(|| matching.last())
                .copied()
                .unwrap_or(self.active_tab_index)
        };
        self.activate_tab(index, ctx);
    }

    pub fn activate_next_tab(&mut self, ctx: &mut ViewContext<Self>) {
        let index = if self.vertical_tabs_panel.search_query.is_empty() {
            if self.active_tab_index + 1 < self.tabs.len() {
                self.active_tab_index + 1
            } else {
                0
            }
        } else {
            let matching = self.vertical_tabs_panel.matching_tab_indices(
                &self.tabs,
                self.active_tab_index,
                ctx,
            );
            matching
                .iter()
                .find(|&&i| i > self.active_tab_index)
                .or_else(|| matching.first())
                .copied()
                .unwrap_or(self.active_tab_index)
        };
        self.activate_tab(index, ctx);
    }

    pub fn activate_last_tab(&mut self, ctx: &mut ViewContext<Self>) {
        if self.tabs.len() > 1 {
            let target_index = self.tabs.len() - 1;
            self.activate_tab(target_index, ctx);
        }
    }

    pub(super) fn remove_tab(
        &mut self,
        index: usize,
        add_to_undo_stack: bool,
        detach_panes_for_close: bool,
        ctx: &mut ViewContext<Self>,
    ) -> bool {
        let Some(tab_data) = self.tabs.get(index) else {
            debug_assert!(false, "Tried to remove a tab with an invalid index");
            return false;
        };
        let removed_tab_had_terminal_panes = tab_data.pane_group.as_ref(ctx).has_terminal_panes();

        // If the vertical-tabs detail sidecar is anchored to this tab's pane group, clear it.
        // Otherwise it will try to position itself against a pane row that is about to disappear
        // (either because the tab is being removed from `self.tabs`, or because we're about to
        // close the window for the last tab).
        self.vertical_tabs_panel
            .clear_detail_sidecar_if_for_pane_group(tab_data.pane_group.id());

        // If this is the last tab, close the window instead of actually removing
        // the tab.
        if self.tabs.len() == 1 {
            if ContextFlag::CloseWindow.is_enabled() {
                ctx.close_window();
            }
            return false;
        }

        if detach_panes_for_close {
            let working_directories_model = self.working_directories_model.clone();
            tab_data.pane_group.update(ctx, |pane_group, ctx| {
                pane_group.for_all_terminal_panes(
                    |terminal_view, ctx| {
                        if terminal_view
                            .model
                            .lock()
                            .block_list()
                            .active_block()
                            .is_active_and_long_running()
                        {
                            terminal_view.shutdown_pty(ctx);
                        }
                    },
                    ctx,
                );

                pane_group.detach_panes_for_close(&working_directories_model, ctx);
            });
        }

        let tab_data = self.tabs.remove(index);

        if add_to_undo_stack {
            let handle = ctx.handle();
            UndoCloseStack::handle(ctx).update(ctx, |stack, ctx| {
                log::info!("storing data for closed tab");
                stack.handle_tab_closed(handle, index, tab_data, ctx);
            });
        }

        match index.cmp(&self.active_tab_index) {
            Ordering::Equal => {
                // If there's a previous tab, activate it. Otherwise, keep the active
                // tab at index 0.
                self.activate_tab_internal(index.saturating_sub(1), ctx);
            }
            Ordering::Less => {
                // If we are closing a tab before the active tab we need to adjust
                // the active tab index.
                self.active_tab_index -= 1;
            }
            _ => {}
        }

        ctx.dispatch_global_action("workspace:save_app", ());
        ctx.notify();
        removed_tab_had_terminal_panes
    }

    /// Checks if the provided tab indices need to be confirmed before closing, unless skip_confirmation is true.
    /// If none of them need confirmation (or the confirm setting is turned off), we close all the provided tabs.
    /// Returns true iff all of the tabs were closed.
    pub(super) fn close_tabs(
        &mut self,
        tab_indices: impl Iterator<Item = usize>,
        dialog_source: OpenDialogSource,
        skip_confirmation: bool,
        add_to_undo_stack: bool,
        ctx: &mut ViewContext<Self>,
    ) -> bool {
        let tab_indices_vec = tab_indices.collect_vec();
        if !skip_confirmation {
            let tabs = tab_indices_vec
                .iter()
                .filter_map(|i| self.get_pane_group_view(*i))
                .map(|tab| tab.downgrade())
                .collect_vec();
            let summary = UnsavedStateSummary::for_tabs(tabs, ctx);

            if summary.should_display_warning(ctx) {
                // The quit-warning dialog uses app-scoped callbacks (ironically, because that's
                // what Self::show_native_modal expects). That means we need a handle to the
                // current workspace here.
                let confirm_self = ctx.handle();
                let navigate_self = ctx.handle();
                let confirm_tabs = tab_indices_vec.clone();
                let dialog = summary
                    .dialog()
                    .on_confirm(move |ctx| {
                        if let Some(workspace) = confirm_self.upgrade(ctx) {
                            workspace.update(ctx, |workspace, ctx| {
                                workspace.close_tabs(
                                    confirm_tabs.into_iter(),
                                    dialog_source,
                                    true,
                                    add_to_undo_stack,
                                    ctx,
                                );
                            });
                        }
                    })
                    .on_cancel(|_ctx| { /* No action needed besides dismissing the dialog. */ })
                    .on_show_processes(move |ctx| {
                        if let Some(workspace) = navigate_self.upgrade(ctx) {
                            workspace.update(ctx, |workspace, ctx| {
                                // TODO(ben): Ideally, this would filter to the relevant tabs.
                                workspace.open_palette_action(
                                    PaletteMode::Navigation,
                                    PaletteSource::QuitModal,
                                    Some("running"),
                                    ctx,
                                );
                            })
                        }
                    })
                    .build();

                send_telemetry_from_ctx!(
                    TelemetryEvent::QuitModalShown {
                        running_processes: summary.total_long_running_commands as u32,
                        modal_for: CloseTarget::Tab,
                    },
                    ctx
                );

                if cfg!(all(not(target_family = "wasm"), target_os = "macos")) {
                    AppContext::show_native_platform_modal(ctx, dialog);
                    return false;
                } else if cfg!(all(
                    not(target_family = "wasm"),
                    any(target_os = "linux", windows)
                )) {
                    self.show_native_modal(dialog, ctx);
                    return false;
                }
            }
        }

        // If we are renaming a tab, cancel that.  Closing tabs causes the renamed tab index
        // to fall out of sync.  This can cause inconsistencies.
        self.cancel_tab_rename(ctx);

        // Remove the tabs in reverse order to avoid indexing OOB.
        for i in tab_indices_vec.into_iter().sorted().rev() {
            self.remove_tab(i, add_to_undo_stack, true, ctx);
        }
        true
    }

    /// Opens a confirmation dialog if necessary, or closes immediately if not.
    /// Always closes immediately if skip_confirmation is true.
    pub(super) fn close_tab(
        &mut self,
        index: usize,
        skip_confirmation: bool,
        add_to_undo_stack: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        let is_last_tab = self.tabs.len() == 1;
        if !ContextFlag::CloseWindow.is_enabled() && is_last_tab {
            return;
        }

        let tabs_closed = self.close_tabs(
            vec![index].into_iter(),
            OpenDialogSource::CloseTab { tab_index: index },
            skip_confirmation || is_last_tab, // If this is the last tab, the confirmation dialog will be handled by the window close.
            add_to_undo_stack,
            ctx,
        );

        // Telemetry whenever tabs actually closed, not when confirmation dialog comes up.
        if tabs_closed {
            ctx.dispatch_global_action("workspace:save_app", ());
            send_telemetry_from_ctx!(
                TelemetryEvent::TabOperations {
                    action: TabTelemetryAction::CloseTab,
                },
                ctx
            );
        }
    }

    /// Opens a confirmation dialog if necessary, or closes immediately if not.
    /// Always closes immediately if skip_confirmation is true.
    pub fn close_other_tabs(
        &mut self,
        index: usize,
        skip_confirmation: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        // Figure out what indices we want to delete for the "other tabs" case.
        let indices_to_remove = (0..self.tabs.len()).filter(|i| *i != index);

        let tabs_closed = self.close_tabs(
            indices_to_remove,
            OpenDialogSource::CloseOtherTabs { tab_index: index },
            skip_confirmation,
            true,
            ctx,
        );

        // Telemetry whenever tabs actually closed, not when confirmation dialog comes up.
        if tabs_closed {
            send_telemetry_from_ctx!(
                TelemetryEvent::TabOperations {
                    action: TabTelemetryAction::CloseOtherTabs,
                },
                ctx
            );
        }
    }

    /// Opens a confirmation dialog if necessary, or closes immediately if not.
    /// Always closes immediately if skip_confirmation is true.
    pub fn close_tabs_direction(
        &mut self,
        index: usize,
        direction: TabMovement,
        skip_confirmation: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        let indices_to_remove = match direction {
            TabMovement::Left => 0..index,
            TabMovement::Right => (index + 1)..self.tabs.len(),
        };
        let tabs_closed = self.close_tabs(
            indices_to_remove,
            OpenDialogSource::CloseTabsDirection {
                tab_index: index,
                direction,
            },
            skip_confirmation,
            true,
            ctx,
        );

        // Telemetry whenever tabs actually closed, not when confirmation dialog comes up.
        if tabs_closed {
            match direction {
                TabMovement::Right if self.active_tab_index > index => {
                    send_telemetry_from_ctx!(
                        TelemetryEvent::TabOperations {
                            action: TabTelemetryAction::CloseTabsToRight,
                        },
                        ctx
                    );
                }
                _ => (),
            }
        }
    }

    /// Closes all tabs that have code panes with the specified file path open.
    /// This is used when a file is renamed or deleted in the file tree
    #[cfg(feature = "local_fs")]
    pub(super) fn close_tabs_with_file_path(
        &mut self,
        old_path: &Path,
        ctx: &mut ViewContext<Self>,
    ) {
        // Find all code panes across all tabs that have this file open
        for tab_data in &self.tabs {
            // Check if this tab has any code panes with the old file path open
            tab_data.pane_group.update(ctx, |pane_group, ctx| {
                // Collect code panes first to avoid borrowing issues
                let code_panes: Vec<_> = pane_group.code_panes(ctx).collect();
                for (_, code_pane) in code_panes {
                    code_pane.update(ctx, |code_view, ctx| {
                        code_view.close_tabs_with_path(old_path, ctx);
                    });
                }
            });
        }

        ctx.notify();
    }

    /// Update this workspace when it is reopened after being closed.
    pub fn handle_reopen(&mut self, ctx: &mut ViewContext<Self>) {
        self.sync_window_button_visibility(ctx);
        for pane_group in self.tab_views() {
            pane_group.update(ctx, |pane_group, ctx| {
                pane_group.reattach_panes(ctx);
            })
        }
        self.update_active_session(ctx);
    }

    pub fn restore_closed_tab(
        &mut self,
        tab_index: usize,
        tab_data: TabData,
        ctx: &mut ViewContext<Self>,
    ) {
        // When restoring a closed tab, we have to reattach its panes so that they know they're
        // user-accessible again.
        tab_data.pane_group.update(ctx, |pane_group, ctx| {
            pane_group.reattach_panes(ctx);
        });

        self.tabs.insert(tab_index, tab_data);
        self.activate_tab(tab_index, ctx);

        ctx.notify();
    }

    pub fn add_terminal_tab(&mut self, hide_homepage: bool, ctx: &mut ViewContext<Self>) {
        self.add_new_session_tab_with_default_mode(
            NewSessionSource::Tab,
            Some(ctx.window_id()),
            None,
            hide_homepage,
            ctx,
        );
        ctx.notify();
    }

    pub(super) fn add_welcome_tab(&mut self, ctx: &mut ViewContext<Self>) {
        let startup_directory = self.get_new_tab_startup_directory(
            NewSessionSource::Tab,
            Some(ctx.window_id()),
            None,
            ctx,
        );
        self.add_tab_with_pane_layout(
            PanesLayout::Snapshot(Box::new(PaneNodeSnapshot::Leaf(LeafSnapshot {
                is_focused: true,
                custom_vertical_tabs_title: None,
                contents: LeafContents::Welcome { startup_directory },
            }))),
            Arc::new(HashMap::new()),
            None,
            ctx,
        );
        ctx.notify();
    }

    pub(super) fn add_docker_sandbox_tab(&mut self, ctx: &mut ViewContext<Self>) {
        if !FeatureFlag::LocalDockerSandbox.is_enabled() {
            log::warn!("Local docker sandbox feature flag is disabled");
            return;
        }
        // Docker sandboxes are inherently local — sbx resolution and the
        // `AvailableShell::new_docker_sandbox_shell` constructor both require
        // `local_tty`. Other builds (e.g. wasm/remote_tty) log and bail.
        #[cfg(feature = "local_tty")]
        {
            // Resolve sbx via the user's interactive shell PATH (same mechanism
            // MCP servers use) so we find it when installed via homebrew on Apple
            // Silicon, `~/.local/bin`, `nvm`-style paths, etc. This is async
            // because capturing the interactive PATH requires spawning the user's
            // login shell.
            let window_id = ctx.window_id();
            let sbx_future = resolve_sbx_path_from_user_shell(ctx);
            ctx.spawn(sbx_future, move |me, sbx_path, ctx| {
                let Some(sbx_path) = sbx_path else {
                    log::error!("sbx binary not found; cannot create Docker sandbox");
                    return;
                };
                let shell = AvailableShell::new_docker_sandbox_shell(
                    sbx_path,
                    DEFAULT_DOCKER_SANDBOX_BASE_IMAGE.map(str::to_owned),
                );
                me.add_new_session_tab_internal_with_default_session_mode_behavior(
                    NewSessionSource::Tab,
                    Some(window_id),
                    Some(shell),
                    true, /* hide_homepage */
                    DefaultSessionModeBehavior::Ignore,
                    ctx,
                );
                ctx.notify();
            });
        }
        #[cfg(not(feature = "local_tty"))]
        {
            let _ = ctx;
            log::warn!("Docker sandbox requires the `local_tty` feature; ignoring request");
        }
    }

    // Adds a tab with a specific shell, only meant to be dispatched directly by actions.
    pub(super) fn add_tab_with_shell(
        &mut self,
        shell: AvailableShell,
        source: AddTabWithShellSource,
        ctx: &mut ViewContext<Self>,
    ) {
        send_telemetry_from_ctx!(
            TelemetryEvent::AddTabWithShell {
                source,
                shell: shell.telemetry_value()
            },
            ctx
        );
        self.add_new_session_tab_with_default_mode(
            NewSessionSource::Tab,
            Some(ctx.window_id()),
            Some(shell),
            false,
            ctx,
        );
        ctx.notify();
    }

    pub(super) fn add_new_session_tab_with_default_mode(
        &mut self,
        new_session_source: NewSessionSource,
        previous_session_window_id: Option<WindowId>,
        chosen_shell: Option<AvailableShell>,
        hide_homepage: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        self.add_new_session_tab_internal_with_default_session_mode_behavior(
            new_session_source,
            previous_session_window_id,
            chosen_shell,
            hide_homepage,
            DefaultSessionModeBehavior::Apply,
            ctx,
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn add_new_session_tab_internal_with_default_session_mode_behavior(
        &mut self,
        new_session_source: NewSessionSource,
        previous_session_window_id: Option<WindowId>,
        chosen_shell: Option<AvailableShell>,
        hide_homepage: bool,
        _default_session_mode_behavior: DefaultSessionModeBehavior,
        ctx: &mut ViewContext<Self>,
    ) {
        #[cfg(feature = "local_tty")]
        let is_docker_sandbox = chosen_shell
            .as_ref()
            .is_some_and(AvailableShell::is_docker_sandbox);
        #[cfg(not(feature = "local_tty"))]
        let is_docker_sandbox = {
            let _ = chosen_shell.as_ref();
            false
        };

        let startup_directory = self.get_new_tab_startup_directory(
            new_session_source,
            previous_session_window_id,
            chosen_shell.as_ref(),
            ctx,
        );

        self.add_tab_with_pane_layout(
            PanesLayout::SingleTerminal(Box::new(NewTerminalOptions {
                shell: chosen_shell,
                initial_directory: startup_directory,
                hide_homepage,
                ..Default::default()
            })),
            Arc::new(HashMap::new()),
            None, /*custom_tab_title*/
            ctx,
        );

        let _ = is_docker_sandbox;
    }

    pub fn add_tab_with_pane_layout(
        &mut self,
        panes_layout: PanesLayout,
        block_lists: Arc<HashMap<PaneUuid, Vec<SerializedBlockListItem>>>,
        custom_tab_title: Option<String>,
        ctx: &mut ViewContext<Self>,
    ) {
        // Remember whether the left panel was open on the current active pane group
        // before creating a new active pane group.
        let left_panel_was_open = if self.tabs.is_empty() {
            false
        } else {
            self.active_tab_pane_group().as_ref(ctx).left_panel_open
        };

        // Capture the active tab's colors before creating the new tab.
        let active_tab = self.tabs.get(self.active_tab_index);
        let active_tab_selected_color = active_tab.map(|tab| tab.selected_color);
        let active_tab_default_color = active_tab.and_then(|tab| tab.default_directory_color);

        let is_new_terminal = matches!(panes_layout, PanesLayout::SingleTerminal(_));
        let is_restoration = matches!(panes_layout, PanesLayout::Snapshot(_));
        let new_pane_group = ctx.add_typed_action_view(|ctx| {
            let mut pane_group = PaneGroup::new_with_panes_layout(
                self.user_default_shell_unsupported_banner_model_handle
                    .clone(),
                panes_layout,
                block_lists,
                self.model_event_sender.clone(),
                ctx,
            );
            if let Some(title) = custom_tab_title {
                pane_group.set_title(&title, ctx);
            }
            pane_group
        });

        ctx.subscribe_to_view(&new_pane_group, move |me, pane_group, event, ctx| {
            me.handle_file_tree_event(pane_group, event, ctx)
        });

        let new_tab_placement_setting = TabSettings::as_ref(ctx).new_tab_placement;

        match new_tab_placement_setting {
            NewTabPlacement::AfterAllTabs => {
                self.tabs.push(TabData::new(new_pane_group));
                self.activate_tab_internal(self.tab_count() - 1, ctx);
            }
            // Add tab after current tab
            _ => {
                if self.tab_count() == 0 {
                    self.tabs.push(TabData::new(new_pane_group));
                    self.activate_tab_internal(self.tab_count() - 1, ctx);
                } else {
                    self.tabs
                        .insert(self.active_tab_index + 1, TabData::new(new_pane_group));
                    self.activate_tab_internal(self.active_tab_index + 1, ctx);
                }
            }
        }

        if !is_restoration {
            if *TabSettings::as_ref(ctx).preserve_active_tab_color.value() {
                if let Some(SelectedTabColor::Color(color)) = active_tab_selected_color {
                    self.tabs[self.active_tab_index].selected_color =
                        SelectedTabColor::Color(color);
                }
            }

            // preserve the current tab's default directory color when the new tab inherits the working directory
            // (otherwise the new tab's color flashes from no-color to default color during bootstrapping).
            if FeatureFlag::DirectoryTabColors.is_enabled() && is_new_terminal {
                let wd_config = &SessionSettings::as_ref(ctx).working_directory_config;
                let inherits_cwd = wd_config.config_for_source(NewSessionSource::Tab).mode
                    == WorkingDirectoryMode::PreviousDir
                    || wd_config.config_for_source(NewSessionSource::Window).mode
                        == WorkingDirectoryMode::PreviousDir;
                if inherits_cwd {
                    if let Some(color) = active_tab_default_color {
                        self.tabs[self.active_tab_index].default_directory_color = Some(color);
                    }
                }
            }
        }

        // If the previous tab's left panel was open, maintain that state with the new tab
        // (unless we're restoring the tab from a persisted snapshot).
        if !is_restoration && left_panel_was_open {
            self.active_tab_pane_group().update(ctx, |pg, ctx| {
                pg.set_left_panel_open(true, ctx);
            });
        }
    }

    pub fn add_tab_from_existing_pane(
        &mut self,
        pane: Box<dyn AnyPaneContent>,
        new_idx: usize,
        ctx: &mut ViewContext<Self>,
    ) {
        let new_pane_group = ctx.add_typed_action_view(|ctx| {
            PaneGroup::new_from_existing_pane(
                pane,
                self.user_default_shell_unsupported_banner_model_handle
                    .clone(),
                self.model_event_sender.clone(),
                ctx,
            )
        });
        ctx.subscribe_to_view(&new_pane_group, move |me, pane_group, event, ctx| {
            me.handle_file_tree_event(pane_group, event, ctx)
        });

        if self.tab_count() == 0 {
            self.tabs.push(TabData::new(new_pane_group));
            self.activate_tab_internal(self.tab_count() - 1, ctx);
        } else {
            self.tabs.insert(new_idx, TabData::new(new_pane_group));
            self.activate_tab_internal(new_idx, ctx);
        }
    }

    /// Add a tab with a file notebook pane open.
    pub fn add_tab_for_file_notebook(
        &mut self,
        file_path: Option<PathBuf>,
        ctx: &mut ViewContext<Self>,
    ) {
        let panes_layout = PanesLayout::Snapshot(Box::new(PaneNodeSnapshot::Leaf(LeafSnapshot {
            is_focused: true,
            custom_vertical_tabs_title: None,
            contents: LeafContents::Notebook(NotebookPaneSnapshot::LocalFileNotebook {
                path: file_path,
            }),
        })));
        self.add_tab_with_pane_layout(panes_layout, Arc::new(HashMap::new()), None, ctx);
    }

    pub fn add_tab_for_assisted_autoupdate<V: View>(
        &mut self,
        update_command_fn: impl 'static + Fn(ShellType) -> String,
        context_block: ViewHandle<V>,
        ctx: &mut ViewContext<Self>,
    ) {
        self.add_tab_with_pane_layout(
            Default::default(),
            Arc::new(HashMap::new()),
            Some("Install Update".to_owned()),
            ctx,
        );

        let Some(terminal_view) = self
            .active_tab_pane_group()
            .as_ref(ctx)
            .active_session_view(ctx)
        else {
            log::error!("Could not access terminal view after creating a new tab!");
            return;
        };
        terminal_view.update(ctx, |terminal_view, ctx| {
            terminal_view.insert_rich_content(
                None,
                context_block,
                None,
                terminal::view::rich_content::RichContentInsertionPosition::Append {
                    insert_below_long_running_block: false,
                },
                ctx,
            );
        });

        // Once we know what shell is being used, update the input with the
        // appropriate assisted auto-update command.
        ctx.subscribe_to_view(&terminal_view, move |me, _, event, ctx| {
            if let terminal::Event::ShellSpawned(shell_type) = event {
                me.set_active_terminal_input_contents_and_focus_app(
                    &(update_command_fn)(*shell_type),
                    ctx,
                );
            }
        });
    }

    /// Add a tab with a code pane open for the specified file.
    pub fn add_tab_for_code_file(
        &mut self,
        file_path: PathBuf,
        line_and_column: Option<LineAndColumnArg>,
        ctx: &mut ViewContext<Self>,
    ) {
        let source = CodeSource::Link {
            path: file_path,
            range_start: None,
            range_end: None,
        };
        let pane = CodePane::new(source, line_and_column, ctx);

        let new_tab_placement_setting = TabSettings::as_ref(ctx).new_tab_placement;
        let new_idx = match new_tab_placement_setting {
            NewTabPlacement::AfterAllTabs => self.tab_count(),
            NewTabPlacement::AfterCurrentTab => self.active_tab_index + 1,
        };
        self.add_tab_from_existing_pane(Box::new(pane), new_idx, ctx);
    }

    pub fn add_tab_for_new_code_file(&mut self, ctx: &mut ViewContext<Self>) {
        #[cfg(feature = "local_fs")]
        {
            let default_directory = self
                .active_session_view(ctx)
                .and_then(|view| view.as_ref(ctx).pwd())
                .map(PathBuf::from)
                .or_else(dirs::home_dir);
            let source = CodeSource::New { default_directory };

            let layout = *EditorSettings::as_ref(ctx).open_file_layout.value();

            // Check if we can add the new file to an existing code pane (when using split pane
            // layout).
            if layout == EditorLayout::SplitPane
                && FeatureFlag::TabbedEditorView.is_enabled()
                && *EditorSettings::as_ref(ctx)
                    .prefer_tabbed_editor_view
                    .value()
            {
                let code_view = self
                    .active_tab_pane_group()
                    .as_ref(ctx)
                    .code_panes(ctx)
                    .find(|(pane_id, _)| {
                        !self
                            .active_tab_pane_group()
                            .as_ref(ctx)
                            .is_pane_hidden_for_close(*pane_id)
                    });

                if let Some((pane_id, code_view)) = code_view {
                    code_view.update(ctx, |code_view, ctx| {
                        code_view.open_or_focus_existing(None, None, ctx);
                    });
                    self.active_tab_pane_group().update(ctx, |pane_group, ctx| {
                        pane_group.focus_pane(pane_id, true, ctx);
                    });
                    return;
                }
            }

            let pane = CodePane::new(source, None, ctx);

            match layout {
                EditorLayout::NewTab => {
                    let new_tab_placement_setting = TabSettings::as_ref(ctx).new_tab_placement;
                    let new_idx = match new_tab_placement_setting {
                        NewTabPlacement::AfterAllTabs => self.tab_count(),
                        NewTabPlacement::AfterCurrentTab => self.active_tab_index + 1,
                    };
                    self.add_tab_from_existing_pane(Box::new(pane), new_idx, ctx);
                }
                EditorLayout::SplitPane => {
                    self.active_tab_pane_group().update(ctx, |pane_group, ctx| {
                        pane_group.add_pane_with_direction(
                            Direction::Right,
                            pane,
                            true, /* focus_new_pane */
                            ctx,
                        );
                    });
                }
            }
        }

        #[cfg(not(feature = "local_fs"))]
        {
            let _ = ctx;
            // Code file functionality is not available without local_fs feature
            log::warn!("NewCodeFile action called but local_fs feature is not enabled");
        }
    }

    // Move tab, given tab index, left or right
    pub(super) fn move_tab(
        &mut self,
        index: usize,
        direction: TabMovement,
        ctx: &mut ViewContext<Self>,
    ) {
        let tabs_len = self.tabs.len();
        let new_index = match direction {
            TabMovement::Left if index > 0 => index - 1,
            TabMovement::Right if index < tabs_len - 1 => index + 1,
            _ => return,
        };
        // Don't need to worry about negative numbers because that case is covered above
        self.tabs.swap(index, new_index);

        if index == self.active_tab_index {
            self.set_active_tab_index(new_index, ctx);
            send_telemetry_from_ctx!(TelemetryEvent::MoveActiveTab { direction }, ctx);
        } else {
            // Don't want to change the active tab for the user due to an adjacent
            // tab being moved left/right.
            if new_index == self.active_tab_index {
                self.set_active_tab_index(index, ctx);
            }
            send_telemetry_from_ctx!(TelemetryEvent::MoveTab { direction }, ctx);
        }

        ctx.notify();
    }
}
