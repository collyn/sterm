//! Writing user input to the PTY.

use super::*;

impl TerminalView {
    /// Shuts down the pty and event loop, terminating the shell process.
    /// Also marks this view as manually shut down for telemetry attribution.
    pub fn shutdown_pty(&mut self, ctx: &mut ViewContext<Self>) {
        self.manual_pty_shutdown_requested = true;
        ctx.emit(Event::ShutdownPty);
    }

    pub(super) fn user_write_ctrl_c_to_pty(&mut self, ctx: &mut ViewContext<Self>) {
        self.write_user_bytes_to_pty(vec![escape_sequences::C0::ETX], ctx);
    }

    pub(super) fn handle_ctrl_c_input_event(
        &mut self,
        _cleared_buffer_len: usize,
        ctx: &mut ViewContext<Self>,
    ) {
        self.ctrl_c(ctx);
    }

    /// Windows users expect ctrl-c to copy if there is selected text. Otherwise,
    /// we perform the normal ctrl-c action.
    pub(super) fn ctrl_c(&mut self, ctx: &mut ViewContext<Self>) {
        let (has_block_list_selection, has_alt_screen_selection, is_long_running) = {
            let model = self.model.lock();
            let has_alt_screen_selection = model.alt_screen().selection().is_some();
            let has_block_list_selection = model.block_list().selection().is_some();
            let active_block = model.block_list().active_block();
            let is_long_running = active_block.is_active_and_long_running();
            (
                has_block_list_selection,
                has_alt_screen_selection,
                is_long_running,
            )
        };
        let has_copiable_block_selection = !self.selected_blocks.is_empty();

        self.ctrl_c_internal(
            has_copiable_block_selection,
            has_block_list_selection,
            has_alt_screen_selection,
            is_long_running,
            ctx,
        );

        // We want to focus the input/rich content block if it is active.
        self.redetermine_global_focus(ctx);
        ctx.notify();
    }

    /// Copy if there is a selection. Otherwise, we defer to the normal ctrl-c
    /// behaviour.
    #[cfg(windows)]
    pub(super) fn ctrl_c_internal(
        &mut self,
        has_copiable_block_selection: bool,
        has_block_list_selection: bool,
        has_alt_screen_selection: bool,
        is_long_running: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        if has_block_list_selection {
            self.copy(ctx);
            self.clear_selections_when_shell_mode_without_focusing_input(ctx);
            return;
        } else if has_alt_screen_selection {
            self.copy(ctx);
            self.model.lock().alt_screen_mut().clear_selection();
            return;
        } else if has_copiable_block_selection {
            // If there are blocks selected, we want to copy them but
            // not prevent the normal ctrl-c behaviour.
            self.copy(ctx);
            self.clear_selections_when_shell_mode_without_focusing_input(ctx);
        }

        self.ctrl_c_to_active_block(is_long_running, ctx);
    }

    #[cfg(not(windows))]
    pub(super) fn ctrl_c_internal(
        &mut self,
        has_copiable_block_selection: bool,
        has_block_list_selection: bool,
        has_alt_screen_selection: bool,
        is_long_running: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        if has_block_list_selection || has_copiable_block_selection {
            self.clear_selections_when_shell_mode_without_focusing_input(ctx);
        } else if has_alt_screen_selection {
            self.model.lock().alt_screen_mut().clear_selection();
        }
        self.ctrl_c_to_active_block(is_long_running, ctx);
    }

    pub(super) fn ctrl_c_to_active_block(
        &mut self,
        is_long_running: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        if is_long_running {
            self.user_write_ctrl_c_to_pty(ctx);
        }
    }

    pub(super) fn ctrl_d(&mut self, ctx: &mut ViewContext<Self>) {
        let arc = self.model.clone();
        let mut model = arc.lock();

        // Only write EOT to the PTY if the input box is not visible, which would
        // happen iff there is a long-running block. The one exception is when
        // the PTY is still bootstrapping, in which case the input would be shown
        // but we still want EOT written to the PTY in case there is a program
        // waiting for input during bootstrapping (e.g. omz update).
        if !self.is_input_box_visible(&model, ctx) || !model.block_list().is_bootstrapped() {
            // This is relevant for the case where the user enters CTRL-d while the
            // ssh wrapper command is being run. The EOT character doesn't stop
            // the session immediately, instead it waits until the command passed
            // to it is complete. This means that the SSH wrapper command will
            // still send the InitShell message to the terminal. In order to
            // prevent it from being processed, we keep state and clear it on
            // the next precmd (i.e. when the command completes).
            model.ignore_bootstrapping_messages();

            // Drop the model before writing bytes to the pty, otherwise we
            // get a deadlock.  This model locking is a bit of a mess.
            drop(model);
            self.write_user_bytes_to_pty(&[escape_sequences::C0::EOT][..], ctx);
        }
    }

