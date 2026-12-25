//! Banners and shell bootstrap status.

use super::*;

impl TerminalView {
    pub(super) fn cancel_bootstrap_workflow(&mut self, ctx: &mut ViewContext<Self>) {
        self.clear_ssh_blocks(ctx);
        self.update_long_running_ssh_block_with_lock(|block| {
            block.unhide();
        });
        self.warpify_state.delete_state();
        ctx.notify();
    }

    pub(super) fn add_bootstrap_success_block(
        &mut self,
        SessionBootstrappedEvent {
            spawning_command,
            subshell_info,
            shell,
            session_type,
            ..
        }: SessionBootstrappedEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        let show_ssh_block_debug = BlockVisibilitySettings::as_ref(ctx)
            .should_show_ssh_block
            .value();
        if !show_ssh_block_debug {
            self.update_long_running_ssh_block_with_lock(|block| {
                block.hide();
            });
        }

        let warpification_source = match session_type {
            BootstrapSessionType::WarpifiedRemote => WarpificationSource::Ssh,
            BootstrapSessionType::Local => WarpificationSource::Subshell,
        };
        let disable_tmux = FeatureFlag::SSHTmuxWrapper.is_enabled()
            && matches!(warpification_source, WarpificationSource::Ssh)
            && { !self.model.lock().tmux_control_mode_active() };
        let ssh_success_block_handle = ctx.add_typed_action_view(|ctx| {
            WarpifySuccessBlock::new(
                warpification_source,
                spawning_command,
                subshell_info,
                shell,
                disable_tmux,
                ctx,
            )
        });
        ctx.subscribe_to_view(&ssh_success_block_handle, move |me, _, event, ctx| {
            me.handle_ssh_success_block_events(event, ctx);
        });

        self.clear_ssh_blocks(ctx);
        self.insert_rich_content(
            Some(RichContentType::WarpifySuccessBlock),
            ssh_success_block_handle.clone(),
            Some(RichContentMetadata::WarpifySuccessBlock {
                bootstrap_success_block_handle: ssh_success_block_handle.clone(),
            }),
            RichContentInsertionPosition::Append {
                insert_below_long_running_block: false,
            },
            ctx,
        );
        self.warpify_state
            .set_ssh_block_state(SshBlockState::WarpifySuccess {
                handle: ssh_success_block_handle,
            });
        let active_session_id = self.active_block_session_id();
        self.warpify_state.on_warpify_start(active_session_id);
        self.refresh_warp_prompt(ctx);
    }

    pub(super) fn alias_expansion_banner_action(
        &mut self,
        action: AliasExpansionBannerAction,
        ctx: &mut ViewContext<Self>,
    ) {
        use AliasExpansionBannerAction::*;

        match action {
            Enable => {
                let mut should_dismiss_banner = true;
                AliasExpansionSettings::handle(ctx).update(ctx, |settings, ctx| {
                    if let Err(e) = settings.alias_expansion_enabled.set_value(true, ctx) {
                        should_dismiss_banner = false;
                        log::error!("Failed to enable alias expansion setting from banner: {e}");
                    }
                });
                if should_dismiss_banner {
                    self.dismiss_alias_expansion_banner(ctx);
                    send_telemetry_from_ctx!(TelemetryEvent::EnableAliasExpansionFromBanner, ctx);
                }
            }
            Dismiss => {
                self.dismiss_alias_expansion_banner(ctx);
                send_telemetry_from_ctx!(TelemetryEvent::DismissAliasExpansionBanner, ctx);
            }
        };
    }

    pub(super) fn dismiss_alias_expansion_banner(&mut self, ctx: &mut ViewContext<Self>) {
        if let AliasExpansionBanner::Open { state } =
            &self.inline_banners_state.alias_expansion_banner
        {
            self.model
                .lock()
                .block_list_mut()
                .remove_inline_banner(state.id);
            self.inline_banners_state.alias_expansion_banner = AliasExpansionBanner::Closed;
        }
        ctx.notify();
    }

