//! History search and last-word insertion.

use super::*;

impl Input {
    pub(super) fn handle_inline_history_menu_event(
        &mut self,
        event: &inline_history::InlineHistoryMenuEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            inline_history::InlineHistoryMenuEvent::AcceptCommand { command, .. } => {
                if self
                    .suggestions_mode_model
                    .as_ref(ctx)
                    .is_inline_history_menu()
                {
                    self.suggestions_mode_model.update(ctx, |model, ctx| {
                        model.set_mode(InputSuggestionsMode::Closed, ctx);
                    });
                    ctx.notify();
                }
                self.editor.update(ctx, |editor, ctx| {
                    editor.set_buffer_text(command, ctx);
                });
                self.input_enter(ctx);
            }
            inline_history::InlineHistoryMenuEvent::SelectCommand { command } => {
                self.editor.update(ctx, |editor, ctx| {
                    editor.set_buffer_text_ignoring_undo(command, ctx);
                });
            }
            inline_history::InlineHistoryMenuEvent::Close => {
                if self
                    .suggestions_mode_model
                    .as_ref(ctx)
                    .is_inline_history_menu()
                {
                    self.suggestions_mode_model.update(ctx, |model, ctx| {
                        model.close_and_restore_buffer(ctx);
                    });
                    ctx.notify();
                }
            }
            inline_history::InlineHistoryMenuEvent::NoResults => {
                // Both the regular inline view and the cloud-mode V2 wrapper
                // render their own "No results" placeholder UI when the
                // mixer query produces zero rows. This handler is therefore
                // a no-op; the user dismisses via Escape.
            }
        }
    }

    pub(super) fn open_inline_history_menu(&mut self, ctx: &mut ViewContext<Self>) {
        if !FeatureFlag::InlineHistoryMenu.is_enabled() {
            return;
        }

        // Don't open inline history menu if a chip menu is already open
        if self.prompt_render_helper.has_open_chip_menu(ctx) {
            return;
        }

        self.suggestions_mode_model.update(ctx, |m, ctx| {
            m.set_mode(InputSuggestionsMode::InlineHistoryMenu, ctx);
        });

        send_telemetry_from_ctx!(
            TelemetryEvent::OpenSuggestionsMenu(
                self.suggestions_mode_model
                    .as_ref(ctx)
                    .mode()
                    .to_telemetry_mode(),
            ),
            ctx
        );
        ctx.notify();
    }

    /// Returns `true` if we can query the [`History`] model for the active session.
    pub(super) fn can_query_history(&self, ctx: &AppContext) -> bool {
        let model = self.model.lock();
        let Some(session_id) = model.block_list().active_block().session_id() else {
            return false;
        };

        let is_bootstrapped = model.block_list().is_bootstrapped();
        let is_history_queryable = History::as_ref(ctx).is_queryable(&session_id);

        // TODO: we should investigate why we need to check for bootstrapped here.
        // It's confusing and might actually be implied
        // (session history is only queryable if the session is bootstrapped).

        is_bootstrapped && is_history_queryable
    }

    pub fn handle_command_search_closed(
        &mut self,
        query_when_closed: &str,
        filter_when_closed: &Option<QueryFilter>,
        ctx: &mut ViewContext<Self>,
    ) {
        // We want to restore / preserve the buffer as follows when the buffer text is "#":
        // - if command search was "#" when closed, keep the "#" in the buffer
        //   because the user probably wanted "#" without command search.
        // - if command search was "#: some_query" when closed, clear the buffer
        //   because the user probably got their answer from ai command search.
        // - if command search was empty when closed, clear the buffer
        //   because the user probably backspace'd out of "#" and then hit escape.
        let is_command_search_empty =
            filter_when_closed.is_none() && query_when_closed.trim().is_empty();
        let was_non_empty_ai_command_search =
            matches!(filter_when_closed, Some(QueryFilter::NaturalLanguage))
                && !query_when_closed.trim().is_empty();
        let was_triggered_by_hashtag = self.buffer_text(ctx).trim() == AI_COMMAND_SEARCH_TRIGGER;

        if (is_command_search_empty || was_non_empty_ai_command_search) && was_triggered_by_hashtag
        {
            self.editor().update(ctx, |editor, ctx| {
                editor.clear_buffer(ctx);
            });
        }
        self.focus_input_box(ctx);
    }

    pub(super) fn ctrl_r(&mut self, ctx: &mut ViewContext<Self>) {
        if self.suggestions_mode_model.as_ref(ctx).is_history_up() {
            // Iterate through menu if we're already in history substring mode and
            // the user hits ctrl-r.
            self.input_suggestions
                .update(ctx, |input_suggestions, ctx| {
                    input_suggestions.select_prev(ctx);
                });
        } else {
            self.fuzzy_history_search(ctx);
        }
    }

    pub(super) fn fuzzy_history_search(&mut self, ctx: &mut ViewContext<Self>) {
        if !self.can_query_history(ctx) {
            return;
        }

        self.focus_input_box(ctx);

        let editor = self.editor.as_ref(ctx);

        let original_cursor_point = editor.single_cursor_to_point(ctx);

        // Although we don't use suggestions_mode_model when using Voltron,
        // we still close the input suggestion menu before opening the Voltron modal,
        // which involves resetting the cursor point.
        let original_buffer = editor.buffer_text(ctx);
        self.suggestions_mode_model.update(ctx, |m, ctx| {
            m.set_mode(
                InputSuggestionsMode::HistoryUp {
                    original_buffer,
                    original_cursor_point,
                    search_mode: HistorySearchMode::Fuzzy,
                },
                ctx,
            );
        });
        send_telemetry_from_ctx!(
            TelemetryEvent::OpenSuggestionsMenu(
                self.suggestions_mode_model
                    .as_ref(ctx)
                    .mode()
                    .to_telemetry_mode(),
            ),
            ctx
        );

        ctx.notify();
    }

    /// Returns the shell command history for this terminal view, newest last.
    pub(super) fn command_history<'a>(
        &'a self,
        ctx: &'a ViewContext<Self>,
    ) -> Vec<HistoryInputSuggestion<'a>> {
        History::as_ref(ctx).up_arrow_suggestions_for_terminal_view(
            self.terminal_view_id,
            self.active_block_session_id(),
            UpArrowHistoryConfig {
                include_commands: true,
            },
            ctx,
        )
    }

    pub(super) fn update_last_word_insertion_state(&mut self) {
        // If an `InsertLastWordPrevCommand` action is received, its handler method will set
        // `is_latest_editor_event` on `self.last_word_insertion` to true, marking the following
        // EditorEvent (buffer edited) received is from this insertion.
        //
        // Any other editor event means the following "last word" insert is not consecutive, so
        // index is reset - the following insert will insert last word from most recent command
        // in history, index 0 (After that, a consecutive insertion would increment to index 1,
        // last word of second last command in history).
        //
        // If the last event was a last word insertion, we increment the
        // `insert_command_from_history_index` on `self.last_word_insertion` to indicate
        // consecutive inserts may be made (if so, insert from next earlier command in history).
        // We then set `is_latest_editor_event` to false for the following editor event; if another
        // last word insertion occurs, it is responsible for re-setting this boolean to true.
        if self.last_word_insertion.is_latest_editor_event {
            self.last_word_insertion.insert_command_from_history_index += 1;
            self.last_word_insertion.is_latest_editor_event = false;
        } else {
            self.last_word_insertion.insert_command_from_history_index = 0;
        }
    }

    pub(super) fn history_commands<'b>(
        &self,
        ctx: &'b ViewContext<Input>,
    ) -> Vec<&'b HistoryEntry> {
        self.active_block_session_id()
            .map_or_else(Vec::new, |session_id| {
                History::as_ref(ctx)
                    .commands(session_id)
                    .unwrap_or_default()
            })
    }

    pub(super) fn insert_last_word_previous_command(&mut self, ctx: &mut ViewContext<Input>) {
        if let Some(word_to_insert) = self.get_last_word_of_command_in_history(
            self.last_word_insertion.insert_command_from_history_index,
            ctx,
        ) {
            self.editor.update(ctx, |editor, ctx| {
                editor.insert_selected_text_to_buffer_ignoring_undo(&word_to_insert, ctx);
            });

            self.last_word_insertion.is_latest_editor_event = true;
        }
    }

    pub(super) fn get_last_word_of_command_in_history(
        &mut self,
        command_history_index: usize,
        ctx: &mut ViewContext<Input>,
    ) -> Option<String> {
        let commands = self.history_commands(ctx);
        if commands.is_empty() {
            return None;
        }

        let view_command_idx = commands.len().saturating_sub(1 + command_history_index);
        let view_command = commands[view_command_idx];

        let last_word = view_command
            .command
            .rsplit_once(' ')
            .map(|(_, last_word)| last_word)
            .unwrap_or(&view_command.command);

        Some(last_word.to_string())
    }
}