    pub(super) fn user_input_sequence(&mut self, code: &[u8], ctx: &mut ViewContext<Self>) {
        let sequence = EscCodes::build_escape_sequence(self.model.lock().deref(), code);
        self.control_sequence_on_terminal(&sequence, ctx);
    }

    pub(super) fn control_sequence_on_terminal(
        &mut self,
        bytes: &[u8],
        ctx: &mut ViewContext<Self>,
    ) {
        if self.is_long_running() {
            self.on_ssh_warpification_key_event(Some(SshKeyEvent::from_bytes(bytes)), ctx);
            self.write_user_bytes_to_pty(bytes.to_owned(), ctx);
        } else {
            safe_warn!(
                safe: ("command not long-running. ignoring control seq on terminal."),
                full: ("command not long-running. ignoring control seq on terminal: {:?}", bytes)
            )
        }
    }

    /// Emits an event indicating that this session has an active alt-screen or
    /// long-running and received keyboard input.
    /// Emits if at least one terminal inputs is synced, so receivers of this
    /// event must determine how to process this event.
    /// Also emits an event for shared session viewers to notify the sharer of a write to pty request.
    pub(super) fn emit_non_editor_typed_event(&self, chars: Vec<u8>, ctx: &mut ViewContext<Self>) {
        if SyncedInputState::as_ref(ctx).is_syncing_any_inputs(ctx.window_id()) {
            ctx.emit(Event::SyncInput(SyncEvent {
                source_view_id: self.view_id,
                data: SyncInputType::NonEditorTyped {
                    chars: Arc::new(chars.clone()),
                },
            }));
        }
    }

    /// Receiving the warpui::Event::KeyDown event from a child element.
    /// Generally, this should be control characters rather than printable characters.
    pub(super) fn keydown_on_terminal(&mut self, characters: &str, ctx: &mut ViewContext<Self>) {
        if self.is_long_running() {
            self.on_ssh_warpification_key_event(Some(SshKeyEvent::from_chars(characters)), ctx);
            self.highlighted_link.invalidate();
            self.report_possible_typeahead(characters);
            self.write_user_bytes_to_pty(characters.as_bytes().to_vec(), ctx);
        } else {
            // When it's not a long-running command, we want to clear the selected block
            // and focus the editor. We specifically don't want to insert
            // anything into the input box. Characters that belong there should go through
            // `typed_characters_on_terminal` rather than through here.
            self.clear_selected_blocks(ctx);
            self.clear_selected_text(ctx);

            self.update_scroll_position_locking(ScrollPositionUpdate::AfterKeydownOnTerminal, ctx);
            self.redetermine_global_focus(ctx);
        }
    }

    pub(super) fn should_write_typed_chars_to_pty(&self, ctx: &mut ViewContext<Self>) -> bool {
        // Lock the model once and hold it throughout the function
        let model = self.model.lock();

        // If the active block hasn't started yet, we don't want to write to the pty.
        // Note that we check block started and NOT block.is_long_running(), because
        // the block starts on enter but only becomes long running on receiving Preexec.
        // We want to make sure we capture any input between enter and receiving Preexec.
        if !model.block_list().active_block().started() {
            return false;
        }

        // Make sure we don't write any text to the pty until we've echoed out
        // the bootstrap script, otherwise the user could accidentally interfere
        // with bootstrap script execution.
        let was_bootstrap_script_echoed = self
            .sessions
            .as_ref(ctx)
            .has_pending_or_bootstrapped_session();

        was_bootstrap_script_echoed
    }