    /// Inserts a notifications discovery banner into the block list.
    pub(super) fn insert_notifications_discovery_banner(
        &mut self,
        trigger: NotificationsTrigger,
        ctx: &mut ViewContext<Self>,
    ) {
        // Don't show if the user has dismissed the banner in this session.
        if matches!(
            self.inline_banners_state.notifications_discovery_banner,
            NotificationsDiscoveryBanner::Closed
        ) {
            return;
        }

        let banner = &self.inline_banners_state.notifications_discovery_banner;
        // Prevent stacking multiple banners or leaving empty space.
        if let NotificationsDiscoveryBanner::Open { state, .. } = banner {
            self.model
                .lock()
                .block_list_mut()
                .remove_inline_banner(state.banner_id);
        }

        let banner_id = self.inline_banners_state.next_banner_id();
        self.inline_banners_state.notifications_discovery_banner =
            NotificationsDiscoveryBanner::Open {
                trigger,
                state: NotificationsDiscoveryBannerState {
                    banner_id,
                    mouse_states: Default::default(),
                },
                request_outcome: None,
            };
        self.model
            .lock()
            .block_list_mut()
            .append_inline_banner(InlineBannerItem::new(
                banner_id,
                InlineBannerType::NotificationsDiscovery,
            ));

        let a11y_content = AccessibilityContent::new(
            trigger.discovery_banner_copy(),
            "You can enable notifications through the command palette.",
            WarpA11yRole::TextRole,
        );
        ctx.emit_a11y_content(a11y_content);

        send_telemetry_from_ctx!(TelemetryEvent::ShowNotificationsDiscoveryBanner, ctx);
        ctx.notify();
    }

    /// Inserts a notifications error banner into the block list.
    pub(super) fn insert_notifications_error_banner(&mut self, ctx: &mut ViewContext<Self>) {
        let banner_id = self.inline_banners_state.next_banner_id();

        self.inline_banners_state
            .notifications_error_banner
            .banner_type = NotificationsErrorBannerType::Open {
            state: NotificationsErrorBannerState {
                banner_id,
                mouse_states: Default::default(),
            },
        };
        self.model
            .lock()
            .block_list_mut()
            .append_inline_banner(InlineBannerItem::new(
                banner_id,
                InlineBannerType::NotificationsError,
            ));

        let banner_title = self
            .inline_banners_state
            .notifications_error_banner
            .error
            .as_ref()
            .map(|e| e.notifications_error_banner_title())
            .unwrap_or("Error sending notification");

        let a11y_content = AccessibilityContent::new(
            banner_title,
            "Make sure you have enabled access for Zap notifications in System Preferences.",
            WarpA11yRole::TextRole,
        );
        ctx.emit_a11y_content(a11y_content);

        send_telemetry_from_ctx!(TelemetryEvent::ShowNotificationsErrorBanner, ctx);

        ctx.notify();
    }

    pub(super) fn insert_alias_expansion_banner(
        &mut self,
        aliased_command: AliasedCommand,
        ctx: &mut ViewContext<Self>,
    ) {
        if let AliasExpansionBanner::Open { .. } = self.inline_banners_state.alias_expansion_banner
        {
            // We only show this banner once to the user.
            log::warn!("Tried to insert more than one alias expansion banner");
            return;
        }
        let banner_id = self.inline_banners_state.next_banner_id();
        self.inline_banners_state.alias_expansion_banner = AliasExpansionBanner::Open {
            state: AliasExpansionBannerState {
                id: banner_id,
                aliased_command,
                yes_button_mouse_state: Default::default(),
                no_button_mouse_state: Default::default(),
            },
        };

        send_telemetry_from_ctx!(TelemetryEvent::ShowAliasExpansionBanner, ctx);

        self.model
            .lock()
            .block_list_mut()
            .append_inline_banner(InlineBannerItem::new(
                banner_id,
                InlineBannerType::AliasExpansion,
            ));
        ctx.notify();
    }

