//! SSH, remote server and subshell integration.

use super::*;

impl TerminalView {
    /// Whether this terminal pane is responsible for uploading a file.
    pub fn is_ssh_uploader(&self) -> bool {
        self.is_ssh_file_uploader
    }

    pub fn set_is_ssh_uploader(&mut self, is_uploader: bool) {
        self.is_ssh_file_uploader = is_uploader;
    }

    pub fn ssh_file_upload(&self) -> &ViewHandle<FileUpload> {
        &self.ssh_file_upload
    }

    /// Returns `true` when an interactive SSH command has been detected at
    /// preexec and the SSH block is still running (long-running). Used by
    /// the workspace to derive `PendingRemoteSession` without storing
    /// mutable state on the workspace itself.
    pub fn has_pending_ssh_command(&self) -> bool {
        self.warpify_state.get_pending_ssh_host().is_some() && self.is_long_running()
    }

    /// This function is invoked whenever we detect an SSH ControlMaster error,
    /// in which case completions will not work as expected.
    pub(super) fn handle_control_master_error(&mut self, ctx: &mut ViewContext<Self>) {
        let active_session_id = self.active_block_session_id();
        // We don't want to display the error banner a second time in a given session
        // if the user has already closed it.  When we open the banner initially, we
        // store the session ID in here, so if the stored value matches the current
        // session, we've already shown the banner.
        //
        // TODO(vorporeal): This logic falls apart for nested ssh sessions - we could
        // show the banner in the outer ssh session, show it again for the inner ssh
        // session, then forgot that we already showed it for the outer session.  This
        // probably won't happen often, but it's something that we might want to clean
        // up eventually.
        if self.control_master_error_banner_state.associated_session_id != active_session_id {
            self.control_master_error_banner_state = ControlMasterErrorBannerState {
                is_open: true,
                associated_session_id: active_session_id,
            };

            ctx.notify();

            send_telemetry_from_ctx!(TelemetryEvent::SSHControlMasterError, ctx);
        }
    }

    /// Turns the active session into a bootstrapped subshell by writing the InitShell DCS hook
    pub(super) fn trigger_subshell_bootstrap(
        &mut self,
        shell_type: Option<ShellType>,
        triggered_by_rc_file_snippet: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        self.dismiss_warpify_banner(&RememberForWarpification::DoNotRememberSubshellCommand, ctx);

        // Record the active long-running block so we can hide it later once the remote
        // actually confirms subshell bootstrap is in progress.
        // If the remote never emits InitShell, the block stays visible.
        {
            let model = self.model.lock();
            if model
                .block_list()
                .active_block()
                .is_active_and_long_running()
            {
                let block_id = model.block_list().active_block_id().clone();
                self.warpify_state.set_block_id(block_id);
            }
        }

        self.write_init_subshell_bytes_to_pty(shell_type, ctx);

        self.start_bootstrap_timer(BOOTSTRAP_FAILED_DURATION, ctx);

        send_telemetry_from_ctx!(
            TelemetryEvent::TriggerSubshellBootstrap {
                triggered_by_rc_file_snippet
            },
            ctx
        );
    }

    /// Util method to update the ssh block, with a lock
    pub(super) fn update_long_running_ssh_block_with_lock(
        &self,
        f: impl FnOnce(&mut Block),
    ) -> bool {
        if let Some(block_id) = self.warpify_state.block_id() {
            if let Some(block) = self
                .model
                .lock()
                .block_list_mut()
                .mut_block_from_id(&block_id)
            {
                f(block);
                return true;
            }
        }
        false
    }

    pub(super) fn remove_ssh_block_by_id(&mut self, view_id: EntityId) {
        self.model
            .lock()
            .block_list_mut()
            .remove_rich_content(view_id);
    }

    pub(super) fn clear_ssh_blocks(&mut self, ctx: &mut ViewContext<Self>) {
        self.dismiss_warpify_banner(&RememberForWarpification::DoNotRememberSSHHost, ctx);
        if let Some(ssh_block) = self.warpify_state.ssh_block_state() {
            let view_id = ssh_block.get_block_view_id();

            self.remove_ssh_block_by_id(view_id);

            self.redetermine_global_focus(ctx);

            self.warpify_state.clear_ssh_block_state();
        }
    }