    /// Receiving a warpui::Event::TypedCharacters event from a child element.
    /// We can assume `characters` consists of all printable characters, and therefore,
    /// can go into the input box.
    pub(super) fn typed_characters_on_terminal(
        &mut self,
        characters: &str,
        ctx: &mut ViewContext<Self>,
    ) {
        self.on_ssh_warpification_key_event(Some(SshKeyEvent::from_chars(characters)), ctx);

        if self.should_write_typed_chars_to_pty(ctx) {
            self.highlighted_link.invalidate();
            self.report_possible_typeahead(characters);
            self.write_user_bytes_to_pty(characters.as_bytes().to_vec(), ctx);
        } else {
            // We should only insert typed characters into the input box buffer.
            // When input_sequence is triggered on KeyDown, we should focus
            // on the input area and let the editor view handle the TypedCharacters
            // event. When it is triggered on TypedCharacters, we should pass
            // the received string down to input view.

            self.clear_selected_blocks(ctx);
            self.clear_selected_text(ctx);

            self.update_scroll_position_locking(ScrollPositionUpdate::AfterTypedCharacters, ctx);
            self.input
                .update(ctx, |input, ctx| input.system_insert(characters, ctx));
        }
    }

    pub(super) fn set_marked_text_on_terminal(
        &mut self,
        marked_text: &str,
        selected_range: &Range<usize>,
        ctx: &mut ViewContext<Self>,
    ) {
        if !FeatureFlag::ImeMarkedText.is_enabled() {
            return;
        }
        self.model
            .lock()
            .set_marked_text(marked_text, selected_range);
        ctx.notify();
    }

    pub(super) fn clear_marked_text_on_terminal(&mut self, ctx: &mut ViewContext<Self>) {
        if !FeatureFlag::ImeMarkedText.is_enabled() {
            return;
        }
        self.model.lock().clear_marked_text();
        ctx.notify();
    }