    /// Inserts a banner notifying the user that the shell process has terminated.
    pub(super) fn insert_shell_process_terminated_banner(
        &mut self,
        termination_type: shell_terminated_banner::TerminationType,
        ctx: &mut ViewContext<Self>,
    ) {
        // If we successfully bootstrapped, show a simple "Shell exited" banner.
        if self.is_login_shell_bootstrapped {
            let banner_id = self.inline_banners_state.next_banner_id();
            self.inline_banners_state.shell_process_terminated_banner =
                Some(ShellProcessTerminatedBanner {
                    banner_id,
                    was_premature_termination: !self.is_login_shell_bootstrapped,
                });
            // In this case, the active block is actually the last block that was run
            // before exiting; it's not a special hidden block. In other words, the "active" block
            // is read-only and no additional blocks will be added to the block list. That's why
            // we need to explicitly insert _after_ the active block.
            let active_block_index = self.model.lock().block_list().active_block_index();
            self.model
                .lock()
                .block_list_mut()
                .insert_inline_banner_after_block(
                    active_block_index,
                    InlineBannerItem::new(banner_id, InlineBannerType::ShellProcessTerminated),
                );
        } else {
            let (termination_reason, termination_details, exit_reason): (
                Option<String>,
                Option<String>,
                Option<&crate::terminal::model::terminal_model::ExitReason>,
            ) = match &termination_type {
                shell_terminated_banner::TerminationType::PtySpawnFailure { .. } => {
                    (Some("PtySpawnFailure".to_string()), None, None)
                }
                shell_terminated_banner::TerminationType::Premature {
                    shell_detail,
                    reason,
                } => (
                    Some("Premature".to_string()),
                    Some(shell_detail.into()),
                    Some(reason),
                ),
                _ => (None, None, None),
            };

            if let Some(termination_reason) = termination_reason {
                let (shell_path, shell_type) = self.get_shell_starter_local(ctx).unzip();
                let antivirus_name = AntivirusInfo::as_ref(ctx).get();

                let long_os_version = crate::system::long_os_version(ctx);

                send_telemetry_from_ctx!(
                    TelemetryEvent::ShellTerminatedPrematurely {
                        shell_type,
                        shell_path,
                        reason: termination_reason,
                        reason_details: termination_details,
                        antivirus_name: antivirus_name.map(ToOwned::to_owned),
                        long_os_version,
                        exit_reason: exit_reason.map(|exit_reason| format!("{exit_reason:?}")),
                    },
                    ctx
                );
            };

            let banner = ctx.add_typed_action_view(|ctx| {
                shell_terminated_banner::ShellTerminatedBanner::new(termination_type, ctx)
            });

            self.insert_rich_content(
                None,
                banner,
                None,
                RichContentInsertionPosition::Append {
                    insert_below_long_running_block: true,
                },
                ctx,
            );
        }

        ctx.notify();
    }

    /// Shared logic for sending a desktop notification (or showing a discovery banner)
    /// for any agent status change (both Zap's agent and any CLI agent).
    pub(super) fn send_agent_desktop_notification_or_show_banner(
        &mut self,
        trigger: NotificationsTrigger,
        title: String,
        description: String,
        agent_variant: Option<NotificationAgentVariant>,
        ctx: &mut ViewContext<Self>,
    ) {
        let notification_settings = SessionSettings::as_ref(ctx).notifications.value().clone();

        match notification_settings.mode {
            NotificationsMode::Unset => {
                if let NotificationsDiscoveryBanner::Triggered(trigger) =
                    self.inline_banners_state.notifications_discovery_banner
                {
                    // if the banner is not yet open, but there is some trigger,
                    // we were likely waiting on the block to finish so insert it now
                    self.insert_notifications_discovery_banner(trigger, ctx);
                } else {
                    // otherwise, insert a discovery banner for the current trigger
                    self.insert_notifications_discovery_banner(trigger, ctx);
                }
            }
            NotificationsMode::Enabled => {
                let success = matches!(trigger, NotificationsTrigger::AgentTaskCompleted(true));
                if success {
                    if !notification_settings.is_agent_task_completed_enabled {
                        return;
                    }
                } else if !notification_settings.is_needs_attention_enabled {
                    return;
                }
                let notification_content = trigger.create_notification_content(title, description);
                ctx.emit(Event::SendNotification(notification_content));
                send_telemetry_from_ctx!(
                    TelemetryEvent::NotificationSent {
                        trigger,
                        agent_variant,
                    },
                    ctx
                );
            }
            _ => {}
        }
    }

    pub(super) fn hide_slow_bootstrap_banner(&mut self, ctx: &mut ViewContext<Self>) {
        if self.is_slow_bootstrap_banner_open {
            self.is_slow_bootstrap_banner_open = false;
            ctx.notify();
        }
    }

    pub fn is_login_shell_bootstrapped(&self) -> bool {
        self.is_login_shell_bootstrapped
    }

    /// Start a timer so that we can detect when a session does not bootstrap in a timely manner
    pub(super) fn start_bootstrap_timer(&self, duration: Duration, ctx: &mut ViewContext<Self>) {
        let _ = ctx.spawn(
            async move {
                warpui::r#async::Timer::after(duration).await;
            },
            Self::on_bootstrap_failed_timer_complete,
        );
    }

