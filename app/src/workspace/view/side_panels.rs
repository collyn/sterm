//! Opening, closing and syncing the side panels.

use super::*;

impl Workspace {
    pub(super) fn initial_vertical_tabs_panel_open(
        workspace_setting: &NewWorkspaceSource,
        ctx: &AppContext,
    ) -> bool {
        let should_default_open =
            FeatureFlag::VerticalTabs.is_enabled() && *TabSettings::as_ref(ctx).use_vertical_tabs;

        match workspace_setting {
            NewWorkspaceSource::Restored {
                window_snapshot, ..
            } => {
                if should_default_open
                    && *TabSettings::as_ref(ctx).show_vertical_tab_panel_in_restored_windows
                {
                    true
                } else {
                    window_snapshot.vertical_tabs_panel_open
                }
            }
            NewWorkspaceSource::TransferredTab {
                vertical_tabs_panel_open,
                ..
            } => *vertical_tabs_panel_open,
            NewWorkspaceSource::Empty { .. }
            | NewWorkspaceSource::Session { .. }
            | NewWorkspaceSource::NotebookFromFilePath { .. } => should_default_open,
        }
    }

    pub(super) fn restore_left_panel_for_tab(
        &mut self,
        pane_group: &ViewHandle<PaneGroup>,
        left_panel_snapshot: &LeftPanelSnapshot,
        ctx: &mut ViewContext<Self>,
    ) {
        pane_group.update(ctx, |pg, ctx| {
            pg.set_left_panel_open(true, ctx);
        });

        let resizable = ResizableData::handle(ctx);
        if let Some(modal_sizes) = resizable.as_ref(ctx).get_all_handles(self.window_id) {
            if let Ok(mut handle) = modal_sizes.left_panel_width.lock() {
                handle.set_size(left_panel_snapshot.width as f32);
            }
        }

        self.left_panel_view.update(ctx, |lp, ctx| {
            // Restore which panel tab was active
            let active_view = match left_panel_snapshot.left_panel_displayed_tab {
                LeftPanelDisplayedTab::FileTree | LeftPanelDisplayedTab::ZapDrive => {
                    ToolPanelView::ProjectExplorer
                }
                LeftPanelDisplayedTab::GlobalSearch => ToolPanelView::GlobalSearch {
                    entry_focus: GlobalSearchEntryFocus::Results,
                },
                LeftPanelDisplayedTab::SourceControl => ToolPanelView::SourceControl,
            };
            lp.restore_active_view_from_snapshot(active_view, ctx);
            lp.set_active_pane_group(pane_group.clone(), &self.working_directories_model, ctx);
        });

        ctx.notify();
    }

    pub(super) fn restore_right_panel_for_tab(
        &mut self,
        pane_group: &ViewHandle<PaneGroup>,
        right_panel_snapshot: &RightPanelSnapshot,
        ctx: &mut ViewContext<Self>,
    ) {
        pane_group.update(ctx, |pg, _| {
            pg.right_panel_open = true;
            pg.is_right_panel_maximized = right_panel_snapshot.is_maximized;
        });

        let resizable = ResizableData::handle(ctx);
        if let Some(modal_sizes) = resizable.as_ref(ctx).get_all_handles(self.window_id) {
            if let Ok(mut handle) = modal_sizes.right_panel_width.lock() {
                handle.set_size(right_panel_snapshot.width as f32);
            }
        }

        self.right_panel_view.update(ctx, |rp, ctx| {
            rp.set_active_pane_group(pane_group.clone(), &self.working_directories_model, ctx);
            rp.set_maximized(right_panel_snapshot.is_maximized, ctx);
        });

        ctx.notify();
    }

