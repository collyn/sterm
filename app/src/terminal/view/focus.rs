//! Focus handling.

use super::*;

impl TerminalView {
    pub fn last_focus_ts(&self) -> Option<NaiveDateTime> {
        self.last_focus_ts
    }

    pub(super) fn should_report_focus(&self, ctx: &mut ViewContext<Self>) -> bool {
        let model = self.model.lock();
        let focus_reporting_enabled = *AltScreenReporting::as_ref(ctx)
            .focus_reporting_enabled
            .value();
        focus_reporting_enabled
            && model.is_alt_screen_active()
            && model.alt_screen().is_mode_set(TermMode::FOCUS_IN_OUT)
    }

    pub(super) fn maybe_report_focus_in(&mut self, ctx: &mut ViewContext<Self>) {
        if self.should_report_focus(ctx) && !self.is_focused_and_active {
            self.write_to_pty(EscCodes::FOCUS_IN, ctx);
        }
        self.is_focused_and_active = true;
    }

    pub(super) fn maybe_report_focus_out(&mut self, ctx: &mut ViewContext<Self>) {
        if self.should_report_focus(ctx) && self.is_focused_and_active {
            self.write_to_pty(EscCodes::FOCUS_OUT, ctx);
        }
        self.is_focused_and_active = false;
    }

    /// Redetermine focus in the terminal view -- note that this will not steal focus
    /// from other parts of the app, the find bar, or the block filter editor.
    ///
    /// See [`Self::redetermine_global_focus`] to change focus without checking that the terminal is focused.
    pub(super) fn redetermine_terminal_focus(&mut self, ctx: &mut ViewContext<Self>) -> bool {
        // Only reset the focus if this terminal is currently focused, don't steal it from
        // another part of the app
        let reset_focus = ctx.is_self_or_child_focused()
            && !self.find_bar.is_self_or_child_focused(ctx)
            && !self.block_filter_editor.is_self_or_child_focused(ctx);
        if reset_focus {
            self.redetermine_global_focus(ctx);
        }

        reset_focus
    }

    pub(super) fn focus_terminal(&mut self, ctx: &mut ViewContext<Self>) {
        ctx.focus_self();
        ctx.notify();
    }

    pub(super) fn focus_input_box(&mut self, ctx: &mut ViewContext<Self>) {
        self.clear_selected_blocks(ctx);

        self.update_find_selection(ctx);
        ctx.focus(&self.input);
        ctx.notify();
    }

    /// Examines the local state of the [`TerminalView`] and chooses where best to assign focus.
    ///
    /// WARNING: this can steal focus even when the user is working in a separate terminal view!
    /// Consider using [`Self::redetermine_terminal_focus`] instead.
    ///
    /// WARNING: this method takes a lock on the TerminalModel.
    /// Caller must ensure the model is not already locked!
    ///
    /// TODO: https://linear.app/warpdotdev/issue/CORE-277
    pub fn redetermine_global_focus(&mut self, ctx: &mut ViewContext<Self>) {
        if self.context_menu_state.is_some() {
            // This is a hack to avoid focusing on the terminal which
            // calls on_blur and closes the context menu when it is supposed
            // to open after closing the command palette
            // TODO: refactor in the future
            return;
        }

        if OneTimeModalModel::as_ref(ctx).is_any_modal_open() {
            return;
        }

        self.last_focus_ts = Some(Local::now().naive_local());

        let is_input_visible = {
            let model = self.model.lock();
            self.is_input_box_visible(&model, ctx)
        };
        let should_focus_terminal = {
            let _semantic_selection = SemanticSelection::as_ref(ctx);
            let model = self.model.lock();
            let block_list = model.block_list();

            let has_bootstrapped = model.block_list().is_bootstrapping_precmd_done();

            let has_active_user_terminal_command = block_list.active_block().is_active_and_long_running()
                // The only case where terminal can take focus _while_ input is visible is
                // pre-bootstrap, for example when oh-my-zsh prompts you to update -- at this point
                // the input is visible but you should still be able to click into the block for the
                // oh-my-zsh prompt and send input directly to the pty.
                && (!is_input_visible || !has_bootstrapped);

            has_active_user_terminal_command
        };
        if should_focus_terminal {
            self.focus_terminal(ctx);
        } else if let Some(ssh_choice_view) = self.active_ssh_remote_server_choice_block() {
            ctx.focus(&ssh_choice_view);
        } else {
            self.focus_input_box(ctx);
        }
    }
}