    /// Called once the bootstrap timer completes
    ///
    /// Will send telemetry if the current session is not bootstrapped and will show a banner to
    /// the user if this is the first bootstrap in the session.
    pub(super) fn on_bootstrap_failed_timer_complete(
        &mut self,
        _: (),
        ctx: &mut ViewContext<Self>,
    ) {
        let (is_ssh, shell, is_subshell, was_triggered_by_rc_file, is_wsl, is_msys2) = {
            let model = self.model.lock();

            // If we did actually bootstrap, or if the session is no longer usable
            // (e.g.: the shell process terminated), don't show a banner.
            if model.is_read_only() || model.is_active_block_bootstrapped() {
                return;
            }

            let is_ssh = model.has_pending_ssh_session();
            let shell = model
                .pending_shell_type()
                .map_or("unknown", |shell| shell.name());
            let pending_subshell_info = model.pending_subshell_session();
            let is_subshell = pending_subshell_info.is_some();
            let was_triggered_by_rc_file = pending_subshell_info
                .map(|info| info.was_triggered_by_rc_file_snippet)
                .unwrap_or(false);
            let is_wsl = model.is_pending_wsl();
            let is_msys2 = model.is_pending_msys2();

            (
                is_ssh,
                shell,
                is_subshell,
                was_triggered_by_rc_file,
                is_wsl,
                is_msys2,
            )
        };

        log::warn!("Bootstrapping failed for shell {shell:?} on ssh {is_ssh}");

        // Unhide the long-running block that was hidden at the start of
        // subshell bootstrap so the user can see the session output again.
        self.update_long_running_ssh_block_with_lock(|block| {
            block.unhide();
        });

        // Send the bootstrapping slow event synchronously to ensure that we don't drop
        // the event if the user quits the app before the event queue is flushed and then
        // never reopens the app.
        send_telemetry_sync_from_ctx!(
            TelemetryEvent::BootstrappingSlow(BootstrappingInfo {
                shell,
                is_ssh,
                is_subshell,
                is_wsl,
                is_msys2,
                was_triggered_by_rc_file,
                bootstrap_duration_seconds: None,
                shell_version: None,
                rcfiles_duration_seconds: None,
                warp_attributed_bootstrap_duration_seconds: None,
                terminal_session_id: None,
            }),
            ctx
        );

        let bootstrap_block_contents = {
            let model = self.model.lock();
            model.block_list().bootstrap_block_contents()
        };
        send_telemetry_sync_from_ctx!(
            TelemetryEvent::BootstrappingSlowContents(SlowBootstrapInfo {
                shell,
                is_ssh,
                is_subshell,
                is_wsl,
                is_msys2,
                bootstrap_block_contents,
            }),
            ctx
        );

        if !self.is_login_shell_bootstrapped {
            log::warn!("Showing bootstrap slow toast");
            self.is_slow_bootstrap_banner_open = true;
            ctx.notify();
        }

        ctx.emit(Event::SlowBootstrap);
    }

