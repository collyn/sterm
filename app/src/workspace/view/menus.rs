//! Menus and the header toolbar editor.

use super::*;

impl Workspace {
    pub(super) fn close_new_session_dropdown_menu(&mut self, ctx: &mut ViewContext<Self>) {
        self.show_new_session_dropdown_menu = None;
        self.new_session_dropdown_menu.update(ctx, |menu, _| {
            menu.set_safe_zone_target(None);
            menu.set_submenu_being_shown_for_item_index(None);
        });
        ctx.notify();
    }

    pub(super) fn build_prompt_editor_modal(
        ctx: &mut ViewContext<Self>,
    ) -> ViewHandle<PromptEditorModal> {
        let modal = ctx.add_typed_action_view(PromptEditorModal::new);
        ctx.subscribe_to_view(&modal, |me, _, event, ctx| {
            me.handle_prompt_editor_modal_event(event, ctx);
        });
        modal
    }

    pub(super) fn build_tab_bar_overflow_menu(
        ctx: &mut ViewContext<Self>,
    ) -> ViewHandle<Menu<WorkspaceAction>> {
        let tab_bar_overflow_menu = ctx.add_typed_action_view(|_| {
            Menu::new()
                .with_width(TAB_BAR_OVERFLOW_MENU_WIDTH)
                .with_drop_shadow()
        });
        ctx.subscribe_to_view(&tab_bar_overflow_menu, move |me, _, event, ctx| {
            me.handle_tab_bar_overflow_menu_event(event, ctx);
        });
        tab_bar_overflow_menu
    }

    pub(super) fn build_menus(ctx: &mut ViewContext<Self>) -> WorkspaceMenuHandles {
        let tab_right_click_menu = ctx.add_typed_action_view(|_| Menu::new());
        ctx.subscribe_to_view(&tab_right_click_menu, move |me, _, event, ctx| {
            me.handle_tab_right_click_menu_event(event, ctx);
        });

        // Currently setting the width to 300 px as a middle ground that looks
        // ok when the shells show the path to the executables, and when they
        // don't. Going forward we may want to enhance the menu to allow for a
        // `max_width` and `min_width` instead, so we can allow the menu to
        // grow as needed.
        const NEW_SESSION_MENU_WIDTH: f32 = 300.;
        let new_session_menu = ctx.add_typed_action_view(|ctx| {
            if FeatureFlag::ShellSelector.is_enabled() {
                let theme = Appearance::as_ref(ctx).theme();
                Menu::new()
                    .with_width(NEW_SESSION_MENU_WIDTH)
                    .with_border(Border::all(1.).with_border_color(theme.outline().into()))
                    .with_drop_shadow()
                    .with_safe_triangle()
                    .with_ignore_hover_when_covered()
                    .prevent_interaction_with_other_elements()
            } else {
                Menu::new()
                    .with_safe_triangle()
                    .with_ignore_hover_when_covered()
            }
        });
        ctx.subscribe_to_view(&new_session_menu, move |me, _, event, ctx| {
            me.handle_new_session_menu_event(event, ctx);
        });

        (tab_right_click_menu, new_session_menu)
    }

    pub fn is_overflow_menu_showing(&self) -> bool {
        self.show_tab_bar_overflow_menu
    }