    /// Collapses any expanded UX within SSH blocks.
    /// To ensure we can always see what we're typing, we collapse
    /// the SSH block when typing.
    pub(super) fn on_ssh_warpification_key_event(
        &mut self,
        key_event: Option<SshKeyEvent>,
        ctx: &mut ViewContext<Self>,
    ) {
        if self.warpify_state.ssh_block_state().is_some() {
            if key_event.is_some_and(|key| key.is_ctrl_c()) {
                send_telemetry_from_ctx!(TelemetryEvent::SshTmuxWarpifyBlockDismissed, ctx);
                self.cancel_bootstrap_workflow(ctx);
            } else if self.warpify_state.should_prevent_input() {
                self.warpify_state.focus(ctx);
                self.warpify_state.collapse_ssh_block(ctx);
                self.update_scroll_position_locking(
                    ScrollPositionUpdate::AfterRichBlockUpdated,
                    ctx,
                );
                ctx.notify();
            }
        }
    }

    pub(super) fn handle_remote_warpification_is_unavailable(
        &mut self,
        reason: WarpificationUnavailableReason,
        ctx: &mut ViewContext<Self>,
    ) {
        // Stop the pending timeout on warpification.
        self.warpify_state.abort_ssh_warpify_timeout();
        match &reason {
            WarpificationUnavailableReason::TmuxNotInstalled {
                system_details,
                root_access,
            } => {
                if system_details.writable_home != Some(true) {
                    if let Some(shell_type) = ShellType::from_name(&system_details.shell) {
                        self.trigger_subshell_bootstrap(Some(shell_type), false, ctx);
                        return;
                    }
                }

                if let Some(tmux_install_script) = install_tmux_script(system_details, ctx) {
                    let root_access = RootAccess::from_str(root_access).unwrap_or_default();
                    let tmux_root_install_script = if root_access == RootAccess::NoRootAccess {
                        None
                    } else {
                        install_root_tmux_script(
                            system_details,
                            ctx,
                            root_access == RootAccess::CanRunSudo,
                        )
                    };
                    self.add_ssh_install_tmux_block(
                        system_details,
                        tmux_install_script,
                        tmux_root_install_script,
                        false,
                        ctx,
                    );
                    return;
                }
            }
            WarpificationUnavailableReason::UnsupportedTmuxVersion { system_details } => {
                if system_details.writable_home != Some(true) {
                    if let Some(shell_type) = ShellType::from_name(&system_details.shell) {
                        self.trigger_subshell_bootstrap(Some(shell_type), false, ctx);
                        return;
                    }
                }

                if let Some(tmux_install_script) = install_tmux_script(system_details, ctx) {
                    self.add_ssh_install_tmux_block(
                        system_details,
                        tmux_install_script,
                        None,
                        true,
                        ctx,
                    );
                    return;
                }
            }
            _ => {}
        }
        self.add_ssh_error_block(reason, ctx);
    }

    pub(super) fn add_ssh_warpify_prompt(
        &mut self,
        command: &str,
        ssh_host: Option<String>,
        ctx: &mut ViewContext<Self>,
    ) {
        self.clear_ssh_blocks(ctx);
        self.handle_action(
            &TerminalAction::ShowWarpifySshBanner(command.to_owned(), ssh_host),
            ctx,
        );
    }

    /// This method assumes the active block in the blocklist is a long-running SSH command.
    pub(super) fn add_ssh_warpifying_block(&mut self, ctx: &mut ViewContext<Self>) {
        self.clear_ssh_blocks(ctx);

        let show_ssh_block_debug = BlockVisibilitySettings::as_ref(ctx)
            .should_show_ssh_block
            .value();
        let (full_ssh_command, hidden_ssh_block_id) = {
            let mut model = self.model.lock();
            if !show_ssh_block_debug {
                model.block_list_mut().active_block_mut().hide();
            }

            (
                model.block_list().active_block().command_to_string(),
                model.block_list().active_block_id().clone(),
            )
        };

        let ssh_warpify_block_handle =
            ctx.add_typed_action_view(|_| SshWarpifyBlock::new(full_ssh_command));
        ctx.subscribe_to_view(&ssh_warpify_block_handle, move |me, _, event, ctx| {
            me.handle_ssh_warpify_block_event(event, ctx);
        });

        self.insert_rich_content(
            None,
            ssh_warpify_block_handle.clone(),
            Some(RichContentMetadata::SshWarpifyBlock {
                ssh_warpify_block_handle: ssh_warpify_block_handle.clone(),
            }),
            RichContentInsertionPosition::Append {
                insert_below_long_running_block: true,
            },
            ctx,
        );

        ctx.focus(&ssh_warpify_block_handle);

        self.warpify_state.set_block_id(hidden_ssh_block_id);
        self.warpify_state
            .set_ssh_block_state(SshBlockState::Warpifying {
                handle: ssh_warpify_block_handle,
            });

        self.warpify_ssh_session(ctx);
    }