    pub(crate) fn write_to_pty<B: Into<Cow<'static, [u8]>>>(
        &mut self,
        data: B,
        ctx: &mut ViewContext<Self>,
    ) {
        ctx.emit(Event::WriteBytesToPty { bytes: data.into() });
    }

    /// Writes a shared session viewer's bytes to the pty
    pub fn write_viewer_bytes_to_pty(&mut self, bytes: Vec<u8>, ctx: &mut ViewContext<Self>) {
        self.write_user_bytes_to_pty(bytes, ctx);
    }

    /// Ends the current line before writing 1000 byte chunks to the pty with a small delay in
    /// between to work around a macos pty bug.
    pub(super) fn clear_line_editor_and_write_to_pty_with_mac_workaround_hack<
        B: Into<Cow<'static, [u8]>>,
    >(
        &mut self,
        data: B,
        ctx: &mut ViewContext<Self>,
    ) {
        // Ctrl-u + ctrl-k clears everything before the cursor, then everything after the cursor.
        // Ctrl-c is dangerous because it could cancel an ongoing command. We add an arbitrary space
        // first so that the ctrl-u always clears at least one character, avoiding the audible bell.
        let mut to_write = vec![
            b' ',
            escape_sequences::C0::VT,  // ctrl-k to clear forward
            escape_sequences::C0::NAK, // ctrl-u to clear backward
        ];
        to_write.extend_from_slice(&data.into());

        for (i, chunk) in to_write.chunks(1000).enumerate() {
            let chunk = chunk.to_vec();
            ctx.spawn(
                Timer::after(Duration::from_millis(i as u64 * 10)),
                move |me, _, ctx| me.write_to_pty(chunk, ctx),
            );
        }
    }

    /// Ends the current line before writing the given bytes to the PTY.
    pub(super) fn clear_line_editor_and_write_to_pty<B: Into<Cow<'static, [u8]>>>(
        &mut self,
        data: B,
        ctx: &mut ViewContext<Self>,
    ) {
        // Ctrl-u + ctrl-k clears everything before the cursor, then everything after the cursor.
        // Ctrl-c is dangerous because it could cancel an ongoing command. We add an arbitrary space
        // first so that the ctrl-u always clears at least one character, avoiding the audible bell.
        let mut to_write = vec![
            b' ',
            escape_sequences::C0::VT,  // ctrl-k to clear forward
            escape_sequences::C0::NAK, // ctrl-u to clear backward
        ];
        to_write.extend_from_slice(&data.into());
        self.write_to_pty(to_write, ctx);
    }

    /// Writes to the PTY, resets selected blocks and updates scroll position.
    /// Also calls logic to emit a sync event.
    pub(super) fn write_user_bytes_to_pty<B: Into<Cow<'static, [u8]>>>(
        &mut self,
        data: B,
        ctx: &mut ViewContext<Self>,
    ) {
        {
            let mut terminal_model = self.model.lock();
            let active_block = terminal_model.block_list().active_block();
            if active_block.is_active_and_long_running() && !active_block.has_received_user_input()
            {
                terminal_model
                    .block_list_mut()
                    .active_block_mut()
                    .mark_received_user_input();
            }
        }

        let bytes = data.into();
        let bytes_vec = bytes.to_vec();
        self.clear_selected_blocks(ctx);
        self.update_scroll_position_locking(ScrollPositionUpdate::AfterWriteUserBytesToPty, ctx);
        self.write_to_pty(bytes, ctx);
        self.emit_non_editor_typed_event(bytes_vec, ctx);
    }

    /// Write to the PTY if the session has finished bootstrapping and
    /// has an active long-running command.
    /// Never emits a sync event.
    pub(super) fn write_to_pty_for_syncing_long_running_commands(
        &mut self,
        characters: Vec<u8>,
        ctx: &mut ViewContext<Self>,
    ) {
        let was_bootstrap_script_echoed = self
            .sessions
            .as_ref(ctx)
            .has_pending_or_bootstrapped_session();
        // Make sure we don't write any text to the pty until we've echoed out
        // the bootstrap script, otherwise the user could accidentally interfere
        // with bootstrap script execution.
        if was_bootstrap_script_echoed && self.is_long_running() {
            self.clear_selected_blocks(ctx);
            self.update_scroll_position_locking(
                ScrollPositionUpdate::AfterWriteUserBytesToPty,
                ctx,
            );
            self.write_to_pty(characters, ctx);
        }
    }

    /// Report user input to the terminal's typeahead model as potential typeahead.
    /// The model matches the input recorded here against the actual characters
    /// echoed to the pty to determine what is typeahead.
    pub(super) fn report_possible_typeahead(&mut self, input: &str) {
        self.model.lock().push_user_input(input);
    }

    pub(super) fn handle_typeahead_event(&mut self, ctx: &mut ViewContext<Self>) {
        let mut model = self.model.lock();
        let Some((typeahead, num_typeahead_chars_inserted)) = model
            .block_list_mut()
            .early_output_mut()
            .advance_typeahead()
        else {
            #[cfg(feature = "integration_tests")]
            log::warn!("Received typeahead event, but typeahead was empty");

            return;
        };

        #[cfg(feature = "integration_tests")]
        log::info!("Writing typeahead to input editor: {typeahead}");

        self.input.update(ctx, |input, ctx| {
            input.insert_typeahead_text(num_typeahead_chars_inserted, typeahead, ctx);
        });
        ctx.notify();
    }

    pub(super) fn middle_click_paste_content(
        shell_family: Option<ShellFamily>,
        ctx: &mut ViewContext<Self>,
    ) -> String {
        let content = SelectionSettings::handle(ctx).update(ctx, |selection, ctx| {
            selection.read_for_middle_click_paste(ctx)
        });

        content
            .map(|content| clipboard_content_with_escaped_paths(content, shell_family, false))
            .unwrap_or_default()
    }

    /// Executes a command that was submitted by the user and not yet sent to the shell.
    pub fn execute_pending_command(&mut self, _: (), ctx: &mut ViewContext<Self>) {
        let had_pending = self.input.read(ctx, |input, _| input.has_pending_command());
        self.input.update(ctx, |input, ctx| {
            input.execute_pending_command(ctx);
        });
        // If the pending command was just consumed, track that we're waiting
        // for the resulting block to complete.
        if had_pending && !self.input.read(ctx, |input, _| input.has_pending_command()) {
            self.awaiting_pending_command_completion = true;
        }
    }

    // Try to execute the provided command. If we cannot execute it now, set it as the pending
    // command.
    //
    // If we set it as pending, the command will execute when we trigger another call to
    // `execute_pending_command` (either from a `BlockCompleted` or `BootstrapPrecmdDone` event)
    pub fn execute_command_or_set_pending(&mut self, command: &str, ctx: &mut ViewContext<Self>) {
        self.set_pending_command(command, ctx);
        self.execute_pending_command((), ctx);
    }

    #[cfg(not(target_family = "wasm"))]
    pub(in crate::terminal) fn on_pty_spawn_failed(
        &mut self,
        pty_spawn_error: anyhow::Error,
        ctx: &mut ViewContext<Self>,
    ) {
        self.pty_spawn_failed = true;
        self.insert_shell_process_terminated_banner(
            shell_terminated_banner::TerminationType::PtySpawnFailure { pty_spawn_error },
            ctx,
        );
        ctx.notify();
    }

    pub(super) fn paste(&mut self, middle_click: bool, ctx: &mut ViewContext<Self>) {
        let (should_paste_in_input, needs_bracketed_paste) = {
            let mut model = self.model.lock();
            (
                // If the block list isn't bootstrapped yet, there could be something in the .rc file waiting for input,
                // and we want the paste to go there if the editor isn't focused.
                self.is_input_box_visible(&model, ctx)
                    && (self.input.as_ref(ctx).editor().is_focused(ctx)
                        || model.block_list().is_bootstrapped()),
                model.needs_bracketed_paste(),
            )
        };

        let is_cli_agent_paste =
            !should_paste_in_input && !middle_click && self.has_active_cli_agent_session(ctx);

        // If we're pasting into a CLI coding agent (e.g. Claude Code) that has its own native
        // handling for pasted file paths and images, skip shell-escaping and let the agent
        // see https://github.com/anthropics/claude-code/issues/18590.
        let shell_family = if is_cli_agent_paste {
            None
        } else {
            Some(self.shell_family(ctx))
        };
        let mut copied = if middle_click {
            TerminalView::middle_click_paste_content(shell_family, ctx)
        } else {
            let clipboard_content = ctx.clipboard().read();

            if is_cli_agent_paste && clipboard_content.has_image_data() {
                // Windows Claude Code paste is `Alt+V` (ESC + 'v'); macOS/Linux is `Ctrl+V` (SYN).
                let paste_bytes: Vec<u8> = if cfg!(windows) {
                    vec![0x1b, b'v']
                } else {
                    vec![0x16]
                };
                self.write_user_bytes_to_pty(paste_bytes, ctx);
                return;
            }

            clipboard_content_with_escaped_paths(clipboard_content, shell_family, false)
        };

        if should_paste_in_input {
            // We put everything from the clipboard into the input box, even
            // if it includes non-printable characters.
            self.input.update(ctx, |input, ctx| {
                input.system_insert(&copied, ctx);
            });
        } else {
            // We need to replace newlines (either \n or \r\n) with \r, as
            // otherwise programs that don't support bracketed paste might
            // misinterpret newlines as a ^J sequence.
            // See: https://github.com/vercel/hyper/issues/1448#issuecomment-367890105
            copied = LINEFEED_REGEX
                .replace_all(copied.as_str(), "\r")
                .to_string();

            if needs_bracketed_paste {
                // If bracketed paste is enabled in the current grid, then we should surround any
                // paste operation with `\x1b[200~` and `\x1b[201~` so that the application knows
                // the text came from paste, rather than from direct user input.
                // See https://cirw.in/blog/bracketed-paste for more info on bracketed paste
                copied = format!("{BRACKETED_PASTE_PREFIX}{copied}{BRACKETED_PASTE_SUFFIX}");
            }
            self.write_user_bytes_to_pty(copied.into_bytes(), ctx);
        }
    }

    pub(super) fn middle_click_on_grid(
        &mut self,
        position: &Option<WithinModel<Point>>,
        ctx: &mut ViewContext<Self>,
    ) {
        if self.highlighted_link.is_some() {
            // Middle click should open a highlighted link if there is one.
            if let Some(position) = position {
                self.maybe_open_link(LinkOpenMethod::MiddleClick, position, ctx);
            }
        } else {
            // Otherwise, assume that the user wants to middle-click paste.
            self.paste(true, ctx);
        }
    }

    pub(super) fn middle_click_on_input(&mut self, ctx: &mut ViewContext<Self>) {
        self.focus_input_and_clear_selections(ctx);
        self.paste(true, ctx);
    }

    pub(super) fn paste_in_input(&mut self, ctx: &mut ViewContext<Self>) {
        let clipboard_content = ctx.clipboard().read();

        self.input.update(ctx, |input, ctx| {
            input.system_insert(clipboard_content.plain_text.as_str(), ctx);
            ctx.focus_self();
        });
        send_telemetry_from_ctx!(TelemetryEvent::InputPaste, ctx);
    }
}
