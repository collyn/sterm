//! Command palette and command search.

use super::*;

impl Workspace {
    #[cfg(any(test, feature = "integration_tests"))]
    pub fn command_palette_view(&self) -> ViewHandle<crate::search::command_palette::View> {
        self.palette.clone()
    }

    #[cfg(feature = "integration_tests")]
    pub fn is_command_search_open(&self) -> bool {
        self.current_workspace_state.is_command_search_open
    }

    pub(super) fn open_command_palette(&mut self, ctx: &mut ViewContext<Self>) {
        self.palette.update(ctx, |view, ctx| {
            view.reset(ctx);
        });
    }

    pub(super) fn open_files_palette(&mut self, ctx: &mut ViewContext<Self>) {
        self.palette.update(ctx, |view, ctx| {
            view.reset(ctx);
            // Reset mixer with correct file data source before setting filter
            let mixer = view.search_bar.as_ref(ctx).mixer().clone();
            view.data_source_store.update(ctx, |store, ctx| {
                store.reset_search_mixer(mixer, ctx);
            });
            view.set_active_query_filter(QueryFilter::Files, ctx);
        });
    }

    pub(super) fn set_command_palette_binding_source(
        &mut self,
        source: PaletteSource,
        ctx: &mut ViewContext<Self>,
    ) {
        let window_id = ctx.window_id();
        // Safety: Unwrap is okay here because we just retrieved the window_id from the context
        // so we know it exists
        let view_id = ctx
            .focused_view_id(window_id)
            .expect("Just retrieved the window_id from the context.");

        let active_palette_handle = if matches!(source, PaletteSource::CtrlTab { .. }) {
            &self.ctrl_tab_palette
        } else {
            &self.palette
        };
        active_palette_handle.update(ctx, |view, ctx| {
            view.set_binding_source(window_id, view_id, ctx);
            ctx.notify();
        });
    }

    pub(super) fn open_navigation_palette(&mut self, ctx: &mut ViewContext<Self>) {
        self.palette.update(ctx, |view, ctx| {
            view.reset(ctx);
            view.set_active_query_filter(QueryFilter::Sessions, ctx);
            view.set_initial_selection_offset(0, ctx);
        });
        ctx.notify();
    }

    pub(super) fn open_ctrl_tab_palette(
        &mut self,
        shift_pressed_initially: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        let offset = if shift_pressed_initially { -1 } else { 1 };
        self.ctrl_tab_palette.update(ctx, |view, ctx| {
            view.reset(ctx);
            view.set_active_query_filter(QueryFilter::Sessions, ctx);
            view.set_initial_selection_offset(offset, ctx);
        });
        ctx.notify();
    }

    pub(super) fn set_navigation_palette_session_source(
        &mut self,
        source: PaletteSource,
        ctx: &mut ViewContext<Self>,
    ) {
        let active_pane_id = self
            .active_tab_pane_group()
            .as_ref(ctx)
            .focused_pane_id(ctx);
        let active_tab_id = self
            .tabs
            .get(self.active_tab_index)
            .map(|tab| tab.pane_group.id());
        let active_window_id = ctx.window_id();

        let active_palette_handle = if matches!(source, PaletteSource::CtrlTab { .. }) {
            &self.ctrl_tab_palette
        } else {
            &self.palette
        };
        active_palette_handle.update(ctx, |view, ctx| {
            // Set the session source when the active_tab_id is Some.
            if let Some(active_tab_id) = active_tab_id {
                view.set_session_source(
                    SessionSource::Set {
                        active_pane_id,
                        active_tab_id,
                        active_window_id,
                    },
                    ctx,
                );
                ctx.notify();
            }
            ctx.notify();
        });
    }

    pub(super) fn set_palette_sources(
        &mut self,
        source: PaletteSource,
        ctx: &mut ViewContext<Self>,
    ) {
        self.set_command_palette_binding_source(source, ctx);
        self.set_navigation_palette_session_source(source, ctx);
    }

    pub(super) fn close_palette(
        &mut self,
        focus_active_tab: bool,
        accepted_action_type: Option<&'static str>,
        ctx: &mut ViewContext<Self>,
    ) {
        self.current_workspace_state.is_palette_open = false;
        self.current_workspace_state.is_ctrl_tab_palette_open = false;
        self.tab_bar_pinned_by_popup = false;
        self.sync_window_button_visibility(ctx);
        if focus_active_tab
            // If the user did not do any action on the command palette (eg. closed via shortcut or clicking away)
            // we always force the focus back onto the terminal input
            // Otherwise we check if any other views are open before moving focus back to terminal input
            && (accepted_action_type.is_none()
                || !self
                    .current_workspace_state
                    .is_any_non_terminal_view_open(ctx))
        {
            self.focus_active_tab(ctx);
        }
        ctx.notify();
    }