    pub(super) fn handle_slow_bootstrap_banner_event(
        &mut self,
        event: &BannerEvent<TerminalAction>,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            BannerEvent::Dismiss { .. } => self.hide_slow_bootstrap_banner(ctx),
            BannerEvent::Action(terminal_action) => {
                self.handle_action(terminal_action, ctx);
            }
        }
    }

    pub(super) fn handle_incompatible_configuration_banner_event(
        &mut self,
        event: &BannerEvent<TerminalAction>,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            BannerEvent::Dismiss { .. } => {
                self.is_incompatible_configuration_banner_open = false;
                ctx.notify();
            }
            BannerEvent::Action(_) => {
                #[cfg(debug_assertions)]
                log::warn!("Incomptabile configuration banner does not support handling actions");
            }
        }
    }

    /// Whether the incompatible shell configuration banner is open.
    pub fn is_incompatible_configuration_banner_open(&self) -> bool {
        self.is_incompatible_configuration_banner_open
    }

    pub(super) fn handle_emacs_bindings_banner_clicked(
        &mut self,
        event: &BannerEvent<TerminalAction>,
        ctx: &mut ViewContext<Self>,
    ) {
        if matches!(event, BannerEvent::Dismiss(DismissalType::Temporary)) {
            set_custom_keybinding(SELECT_ALL_BINDING_NAME, &CTRL_SHIFT_A_KEYSTROKE, ctx);
            set_custom_keybinding(MOVE_LINE_START_BINDING_NAME, &CTRL_A_KEYSTROKE, ctx);
            set_custom_keybinding(MOVE_LINE_END_BINDING_NAME, &CTRL_E_KEYSTROKE, ctx);
        }
        EmacsBindingsSettings::handle(ctx).update(ctx, |settings_model, settings_ctx| {
            report_if_error!(settings_model
                .emacs_bindings_banner_state
                .set_value(BannerState::Dismissed, settings_ctx));
        });
        self.is_emacs_bindings_banner_open = false;
        ctx.notify();
    }

    pub(super) fn should_show_emacs_bindings_banner(
        &mut self,
        ctx: &mut ViewContext<Self>,
    ) -> bool {
        // Is this the active session?
        // We should only show the banner in one place at a time.
        if !self.is_active_session(ctx) {
            return false;
        }

        // Was the banner already open or dismissed?
        let emacs_bindings_banner_displayed = self.is_emacs_bindings_banner_open
            || EmacsBindingsSettings::handle(ctx).read(ctx, |banner_settings, _| {
                *banner_settings.emacs_bindings_banner_state.value() == BannerState::Dismissed
            });

        !emacs_bindings_banner_displayed
    }

    pub(super) fn show_emacs_bindings_banner(&mut self, ctx: &mut ViewContext<Self>) {
        self.is_emacs_bindings_banner_open = true;
        ctx.notify();
    }

    /// Updates the state of the "incompatible shell configuration" banner with
    /// a new set of shell plugins. This should be called when either a new session
    /// is bootstrapped or the `honor_ps1` setting changes.
    pub(super) fn update_incompatible_configuration_banner(
        &mut self,
        shell_plugins: &HashSet<String>,
        ctx: &mut ViewContext<Self>,
    ) {
        let honor_ps1 = *SessionSettings::as_ref(ctx).honor_ps1;

        let show_banner = if honor_ps1 {
            let banner_content = if shell_plugins.contains("p10k_unsupported") {
                Some(BannerTextContent::formatted_text(vec![
                    FormattedTextFragment::bold(crate::t!("terminal-banner-p10k-supported")),
                    FormattedTextFragment::plain_text(crate::t!(
                        "terminal-banner-p10k-older-version-prefix"
                    )),
                    FormattedTextFragment::hyperlink(
                        crate::t!("terminal-banner-these-instructions"),
                        P10K_UPDATE_INSTRUCTIONS_URL,
                    ),
                    FormattedTextFragment::plain_text(crate::t!(
                        "terminal-banner-update-latest-suffix"
                    )),
                ]))
            } else if shell_plugins.contains("pure") {
                Some(BannerTextContent::formatted_text(vec![
                    FormattedTextFragment::plain_text(crate::t!(
                        "terminal-banner-pure-unsupported"
                    )),
                    FormattedTextFragment::hyperlink(
                        crate::t!("common-learn-more"),
                        PROMPT_COMPATIBILITY_URL,
                    ),
                ]))
            } else {
                None
            };

            if let Some(banner_content) = banner_content {
                self.incompatible_configuration_banner
                    .update(ctx, |banner, ctx| {
                        banner.set_content(banner_content, ctx);
                    });
                true
            } else {
                false
            }
        } else {
            false
        };

        if show_banner != self.is_incompatible_configuration_banner_open {
            self.is_incompatible_configuration_banner_open = show_banner;
            ctx.notify();
        }
    }

    pub(super) fn notifications_error_banner_action(
        &mut self,
        action: NotificationsErrorBannerAction,
        ctx: &mut ViewContext<Self>,
    ) {
        use NotificationsErrorBannerAction::*;

        match action {
            Troubleshoot => {
                ctx.open_url(NOTIFICATIONS_TROUBLESHOOT_URL);
            }
            Close => self.close_notification_error_banner(ctx),
            SetPermissions => {
                ctx.request_desktop_notification_permissions(move |view, outcome, ctx| {
                    // If the request was accepted, we can close the banner. Otherwise, keep it open, indicating the problem
                    // has not been resolved.
                    if matches!(outcome, RequestPermissionsOutcome::Accepted) {
                        view.close_notification_error_banner(ctx);
                    }
                });
            }
        }

        send_telemetry_from_ctx!(TelemetryEvent::NotificationsErrorBannerAction(action), ctx);
    }

    pub(super) fn close_notification_error_banner(&mut self, ctx: &mut ViewContext<Self>) {
        if let NotificationsErrorBannerType::Open { state, .. } = &self
            .inline_banners_state
            .notifications_error_banner
            .banner_type
        {
            self.model
                .lock()
                .block_list_mut()
                .remove_inline_banner(state.banner_id);
        }
        self.inline_banners_state
            .notifications_error_banner
            .banner_type = NotificationsErrorBannerType::Closed;
        ctx.notify();
    }

    pub(super) fn notifications_discovery_banner_action(
        &mut self,
        action: NotificationsDiscoveryBannerAction,
        ctx: &mut ViewContext<Self>,
    ) {
        use NotificationsDiscoveryBannerAction::*;

        match action {
            LearnMore => {
                ctx.open_url(NOTIFICATIONS_LEARN_MORE_URL);
            }
            Troubleshoot => {
                ctx.open_url(NOTIFICATIONS_TROUBLESHOOT_URL);
            }
            TurnOn(trigger) => {
                let current_settings = SessionSettings::as_ref(ctx).notifications.value().clone();
                let new_settings = NotificationsSettings {
                    mode: NotificationsMode::Enabled,
                    ..current_settings
                };
                SessionSettings::handle(ctx).update(ctx, |session_settings, ctx| {
                    if let Err(e) = session_settings.notifications.set_value(new_settings, ctx) {
                        log::error!("Error persisting notifications setting: {e}");
                    }
                });

                // On Linux, immediately mark the request permission status as accepted since there's no concept of
                // requesting desktop notification permissions.
                #[cfg(any(target_os = "linux", target_os = "freebsd"))]
                {
                    if let NotificationsDiscoveryBanner::Open {
                        request_outcome, ..
                    } = &mut self.inline_banners_state.notifications_discovery_banner
                    {
                        *request_outcome = Some(RequestPermissionsOutcome::Accepted);
                    }
                }

                ctx.request_desktop_notification_permissions(move |view, outcome, ctx| {
                    if let NotificationsDiscoveryBanner::Open {
                        request_outcome, ..
                    } = &mut view.inline_banners_state.notifications_discovery_banner
                    {
                        *request_outcome = Some(outcome.clone());
                    }
                    // 未知错误写本地日志,便于排查通知权限问题。
                    if let RequestPermissionsOutcome::OtherError { error_message } = &outcome {
                        log::error!(
                            "Unknown error when requesting notification permissions. error_msg: {error_message}"
                        );
                    }

                    send_telemetry_from_ctx!(
                        TelemetryEvent::NotificationsRequestPermissionsOutcome { outcome },
                        ctx
                    );
                    ctx.notify();
                });
                send_telemetry_from_ctx!(
                    TelemetryEvent::NotificationPermissionsRequested {
                        source: NotificationsTurnedOnSource::Banner,
                        trigger: Some(trigger),
                    },
                    ctx
                );
                ctx.notify();
            }
            Configure => {
                ctx.emit(Event::OpenSettings(SettingsSection::Features));
            }
            Close => {
                // Update settings to mark notifications as dismissed to prevent banner from showing again
                let current_settings = SessionSettings::as_ref(ctx).notifications.value().clone();
                let new_settings = NotificationsSettings {
                    mode: NotificationsMode::Dismissed,
                    ..current_settings
                };
                SessionSettings::handle(ctx).update(ctx, |session_settings, ctx| {
                    if let Err(e) = session_settings.notifications.set_value(new_settings, ctx) {
                        log::error!("Error persisting notifications setting: {e}");
                    }
                });

                if let NotificationsDiscoveryBanner::Open { state, .. } =
                    &self.inline_banners_state.notifications_discovery_banner
                {
                    self.model
                        .lock()
                        .block_list_mut()
                        .remove_inline_banner(state.banner_id);
                }
                self.inline_banners_state.notifications_discovery_banner =
                    NotificationsDiscoveryBanner::Closed;
                ctx.notify();
            }
        }

        send_telemetry_from_ctx!(
            TelemetryEvent::NotificationsDiscoveryBannerAction(action),
            ctx
        );
    }
}
