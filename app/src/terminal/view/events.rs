//! Handling of terminal, session and input events.

use super::*;

impl TerminalView {
    pub(super) fn handle_sessions_event(
        &mut self,
        event: SessionsEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            SessionsEvent::SessionInitialized { .. } => {
                self.handle_session_initialized(ctx);
            }
            SessionsEvent::SessionBootstrapped(event) => {
                self.handle_session_bootstrapped(*event, ctx);
            }
            _ => {}
        }
    }

    /// This function is invoked every time there is some form of view event
    /// such as a state change or terminal wakeup to update the view context.
    pub(super) fn handle_terminal_wakeup(&mut self, _: (), ctx: &mut ViewContext<Self>) {
        // If find bar is active, we update the matches for the last/active block or the alt screen.
        if self.find_model.as_ref(ctx).is_find_bar_open() {
            self.find_model.update(ctx, |find_model, ctx| {
                find_model.rerun_find_on_active_grid(ctx);
            });
        }

        // For simplicity, we simply rescan the entire block for block filter matches.
        self.model
            .lock()
            .block_list_mut()
            .maybe_refilter_active_block_output();

        // If the block filter editor is open on an active block we update the
        // number of line matches.
        if let Some(block_index) = self.active_filter_editor_block_index {
            let model = self.model.lock();
            let active_block_index = model.block_list().active_block_index();
            let num_matched_lines = model
                .block_list()
                .num_matched_lines_in_filter_for_block(block_index);
            if block_index == active_block_index {
                self.block_filter_editor.update(ctx, |filter_editor, ctx| {
                    filter_editor.set_num_matched_lines(num_matched_lines);
                    ctx.notify();
                });
            }
        }

        // The active block height could have changed since the last time it was calculated, as
        // one cause of the Wakeup signal is the long-running process timer. Make sure that the
        // model is up-to-date with the current height information.
        if !self.model.lock().is_alt_screen_active() {
            let mut model = self.model.lock();
            model.block_list_mut().update_background_block_height();
            model.block_list_mut().update_active_block_height();
        }
        self.maybe_emit_terminal_view_state_changed_for_long_running_block(ctx);

        // Need to re-render both the alt screen and the blocklist on keypresses.
        ctx.notify();
    }

    // Abort any pending prompt or code suggestions, which may now be irrelevant.

    pub(super) fn handle_terminal_event(
        &mut self,
        event: &ModelEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            ModelEvent::TerminalClear => {
                self.handle_terminal_wakeup((), ctx);
                self.update_scroll_position_locking(ScrollPositionUpdate::AfterClear, ctx);
                ctx.notify();
            }
            ModelEvent::Title(title) => {
                self.terminal_title = title.to_owned();
                if self.ignore_next_set_title_event {
                    self.ignore_next_set_title_event = false;
                } else {
                    self.update_pane_configuration(ctx);
                }
            }
            ModelEvent::ClipboardStore(_, contents) => {
                ctx.clipboard()
                    .write(ClipboardContent::plain_text(contents.to_owned()));
            }
            ModelEvent::ClipboardLoad(_, format) => {
                self.write_to_pty(
                    format(&TerminalView::read_from_clipboard(
                        Some(self.shell_family(ctx)),
                        ctx,
                    ))
                    .into_bytes(),
                    ctx,
                );
            }
            ModelEvent::CursorBlinkingChange(_) => {}
            ModelEvent::MouseCursorDirty => {}
            ModelEvent::Bell => {
                if *TerminalSettings::as_ref(ctx).use_audible_bell {
                    if let Err(e) = AudibleBell::as_ref(ctx).ring() {
                        log::warn!("Unable to play bell: {e:#}");
                    }
                }
                // TODO(vorporeal): Remove this once we have a visual bell
                // indicator in terminal tabs.
                ctx.request_user_attention();
            }
            ModelEvent::Exit { reason } => {
                // If the pty spawn has failed, we've already inserted a banner.
                if !self.pty_spawn_failed {
                    let shell_detail = self.shell_detail.take().unwrap_or("shell".to_owned());
                    self.insert_shell_process_terminated_banner(
                        shell_terminated_banner::TerminationType::Premature {
                            shell_detail,
                            reason: *reason,
                        },
                        ctx,
                    );
                }
                // Mark the editor as disabled to ensure user interactions with
                // it are ignored.
                self.input.update(ctx, |input, ctx| {
                    input.editor().update(ctx, |editor, ctx| {
                        editor
                            .set_interaction_state(crate::editor::InteractionState::Disabled, ctx);
                    });
                });

                // If we failed to bootstrap by the time we exited, show the
                // bootstrap block so the user might be able to see what went wrong.
                if !self.is_login_shell_bootstrapped {
                    self.show_initialization_block();
                }

                if !self.pty_spawn_failed {
                    ctx.emit(Event::Exited);
                }
            }
            ModelEvent::BlockCompleted(block_completed_event) => {
                record_trace_event!("command_execution:block_completed");
                end_trace_after_next!("window:redraw:end");
                let block_completed_event_clone = block_completed_event.clone();
                self.input.update(ctx, |input, ctx| {
                    input.handle_block_completed_event(block_completed_event_clone, ctx);
                });

                // If this block ran a possible subshell command, and it exited before the 1s timer
                // completed, abort showing the banner.
                if let Some(abort_handle) = self.warpify_state.take_subshell_banner_abort_handle() {
                    abort_handle.abort();
                }

                // In-band commands finishing should never trigger a focus change as it could steal
                // focus from the TerminalView.
                if !matches!(block_completed_event.block_type, BlockType::InBandCommand) {
                    let reset_focus = self.redetermine_terminal_focus(ctx);
                    // There are two different cases for redraws here:
                    // 1. If this terminal or its children were focused, redraw immediately after
                    //    this event.
                    // 2. Otherwise, redraw after the next terminal wakeup.
                    //
                    // Additionally, our API for measuring the latency requires installing a
                    // callback for the next redraw. We only want to install this callback in the
                    // first case because otherwise, it could be inaccurate.
                    //
                    // Since our baseline commands are all very small, when the command finishes,
                    // the same terminal almost certainly still has the focus.
                    if reset_focus {
                        if let Some(block_latency_data) = &block_completed_event.block_latency_data
                        {
                            self.install_block_latency_telemetry_callback(
                                block_latency_data.clone(),
                                ctx,
                            );
                        }
                    }
                }

                if let BlockType::User(_) = &block_completed_event.block_type {
                    self.on_user_block_completed();
                }

                if matches!(block_completed_event.block_type, BlockType::User(_)) {
                    CLIAgentSessionsModel::handle(ctx).update(ctx, |sessions_model, ctx| {
                        sessions_model.remove_session(self.view_id, ctx);
                    });
                }

                let next_block_index = block_completed_event.block_index + BlockIndex::from(1);

                // Don't populate mouse states for In-Band blocks. In-band blocks are hidden to the
                // user and there can be an arbitrarily large number of blocks as the user types
                // and interacts with the session. This in turn can cause performance and memory
                // issues since we clone the mouse states on every render.
                if !matches!(block_completed_event.block_type, BlockType::InBandCommand) {
                    self.block_list_mouse_states
                        .label_mouse_states
                        .entry(next_block_index)
                        .or_default();
                    self.block_list_mouse_states
                        .bookmark_mouse_states
                        .entry(next_block_index)
                        .or_default();
                    self.block_list_mouse_states
                        .filter_mouse_states
                        .entry(next_block_index)
                        .or_default();
                }

                // Revert the pane title to the conversation name (if any) now that
                // is_long_running() has become false. Without this, the title stays at the
                // terminal title until the shell's precmd hook fires its next SetTitle event.
                self.update_pane_configuration(ctx);
            }
            ModelEvent::VisibleBootstrapBlock => {
                // We don't want to focus the input box in the case where
                // the block list isn't bootstrapped and there's a visible
                // bootstrap block oh-my-zsh (update prompt appears). In the
                // case, we want the block to be focused because otherwise,
                // users get stuck as they'd otherwise need to click into the
                // box to respond to whether or not they want to update oh my zsh.
                self.focus_terminal(ctx);
            }
            ModelEvent::AfterBlockStarted {
                command,
                is_for_in_band_command,
                block_id: _,
                ..
            } => {
                if *is_for_in_band_command {
                    return;
                }
                self.did_notify_long_running = false;

                // Snapshot the prompt state as of when the command began executing.
                // Commands may themselves affect the prompt (if running `git checkout`), for
                // example, so we want the saved prompt state to match what the user saw when
                // they entered the command.
                let prompt_snapshot = self.current_prompt.as_ref(ctx).snapshot(ctx);
                self.model
                    .lock()
                    .block_list_mut()
                    .active_block_mut()
                    .set_prompt_snapshot(prompt_snapshot);

                // If the first word of the command is a shell alias, expand it
                // for subshell/SSH detection. This enables warpification for
                // aliased SSH commands (e.g. `alias myssh='ssh user@host'`).
                let expanded_command = self
                    .active_block_session_id()
                    .and_then(|session_id| self.sessions.as_ref(ctx).get(session_id))
                    .and_then(|session| {
                        let (first_word, rest) = command_first_word_and_suffix(command)?;
                        let alias_value = session.alias_value(first_word)?;
                        Some(format!("{alias_value}{rest}"))
                    });
                let warpify_command = expanded_command.as_deref().unwrap_or(command.as_str());

                // Check if the current running command spawns a subshell eligible for Warpification.
                let shell_family = self.shell_family(ctx);
                let warpify_settings = WarpifySettings::as_ref(ctx);
                let is_compatible_subshell_command = warpify_settings
                    .is_compatible_subshell_command(command, shell_family)
                    || warpify_settings
                        .is_compatible_subshell_command(warpify_command, shell_family);
                let command_is_denylisted = warpify_settings
                    .is_denylisted_subshell_command(command)
                    || warpify_settings.is_denylisted_subshell_command(warpify_command);
                if is_compatible_subshell_command {
                    if command_is_denylisted {
                        // Don't auto-warpify or surface warpification for these commands.
                    } else if let Some(shell_type) = self.pending_auto_bootstrap_shell_type.take() {
                        // If there is a subshell we're waiting to bootstrap until we receive
                        // the preexec hook, now we can bootstrap it.
                        let auto_warpify_abort_handle = ctx.spawn_abortable(
                            Timer::after(Duration::from_millis(AUTO_WARPIFY_DELAY)),
                            move |me, _, ctx| {
                                me.trigger_subshell_bootstrap(Some(shell_type), false, ctx);
                            },
                            |_, _| (),
                        );
                        self.warpify_state
                            .add_auto_warpify_abort_handle(auto_warpify_abort_handle);
                    } else {
                        // Wait 1 second before showing the banner, just to make sure the
                        // command stays running for a bit. If the command fails instantly,
                        // we don't want to flicker the banner away so quickly.
                        let command = command.clone();
                        self.warpify_state
                            .add_subshell_banner_abort_handle(ctx.spawn_abortable(
                                Timer::after(*SUBSHELL_BANNER_DELAY_DURATION),
                                |view, _, ctx| {
                                    view.handle_action(
                                        &TerminalAction::ShowSubshellBanner(command),
                                        ctx,
                                    );
                                },
                                |_, _| {},
                            ));
                    }
                } else {
                    {
                        if let Some(ssh_host) =
                            parse_interactive_ssh_command(warpify_command).map(|cmd| cmd.host)
                        {
                            if !self.model.lock().tmux_control_mode_active() {
                                self.warpify_state
                                    .set_pending_ssh_host(warpify_command.to_string(), ssh_host);
                                self.model.lock().start_notify_on_end_of_ssh_login();
                                ctx.emit(Event::TerminalViewStateChanged);
                            }
                        } else {
                            self.warpify_state.clear_pending_ssh_host();

                            ctx.spawn(
                                Timer::after(Duration::from_millis(
                                    LONG_RUNNING_COMMAND_DURATION_MS,
                                )),
                                move |me, _, ctx| {
                                    // Detect CLI agent and create session before
                                    // showing the footer, so the session drives
                                    // the footer rather than the other way around.
                                    let detection = {
                                        let model = me.model.lock();
                                        me.detect_cli_agent_from_model(&model, ctx)
                                    };
                                    let view_id = me.view_id;
                                    CLIAgentSessionsModel::handle(ctx).update(
                                        ctx,
                                        |sessions_model, ctx| match detection {
                                            Some((agent, _))
                                                if !sessions_model
                                                    .session(view_id)
                                                    .is_some_and(|s| s.agent == agent) =>
                                            {
                                                let remote_host =
                                                    me.active_session_remote_host(ctx);
                                                sessions_model.set_session(
                                                    view_id,
                                                    CLIAgentSession {
                                                        agent,
                                                        status: CLIAgentSessionStatus::InProgress,
                                                        input_state: CLIAgentInputState::Closed,
                                                        should_auto_toggle_input: false,
                                                        listener: None,
                                                        plugin_version: None,
                                                        remote_host,
                                                        draft_text: None,
                                                        custom_command_prefix: None,
                                                        session_context: Default::default(),
                                                    },
                                                    ctx,
                                                );
                                            }
                                            _ => {}
                                        },
                                    );

                                    // 使用 OSC 9 通知的 agent 不会发结构化 SessionStart 事件，
                                    // 因此在命令检测时主动创建监听器。
                                    if let Some((
                                        agent @ (CLIAgent::Codex | CLIAgent::DeepSeek),
                                        _,
                                    )) = detection
                                    {
                                        me.register_cli_agent_listener_without_session_start_event(
                                            agent, ctx,
                                        );
                                    }
                                },
                            );
                        }
                    }

                    self.set_current_state(TerminalViewState::LongRunning, ctx);
                    ctx.emit(Event::BlockStarted {
                        is_for_in_band_command: *is_for_in_band_command,
                    });
                }
            }
            ModelEvent::AfterBlockCompleted(AfterBlockCompletedEvent {
                command_finished_to_precmd_delay,
                block_type,
                num_secrets_obfuscated,
            }) => {
                // To automatically warpify a subshell, we run the relevant command to open the
                // subshell and create a future to delay bootstrapping the subshell long enough for
                // the command to complete. We receive AfterBlockCompleted if the subshell command
                // returns an error or the user exits the subshell. Here we abort the future to
                // avoid an attempt to trigger bootstrapping if the subshell command failed. If the
                // future already resolved, abort has no effect. We handle this as early as possible
                // because the abort is time sensitive.
                self.warpify_state.abort_auto_warpify();

                let active_session = self
                    .active_block_session_id()
                    .and_then(|id| self.sessions.as_ref(ctx).get(id));
                if let Some(active_session) = active_session {
                    if !active_session.has_attempted_to_load_external_commands() {
                        ctx.background_executor()
                            .spawn(async move { active_session.load_external_commands().await })
                            .detach();
                    }
                }

                if let Some(delay) = command_finished_to_precmd_delay {
                    let delay_ms = delay.as_millis() as u64;
                    let honor_ps1_enabled = match &block_type {
                        // If we have access to the value of honor_ps1 that the
                        // block was holding, use that.
                        BlockType::User(UserBlockCompleted {
                            serialized_block, ..
                        })
                        | BlockType::BootstrapVisible(serialized_block) => {
                            serialized_block.honor_ps1
                        }
                        // Otherwise, grab the current value.
                        _ => *SessionSettings::as_ref(ctx).honor_ps1,
                    };
                    if let BlockType::User(user_block_completed) = block_type {
                        let is_universal_developer_input_enabled =
                            InputSettings::as_ref(ctx).is_universal_developer_input_enabled(ctx);
                        send_telemetry_from_ctx!(
                            TelemetryEvent::BlockCompleted {
                                block_finished_to_precmd_delay_ms: delay_ms,
                                honor_ps1_enabled,
                                num_secrets_redacted: *num_secrets_obfuscated,
                                num_output_lines: user_block_completed.num_output_lines,
                                num_output_lines_truncated: user_block_completed
                                    .num_output_lines_truncated,
                                terminal_session_id: user_block_completed
                                    .serialized_block
                                    .session_id,
                                is_udi_enabled: is_universal_developer_input_enabled,
                            },
                            ctx
                        );

                        // On dogfood only, we're interested in the block commands, durations,
                        // and exit codes to trial Zap Analytics.
                        if ChannelState::channel().is_dogfood() {
                            send_telemetry_from_ctx!(
                                TelemetryEvent::BlockCompletedOnDogfoodOnly {
                                    block_finished_to_precmd_delay_ms: delay_ms,
                                    honor_ps1_enabled,
                                    num_secrets_redacted: *num_secrets_obfuscated,
                                    num_output_lines: user_block_completed.num_output_lines,
                                    num_output_lines_truncated: user_block_completed
                                        .num_output_lines_truncated,
                                    command: user_block_completed.command.clone(),
                                    duration: self
                                        .block_duration(&user_block_completed.serialized_block)
                                        .unwrap_or_default(),
                                    exit_code: user_block_completed.serialized_block.exit_code,
                                    terminal_session_id: user_block_completed
                                        .serialized_block
                                        .session_id,
                                },
                                ctx
                            );
                        }
                    }
                }
                let active_session_id = self.active_block_session_id();
                if let Some(block_id) = self
                    .warpify_state
                    .get_completed_warpify_session_id(active_session_id, ctx)
                {
                    self.remove_ssh_block_by_id(block_id);
                }

                self.dismiss_warpify_banner(
                    &RememberForWarpification::DoNotRememberSubshellCommand,
                    ctx,
                );

                // Emit PendingCommandCompleted when a pending command's block
                // finishes (e.g. tab config setup commands like `git worktree add`).
                if self.awaiting_pending_command_completion {
                    self.awaiting_pending_command_completion = false;
                    ctx.emit(Event::PendingCommandCompleted);
                }

                // For the case when the user uses session configuration with a
                // command list, we execute the command after a delay.
                // The delay is necessary because the shell needs a tiny bit of
                // extra time after the last precmd function is finished.
                // Additionally, it's possible for hooks to install themselves after the warp
                // precmd. For example, `fig_precmd` does this.
                if self.is_login_shell_bootstrapped {
                    let _ = ctx.spawn(
                        async move {
                            warpui::r#async::Timer::after(EXECUTE_PENDING_COMMAND_DELAY).await;
                        },
                        Self::execute_pending_command,
                    );
                }

                // When a block completes, we need to update the prompt for the next
                // active block. We specifically want to avoid doing this for in-band
                // commands because otherwise we'll create a loop if updating the prompt
                // involves running an in-band command. Similarly, we want to ensure
                // that the shell has been bootstrapped. Since we're in the BlockCompleted
                // event, that also implies we would have received the first precmd
                // so we know that the active block has valid metadata.
                if !matches!(block_type, BlockType::InBandCommand)
                    && self
                        .model
                        .lock()
                        .block_list()
                        .is_bootstrapping_precmd_done()
                {
                    self.refresh_warp_prompt(ctx);
                }

                if let BlockType::User(block_completed) = block_type {
                    if let Some(block_duration) =
                        self.block_duration(&block_completed.serialized_block)
                    {
                        self.maybe_send_block_completed_notification(
                            block_completed,
                            block_duration,
                            ctx,
                        );
                    }

                    self.maybe_generate_command_suggestions(block_completed, ctx);

                    if self.can_suggest_alias_expansion(ctx) {
                        self.maybe_suggest_alias_expansion(block_completed, ctx);
                    }

                    self.maybe_suggest_open_in_warp(block_completed, ctx);

                    let terminal_view_state = {
                        let model = self.model.lock();
                        match model.block_list().last_non_hidden_block() {
                            Some(block) if block.has_failed() => TerminalViewState::Errored,
                            _ => TerminalViewState::Normal,
                        }
                    };
                    self.did_notify_long_running = false;
                    self.set_current_state(terminal_view_state, ctx);

                    if let (
                        Some(active_session_id),
                        exit_code,
                        Some(start_ts),
                        Some(completed_ts),
                        Some(model_event_sender),
                    ) = (
                        self.active_block_session_id(),
                        block_completed.serialized_block.as_ref().exit_code,
                        block_completed.serialized_block.as_ref().start_ts,
                        block_completed.serialized_block.as_ref().completed_ts,
                        &self.model_event_sender,
                    ) {
                        History::handle(ctx).update(ctx, move |history, _ctx| {
                            history.mark_command_as_finished(
                                active_session_id,
                                start_ts,
                                completed_ts,
                                exit_code,
                            );
                        });

                        let sender_clone = model_event_sender.clone();
                        let update_finished_command_event =
                            persistence::ModelEvent::UpdateFinishedCommand {
                                metadata: FinishedCommandMetadata {
                                    exit_code,
                                    start_ts,
                                    completed_ts,
                                    session_id: active_session_id,
                                },
                            };
                        let _ = ctx.spawn(
                            async move {
                                // Sending over a sync sender can block the current thread, so we do this async.
                                sender_clone.send(update_finished_command_event)
                            },
                            move |_, res, _| {
                                if let Err(err) = res {
                                    log::error!(
                                        "Error sending UpdateFinishedCommand event: {err:?}"
                                    );
                                }
                            },
                        );
                    }

                    #[cfg(not(target_family = "wasm"))]
                    crate::system::SystemInfo::handle(ctx).update(ctx, |system_info, _ctx| {
                        system_info.handle_block_created();
                    });

                    // Emit the event to the parent view. This will save the block to sqlite if
                    // session restoration is enabled.
                    ctx.emit(Event::BlockCompleted {
                        block: block_completed.serialized_block.clone(),
                        is_local: !self.is_block_considered_remote(
                            block_completed.serialized_block.session_id,
                            Some(&block_completed.command),
                            ctx,
                        ),
                    });
                } else if let BlockType::Background(serialized_block) = block_type {
                    // Because background output blocks are before the active block, they need to be saved
                    // via a BlockCompleted event but don't affect focus or input.
                    ctx.emit(Event::BlockCompleted {
                        block: serialized_block.clone(),
                        is_local: !self.is_block_considered_remote(
                            serialized_block.session_id,
                            None,
                            ctx,
                        ),
                    });
                } else if let BlockType::BootstrapVisible(serialized_block) = block_type {
                    // Re-compute the focus after the visible bootstrap block has completed.
                    self.redetermine_terminal_focus(ctx);
                    ctx.emit(Event::BlockCompleted {
                        block: serialized_block.clone(),
                        is_local: !self.is_block_considered_remote(
                            serialized_block.session_id,
                            None,
                            ctx,
                        ),
                    });
                }

                self.input.update(ctx, |input, ctx| {
                    input.handle_after_block_completed_event(block_type.clone(), ctx);
                });
            }
            ModelEvent::BackgroundBlockStarted => {
                // For now, this event is only used for telemetry. It may also
                // be useful to request attention if the user's session starts
                //receiving background output, or to auto-scroll it.
                send_telemetry_from_ctx!(TelemetryEvent::BackgroundBlockStarted, ctx);
            }
            ModelEvent::PreInteractiveSSHSession => {}
            ModelEvent::SSH(remote_shell) => {
                if let Some(shell) = ShellType::from_name(remote_shell) {
                    if shell.is_fully_supported_remotely() {
                        // Start a bootstrap timer for the SSH session, so we can log when the session
                        // takes too long to initialize
                        self.start_bootstrap_timer(BOOTSTRAP_FAILED_DURATION, ctx);
                    }
                }
                send_telemetry_from_ctx!(
                    TelemetryEvent::SSHBootstrapAttempt(remote_shell.clone()),
                    ctx
                );
            }
            ModelEvent::SSHControlMasterError => {
                self.handle_control_master_error(ctx);
            }
            ModelEvent::BlockMetadataReceived(block_metadata_received_event) => {
                let block_metadata = &block_metadata_received_event.block_metadata;

                // In-band commands don't change the CWD, git state, or session
                // metadata. Skip the expensive processing (git repo detection,
                // directory indexing, re-renders) to avoid an infinite loop where
                // a re-render triggers completions which fire another in-band
                // command. See also the complementary guard in
                // Input::set_active_block_metadata.
                if block_metadata_received_event.is_after_in_band_command {
                    self.active_block_metadata = Some(block_metadata.clone());
                    self.input.update(ctx, |view, ctx| {
                        view.set_active_block_metadata(
                            block_metadata.clone(),
                            true, // is_after_in_band_command
                            ctx,
                        );
                    });
                    return;
                }

                if let Some(prev_block_metadata) = self.active_block_metadata.take() {
                    // Only send event to save app state when the block is post bootstrap
                    // and working directory has changed.
                    if prev_block_metadata.current_working_directory()
                        != block_metadata.current_working_directory()
                        && block_metadata_received_event.is_done_bootstrapping
                    {
                        ctx.emit(Event::AppStateChanged);
                    }

                    // Update the shell launch data for the active session.
                    if prev_block_metadata.session_id() != block_metadata.session_id()
                        && block_metadata_received_event.is_done_bootstrapping
                    {
                        let shell_launch_data = self.shell_launch_data_if_local(ctx);
                        self.on_active_shell_launch_data_updated(shell_launch_data, ctx);
                    }

                    // Check if the block is done bootstrapping and the directory is set.
                    #[cfg(feature = "local_fs")]
                    if let Some(active_directory) = block_metadata_received_event
                        .block_metadata
                        .current_working_directory()
                    {
                        // Check if we need to index the directory
                        if block_metadata_received_event.is_done_bootstrapping {
                            #[cfg(feature = "local_fs")]
                            {
                                // Convert the shell-native CWD (e.g. "/c/Users/..." for
                                // Git Bash/MSYS2) to a Windows-native path before passing
                                // it to repo detection, which requires an OS-native path.
                                let native_directory = block_metadata_received_event
                                    .block_metadata
                                    .session_id()
                                    .and_then(|session_id| {
                                        self.sessions.as_ref(ctx).get(session_id)
                                    })
                                    .and_then(|session| {
                                        session.launch_data().and_then(|data| {
                                            data.maybe_convert_absolute_path(active_directory)
                                        })
                                    })
                                    .map(|path| path.to_string_lossy().into_owned());
                                let directory_for_detection =
                                    native_directory.as_deref().unwrap_or(active_directory);

                                let fut = DetectedRepositories::handle(ctx).update(
                                    ctx,
                                    |updater, ctx| {
                                        updater.detect_possible_git_repo(
                                            directory_for_detection,
                                            RepoDetectionSource::TerminalNavigation,
                                            ctx,
                                        )
                                    },
                                );

                                ctx.spawn(fut, move |me, repo_path_opt, ctx| {
                                    let old_repo_path = me.current_repo_path.clone();
                                    // Update the current repo path
                                    me.current_repo_path = repo_path_opt.clone();

                                    // Notify the pane group that the detected repo
                                    // changed so the code review panel can
                                    // (re-)initialize with the correct context.
                                    if old_repo_path != me.current_repo_path {
                                        ctx.emit(Event::Pane(PaneEvent::RepoChanged));
                                    }

                                    let callbacks =
                                        me.block_completed_callbacks.drain(..).collect_vec();
                                    for callback in callbacks {
                                        callback(me, ctx);
                                    }

                                    let Some(active_directory) =
                                        me.active_session_path_if_local(ctx)
                                    else {
                                        me.clear_git_repo_status(ctx);
                                        return;
                                    };

                                    if let Some(repo_path) = &repo_path_opt {
                                        let Ok(active_directory) =
                                            repo_metadata::CanonicalizedPath::try_from(
                                                active_directory,
                                            )
                                        else {
                                            return;
                                        };

                                        // Make sure the repo path is still an ancestor of the active directory.
                                        let is_ancestor = active_directory
                                            .as_path_buf()
                                            .ancestors()
                                            .any(|ancestor| ancestor == repo_path.as_path());
                                        if !is_ancestor {
                                            return;
                                        }

                                        // Subscribe to GitRepoStatusModel if the repo changed
                                        // and git status updates are needed.
                                        if old_repo_path.as_ref() != Some(repo_path) {
                                            // Drop old handle (unsubscribes automatically).
                                            me.git_repo_status = None;
                                            me.update_git_status_subscription(ctx);
                                        }

                                        // Notify chips of the new repo path.
                                        me.input.update(ctx, |input, ctx| {
                                            input.update_repo_path(Some(repo_path.clone()), ctx);
                                        });
                                    } else {
                                        me.clear_git_repo_status(ctx);
                                        ctx.notify();
                                    }
                                });
                            }
                        }
                    }
                }

                self.active_block_metadata = Some(block_metadata.clone());

                if let Some(session) = block_metadata
                    .session_id()
                    .and_then(|id| self.sessions.as_ref(ctx).get(id))
                {
                    let shell_host = ShellHost::from_session(session.as_ref());
                    self.model
                        .lock()
                        .block_list_mut()
                        .set_active_shell_host(shell_host);
                }

                self.input.update(ctx, |view, ctx| {
                    view.set_active_block_metadata(
                        block_metadata.clone(),
                        block_metadata_received_event.is_after_in_band_command,
                        ctx,
                    );
                    // Now that we've received the metadata for the active block, redraw the
                    // prompt area so it's up to date.
                    ctx.notify();
                });
            }
            ModelEvent::TerminalModeSwapped(mode) => {
                #[cfg(feature = "local_tty")]
                {
                    let active_command = self
                        .model
                        .lock()
                        .block_list()
                        .active_block()
                        .top_level_command(self.sessions.as_ref(ctx));
                    if FeatureFlag::RemoveAltScreenPadding.is_enabled()
                        // If we don't know what the top-level command is,
                        // we should still perform the redundant resize.
                        && active_command.is_none_or(|cmd| {
                            !ALT_SCREEN_APPS_THAT_MUST_MATCH_BLOCKLIST_PADDING
                                .contains(cmd.as_str())
                        })
                    {
                        // Since the alt-screen and blocklist have different sizes,
                        // let's make sure to refresh the winsize when switching
                        // back and forth between these modes.
                        self.refresh_size(ctx);

                        if matches!(mode, TerminalMode::AltScreen)
                            && matches!(
                                *TerminalSettings::as_ref(ctx).alt_screen_padding,
                                AltScreenPaddingMode::Custom { .. }
                            )
                        {
                            // Redundantly send resizes in case the alt-screens
                            // resize handler was not registered in time.
                            self.resize_alt_screen_redundantly(ctx);
                        }
                    }
                }

                let existing_find_options = match mode {
                    TerminalMode::AltScreen => self
                        .find_model
                        .as_ref(ctx)
                        .block_list_find_run()
                        .map(|run| run.options()),
                    TerminalMode::BlockList => self
                        .find_model
                        .as_ref(ctx)
                        .alt_screen_find_run()
                        .map(|run| run.options()),
                }
                .cloned();
                if let Some(FindOptions {
                    query: Some(query),
                    is_regex_enabled,
                    is_case_sensitive,
                    ..
                }) = existing_find_options
                {
                    // If there was an active find in the old mode, preserve and re-run the same
                    // query in the new mode.
                    self.find_model.update(ctx, |find_model, ctx| {
                        find_model.run_find(
                            FindOptions {
                                query: Some(query),
                                is_regex_enabled,
                                is_case_sensitive,
                                ..Default::default()
                            },
                            ctx,
                        );
                    });
                }

                self.input.update(ctx, |_, ctx| {
                    ctx.emit(InputEvent::InputStateChanged(match mode {
                        TerminalMode::AltScreen => InputState::Disabled,
                        TerminalMode::BlockList => InputState::Enabled,
                    }));
                });

                // Close the find bar across the screen transition.
                // We don't want to change focus unnecessarily, e.g. when
                // using synced inputs and exiting `vim`.
                if self.find_model.as_ref(ctx).is_find_bar_open() {
                    self.close_find_bar(ctx);
                    self.redetermine_global_focus(ctx);
                }
            }
            ModelEvent::TmuxControlModeReady { .. } => {
                self.trigger_subshell_bootstrap(None, false, ctx);
            }
            ModelEvent::DetectedEndOfSshLogin(check_type) => {
                self.handle_detected_end_of_ssh_login(check_type, ctx);
            }
            ModelEvent::RemoteWarpificationIsUnavailable(reason) => {
                self.handle_remote_warpification_is_unavailable(reason.clone(), ctx);
            }
            ModelEvent::SshTmuxInstaller(tmux_installation) => {
                self.warpify_state
                    .set_tmux_installation_state(*tmux_installation);
            }
            ModelEvent::TmuxInstallFailed { line, command } => {
                let system_details = self
                    .warpify_state
                    .ssh_block_state()
                    .and_then(|s| s.get_system_details(ctx));
                self.warpify_state.abort_ssh_warpify_timeout();
                self.add_ssh_error_block(
                    WarpificationUnavailableReason::TmuxInstallFailed {
                        system_details,
                        line: Some(line.to_string()),
                        command: Some(command.to_string()),
                    },
                    ctx,
                );
            }
            ModelEvent::ExecutedInBandCommand(event) => {
                // TODO(vorporeal): Figure out a way to not need the terminal view involved
                // in this flow.
                let active_session_id = self.active_block_session_id();
                if let Some(active_session_id) = active_session_id {
                    self.sessions.update(ctx, |sessions, _ctx| {
                        sessions.handle_executed_command_event(active_session_id, event.clone());
                    });
                }
            }
            ModelEvent::InitSubshell(event) => {
                let shell_type = event.shell_type;
                self.trigger_subshell_bootstrap(Some(shell_type), false, ctx);
            }
            ModelEvent::InitSsh(event) => {
                let shell_type = event.shell_type;
                let uname = event.uname.as_ref().unwrap_or(&String::default()).clone();
                self.continue_warpify_ssh_session(&uname, shell_type, ctx);
            }
            ModelEvent::SourcedRcFileInSubshell(event) => {
                send_telemetry_from_ctx!(TelemetryEvent::ReceivedSubshellRcFileDcs, ctx);
                let shell_type = event.shell_type;
                let uname = event.uname.clone();
                let disable_tmux = event.tmux == Some(false);

                ctx.spawn(
                    async {
                        warpui::r#async::Timer::after(*TRIGGER_RC_FILE_SUBSHELL_BOOTSTRAP_DELAY)
                            .await
                    },
                    move |me, _, ctx| {
                        let uname = uname.to_owned().unwrap_or_default();
                        let (is_ssh, is_tmux_control_mode_active) = {
                            let lock = me.model.lock();
                            (lock.is_ssh_block(), lock.tmux_control_mode_active())
                        };
                        // To simplify the implementation, we do not support warpifying while SSH-warpified.
                        if is_tmux_control_mode_active {
                            return;
                        }
                        if is_ssh && !disable_tmux {
                            me.continue_warpify_ssh_session(&uname, shell_type, ctx);
                        } else {
                            me.trigger_subshell_bootstrap(Some(shell_type), true, ctx);
                        }
                    },
                );
            }
            ModelEvent::PromptUpdated => {
                self.input.update(ctx, |input, ctx| {
                    input.notify_and_notify_children(ctx);
                });
            }
            ModelEvent::HonorPS1OutOfSync => {}
            ModelEvent::Typeahead => {
                self.handle_typeahead_event(ctx);
            }
            ModelEvent::Handler(AnsiHandlerEvent::InitShell {
                pending_session_info,
            }) => {
                // The remote confirmed a subshell bootstrap is starting. Hide the
                // original long-running block now so the user doesn't see the
                // bootstrap payload echoed into it.
                if pending_session_info.subshell_info.is_some() {
                    let show_debug_block = BlockVisibilitySettings::as_ref(ctx)
                        .should_show_ssh_block
                        .value();
                    if !show_debug_block {
                        self.update_long_running_ssh_block_with_lock(|block| block.hide());
                    }
                }
            }
            ModelEvent::Handler(_) => {}
            ModelEvent::FinishUpdate(data) => {
                let AutoupdateStage::UpdateReady {
                    update_id: expected_update_id,
                    ..
                } = get_update_state(ctx)
                else {
                    log::warn!(
                        "Got a FinishUpdate event without AutoupdateState being UpdateReady!"
                    );
                    return;
                };
                if expected_update_id == data.update_id {
                    // Terminate this shell session so that it doesn't come
                    // back when we restore sessions after the relaunch.
                    self.shutdown_pty(ctx);
                    autoupdate::initiate_relaunch_for_update(ctx);
                } else {
                    log::warn!("Got a FinishUpdate event with non-matching update id!");
                }
            }
            ModelEvent::SelectedTextChanged => {
                ctx.emit(Event::SelectedTextChanged);
            }
            ModelEvent::ShellSpawned(shell_type) => {
                ctx.emit(Event::ShellSpawned(*shell_type));
                ctx.notify();
            }
            ModelEvent::CompletionsFinished(_data) => {}
            ModelEvent::SendCompletionsPrompt => {}
            ModelEvent::ImageReceived {
                image_id,
                image_data,
                image_protocol,
            } => {
                AssetCache::handle(ctx).update(ctx, |asset_cache, ctx| {
                    asset_cache.insert_raw_asset_bytes::<ImageType>(
                        image_id.to_string(),
                        &image_data[..],
                        ctx,
                    );
                });
                ctx.notify();
                send_telemetry_from_ctx!(
                    TelemetryEvent::ImageReceived {
                        image_protocol: *image_protocol
                    },
                    ctx
                );
            }
            ModelEvent::BootstrapPrecmdDone => {
                self.execute_pending_command((), ctx);
            }
            ModelEvent::PluggableNotification { title, body } => {
                // Intercept structured CLI agent notifications (e.g. from Claude Code plugin).
                // The listener's own subscription handles subsequent events; we just
                // suppress the raw JSON from becoming a toast/desktop notification.
                if title.as_deref() == Some(CLI_AGENT_NOTIFICATION_SENTINEL) {
                    self.handle_cli_agent_notification(title.as_deref(), body, ctx);
                    return;
                }

                // 如果当前 agent 已有监听器，OSC 9 通知由 agent 专属 handler 处理。
                if title.is_none() {
                    let has_osc9_listener = CLIAgentSessionsModel::as_ref(ctx)
                        .session(self.view_id)
                        .is_some_and(|s| {
                            matches!(s.agent, CLIAgent::Codex | CLIAgent::DeepSeek)
                                && s.listener.is_some()
                        });
                    if has_osc9_listener {
                        return;
                    }
                }

                // Skip notifications with XML-like content (e.g. <task-notification>
                // from Claude Code hooks) – these are internal and should not be shown
                // as toasts or desktop notifications.
                let is_xml_notification = body.trim_start().starts_with('<');
                if is_xml_notification {
                    return;
                }

                if self.is_navigated_away_from_window(ctx) {
                    let notification_title =
                        title.clone().unwrap_or_else(|| "Notification".to_string());
                    let notification = BlockNotification {
                        title: notification_title,
                        body: body.clone(),
                    };
                    ctx.emit(Event::SendNotification(notification));
                } else {
                    ctx.emit(Event::PluggableNotification {
                        title: title.clone(),
                        body: body.clone(),
                    });
                }
            }
            ModelEvent::ExitShell { session_id } => {
                // Drop the remote server client for this session before the
                // user's outer ssh tunnel starts closing. The last
                // `Arc<RemoteServerClient>` carries an owned `Child` for the
                // `ssh … remote-server-proxy` subprocess; dropping it kills
                // that child via `kill_on_drop`, which closes the
                // multiplexed channel on the ControlMaster so the foreground
                // ssh can exit cleanly instead of hanging.
                #[cfg(not(target_family = "wasm"))]
                if FeatureFlag::SshRemoteServer.is_enabled() {
                    use crate::remote_server::manager::RemoteServerManager;
                    RemoteServerManager::handle(ctx).update(
                        ctx,
                        |mgr: &mut RemoteServerManager, ctx| {
                            mgr.deregister_session(*session_id, ctx);
                        },
                    );
                }
                // The remote-server manager only exists on non-wasm targets,
                // so this handler is a no-op on wasm.
                #[cfg(target_family = "wasm")]
                let _ = session_id;
            }
            // Handled by RemoteServerController via model subscription.
            ModelEvent::SshInitShell { .. } => {}
            ModelEvent::RemoteServerBlockRequested { session_id } => {
                self.show_ssh_remote_server_choice_block(*session_id, ctx);
            }
        }
    }

    /// Handles an OSC 777 event with the `warp://cli-agent` sentinel title.
    /// On `session_start`, creates a `CLIAgentSessionListener` that subscribes
    /// to subsequent events from this terminal's PTY.
    pub(super) fn handle_cli_agent_notification(
        &mut self,
        title: Option<&str>,
        body: &str,
        ctx: &mut ViewContext<Self>,
    ) {
        let Some(notification) = parse_event(title, body) else {
            return;
        };

        if !is_agent_supported(&notification.agent) {
            return;
        }
        self.register_cli_agent_listener_from_event(&notification, ctx);

        CLIAgentSessionsModel::handle(ctx).update(ctx, |sessions_model, ctx| {
            sessions_model.update_from_event(self.view_id, &notification, ctx);
        });

        if notification.event == CLIAgentEventType::SessionStart {
            send_telemetry_from_ctx!(
                TelemetryEvent::CLIAgentPluginDetected {
                    cli_agent: notification.agent.into(),
                },
                ctx
            );
        }
    }

    pub(super) fn register_cli_agent_listener_from_event(
        &mut self,
        notification: &CLIAgentEvent,
        ctx: &mut ViewContext<Self>,
    ) -> bool {
        if !is_agent_supported(&notification.agent) {
            return false;
        }
        let has_listener = CLIAgentSessionsModel::as_ref(ctx)
            .session(self.view_id)
            .is_some_and(|s| s.listener.is_some());
        if has_listener {
            return false;
        }

        let model_events_handle = self.model_events_handle.clone();
        let view_id = self.view_id;
        let agent = notification.agent;
        let listener = ctx.add_model(|ctx| {
            CLIAgentSessionListener::new(view_id, agent, &model_events_handle, ctx)
        });
        let remote_host = self.active_session_remote_host(ctx);
        let should_auto_toggle_input = false;
        // Seed context from the event that caused registration before the
        // listener subscribes to future events.
        CLIAgentSessionsModel::handle(ctx).update(ctx, |sessions_model, ctx| {
            sessions_model.register_listener(
                view_id,
                agent,
                notification.cwd.clone(),
                notification.project.clone(),
                notification.session_id.clone(),
                notification.payload.plugin_version.clone(),
                remote_host,
                should_auto_toggle_input,
                listener,
                ctx,
            );
        });
        true
    }

    /// Creates and registers a listener for flows without a `SessionStart` event.
    pub(super) fn register_cli_agent_listener_without_session_start_event(
        &mut self,
        agent: CLIAgent,
        ctx: &mut ViewContext<Self>,
    ) {
        // No SessionStart event in this path (mid-session install/update).
        // Assume the just-installed plugin meets the minimum version for this agent
        // so the update chip doesn't flash before the user runs /reload-plugins.
        #[cfg(not(target_family = "wasm"))]
        let plugin_version =
            plugin_manager_for(agent).map(|m| m.minimum_plugin_version().to_owned());
        #[cfg(target_family = "wasm")]
        let plugin_version = None;
        let notification = CLIAgentEvent {
            v: 1,
            agent,
            event: CLIAgentEventType::SessionStart,
            session_id: None,
            cwd: None,
            project: None,
            payload: CLIAgentEventPayload {
                plugin_version,
                ..Default::default()
            },
        };
        self.register_cli_agent_listener_from_event(&notification, ctx);
    }

    /// Handles CLI agent session status changes from the singleton model.
    /// Sends a desktop notification when a CLI agent reaches a completed state
    /// (blocked or succeeded) and the user is in a different window.
    /// Also handles auto-show/hide of CLI agent rich input based on the
    /// `auto_toggle_rich_input` setting: closes rich input when blocked
    /// (agent requires keyboard interaction) and opens it when the agent resumes.
    pub(super) fn handle_cli_agent_sessions_event(
        &mut self,
        event: &CLIAgentSessionsModelEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            CLIAgentSessionsModelEvent::Started {
                terminal_view_id, ..
            } if *terminal_view_id == self.view_id => {
                if FeatureFlag::TrimTrailingBlankLines.is_enabled() {
                    self.model
                        .lock()
                        .block_list_mut()
                        .active_block_mut()
                        .set_trim_trailing_blank_rows(true);
                }
            }
            CLIAgentSessionsModelEvent::Ended {
                terminal_view_id, ..
            } if *terminal_view_id == self.view_id => {
                if FeatureFlag::TrimTrailingBlankLines.is_enabled() {
                    self.model
                        .lock()
                        .block_list_mut()
                        .active_block_mut()
                        .set_trim_trailing_blank_rows(false);
                }
            }
            _ => {}
        }
        if event.terminal_view_id() == self.view_id
            && matches!(
                event,
                CLIAgentSessionsModelEvent::Started { .. }
                    | CLIAgentSessionsModelEvent::StatusChanged { .. }
                    | CLIAgentSessionsModelEvent::SessionUpdated { .. }
                    | CLIAgentSessionsModelEvent::Ended { .. }
            )
        {
            self.update_pane_configuration(ctx);
            ctx.notify();
        }

        let CLIAgentSessionsModelEvent::StatusChanged {
            terminal_view_id,
            agent,
            status,
            session_context,
        } = event
        else {
            return;
        };

        if *terminal_view_id != self.view_id {
            return;
        }

        // Desktop notifications for CLI agents use the user's notification settings
        // directly. CLI agent notifications are explicit agent lifecycle events,
        // so they should still notify when Zap is focused.
        if matches!(status, CLIAgentSessionStatus::InProgress) {
            return;
        }

        let title = session_context
            .query
            .as_deref()
            .filter(|q| !q.is_empty())
            .or(session_context.summary.as_deref().filter(|s| !s.is_empty()))
            .unwrap_or(agent.command_prefix())
            .to_owned();
        let description = if let CLIAgentSessionStatus::Blocked { message } = status {
            message.clone().unwrap_or_default()
        } else {
            session_context.response.clone().unwrap_or_default()
        };

        let trigger = if matches!(status, CLIAgentSessionStatus::Blocked { .. }) {
            NotificationsTrigger::NeedsAttention
        } else {
            NotificationsTrigger::AgentTaskCompleted(true)
        };
        self.send_agent_desktop_notification_or_show_banner(
            trigger,
            title,
            description,
            Some(NotificationAgentVariant::CLIAgent((*agent).into())),
            ctx,
        );
    }

    /// Handles the initialization of a session within this terminal pane.
    ///
    /// This does not indicate that the session has bootstrapped, but only
    /// that we're aware of the beginning of a session that we will attempt
    /// to bootstrap.
    pub(super) fn handle_session_initialized(&self, ctx: &mut ViewContext<Self>) {
        // Make sure we re-render the input so we're displaying an appropriate
        // prompt.
        self.input.update(ctx, |_, ctx| {
            ctx.notify();
        });
    }

    /// Handles a session in this terminal pane completing the bootstrapping
    /// process.
    pub(super) fn handle_session_bootstrapped(
        &mut self,
        bootstrap_event: SessionBootstrappedEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        let session_id = bootstrap_event.session_id;
        let Some(session) = self.sessions.as_ref(ctx).get(session_id) else {
            log::error!(
                "Could not find session {session_id:?} in sessions model after \
                         being notified that the session had bootstrapped!"
            );
            return;
        };

        // Ensure that the new session's working directory and environment are persisted.
        ctx.dispatch_global_action("workspace:save_app", ());

        self.update_incompatible_configuration_banner(session.shell().plugins(), ctx);

        if let Some(subshell_info) = session.subshell_info() {
            self.warpify_state
                .add_subshell_separator(subshell_info, self.model.clone(), ctx);
        }

        self.is_login_shell_bootstrapped = true;
        self.hide_slow_bootstrap_banner(ctx);

        let _is_subshell_or_ssh = session.is_subshell_or_ssh();

        // Make sure we decorate any text that is already in the input.  We
        // need to make sure external commands have finished loading before
        // doing the decoration to ensure we don't erroneously apply error
        // underlines to valid commands.
        let input = self.input().clone();
        ctx.spawn(
            async move { session.load_external_commands().await },
            move |me, _, ctx| {
                input.update(ctx, |input, ctx| {
                    input.run_input_background_jobs(
                        InputBackgroundJobOptions::default().with_command_decoration(),
                        ctx,
                    );
                });
                me.refresh_warp_prompt(ctx);
            },
        );

        // If we were waiting for a successful warpification, it's come. Stop the timeout.
        self.warpify_state.abort_ssh_warpify_timeout();

        if bootstrap_event.subshell_info.is_some() {
            self.add_bootstrap_success_block(bootstrap_event, ctx);
        }
        self.any_session_contains_restored_remote_blocks = self.contains_restored_remote_blocks();
        self.any_session_contains_remote_blocks |= self.active_block_is_considered_remote(ctx);

        // At the end of bootstrapping, set the title to the title of
        // the selected conversation. If there is no selected conversation,
        // the title will default to the regular terminal title.
        self.update_pane_configuration(ctx);

        self.ignore_next_set_title_event = true;

        self.refresh_warp_prompt(ctx);
        ctx.emit(Event::SessionBootstrapped);
    }

    pub(super) fn handle_input_event(&mut self, event: &InputEvent, ctx: &mut ViewContext<Self>) {
        match event {
            InputEvent::PageUp => self.page_up(ctx),
            InputEvent::PageDown => self.page_down(ctx),
            InputEvent::ExecuteCommand(event) => {
                self.update_scroll_position_locking(
                    ScrollPositionUpdate::AfterCommandExecutionStarted,
                    ctx,
                );
                if let Some(active_session) = self
                    .active_block_session_id()
                    .and_then(|session_id| self.sessions.as_ref(ctx).get(session_id))
                {
                    active_session.cancel_active_commands();
                }

                // Don't steal focus from other parts of the app.
                if ctx.is_self_or_child_focused() {
                    self.focus_terminal(ctx);
                }

                ctx.emit(Event::ExecuteCommand(event.as_ref().clone()));
            }
            InputEvent::ClearSelectedBlock => self.clear_selected_blocks(ctx),
            InputEvent::SelectRecentBlocks { count } => self.select_most_recent_blocks(*count, ctx),
            InputEvent::Copy => self.copy(ctx),
            InputEvent::UnhandledModifierKeyOnEditor(keystroke) => {
                send_telemetry_from_ctx!(
                    TelemetryEvent::EditorUnhandledModifierKey(keystroke.as_ref().to_owned()),
                    ctx
                );
            }
            InputEvent::ClearSelectionsWhenShellMode => self.clear_selections_when_shell_mode(ctx),
            InputEvent::AutosuggestionAccepted => {
                // TODO(suraj): maybe pass down the autosuggestion type and send
                // the telemetry deeper so we don't have to guesstimate the state
                if let Some(most_recent_command_correction) =
                    self.most_recent_command_correction.as_ref()
                {
                    let buffer_text = self.input.as_ref(ctx).buffer_text(ctx);
                    if buffer_text == most_recent_command_correction.command {
                        send_telemetry_from_ctx!(
                            TelemetryEvent::CommandCorrection {
                                event: CommandCorrectionEvent::Accepted {
                                    via: CommandCorrectionAcceptedType::Autosuggestion,
                                    rule: most_recent_command_correction.rule_applied.to_str(),
                                }
                            },
                            ctx
                        );
                    }
                }
                ctx.notify()
            }
            InputEvent::Escape => ctx.emit(Event::Escape),
            InputEvent::InputStateChanged(_) => {}
            InputEvent::InputEmptyStateChanged { .. } => {}
            InputEvent::SyncInput(input) => {
                if !SyncedInputState::as_ref(ctx).is_syncing_any_inputs(ctx.window_id()) {
                    return;
                }

                match input {
                    SyncInputType::InputEditorContentsChanged { contents, .. } => {
                        ctx.emit(Event::SyncInput(SyncEvent {
                            source_view_id: self.view_id,
                            data: SyncInputType::InputEditorContentsChanged {
                                contents: contents.clone(),
                            },
                        }));
                    }
                    SyncInputType::RanCommand => {
                        ctx.emit(Event::SyncInput(SyncEvent {
                            source_view_id: self.view_id,
                            data: SyncInputType::RanCommand,
                        }));
                    }
                    // Terminal Inputs should only be sending
                    // InputEditorContentsChanged and RanCommand events.
                    _ => (),
                }
            }
            InputEvent::ShowCommandSearch(options) => {
                ctx.emit(Event::ShowCommandSearch(options.clone()));
            }
            InputEvent::CtrlD => {
                ctx.emit(Event::CtrlD);
            }
            InputEvent::CtrlC { cleared_buffer_len } => {
                self.handle_ctrl_c_input_event(*cleared_buffer_len, ctx);
            }
            InputEvent::EmacsBindingUsed => {
                if OperatingSystem::get().is_linux() && self.should_show_emacs_bindings_banner(ctx)
                {
                    self.show_emacs_bindings_banner(ctx);
                }
            }
            InputEvent::InputFocusedFromMiddleClick => {
                self.focus_input_box(ctx);
            }
            InputEvent::EditorFocused => {
                ctx.dispatch_typed_action(&PaneGroupAction::HandleFocusChange);
                ctx.notify();
            }
            InputEvent::OpenSettings(section) => {
                ctx.emit(Event::OpenSettings(*section));
            }
            #[cfg(feature = "local_fs")]
            InputEvent::OpenCodeInWarp { source, layout } => {
                ctx.emit(Event::OpenCodeInWarp {
                    source: source.clone(),
                    layout: *layout,
                });
            }
            InputEvent::OpenCodeReviewPane => {
                ctx.emit(Event::OpenCodeReviewPane(CodeReviewPanelArg {
                    terminal_view: self.view_handle.clone(),
                    entrypoint: CodeReviewPaneEntrypoint::GitDiffChip,
                    focus_new_pane: true,
                    cli_agent: None,
                    repo_path: self.current_repo_path.clone(),
                }));
            }
            InputEvent::OpenFilesPalette { source } => {
                ctx.emit(Event::OpenFilesPalette { source: *source })
            }
            InputEvent::ShowToast { message, flavor } => {
                ctx.emit(Event::ShowToast {
                    message: message.clone(),
                    flavor: *flavor,
                });
            }
            InputEvent::RegisterPluginListener(agent) => {
                self.register_cli_agent_listener_without_session_start_event(*agent, ctx);
            }
            #[cfg(not(target_family = "wasm"))]
            InputEvent::OpenPluginInstructionsPane(agent, kind) => {
                ctx.emit(Event::OpenPluginInstructionsPane(*agent, *kind));
            }
        }
    }

    pub(super) fn handle_session_settings_event(
        &mut self,
        evt: &SessionSettingsChangedEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match evt {
            SessionSettingsChangedEvent::HonorPS1 { .. } => {
                let session = self
                    .active_block_session_id()
                    .and_then(|session_id| self.sessions.as_ref(ctx).get(session_id));

                if let Some(session) = session {
                    self.update_incompatible_configuration_banner(session.shell().plugins(), ctx)
                }

                // honor_ps1 affects whether the Zap prompt is active, which
                // determines if we need git status updates.
                self.update_git_status_subscription(ctx);
            }
            _ => {}
        }
    }
}