    /// Close all overlays in this workspace and the active pane group.
    pub(super) fn close_all_overlays(&mut self, ctx: &mut ViewContext<Self>) {
        self.current_workspace_state.close_all_modals();
        self.close_tab_bar_overflow_menu(ctx);
        self.close_all_chip_menus(ctx);

        self.active_tab_pane_group()
            .update(ctx, |pane_group, ctx| pane_group.close_overlays(ctx));
    }

    pub(super) fn open_palette(
        &mut self,
        mode: PaletteMode,
        source: PaletteSource,
        ctx: &mut ViewContext<Self>,
    ) {
        self.close_all_overlays(ctx);

        if matches!(source, PaletteSource::TitleBarSearchBar) {
            self.tab_bar_pinned_by_popup = true;
        }
        if matches!(source, PaletteSource::CtrlTab { .. }) {
            self.current_workspace_state.is_ctrl_tab_palette_open = true;
        } else {
            self.current_workspace_state.is_palette_open = true;
        }
        match mode {
            PaletteMode::Command => self.open_command_palette(ctx),
            PaletteMode::Navigation => match source {
                PaletteSource::CtrlTab {
                    shift_pressed_initially,
                } => self.open_ctrl_tab_palette(shift_pressed_initially, ctx),
                _ => self.open_navigation_palette(ctx),
            },
            PaletteMode::Files => self.open_files_palette(ctx),
        }

        ctx.focus(&self.palette);

        send_telemetry_from_ctx!(TelemetryEvent::PaletteSearchOpened { mode, source }, ctx);

        ctx.notify();
    }

    /// Implements the WorkspaceAction::OpenPalette. This method makes sure the palette is open and
    /// has up-to-date sources. Use this if you don't want toggle semantics.
    pub(super) fn open_palette_action(
        &mut self,
        palette_mode: PaletteMode,
        source: PaletteSource,
        with_content: Option<&str>,
        ctx: &mut ViewContext<Self>,
    ) {
        // ensure the palette sources are up-to-date, e.g. maybe there is already a navigation
        // palette open and then new sessions were opened after that
        self.set_palette_sources(source, ctx);
        self.open_palette(palette_mode, source, ctx);
        if let Some(text) = with_content {
            self.palette.update(ctx, |palette, ctx| {
                palette.insert_query_text(text, ctx);
            });
        }
    }

    pub fn is_palette_mode_enabled(&self, palette_mode: PaletteMode, app: &AppContext) -> bool {
        self.palette.as_ref(app).is_mode_enabled(palette_mode, app)
    }

    /// Toggle the open / closed state of the palette (so that hitting shortcut a second time
    /// will close the palette)
    pub(super) fn toggle_palette(
        &mut self,
        palette_mode: PaletteMode,
        source: PaletteSource,
        ctx: &mut ViewContext<Self>,
    ) {
        // If the invite modal is open, don't show the palette since it won't be visible anyway
        if !self
            .current_workspace_state
            .is_any_non_palette_modal_open(ctx)
        {
            let is_palette_mode_already_open =
                self.palette.as_ref(ctx).is_mode_enabled(palette_mode, ctx)
                    && ((matches!(source, PaletteSource::CtrlTab { .. })
                        && self.current_workspace_state.is_ctrl_tab_palette_open)
                        || self.current_workspace_state.is_palette_open);
            if is_palette_mode_already_open {
                self.close_palette(true, None, ctx);
            } else {
                self.set_palette_sources(source, ctx);
                self.open_palette(palette_mode, source, ctx);
            }
        }
    }