    /// This function shifts focus to the panel on the left.
    /// The current focusable panels are: theme chooser, AI, and resource center (keyboard shortcuts page only)
    pub(super) fn focus_left_panel(&mut self, ctx: &mut ViewContext<Self>) {
        // Starts from terminal
        if self.active_tab_pane_group().is_self_or_child_focused(ctx) {
            if self.is_theme_chooser_open() {
                ctx.focus(&self.theme_chooser_view);
            } else if self.current_workspace_state.is_resource_center_open {
                ctx.focus(&self.resource_center_view);
            }
        }
        // Starts from a right panel: AI panel, resource center (keyboard shortcuts page only)
        else if self.resource_center_view.is_self_or_child_focused(ctx) {
            self.focus_active_tab(ctx);
        }
        // Starts from a left panel: theme chooser
        else if self.theme_chooser_view.is_self_or_child_focused(ctx) {
            if self.current_workspace_state.is_right_panel_open() {
                if self.current_workspace_state.is_resource_center_open {
                    ctx.focus(&self.resource_center_view);
                }
            } else {
                self.focus_active_tab(ctx);
            }
        }

        self.update_pane_dimming_for_current_focus_region(ctx);

        ctx.notify();
    }

    /// This function shifts focus to the panel on the right.
    pub(super) fn focus_right_panel(&mut self, ctx: &mut ViewContext<Self>) {
        // Starts from terminal
        if self.active_tab_pane_group().is_self_or_child_focused(ctx) {
            if self.current_workspace_state.is_resource_center_open {
                ctx.focus(&self.resource_center_view);
            } else if self.is_theme_chooser_open() {
                ctx.focus(&self.theme_chooser_view);
            }
        }
        // Starts from a left panel: theme chooser
        else if self.theme_chooser_view.is_self_or_child_focused(ctx) {
            self.focus_active_tab(ctx);
        }
        // Starts from a right panel: AI panel, resource center (keyboard shortcuts page only)
        else if self.resource_center_view.is_self_or_child_focused(ctx) {
            if self.current_workspace_state.is_left_panel_open() {
                if self.is_theme_chooser_open() {
                    ctx.focus(&self.theme_chooser_view);
                }
            } else {
                self.focus_active_tab(ctx);
            }
        }

        self.update_pane_dimming_for_current_focus_region(ctx);

        ctx.notify();
    }

    pub(super) fn left_panel_visibility_across_tabs_enabled(&self, ctx: &AppContext) -> bool {
        *WindowSettings::as_ref(ctx)
            .left_panel_visibility_across_tabs
            .value()
    }

    /// Reconciles the active tab's tools panel open/closed state to match the window-scoped desired state
    /// (syncing left panel open/closed state across tabs).
    pub(super) fn reconcile_left_panel_open_for_active_tab(&mut self, ctx: &mut ViewContext<Self>) {
        let pane_group = self.active_tab_pane_group().clone();
        let pane_group_supports_tools_panel = pane_group.read(ctx, |pane_group, _| {
            Self::should_enable_file_tree_and_global_search_for_pane_group(pane_group)
        });

        if !pane_group_supports_tools_panel {
            return;
        }

        let desired_open = self.left_panel_open;
        pane_group.update(ctx, |pane_group, ctx| {
            pane_group.set_left_panel_open(desired_open, ctx);
        });
    }

    pub(super) fn ensure_tabs_panel_in_config(ctx: &mut ViewContext<Self>) {
        let config = TabSettings::as_ref(ctx)
            .header_toolbar_chip_selection
            .clone();
        let left = config.left_items();
        let right = config.right_items();
        let already_present = left.contains(&HeaderToolbarItemKind::TabsPanel)
            || right.contains(&HeaderToolbarItemKind::TabsPanel);
        if already_present {
            return;
        }

        let mut new_left = left;
        new_left.insert(0, HeaderToolbarItemKind::TabsPanel);
        let selection = HeaderToolbarChipSelection::Custom {
            left: new_left,
            right,
        };
        TabSettings::handle(ctx).update(ctx, |settings, ctx| {
            report_if_error!(settings
                .header_toolbar_chip_selection
                .set_value(selection, ctx));
        });
    }

    pub(super) fn sync_panel_positions_from_config(&mut self, ctx: &mut ViewContext<Self>) {
        let config = TabSettings::as_ref(ctx)
            .header_toolbar_chip_selection
            .clone();
        let left_items = config.left_items();
        let tools_position = if left_items.contains(&HeaderToolbarItemKind::ToolsPanel) {
            PanelPosition::Left
        } else {
            PanelPosition::Right
        };
        let code_review_position = if left_items.contains(&HeaderToolbarItemKind::CodeReview) {
            PanelPosition::Left
        } else {
            PanelPosition::Right
        };
        self.left_panel_view.update(ctx, |view, ctx| {
            view.set_panel_position(tools_position, ctx);
        });
        self.right_panel_view.update(ctx, |view, ctx| {
            view.set_panel_position(code_review_position, ctx);
        });
    }