    /// This method assumes the active block in the blocklist is a long-running SSH command.
    pub(super) fn add_ssh_install_tmux_block(
        &mut self,
        system_details: &SystemDetails,
        tmux_install_script: String,
        tmux_root_install_script: Option<String>,
        outdated_version: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        self.clear_ssh_blocks(ctx);

        let show_ssh_block_debug = BlockVisibilitySettings::as_ref(ctx)
            .should_show_ssh_block
            .value();
        let (full_ssh_command, hidden_ssh_block_id) = {
            let mut model = self.model.lock();
            if !show_ssh_block_debug {
                model.block_list_mut().active_block_mut().hide();
            }
            (
                model.block_list().active_block().command_to_string(),
                model.block_list().active_block_id().clone(),
            )
        };

        let ssh_host = self.warpify_state.get_pending_ssh_host();

        let ssh_install_tmux_block_handle = ctx.add_typed_action_view(|_| {
            SshInstallTmuxBlock::new(
                system_details.clone(),
                tmux_install_script,
                tmux_root_install_script,
                full_ssh_command,
                ssh_host,
                outdated_version,
            )
        });
        ctx.subscribe_to_view(&ssh_install_tmux_block_handle, move |me, _, event, ctx| {
            me.handle_ssh_install_tmux_block_event(event, ctx);
        });

        self.insert_rich_content(
            None,
            ssh_install_tmux_block_handle.clone(),
            Some(RichContentMetadata::SshInstallTmuxBlock {
                ssh_install_tmux_block_handle: ssh_install_tmux_block_handle.clone(),
            }),
            RichContentInsertionPosition::Append {
                insert_below_long_running_block: true,
            },
            ctx,
        );

        ctx.focus(&ssh_install_tmux_block_handle);

        send_telemetry_from_ctx!(TelemetryEvent::SshInstallTmuxBlockDisplayed, ctx);

        self.warpify_state.set_block_id(hidden_ssh_block_id);
        self.warpify_state
            .set_ssh_block_state(SshBlockState::InstallTmux {
                handle: ssh_install_tmux_block_handle,
            });
    }

    pub(super) fn add_ssh_error_block(
        &mut self,
        error_reason: WarpificationUnavailableReason,
        ctx: &mut ViewContext<Self>,
    ) {
        // If there's already an error block showing, don't overwrite the existing one.
        if matches!(
            self.warpify_state.ssh_block_state(),
            Some(SshBlockState::Error { .. })
        ) {
            return;
        }

        self.clear_ssh_blocks(ctx);
        self.update_long_running_ssh_block_with_lock(|block| {
            block.unhide();
        });

        let ssh_host = self.warpify_state.take_pending_ssh_host();

        let ssh_error_block_handle =
            ctx.add_typed_action_view(|_| SshErrorBlock::new(error_reason.clone(), ssh_host));
        ctx.subscribe_to_view(&ssh_error_block_handle, move |me, _, event, ctx| {
            me.handle_ssh_error_block_events(event, ctx);
        });

        self.insert_rich_content(
            None,
            ssh_error_block_handle.clone(),
            Some(RichContentMetadata::SshErrorBlock {
                ssh_error_block_handle: ssh_error_block_handle.clone(),
            }),
            RichContentInsertionPosition::Append {
                insert_below_long_running_block: true,
            },
            ctx,
        );

        send_telemetry_from_ctx!(
            TelemetryEvent::SshTmuxWarpificationErrorBlock {
                error: error_reason,
                tmux_installation: self.warpify_state.tmux_installation(),
            },
            ctx
        );

        self.warpify_state
            .set_ssh_block_state(SshBlockState::Error {
                handle: ssh_error_block_handle,
            });
        self.warpify_state.focus(ctx);
    }

    pub(super) fn handle_ssh_warpify_block_event(
        &mut self,
        event: &SshWarpifyBlockEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        fn dismiss_ssh_warpify_block(me: &mut TerminalView, ctx: &mut ViewContext<TerminalView>) {
            send_telemetry_from_ctx!(TelemetryEvent::SshTmuxWarpifyBlockDismissed, ctx);
            me.cancel_bootstrap_workflow(ctx);
        }

        match event {
            SshWarpifyBlockEvent::Cancel => {
                self.warpify_state.replace_timeout_id();
                dismiss_ssh_warpify_block(self, ctx);
            }
            SshWarpifyBlockEvent::Interrupt => {
                dismiss_ssh_warpify_block(self, ctx);
                self.warpify_state.abort_ssh_warpify_timeout();
                self.user_write_ctrl_c_to_pty(ctx);
            }
            SshWarpifyBlockEvent::WarpifySession => {
                send_telemetry_from_ctx!(TelemetryEvent::SshTmuxWarpifyBlockAccepted, ctx);
                self.add_ssh_warpifying_block(ctx);
                self.update_scroll_position_locking(
                    ScrollPositionUpdate::AfterRichBlockUpdated,
                    ctx,
                );
                ctx.notify();
            }
        }
    }