    pub(super) fn handle_palette_event(
        &mut self,
        event: &CommandPaletteEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            CommandPaletteEvent::Close {
                accepted_action_type,
            } => self.close_palette(true, *accepted_action_type, ctx),
            #[allow(unused_variables)]
            CommandPaletteEvent::OpenFile {
                path,
                line_and_column_arg,
            } => {
                #[cfg(feature = "local_fs")]
                self.open_code(
                    CodeSource::Link {
                        path: path.clone().into(),
                        range_start: None,
                        range_end: None,
                    },
                    *EditorSettings::as_ref(ctx).open_file_layout.value(),
                    *line_and_column_arg,
                    false, // preview
                    &[],
                    ctx,
                );
            }
            CommandPaletteEvent::OpenDirectory { path } => {
                let active_terminal_view = self
                    .active_tab_pane_group()
                    .as_ref(ctx)
                    .active_session_view(ctx);

                if let Some(terminal_view) = active_terminal_view {
                    terminal_view.update(ctx, |terminal_view, ctx| {
                        terminal_view.open_repo_folder(path.to_string(), ctx);
                    });
                }
            }
        }
    }

    pub fn is_palette_open(&self) -> bool {
        self.current_workspace_state.is_palette_open
            || self.current_workspace_state.is_ctrl_tab_palette_open
    }

    pub(super) fn show_command_search(
        &mut self,
        query_filter: Option<search::QueryFilter>,
        init_content: &InitContent,
        ctx: &mut ViewContext<Self>,
    ) {
        // Close all overlays including chip menus before opening command search
        self.close_all_overlays(ctx);

        if let Some(session_id) = self.active_session_id(ctx) {
            let active_input_handle = self.get_active_input_view_handle(ctx);

            let initial_query = match init_content {
                InitContent::FromInputBuffer => {
                    if let Some(input_handle) = &active_input_handle {
                        input_handle.read(ctx, |input, ctx| input.buffer_text(ctx))
                    } else {
                        "".to_owned()
                    }
                }
                InitContent::Custom(query) => query.to_owned(),
            };

            let session_context = active_input_handle.as_ref().and_then(|input_handle| {
                input_handle.read(ctx, |input, ctx| input.completion_session_context(ctx))
            });

            let menu_positioning = active_input_handle
                .as_ref()
                .map_or_else(MenuPositioning::default, |input_handle| {
                    input_handle.read(ctx, |input, ctx| input.menu_positioning(ctx))
                });

            if !self.current_workspace_state.is_command_search_open {
                send_telemetry_from_ctx!(
                    TelemetryEvent::CommandSearchOpened {
                        has_initial_query: !initial_query.is_empty(),
                    },
                    ctx
                );
            }

            // Make sure we close any already-open input suggestions panel.
            if let Some(input_handle) = &active_input_handle {
                input_handle.update(ctx, |input, ctx| {
                    input.close_input_suggestions(false, ctx);
                });
            };

            self.current_workspace_state.is_command_search_open = true;
            self.command_search_view.update(ctx, |view, ctx| {
                view.reset_state(
                    session_id,
                    session_context,
                    initial_query,
                    query_filter,
                    menu_positioning,
                    ctx,
                );
            });

            ctx.notify();
            ctx.focus(&self.command_search_view);
        } else {
            log::error!("Command search keybinding triggered but no session is active!");
        }
    }

    pub(super) fn handle_command_search_event(
        &mut self,
        event: &CommandSearchEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        use CommandSearchEvent::*;
        let Some(active_input_handle) = self.get_active_input_view_handle(ctx) else {
            return;
        };
        match event {
            Close {
                query: query_when_closed,
                filter: filter_when_closed,
            } => {
                self.current_workspace_state.is_command_search_open = false;

                active_input_handle.update(ctx, |input, ctx| {
                    input.handle_command_search_closed(query_when_closed, filter_when_closed, ctx);
                    ctx.notify();
                });

                ctx.notify();
            }
            Blur => {
                self.current_workspace_state.is_command_search_open = false;
                ctx.notify();
            }
            ItemSelected { query: _, payload } => {
                use CommandSearchItemAction::*;
                match payload.as_ref() {
                    AcceptHistory(AcceptedHistoryItem { command }) => {
                        active_input_handle.update(ctx, |input, ctx| {
                            input.replace_buffer_content(command.as_str(), ctx);
                            input.focus_input_box(ctx);
                        });
                    }
                    ExecuteHistory(command) => {
                        active_input_handle.update(ctx, |input, ctx| {
                            input.try_execute_command(command.as_str(), ctx);
                            ctx.notify();
                        });
                    }
                }
            }
            Resize => {
                // A resize of universal search should write the app snapshot to sqlite.
                ctx.dispatch_global_action("workspace:save_app", ());
            }
        }
    }
}