    pub(super) fn handle_left_panel_event(
        &mut self,
        event: &LeftPanelEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            LeftPanelEvent::FileTree(pane_group_event) => {
                let pane_group = self.active_tab_pane_group().clone();
                self.handle_file_tree_event(pane_group, pane_group_event, ctx);
            }
            LeftPanelEvent::OpenFileWithTarget {
                path,
                target,
                line_col,
                preview,
            } => {
                self.open_file_with_target_internal(
                    path.clone(),
                    target.clone(),
                    *line_col,
                    CodeSource::FileTree { path: path.clone() },
                    *preview,
                    ctx,
                );
            }
            LeftPanelEvent::OpenDiff { path, target, base } => {
                self.open_file_with_target_internal(
                    path.clone(),
                    target.clone(),
                    None,
                    CodeSource::FileTree { path: path.clone() },
                    true,
                    ctx,
                );
                let base = base.clone();
                self.active_tab_pane_group().update(ctx, |pane_group, ctx| {
                    pane_group.compare_focused_code_with_base(base, ctx);
                });
            }
            #[cfg(feature = "local_tty")]
            LeftPanelEvent::OpenRemoteFile { remote_path } => {
                self.open_remote_file(remote_path.clone(), ctx);
            }
            #[cfg(not(feature = "local_tty"))]
            LeftPanelEvent::OpenRemoteFile { .. } => {}
        }
    }

    pub(super) fn handle_right_panel_event(
        &mut self,
        event: RightPanelEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        #[cfg(feature = "local_fs")]
        match event {
            RightPanelEvent::ToggleMaximize => {
                self.toggle_right_panel_maximized(ctx);
            }
            RightPanelEvent::OpenFileWithTarget {
                path,
                target,
                line_col,
            } => {
                // Exit maximized mode so the opened file is visible.
                if self
                    .active_tab_pane_group()
                    .as_ref(ctx)
                    .is_right_panel_maximized
                {
                    self.toggle_right_panel_maximized(ctx);
                }

                self.open_file_with_target(
                    path.clone(),
                    target,
                    line_col,
                    CodeSource::Link {
                        path,
                        range_start: None,
                        range_end: None,
                    },
                    ctx,
                );
            }
            RightPanelEvent::OpenFileInNewTab {
                path,
                line_and_column,
            } => {
                self.add_tab_for_code_file(path, line_and_column, ctx);
            }
        }
        #[cfg(not(feature = "local_fs"))]
        let _ = (event, ctx);
    }

    pub(super) fn undo_revert_in_code_review_pane(
        &mut self,
        window_id: WindowId,
        view_id: EntityId,
        ctx: &mut ViewContext<Self>,
    ) {
        GlobalCodeReviewModel::handle(ctx).update(ctx, |global_code_review_model, ctx| {
            global_code_review_model.undo_revert_in_code_review_pane(window_id, view_id, ctx);
        });
    }

    pub(super) fn open_left_panel(&mut self, ctx: &mut ViewContext<Self>) {
        self.left_panel_open = true;

        let active_pane_group = self.active_tab_pane_group().clone();
        active_pane_group.update(ctx, |pane_group, ctx| {
            pane_group.set_left_panel_open(true, ctx);
        });

        ctx.notify();
    }

    pub(super) fn close_left_panel(&mut self, ctx: &mut ViewContext<Self>) {
        self.left_panel_open = false;

        let active_pane_group = self.active_tab_pane_group().clone();
        active_pane_group.update(ctx, |pane_group, ctx| {
            pane_group.set_left_panel_open(false, ctx);
        });

        ctx.notify();
    }

    pub(super) fn toggle_vertical_tabs_panel(&mut self, ctx: &mut ViewContext<Self>) {
        self.vertical_tabs_panel_open = !self.vertical_tabs_panel_open;
        if !self.vertical_tabs_panel_open {
            self.close_vertical_tabs_settings_popup();
            self.vertical_tabs_panel.clear_detail_sidecar();
        }
        self.sync_window_button_visibility(ctx);
        ctx.notify();
    }

    pub(super) fn toggle_left_panel(&mut self, ctx: &mut ViewContext<Self>) {
        let active_pane_group = self.active_tab_pane_group().clone();

        let was_open = active_pane_group.read(ctx, |pane_group, _| pane_group.left_panel_open);
        let new_state = !was_open;

        if new_state {
            self.open_left_panel(ctx);
        } else {
            self.close_left_panel(ctx);
        }

        // If we are opening the panel, set width based on the most recent tab's width if available,
        // otherwise compute default width from current window size. Also auto-expand the project
        // explorer if it's the active left panel view.
        if new_state {
            let window_id = ctx.window_id();
            let resizable_data = ResizableData::handle(ctx);
            if let Some(handle) = resizable_data
                .as_ref(ctx)
                .get_handle(window_id, ModalType::LeftPanelWidth)
            {
                if let Ok(mut state) = handle.lock() {
                    // Get the current width from ResizableData - this reflects the most recent tab's width
                    let current_width = state.size();

                    // Only recompute default if the current width is at the default value
                    // This preserves the width from the most recent tab
                    if current_width == DEFAULT_LEFT_PANEL_WIDTH {
                        let has_horizontal_split = active_pane_group
                            .read(ctx, |pane_group, _| pane_group.has_horizontal_split());
                        let (left_width, _right_width) =
                            compute_default_panel_widths(ctx, window_id, has_horizontal_split);
                        state.set_size(left_width);
                    }
                    // If current_width is not the default, it means we have a width from a previous tab,
                    // so we don't need to do anything - the width is already preserved
                }
            }

            // Auto-expand the file tree when the left panel is opened and the project explorer is
            // the active view.
            let file_tree_active = self
                .left_panel_view
                .read(ctx, |lp, _| lp.is_file_tree_active());
            if file_tree_active {
                self.left_panel_view.update(ctx, |left_panel, ctx| {
                    left_panel.auto_expand_active_file_tree_to_most_recent_directory(ctx);
                });
            }
        }

        if !new_state {
            self.focus_active_tab(ctx);
        }

        ctx.notify();
    }

    #[cfg(feature = "local_fs")]
    pub(super) fn setup_code_review_panel(
        &mut self,
        context: Option<&CodeReviewPaneContext>,
        ctx: &mut ViewContext<Self>,
    ) {
        if !*TabSettings::as_ref(ctx).show_code_review_button {
            return;
        }

        // If context is provided, use it directly. Otherwise, derive from active pane group.
        let context_data: Option<(
            Option<PathBuf>,
            ModelHandle<DiffStateModel>,
            WeakViewHandle<TerminalView>,
        )> = if let Some(context) = context {
            Some((
                context.repo_path.clone(),
                context.diff_state_model.clone(),
                context.terminal_view.clone(),
            ))
        } else {
            let active_pane_group = self.active_tab_pane_group().clone();
            // Read repo_path and terminal_view from the pane group (immutable context).
            let read_result = active_pane_group.read(ctx, |pane_group, ctx| {
                pane_group.active_session_view(ctx).map(|terminal_view| {
                    let repo_path = terminal_view.as_ref(ctx).current_repo_path().cloned();
                    (repo_path, terminal_view.downgrade())
                })
            });
            // Resolve DiffStateModel outside the read closure (needs mutable context).
            read_result.and_then(
                |(repo_path, terminal_view): (Option<PathBuf>, WeakViewHandle<TerminalView>)| {
                    let diff_state_model = repo_path.as_ref().and_then(|rp: &PathBuf| {
                        self.working_directories_model.update(ctx, |model, ctx| {
                            model.get_or_create_diff_state_model(rp.clone(), ctx)
                        })
                    })?;
                    Some((repo_path, diff_state_model, terminal_view))
                },
            )
        };

        if let Some((repo, diff_state_model, terminal_view)) = context_data {
            self.right_panel_view.update(ctx, |right_pane_view, ctx| {
                right_pane_view.open_code_review(
                    repo.clone(),
                    diff_state_model,
                    terminal_view,
                    ctx,
                );
            });
        } else {
            self.right_panel_view.update(ctx, |right_panel_view, ctx| {
                right_panel_view.close_code_review(ctx);
            })
        }
    }

    pub(super) fn open_code_review_panel_from_arg(
        &mut self,
        panel_context: &CodeReviewPanelArg,
        pane_group: ViewHandle<PaneGroup>,
        ctx: &mut ViewContext<Self>,
    ) {
        // Skip the full panel setup when the panel is already open for the target repo.
        let panel_already_showing_repo = pane_group.as_ref(ctx).right_panel_open
            && panel_context
                .repo_path
                .as_ref()
                .is_some_and(|target_repo_path| {
                    self.right_panel_view.as_ref(ctx).selected_repo_path() == Some(target_repo_path)
                });
        if panel_already_showing_repo {
            return;
        }

        let repo_path = panel_context.repo_path.clone();
        let diff_state_model = repo_path.as_ref().and_then(|rp| {
            self.working_directories_model.update(ctx, |model, ctx| {
                model.get_or_create_diff_state_model(rp.clone(), ctx)
            })
        });
        let Some(diff_state_model) = diff_state_model else {
            return;
        };
        let context = CodeReviewPaneContext {
            repo_path,
            diff_state_model,
            terminal_view: panel_context.terminal_view.clone(),
        };

        self.open_right_panel(
            &context,
            &pane_group,
            panel_context.entrypoint,
            panel_context.cli_agent,
            ctx,
        );
    }

    pub(super) fn update_right_panel_open_state(
        &mut self,
        #[cfg_attr(target_family = "wasm", allow(unused_variables))]
        panel_update_params: RightPanelUpdateParams,
        ctx: &mut ViewContext<Self>,
    ) {
        let should_open = panel_update_params.target_open_state;
        let should_close = !panel_update_params.target_open_state;

        let new_is_maximized = panel_update_params.pane_group.update(ctx, |pane_group, _| {
            pane_group.right_panel_open = should_open;
            pane_group.is_right_panel_maximized
        });

        self.right_panel_view.update(ctx, |view, ctx| {
            view.set_maximized(new_is_maximized, ctx);
            if should_close {
                view.close_code_review(ctx);
            }
        });

        if should_open {
            #[cfg(feature = "local_fs")]
            {
                let window_id = ctx.window_id();
                let resizable_data = ResizableData::handle(ctx);
                if let Some(handle) = resizable_data
                    .as_ref(ctx)
                    .get_handle(window_id, ModalType::RightPanelWidth)
                {
                    if let Ok(mut state) = handle.lock() {
                        // Get the current width from ResizableData - this reflects the most recent tab's width
                        let current_width = state.size();

                        // Only recompute default if the current width is at the default value
                        // This preserves the width from the most recent tab
                        if current_width == DEFAULT_RIGHT_PANEL_WIDTH {
                            let has_horizontal_split = panel_update_params
                                .pane_group
                                .read(ctx, |pane_group, _| pane_group.has_horizontal_split());
                            let (_left_width, right_width) =
                                compute_default_panel_widths(ctx, window_id, has_horizontal_split);
                            state.set_size(right_width);
                        }
                        // If current_width is not the default, it means we have a width from a previous tab,
                        // so we don't need to do anything - the width is already preserved
                    }
                }
                send_telemetry_from_ctx!(
                    CodeReviewTelemetryEvent::PaneOpened {
                        entrypoint: panel_update_params.entrypoint.unwrap_or_default(),
                        is_code_mode_v2: true,
                        cli_agent: panel_update_params.cli_agent.map(Into::into),
                    },
                    ctx
                );
                self.setup_code_review_panel(panel_update_params.review_pane_context, ctx);
            }
        } else {
            self.focus_active_tab(ctx);
        }

        ctx.notify();
    }

    pub(super) fn toggle_right_panel(
        &mut self,
        pane_group_handle: &ViewHandle<PaneGroup>,
        ctx: &mut ViewContext<Self>,
    ) {
        let target_open_state =
            pane_group_handle.read(ctx, |pane_group, _| !pane_group.right_panel_open);

        // Read repo_path and terminal_view from pane group (immutable context).
        let read_result = pane_group_handle.read(ctx, |pane_group, ctx| {
            pane_group.active_session_view(ctx).map(|terminal_view| {
                let repo_path = terminal_view.as_ref(ctx).current_repo_path().cloned();
                (repo_path, terminal_view.downgrade())
            })
        });
        // Resolve DiffStateModel outside the read closure (needs mutable context).
        let context = read_result.and_then(
            |(repo_path, terminal_view): (Option<PathBuf>, WeakViewHandle<TerminalView>)| {
                let diff_state_model = repo_path.as_ref().and_then(|rp: &PathBuf| {
                    self.working_directories_model.update(ctx, |model, ctx| {
                        model.get_or_create_diff_state_model(rp.clone(), ctx)
                    })
                })?;
                Some(CodeReviewPaneContext {
                    repo_path,
                    diff_state_model,
                    terminal_view,
                })
            },
        );

        self.update_right_panel_open_state(
            RightPanelUpdateParams {
                pane_group: pane_group_handle,
                target_open_state,
                entrypoint: Some(CodeReviewPaneEntrypoint::RightPanel),
                cli_agent: None,
                review_pane_context: context.as_ref(),
            },
            ctx,
        );
    }

    #[cfg(feature = "local_fs")]
    pub(super) fn open_right_panel(
        &mut self,
        context: &CodeReviewPaneContext,
        pane_group_handle: &ViewHandle<PaneGroup>,
        entrypoint: CodeReviewPaneEntrypoint,
        cli_agent: Option<crate::terminal::CLIAgent>,
        ctx: &mut ViewContext<Self>,
    ) {
        if pane_group_handle.as_ref(ctx).right_panel_open {
            if let Some(repo_path) = &context.repo_path {
                self.right_panel_view.update(ctx, |right_panel, ctx| {
                    right_panel.update_selected_repo(repo_path.clone(), ctx);
                });
            }
            return;
        }

        self.update_right_panel_open_state(
            RightPanelUpdateParams {
                pane_group: pane_group_handle,
                target_open_state: true,
                entrypoint: Some(entrypoint),
                cli_agent,
                review_pane_context: Some(context),
            },
            ctx,
        );
        if let Some(repo_path) = &context.repo_path {
            self.right_panel_view.update(ctx, |right_panel, ctx| {
                right_panel.update_selected_repo(repo_path.clone(), ctx);
            });
        }
    }

    #[cfg(not(feature = "local_fs"))]
    pub(super) fn open_right_panel(
        &mut self,
        _context: &CodeReviewPaneContext,
        _pane_group_handle: &ViewHandle<PaneGroup>,
        _entrypoint: CodeReviewPaneEntrypoint,
        _cli_agent: Option<crate::terminal::CLIAgent>,
        _ctx: &mut ViewContext<Self>,
    ) {
    }

    pub fn close_right_panel(
        &mut self,
        pane_group_handle: &ViewHandle<PaneGroup>,
        ctx: &mut ViewContext<Self>,
    ) {
        self.update_right_panel_open_state(
            RightPanelUpdateParams {
                pane_group: pane_group_handle,
                target_open_state: false,
                entrypoint: None,
                cli_agent: None,
                review_pane_context: None,
            },
            ctx,
        );
    }

    #[cfg_attr(not(feature = "local_fs"), allow(dead_code))]
    pub(super) fn toggle_right_panel_maximized(&mut self, ctx: &mut ViewContext<Self>) {
        let pane_group = self.active_tab_pane_group().clone();
        let is_maximized = pane_group.update(ctx, |pane_group, _| {
            pane_group.is_right_panel_maximized = !pane_group.is_right_panel_maximized;
            pane_group.is_right_panel_maximized
        });

        self.right_panel_view.update(ctx, |view, ctx| {
            view.set_maximized(is_maximized, ctx);
            if is_maximized {
                view.focus_active_code_review_view(ctx);
            }
        });
        if !is_maximized {
            self.focus_active_tab(ctx);
        }
        ctx.notify();
    }

    pub(super) fn compute_left_panel_snapshot(
        &self,
        pane_group: &ViewHandle<PaneGroup>,
        left_panel_width: Option<f32>,
        app: &AppContext,
    ) -> Option<LeftPanelSnapshot> {
        let pane_group_ref = pane_group.as_ref(app);
        if !pane_group_ref.left_panel_open {
            return None;
        }

        let pane_group_id = pane_group.id();

        self.left_panel_view.read(app, |lp, _| {
            Some(LeftPanelSnapshot {
                left_panel_displayed_tab: lp.active_view().into(),
                pane_group_id: pane_group_id.to_string(),
                width: left_panel_width.unwrap_or(DEFAULT_LEFT_PANEL_WIDTH) as usize,
            })
        })
    }

    pub(super) fn compute_right_panel_snapshot(
        &self,
        pane_group: &ViewHandle<PaneGroup>,
        right_panel_width: Option<f32>,
        app: &AppContext,
    ) -> Option<RightPanelSnapshot> {
        let pane_group_ref = pane_group.as_ref(app);
        if !pane_group_ref.right_panel_open {
            return None;
        }

        let pane_group_id = pane_group.id();
        let is_maximized = pane_group_ref.is_right_panel_maximized;

        Some(RightPanelSnapshot {
            pane_group_id: pane_group_id.to_string(),
            width: right_panel_width.unwrap_or(DEFAULT_RIGHT_PANEL_WIDTH) as usize,
            is_maximized,
        })
    }

    pub fn is_left_panel_open(&self, ctx: &AppContext) -> bool {
        self.active_tab_pane_group().as_ref(ctx).left_panel_open
    }

    pub(super) fn open_left_panel_view(
        &mut self,
        action: &LeftPanelAction,
        ctx: &mut ViewContext<Self>,
    ) {
        if !self.active_tab_pane_group().as_ref(ctx).left_panel_open {
            self.toggle_left_panel(ctx);
        }

        if self.active_tab_pane_group().as_ref(ctx).left_panel_open {
            self.left_panel_view.update(ctx, |left_panel, ctx| {
                left_panel.handle_action_with_force_open(action, false, ctx);
                left_panel.focus_active_view_on_entry(ctx);
            });
        }
    }

    pub(super) fn toggle_left_panel_view(
        &mut self,
        action: &LeftPanelAction,
        is_showing_target_view: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        let is_left_panel_open = self.active_tab_pane_group().as_ref(ctx).left_panel_open;

        if is_left_panel_open && is_showing_target_view {
            // If we're showing the target view for this action,
            // toggle the left panel closed.
            self.toggle_left_panel(ctx);
        } else {
            self.open_left_panel_view(action, ctx);
        }
    }

    /// Computes the list of available left panel views based on current AI settings and feature flags.
    pub(super) fn compute_left_panel_views(ctx: &AppContext) -> Vec<ToolPanelView> {
        let mut views = vec![];
        if cfg!(feature = "local_fs") && *CodeSettings::as_ref(ctx).show_project_explorer.value() {
            views.push(ToolPanelView::ProjectExplorer);
        }
        if cfg!(feature = "local_fs")
            && FeatureFlag::GlobalSearch.is_enabled()
            && *CodeSettings::as_ref(ctx).show_global_search.value()
        {
            views.push(ToolPanelView::GlobalSearch {
                entry_focus: GlobalSearchEntryFocus::Results,
            });
        }
        if cfg!(feature = "local_fs") {
            views.push(ToolPanelView::SourceControl);
        }
        views
    }

    /// Recomputes the available left panel views based on current AI settings and feature flags,
    /// then updates both the workspace's left_panel_views and the LeftPanelView's toolbelt buttons.
    pub(super) fn update_left_panel_available_views(&mut self, ctx: &mut ViewContext<Self>) {
        let views = Self::compute_left_panel_views(ctx);
        self.left_panel_views = views.clone();
        self.left_panel_view.update(ctx, |left_panel, ctx| {
            left_panel.update_available_views(views, ctx);
        });
    }
}