    pub(super) fn handle_ssh_install_tmux_block_event(
        &mut self,
        event: &SshInstallTmuxBlockEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        fn cancel_tmux_install(me: &mut TerminalView, ctx: &mut ViewContext<TerminalView>) {
            send_telemetry_from_ctx!(TelemetryEvent::SshInstallTmuxBlockDismissed, ctx);
            me.cancel_bootstrap_workflow(ctx);
        }

        match event {
            SshInstallTmuxBlockEvent::Cancel => {
                cancel_tmux_install(self, ctx);
            }
            SshInstallTmuxBlockEvent::Interrupt => {
                cancel_tmux_install(self, ctx);
                self.warpify_state.abort_ssh_warpify_timeout();
                self.user_write_ctrl_c_to_pty(ctx);
            }
            SshInstallTmuxBlockEvent::InstallTmuxAndWarpify(install_method) => {
                send_telemetry_from_ctx!(TelemetryEvent::SshInstallTmuxBlockAccepted, ctx);
                self.clear_ssh_blocks(ctx);
                self.install_tmux_and_warpify(ctx, install_method);
                self.update_scroll_position_locking(
                    ScrollPositionUpdate::AfterRichBlockUpdated,
                    ctx,
                );
                ctx.notify();
            }
            SshInstallTmuxBlockEvent::ToggleScriptVisibility => {
                self.update_scroll_position_locking(
                    ScrollPositionUpdate::AfterRichBlockUpdated,
                    ctx,
                );
                ctx.notify();
            }
            SshInstallTmuxBlockEvent::ToggleTmuxInstallVisibility => {
                if let Some(ssh_block_id) = self.warpify_state.block_id() {
                    if let Some(is_visible) = self
                        .model
                        .lock()
                        .block_list_mut()
                        .toggle_visibility_of_block(&ssh_block_id)
                    {
                        if is_visible {
                            ctx.focus_self();
                        }
                    }
                    ctx.notify();
                }
            }
            SshInstallTmuxBlockEvent::UnhideTmuxInstall => {
                if let Some(ssh_block_id) = self.warpify_state.block_id() {
                    self.model
                        .lock()
                        .block_list_mut()
                        .unhide_block(&ssh_block_id);
                    ctx.focus_self();
                    ctx.notify();
                }
            }
        }
    }