    pub(super) fn handle_prompt_editor_modal_event(
        &mut self,
        event: &PromptEditorModalEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            PromptEditorModalEvent::Close => {
                self.current_workspace_state.is_prompt_editor_open = false;
                self.focus_active_tab(ctx);
                ctx.notify();
            }
        }
    }

    pub(super) fn build_header_toolbar_editor_modal(
        ctx: &mut ViewContext<Self>,
    ) -> ViewHandle<HeaderToolbarEditorModal> {
        let modal = ctx.add_typed_action_view(HeaderToolbarEditorModal::new);
        ctx.subscribe_to_view(&modal, |me, _, event, ctx| {
            me.handle_header_toolbar_editor_modal_event(event, ctx);
        });
        modal
    }

    pub(super) fn handle_header_toolbar_editor_modal_event(
        &mut self,
        event: &HeaderToolbarEditorEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            HeaderToolbarEditorEvent::Close => {
                self.current_workspace_state.is_header_toolbar_editor_open = false;
                self.focus_active_tab(ctx);
                ctx.notify();
            }
        }
    }

    pub(super) fn build_header_toolbar_context_menu(
        ctx: &mut ViewContext<Self>,
    ) -> ViewHandle<Menu<WorkspaceAction>> {
        let menu = ctx.add_typed_action_view(|_| Menu::new().with_drop_shadow());
        ctx.subscribe_to_view(&menu, |me, _, event, ctx| {
            if let MenuEvent::Close { .. } = event {
                me.show_header_toolbar_context_menu = None;
                ctx.notify();
            }
        });
        menu
    }

    pub(super) fn show_header_toolbar_context_menu(
        &mut self,
        position: Vector2F,
        ctx: &mut ViewContext<Self>,
    ) {
        if !FeatureFlag::ConfigurableToolbar.is_enabled() {
            return;
        }
        let items = vec![
            MenuItemFields::new(crate::t!("workspace-rearrange-toolbar-items"))
                .with_on_select_action(WorkspaceAction::OpenHeaderToolbarEditor)
                .into_item(),
        ];
        self.header_toolbar_context_menu
            .update(ctx, |menu, ctx| menu.set_items(items, ctx));
        self.show_header_toolbar_context_menu = Some(position);
        ctx.focus(&self.header_toolbar_context_menu);
        ctx.notify();
    }

    pub(super) fn open_header_toolbar_editor(&mut self, ctx: &mut ViewContext<Self>) {
        if !FeatureFlag::ConfigurableToolbar.is_enabled() {
            return;
        }
        self.header_toolbar_editor_modal
            .update(ctx, |modal, ctx| modal.open(ctx));
        self.close_all_overlays(ctx);
        self.current_workspace_state.is_header_toolbar_editor_open = true;
        ctx.focus(&self.header_toolbar_editor_modal);
    }

    /// Builds the unified new-session menu items
    /// tab bar chevron and the vertical tab bar `+` button.
    ///
    /// Order: Terminal → separator → Coding Agents → separator → Reopen closed session.
    pub(super) fn unified_new_session_menu_items(
        &self,
        ctx: &mut ViewContext<Self>,
    ) -> Vec<MenuItem<WorkspaceAction>> {
        let mut menu_items = vec![];

        let _is_any_ai_enabled = AISettings::as_ref(ctx).is_any_ai_enabled(ctx);
        let ai_settings = AISettings::as_ref(ctx);
        let effective_default = ai_settings.default_session_mode(ctx);
        let shortcut_label = keybinding_name_to_display_string(NEW_TAB_BINDING_NAME, ctx);
        let reopen_closed_session_shortcut_label =
            keybinding_name_to_display_string("app:reopen_closed_session", ctx);

        // 1. Terminal (+ individual shells on Windows)
        {
            // On Windows, list the default terminal and each available shell as
            // individual top-level items (no submenu) so each gets a sidecar.
            #[cfg(target_os = "windows")]
            {
                let is_terminal_default = effective_default == DefaultSessionMode::Terminal;
                let mut terminal_item =
                    MenuItemFields::new(crate::t!("workspace-new-session-terminal"))
                        .with_on_select_action(WorkspaceAction::AddTerminalTab {
                            hide_homepage: false,
                        })
                        .with_icon(icons::Icon::LayoutAlt01);
                if is_terminal_default {
                    terminal_item = terminal_item.with_key_shortcut_label(shortcut_label.clone());
                }
                menu_items.push(terminal_item.into_item());

                #[cfg(feature = "local_tty")]
                if FeatureFlag::ShellSelector.is_enabled() {
                    AvailableShells::handle(ctx).read(ctx, |model, _| {
                        for shell in model.get_available_shells() {
                            let shell_name = model.display_name_for_shell(shell);
                            let icon = shell
                                .get_valid_shell_path_and_type()
                                .and_then(|shell_launch_data| {
                                    ShellIndicatorType::try_from(&shell_launch_data).ok()
                                })
                                .map(|shell_indicator_type| shell_indicator_type.to_icon())
                                .unwrap_or(icons::Icon::Terminal);
                            let item = MenuItemFields::new(shell_name)
                                .with_on_select_action(WorkspaceAction::AddTabWithShell {
                                    shell: shell.clone(),
                                    source: AddTabWithShellSource::ShellSelectorMenu,
                                })
                                .with_icon(icon);
                            menu_items.push(item.into_item());
                        }
                    });
                }
            }

            // On other platforms, Terminal is a regular item.
            #[cfg(not(target_os = "windows"))]
            {
                let mut terminal_item =
                    MenuItemFields::new(crate::t!("workspace-new-session-terminal"))
                        .with_on_select_action(WorkspaceAction::AddTerminalTab {
                            hide_homepage: false,
                        })
                        .with_icon(icons::Icon::LayoutAlt01);
                if effective_default == DefaultSessionMode::Terminal {
                    terminal_item = terminal_item.with_key_shortcut_label(shortcut_label.clone());
                }
                menu_items.push(terminal_item.into_item());
            }
        }

        // 3. Separator before coding agents
        menu_items.push(MenuItem::Separator);

        // 5. Coding Agents — 仅已安装的出现在菜单中
        {
            for agent in enum_iterator::all::<CLIAgent>() {
                if matches!(agent, CLIAgent::Unknown) {
                    continue;
                }
                if !agent.is_installed() {
                    continue;
                }
                let icon = agent.icon().unwrap_or(icons::Icon::LayoutAlt01);
                let item = MenuItemFields::new(agent.display_name())
                    .with_on_select_action(WorkspaceAction::AddSpecificAgentTab(agent))
                    .with_icon(icon);
                menu_items.push(item.into_item());
            }
        }

        menu_items.push(MenuItem::Separator);
        menu_items.push(
            MenuItemFields::new(crate::t!("workspace-reopen-closed-session"))
                .with_on_select_action(WorkspaceAction::ReopenClosedSession)
                .with_key_shortcut_label(reopen_closed_session_shortcut_label)
                .with_disabled(UndoCloseStack::handle(ctx).as_ref(ctx).is_empty())
                .into_item(),
        );

        menu_items
    }

    pub(super) fn open_new_session_menu(
        &mut self,
        position: Vector2F,
        is_vertical_tabs: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        let menu_items = self.unified_new_session_menu_items(ctx);
        ctx.update_view(&self.new_session_dropdown_menu, |context_menu, view_ctx| {
            if is_vertical_tabs {
                // Match the Figma mock width (OptionMenuItem component is 268px).
                context_menu.set_width(268.);
            } else {
                context_menu.set_width(MENU_DEFAULT_WIDTH);
            }
            context_menu.set_items(menu_items, view_ctx);
            context_menu.reset_selection(view_ctx);
        });
        self.show_new_session_dropdown_menu = Some(position);
        ctx.focus(&self.new_session_dropdown_menu);
        ctx.notify();
    }

    pub fn open_new_session_dropdown_menu(
        &mut self,
        position: Vector2F,
        ctx: &mut ViewContext<Self>,
    ) {
        self.open_new_session_menu(position, false, ctx);
    }

    pub fn toggle_new_session_dropdown_menu(
        &mut self,
        position: Vector2F,
        is_vertical_tabs: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        if self.show_new_session_dropdown_menu.is_some() {
            self.close_new_session_dropdown_menu(ctx);
            return;
        }

        self.open_new_session_menu(position, is_vertical_tabs, ctx);
    }

    pub fn toggle_tab_right_click_menu(
        &mut self,
        tab_index: usize,
        anchor: TabContextMenuAnchor,
        ctx: &mut ViewContext<Self>,
    ) {
        if self.show_tab_right_click_menu.is_some() {
            self.show_tab_right_click_menu = None;
            ctx.notify();
            return;
        }

        let tab = &self.tabs[tab_index];
        let menu_items = tab.menu_items(tab_index, self.tabs.len(), ctx);
        ctx.update_view(&self.tab_right_click_menu, |context_menu, view_ctx| {
            context_menu.set_items(menu_items, view_ctx);
        });
        self.show_tab_right_click_menu = Some((tab_index, anchor));
        ctx.focus(&self.tab_right_click_menu);
        ctx.notify();
    }

    pub fn toggle_vertical_tabs_pane_context_menu(
        &mut self,
        tab_index: usize,
        target: VerticalTabsPaneContextMenuTarget,
        position: Vector2F,
        ctx: &mut ViewContext<Self>,
    ) {
        if self.show_tab_right_click_menu.is_some() {
            self.show_tab_right_click_menu = None;
            ctx.notify();
            return;
        }

        let Some(tab) = self.tabs.get(tab_index) else {
            log::warn!("Tried to open pane context menu for a missing tab");
            return;
        };
        let pane = target.locator();
        if tab.pane_group.id() != pane.pane_group_id {
            log::warn!("Tried to open pane context menu for a pane in another tab");
            return;
        }

        let pane_name_target = match target {
            VerticalTabsPaneContextMenuTarget::ClickedPane(locator) => PaneNameMenuTarget {
                locator,
                rename_label: "Rename pane",
                reset_label: "Reset pane name",
            },
            VerticalTabsPaneContextMenuTarget::ActivePane(locator) => PaneNameMenuTarget {
                locator,
                rename_label: "Rename active pane",
                reset_label: "Reset active pane name",
            },
        };
        let menu_items = tab.menu_items_with_pane_name_target(
            tab_index,
            self.tabs.len(),
            Some(pane_name_target),
            ctx,
        );

        ctx.update_view(&self.tab_right_click_menu, |context_menu, view_ctx| {
            context_menu.set_items(menu_items, view_ctx);
        });
        self.show_tab_right_click_menu = Some((tab_index, TabContextMenuAnchor::Pointer(position)));
        ctx.focus(&self.tab_right_click_menu);
        ctx.notify();
    }

    /// The tab bar overflow menu is the context menu that appears when
    /// a user clicks "Update Zap" in the top right of the tab bar.
    pub fn toggle_tab_bar_overflow_menu(&mut self, ctx: &mut ViewContext<Self>) {
        if self.show_tab_bar_overflow_menu {
            self.close_tab_bar_overflow_menu(ctx);
            return;
        }

        let mut menu_items = vec![];
        if FeatureFlag::Autoupdate.is_enabled() && ChannelState::show_autoupdate_menu_items() {
            if let Some(version) = ChannelState::app_version() {
                menu_items.push(
                    MenuItemFields::new(format!("Current version is {version}"))
                        .with_disabled(true)
                        .into_item(),
                );
                match autoupdate::get_update_state(ctx) {
                    AutoupdateStage::UpdateReady { new_version, .. }
                    | AutoupdateStage::UpdatedPendingRestart { new_version } => menu_items.push(
                        MenuItemFields::new(format!("Install update ({})", new_version.version))
                            .with_on_select_action(WorkspaceAction::ApplyUpdate)
                            .into_item(),
                    ),
                    AutoupdateStage::Updating { new_version, .. } => menu_items.push(
                        MenuItemFields::new(format!("Updating to ({})", new_version.version))
                            .with_disabled(true)
                            .into_item(),
                    ),
                    AutoupdateStage::UnableToUpdateToNewVersion { .. } => menu_items.push(
                        MenuItemFields::new(crate::t!("workspace-menu-update-warp-manually"))
                            .with_on_select_action(WorkspaceAction::DownloadNewVersion)
                            .into_item(),
                    ),
                    AutoupdateStage::NoUpdateAvailable
                    | AutoupdateStage::CheckingForUpdate
                    | AutoupdateStage::DownloadingUpdate
                    | AutoupdateStage::UnableToLaunchNewVersion { .. } => {}
                }
            }
        }

        ctx.update_view(&self.tab_bar_overflow_menu, |context_menu, view_ctx| {
            context_menu.set_items(menu_items, view_ctx);
        });
        self.show_tab_bar_overflow_menu = true;
        ctx.focus(&self.tab_bar_overflow_menu);
        ctx.notify();
    }

    pub fn close_tab_bar_overflow_menu(&mut self, ctx: &mut ViewContext<Self>) {
        self.show_tab_bar_overflow_menu = false;
        ctx.notify();
    }

    pub(super) fn user_menu_items(&self, app: &AppContext) -> Vec<MenuItem<WorkspaceAction>> {
        // 去中心化分支:用户菜单不再展示账户名 / 账号 CTA / Upgrade / Billing / Invite /
        // Log out 等云端账户相关项,只保留本地可用入口(更新、设置、文档、反馈、日志)。
        let mut items = Vec::new();

        let appearance = Appearance::as_ref(app);

        // Render the subtle autoupdate UI if autoupdate is ready and there is no incoming prominent update version.
        if FeatureFlag::Autoupdate.is_enabled()
            && FeatureFlag::AutoupdateUIRevamp.is_enabled()
            && ChannelState::show_autoupdate_menu_items()
        {
            match autoupdate::get_update_state(app) {
                AutoupdateStage::UpdateReady { new_version, .. }
                | AutoupdateStage::UpdatedPendingRestart { new_version }
                    if !is_incoming_version_past_current(
                        new_version.last_prominent_update.as_deref(),
                    ) =>
                {
                    items.push(
                        MenuItemFields::new(crate::t!("workspace-update-and-relaunch-warp"))
                            .with_on_select_action(WorkspaceAction::ApplyUpdate)
                            .with_override_text_color(appearance.theme().ansi_fg_red())
                            .into_item(),
                    )
                }
                AutoupdateStage::Updating { new_version, .. }
                    if !is_incoming_version_past_current(
                        new_version.last_prominent_update.as_deref(),
                    ) =>
                {
                    items.push(
                        MenuItemFields::new(crate::t!(
                            "workspace-updating-to-version",
                            version = new_version.version
                        ))
                        .with_disabled(true)
                        .into_item(),
                    )
                }
                AutoupdateStage::UnableToUpdateToNewVersion { new_version }
                    if !is_incoming_version_past_current(
                        new_version.last_prominent_update.as_deref(),
                    ) =>
                {
                    items.push(
                        MenuItemFields::new(crate::t!("workspace-update-warp-manually"))
                            .with_on_select_action(WorkspaceAction::DownloadNewVersion)
                            .with_override_text_color(appearance.theme().ansi_fg_red())
                            .into_item(),
                    )
                }
                _ => {}
            }
        }

        items.extend([
            MenuItemFields::new(crate::t!("workspace-menu-settings"))
                .with_on_select_action(WorkspaceAction::ShowSettings)
                .into_item(),
            MenuItemFields::new(crate::t!("workspace-menu-keyboard-shortcuts"))
                .with_on_select_action(WorkspaceAction::ToggleKeybindingsPage)
                .into_item(),
            MenuItem::Separator,
            MenuItemFields::new(crate::t!("workspace-menu-documentation"))
                .with_on_select_action(WorkspaceAction::ViewUserDocs)
                .into_item(),
            MenuItemFields::new(crate::t!("workspace-menu-feedback"))
                .with_on_select_action(WorkspaceAction::SendFeedback)
                .into_item(),
        ]);

        #[cfg(not(target_family = "wasm"))]
        items.push(
            MenuItemFields::new(crate::t!("workspace-menu-view-warp-logs"))
                .with_on_select_action(WorkspaceAction::ViewLogs)
                .into_item(),
        );

        items.extend([
            MenuItemFields::new(crate::t!("workspace-menu-slack"))
                .with_on_select_action(WorkspaceAction::JoinSlack)
                .into_item(),
            MenuItem::Separator,
        ]);

        // 去中心化分支:此处原本会追加账号 CTA / Upgrade / Billing / Invite / Log out
        // 等账号相关项,本地模式下全部移除。
        items
    }

    pub(super) fn toggle_user_menu(&mut self, ctx: &mut ViewContext<Self>) {
        self.is_user_menu_open = !self.is_user_menu_open;
        if self.is_user_menu_open {
            let items = self.user_menu_items(ctx);
            self.user_menu.update(ctx, |menu, ctx| {
                menu.set_items(items, ctx);
            });
        }
        ctx.focus(&self.user_menu);
        ctx.notify();
    }

    pub(super) fn handle_tab_right_click_menu_event(
        &mut self,
        event: &MenuEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        if let MenuEvent::Close { via_select_item: _ } = event {
            self.show_tab_right_click_menu = None;
            ctx.notify();
        }
    }

    pub(super) fn handle_new_session_menu_event(
        &mut self,
        event: &MenuEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            MenuEvent::Close { .. } => {
                self.close_new_session_dropdown_menu(ctx);
            }
            MenuEvent::ItemHovered | MenuEvent::ItemSelected => {}
        }
    }

    pub(super) fn handle_tab_bar_overflow_menu_event(
        &mut self,
        event: &MenuEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        if let MenuEvent::Close { via_select_item: _ } = event {
            self.close_tab_bar_overflow_menu(ctx)
        }
    }

    /// Close all chip menus across all inputs to prevent overlapping with modals.
    /// This is a defensive measure to ensure chip menus don't stay open when focus-stealing modals appear.
    pub(super) fn close_all_chip_menus(&mut self, ctx: &mut ViewContext<Self>) {
        if let Some(active_input_handle) = self.get_active_input_view_handle(ctx) {
            active_input_handle.update(ctx, |input, ctx| {
                input.prompt_render_helper.prompt_view().update(
                    ctx,
                    |prompt_display, prompt_ctx| {
                        prompt_display.close_all_chip_menus(prompt_ctx);
                    },
                );
            });
        }
    }

    pub(super) fn open_prompt_editor(
        &mut self,
        open_source: PromptEditorOpenSource,
        ctx: &mut ViewContext<Self>,
    ) {
        // Try to get a prompt preview from an active session. Otherwise, read it from the settings
        // view.
        let ps1_grid_info = self.active_session_ps1_grid_info(ctx).or_else(|| {
            self.settings_pane
                .read(ctx, |settings, app| settings.get_ps1_info(app))
        });
        let chip_runtime_capabilities = self
            .active_tab_pane_group()
            .as_ref(ctx)
            .active_session_view(ctx)
            .and_then(|terminal_view| {
                terminal_view.read(ctx, |terminal, ctx| {
                    let required_executables = crate::context_chips::available_chips()
                        .into_iter()
                        .filter_map(|kind| kind.to_chip())
                        .flat_map(|chip| chip.runtime_policy().required_executables().to_vec())
                        .collect::<std::collections::HashSet<_>>();
                    terminal
                        .active_block_session_id()
                        .and_then(|id| terminal.sessions_model().as_ref(ctx).get(id))
                        .as_deref()
                        .map(|session| {
                            ChipRuntimeCapabilities::from_session_with_external_command_queries(
                                session,
                                required_executables.iter().map(String::as_str),
                                false,
                            )
                        })
                })
            })
            .unwrap_or_default();
        self.prompt_editor_modal.update(ctx, |prompt_editor, ctx| {
            prompt_editor.open(ps1_grid_info, chip_runtime_capabilities, ctx);
        });
        self.close_all_overlays(ctx);
        self.current_workspace_state.is_prompt_editor_open = true;
        ctx.focus(&self.prompt_editor_modal);

        send_telemetry_from_ctx!(
            TelemetryEvent::OpenPromptEditor {
                entrypoint: open_source
            },
            ctx
        );
    }
}