    pub(super) fn handle_ssh_error_block_events(
        &mut self,
        event: &SshErrorBlockEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            SshErrorBlockEvent::WarpifyWithoutTmux => {
                let shell_type = self.warpify_state.get_shell_type();
                self.clear_ssh_blocks(ctx);
                self.trigger_subshell_bootstrap(shell_type, false, ctx);
            }
            SshErrorBlockEvent::ContinueWithoutWarpification => {
                self.cancel_bootstrap_workflow(ctx);
            }
        }
    }

    pub(super) fn handle_ssh_success_block_events(
        &mut self,
        event: &WarpifySuccessBlockEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            WarpifySuccessBlockEvent::ZapifySettings => {
                ctx.emit(Event::OpenSettings(SettingsSection::Warpify));
            }
        }
    }

    pub(super) fn dismiss_warpify_banner(
        &mut self,
        remember_command: &RememberForWarpification,
        ctx: &mut ViewContext<Self>,
    ) {
        {
            let mut model = self.model.lock();
            model.block_list_mut().set_active_block_banner(None);
        }

        match remember_command {
            RememberForWarpification::RememberSubshellCommand(command) => {
                WarpifySettings::handle(ctx).update(ctx, |warpify, ctx| {
                    warpify.denylist_subshell_command(command, ctx);
                });
            }
            RememberForWarpification::RememberSSHHost(host) => {
                WarpifySettings::handle(ctx).update(ctx, |warpify, ctx| {
                    warpify.denylist_ssh_host(host, ctx);
                });
            }
            RememberForWarpification::DoNotRememberSubshellCommand
            | RememberForWarpification::DoNotRememberSSHHost => {}
        }
    }

    pub(super) fn show_warpify_banner(
        &mut self,
        input: WarpificationMode,
        title: &str,
        lowercase_title: &str,
        warpify_keybinding: Option<Keystroke>,
        telemetry_event: TelemetryEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        let mut model = self.model.lock();

        let a11y_message = match &warpify_keybinding {
            Some(keystroke) => format!(
                "You can press {} to Warpify this {} for more Zap features.",
                keystroke.displayed(),
                lowercase_title
            ),
            None => format!("You can Warpify this {lowercase_title} for more Zap features."),
        };

        model
            .block_list_mut()
            .set_active_block_banner(Some(WithinBlockBanner::WarpifyBanner(
                WarpifyBannerState::new(input, warpify_keybinding),
            )));

        let a11y_content = AccessibilityContent::new(
            format!("{title} recognized."),
            a11y_message,
            WarpA11yRole::TextRole,
        );
        ctx.emit_a11y_content(a11y_content);

        send_telemetry_from_ctx!(telemetry_event, ctx);

        ctx.notify();
    }

    /// Creates the [`SshRemoteServerChoiceView`] and inserts it as a
    /// rich content block pinned to the bottom of the block list.
    pub(super) fn show_ssh_remote_server_choice_block(
        &mut self,
        session_id: SessionId,
        ctx: &mut ViewContext<Self>,
    ) {
        let already_present = self.rich_content_views.iter().any(|view| {
            matches!(
                view.metadata(),
                Some(RichContentMetadata::SshRemoteServerChoiceBlock { handle })
                if handle.as_ref(ctx).session_id() == session_id
            )
        });
        if already_present {
            return;
        }

        let choice_view =
            ctx.add_typed_action_view(|ctx| SshRemoteServerChoiceView::new(session_id, ctx));

        ctx.subscribe_to_view(&choice_view, move |me, _, event, ctx| match event {
            SshRemoteServerChoiceViewEvent::Install => {
                me.remove_ssh_remote_server_choice_block(session_id, ctx);
                ctx.emit(Event::RemoteServerInstallRequested { session_id });
            }
            SshRemoteServerChoiceViewEvent::Skip => {
                me.remove_ssh_remote_server_choice_block(session_id, ctx);
                ctx.emit(Event::RemoteServerSkipRequested { session_id });
            }
            SshRemoteServerChoiceViewEvent::ZapifySettings => {
                ctx.emit(Event::OpenSettings(SettingsSection::Warpify));
            }
        });

        self.insert_rich_content(
            None,
            choice_view.clone(),
            Some(RichContentMetadata::SshRemoteServerChoiceBlock {
                handle: choice_view,
            }),
            RichContentInsertionPosition::PinToBottom,
            ctx,
        );

        self.redetermine_global_focus(ctx);
    }

    /// Returns a clone of the `SshRemoteServerChoiceView` handle for the
    /// first active SSH remote-server choice block, if any.
    pub(super) fn active_ssh_remote_server_choice_block(
        &self,
    ) -> Option<ViewHandle<SshRemoteServerChoiceView>> {
        self.rich_content_views.iter().find_map(|view| {
            if let Some(RichContentMetadata::SshRemoteServerChoiceBlock { handle }) =
                view.metadata()
            {
                Some(handle.clone())
            } else {
                None
            }
        })
    }

    /// Returns `true` when the pending session has a connecting remote-server setup state
    /// and no failure banner is already shown for that session.
    pub(super) fn show_remote_server_loading_footer(
        &self,
        model: &TerminalModel,
        app: &AppContext,
    ) -> bool {
        if !FeatureFlag::SshRemoteServer.is_enabled() {
            return false;
        }
        // Don't show the loading footer while the choice block is visible;
        // the choice block replaces it.
        if self.active_ssh_remote_server_choice_block().is_some() {
            return false;
        }
        let Some(pending_sid) = model.pending_session_id() else {
            return false;
        };
        let has_failed_banner = self.rich_content_views.iter().any(|view| {
            matches!(
                view.metadata(),
                Some(RichContentMetadata::SshRemoteServerFailedBanner { handle })
                if handle.as_ref(app).session_id() == pending_sid
            )
        });
        if has_failed_banner {
            return false;
        }
        self.sessions
            .as_ref(app)
            .remote_server_setup_state(pending_sid)
            .is_some_and(|state| state.is_in_progress())
    }

    /// Creates and inserts the install-failed banner as rich content.
    pub(super) fn show_ssh_remote_server_failed_banner(
        &mut self,
        session_id: SessionId,
        kind: SshRemoteServerFailureKind,
        error: &str,
        ctx: &mut ViewContext<Self>,
    ) {
        let already_present = self.rich_content_views.iter().any(|view| {
            matches!(
                view.metadata(),
                Some(RichContentMetadata::SshRemoteServerFailedBanner { handle })
                if handle.as_ref(ctx).session_id() == session_id
            )
        });
        if already_present {
            return;
        }

        let error = error.to_owned();
        let banner = ctx
            .add_typed_action_view(|_| SshRemoteServerFailedBanner::new(session_id, kind, error));

        ctx.subscribe_to_view(&banner, move |me, _, event, ctx| match event {
            SshRemoteServerFailedBannerEvent::Dismissed => {
                me.remove_ssh_remote_server_failed_banner(session_id, ctx);
            }
        });

        self.insert_rich_content(
            None,
            banner.clone(),
            Some(RichContentMetadata::SshRemoteServerFailedBanner { handle: banner }),
            RichContentInsertionPosition::Append {
                insert_below_long_running_block: true,
            },
            ctx,
        );
    }

    /// Removes any install-failed banner for the given session.
    pub(super) fn remove_ssh_remote_server_failed_banner(
        &mut self,
        session_id: SessionId,
        ctx: &mut ViewContext<Self>,
    ) {
        let mut view_ids_to_remove = Vec::new();
        for rich_content in self.rich_content_views.iter() {
            if let Some(RichContentMetadata::SshRemoteServerFailedBanner { handle }) =
                rich_content.metadata()
            {
                if handle.as_ref(ctx).session_id() == session_id {
                    view_ids_to_remove.push(rich_content.view_id());
                }
            }
        }

        if view_ids_to_remove.is_empty() {
            return;
        }

        let mut model = self.model.lock();
        for view_id in &view_ids_to_remove {
            model.block_list_mut().remove_rich_content(*view_id);
        }
        drop(model);
        self.rich_content_views
            .retain(|rich_content| !view_ids_to_remove.contains(&rich_content.view_id()));
        ctx.notify();
    }

    /// Removes [`SshRemoteServerChoiceView`] with the given `session_id`, if present.
    pub(super) fn remove_ssh_remote_server_choice_block(
        &mut self,
        session_id: SessionId,
        ctx: &mut ViewContext<Self>,
    ) {
        let mut view_ids_to_remove = Vec::new();
        for rich_content in self.rich_content_views.iter() {
            if let Some(RichContentMetadata::SshRemoteServerChoiceBlock { handle }) =
                rich_content.metadata()
            {
                if handle.as_ref(ctx).session_id() == session_id {
                    view_ids_to_remove.push(rich_content.view_id());
                }
            }
        }

        if view_ids_to_remove.is_empty() {
            return;
        }

        let mut model = self.model.lock();
        for view_id in &view_ids_to_remove {
            model.block_list_mut().remove_rich_content(*view_id);
        }
        drop(model);
        self.rich_content_views
            .retain(|rich_content| !view_ids_to_remove.contains(&rich_content.view_id()));
        ctx.notify();
    }

    pub(super) fn write_init_subshell_bytes_to_pty(
        &mut self,
        shell_type: Option<ShellType>,
        ctx: &mut ViewContext<Self>,
    ) {
        self.clear_line_editor_and_write_to_pty(
            init_subshell_command(shell_type, &[], ctx).into_bytes(),
            ctx,
        );
        self.write_to_pty(vec![escape_sequences::C0::CR], ctx);
    }

    pub(super) fn handle_controlmaster_error_banner_event(
        &mut self,
        event: &BannerEvent<TerminalAction>,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            BannerEvent::Dismiss { .. } => {
                self.control_master_error_banner_state.is_open = false;
                ctx.notify();
            }
            BannerEvent::Action(_) => {
                #[cfg(debug_assertions)]
                unimplemented!(
                    "Control master error banner does not yet support handling terminal actions"
                );
            }
        }
    }

    pub(super) fn spawning_command_for_subshell_sessions(
        &self,
        app: &AppContext,
    ) -> HashMap<SessionId, SubshellSource> {
        self.sessions
            .as_ref(app)
            .spawning_command_for_subshell_sessions()
    }

    pub(super) fn ssh_banner_action(&self, action: SSHBannerAction, ctx: &mut ViewContext<Self>) {
        use SSHBannerAction::*;

        match action {
            LearnMore => {
                ctx.open_url("");
            }
            Settings => {
                if FeatureFlag::SSHTmuxWrapper.is_enabled() {
                    ctx.emit(Event::OpenSettings(SettingsSection::Warpify));
                } else {
                    ctx.emit(Event::OpenSettings(SettingsSection::Features));
                }
            }
        }
    }

    /// Replace the terminal input buffer with the given command that is meant to open a subshell.
    /// Set a flag that we should automatically bootstrap AKA "warpify" the subshell when we
    /// receive the [`AfterBlockStarted`] event.
    pub fn insert_subshell_command_and_bootstrap_if_supported(
        &mut self,
        command: &str,
        shell_type: Option<ShellType>,
        ctx: &mut ViewContext<Self>,
    ) {
        // If the shell type is not supported, it will be None.
        self.pending_auto_bootstrap_shell_type = shell_type;

        self.input.update(ctx, |input, ctx| {
            input.replace_buffer_content(command, ctx);
        });
    }

    pub(super) fn drag_and_drop_files(&mut self, paths: &[String], ctx: &mut ViewContext<Self>) {
        self.is_file_drop_target = false;
        if paths.is_empty() {
            return;
        }

        // Focus this pane when files are dropped on it.
        self.redetermine_global_focus(ctx);

        // Check if we're in a long-running command
        let is_in_long_running_command = self
            .model
            .lock()
            .block_list()
            .active_block()
            .is_active_and_long_running();

        let Some(session) = self
            .active_block_session_id()
            .and_then(|session_id| self.sessions.as_ref(ctx).get(session_id))
        else {
            return;
        };

        let sshed = self.model.lock().is_warpified_ssh() || session.is_legacy_ssh_session();
        if sshed && !paths.is_empty() && FeatureFlag::SshDragAndDrop.is_enabled() {
            self.initiate_ssh_file_upload(paths, ctx);
        } else {
            // For long-running commands in MSYS2/Git Bash on Windows, skip
            // conversion and shell escaping. Executables in git bash
            // aren't git bash _specific_, they still expect paths in
            // the native windows format.
            let is_msys2_long_running = cfg!(windows)
                && !session.is_wsl()
                && session.shell_family() == ShellFamily::Posix
                && is_in_long_running_command;
            if is_msys2_long_running {
                let input = warpui::clipboard_utils::escaped_paths_str(paths, None);
                self.typed_characters_on_terminal(&input, ctx);
                return;
            }

            // For WSL sessions on Windows, convert paths to /mnt/<drive>/... format
            // so the WSL session can read the file at the correct path.
            let paths_converted;
            let paths = if session.is_wsl() {
                paths_converted = paths
                    .iter()
                    .map(|p| warp_util::path::convert_windows_path_to_wsl(p))
                    .collect::<Vec<_>>();
                paths_converted.as_slice()
            } else {
                paths
            };

            let input =
                warpui::clipboard_utils::escaped_paths_str(paths, Some(self.shell_family(ctx)));
            self.typed_characters_on_terminal(&input, ctx);
        }
    }

    pub fn initiate_ssh_file_upload(&self, paths: &[String], ctx: &mut ViewContext<Self>) {
        let remote_pwd = self.pwd();
        if let Some(ssh_connection_info) = self.ssh_session_info(ctx) {
            let Some(ref ssh_host) = ssh_connection_info.host else {
                return;
            };
            self.ssh_file_upload.update(ctx, |file_upload, ctx| {
                file_upload.start_file_upload(
                    ssh_host,
                    paths,
                    &remote_pwd,
                    &ssh_connection_info,
                    ctx,
                )
            });
        }
    }

    pub(super) fn ssh_session_info(
        &self,
        ctx: &ViewContext<Self>,
    ) -> Option<InteractiveSshCommand> {
        let session = self
            .active_block_session_id()
            .and_then(|session_id| self.sessions.as_ref(ctx).get(session_id))?;
        session
            .as_ref()
            .subshell_info()
            .as_ref()
            .and_then(|info| info.ssh_connection_info.clone())
    }

    pub(super) fn warpify_ssh_session(&mut self, ctx: &mut ViewContext<Self>) {
        self.warpify_state.set_shell_detection_in_progress();
        self.begin_ssh_warpify_timeout(SSH_WARPIFY_TIMEOUT_DURATION, ctx);
        self.clear_line_editor_and_write_to_pty(
            convert_script_to_one_line(&begin_warpify_ssh_session_command(ctx)).into_bytes(),
            ctx,
        );
    }

    pub(super) fn continue_warpify_ssh_session(
        &mut self,
        uname: &str,
        shell_type: ShellType,
        ctx: &mut ViewContext<Self>,
    ) {
        self.warpify_state.set_shell_type(&shell_type);
        self.model.lock().set_pending_warp_initiated_control_mode();
        if let Some(script) = warpify_ssh_session_command(uname, shell_type, ctx) {
            self.clear_line_editor_and_write_to_pty_with_mac_workaround_hack(
                convert_script_to_one_line(&script).into_bytes(),
                ctx,
            );
        } else {
            self.add_ssh_error_block(
                WarpificationUnavailableReason::UnsupportedShell {
                    shell_name: shell_type.name().to_string(),
                },
                ctx,
            );
        }
    }

    pub(super) fn install_tmux_and_warpify(
        &mut self,
        ctx: &mut ViewContext<Self>,
        install_method: &TmuxInstallMethod,
    ) {
        let install_with_root_method = install_method.should_use_package_manager;
        let install_script = &install_method.script;
        self.model
            .lock()
            .set_pending_warp_initiated_control_mode_with_install_tmux(install_with_root_method);
        self.clear_line_editor_and_write_to_pty(
            convert_script_to_one_line(install_script).into_bytes(),
            ctx,
        );
    }

    pub(super) fn begin_ssh_warpify_timeout(
        &mut self,
        duration: Duration,
        ctx: &mut ViewContext<Self>,
    ) {
        let timeout_id = self.warpify_state.replace_timeout_id();
        let active_block_id = self.model.lock().block_list().active_block_id().clone();
        let system_details = self
            .warpify_state
            .ssh_block_state()
            .and_then(|s| s.get_system_details(ctx))
            .to_owned();
        self.warpify_state.add_ssh_warpify_timeout_handle(ctx.spawn(
            async move {
                Timer::after(duration).await;
                (timeout_id, active_block_id, system_details)
            },
            |terminal_view, (timeout_id, active_block_id, system_details), ctx| {
                let is_shell_detection =
                    terminal_view.warpify_state.is_shell_detection_in_progress();
                if timeout_id == terminal_view.warpify_state.timeout_id()
                    && terminal_view.model.lock().block_list().active_block_id() == &active_block_id
                {
                    terminal_view.add_ssh_error_block(
                        WarpificationUnavailableReason::Timeout {
                            is_tmux_install: false,
                            is_shell_detection,
                            system_details,
                        },
                        ctx,
                    );
                }
            },
        ));
    }

    pub(super) fn handle_detected_end_of_ssh_login(
        &mut self,
        check_type: &SshLoginStatus,
        ctx: &mut ViewContext<TerminalView>,
    ) {
        match check_type {
            SshLoginStatus::RecheckBeforeWarpifying => {
                // After we receive a line of output from ssh that is NOT prompting for user input (unlike "Enter passphrase: "),
                // we wait and repeat the check after a small delay in case the state returned to something that's user-input bound.
                // For example, say the output that kicked off this event was "Permission denied, please try again." and
                // ssh will subsequently re-prompt for user input. We want to avoid assuming that ssh authentication is completed until
                // we confirm twice that user input is not currently being requested.
                //
                // Note: 100ms is an estimate, not backed by any particular technical happenings.
                let active_block_id = self.model.lock().block_list().active_block_id().clone();
                ctx.spawn(
                    async {
                        warpui::r#async::Timer::after(Duration::from_secs(3)).await;
                        active_block_id
                    },
                    move |terminal_view, active_block_id, _| {
                        let mut model = terminal_view.model.lock();
                        if model.block_list().active_block_id() == &active_block_id {
                            model.check_for_end_of_ssh_login(true);
                        }
                    },
                );
            }
            SshLoginStatus::ReadyToWarpify => {
                // After the confirmation check, we are confident enough to auto-warpify or offer warpification.
                let Some(command) = &self.warpify_state.get_pending_ssh_command() else {
                    return;
                };
                let ssh_host = &self.warpify_state.get_pending_ssh_host();

                let shell_family = self.shell_family(ctx);
                let warpify_settings = WarpifySettings::as_ref(ctx);

                let ssh_interactive_session_event = evaluate_warpify_ssh_host(
                    command,
                    ssh_host.as_deref(),
                    shell_family,
                    warpify_settings,
                );

                if let SshInteractiveSessionDetected::ShouldPromptWarpification {
                    ref host,
                    ref command,
                } = ssh_interactive_session_event
                {
                    self.add_ssh_warpify_prompt(command, host.to_owned(), ctx)
                }

                send_telemetry_from_ctx!(
                    TelemetryEvent::SshInteractiveSessionDetected(ssh_interactive_session_event),
                    ctx
                );
            }
        }
    }
}
