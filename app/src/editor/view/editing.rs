//! Editing the buffer.

use super::*;

impl EditorView {
    pub(super) fn clipboard_content(&mut self, ctx: &mut ViewContext<Self>) -> String {
        let content = ctx.clipboard().read();
        self.clipboard_text_content(content)
    }

    pub fn clipboard_text_content(&self, content: ClipboardContent) -> String {
        clipboard_content_with_escaped_paths(
            content,
            self.shell_family,
            self.convert_newline_to_space,
        )
    }

    pub(super) fn middle_click_paste_content(
        &mut self,
        ctx: &mut ViewContext<Self>,
    ) -> Option<String> {
        let content = SelectionSettings::handle(ctx).update(ctx, |selection, ctx| {
            selection.read_for_middle_click_paste(ctx)
        });
        content.map(|content| self.clipboard_text_content(content))
    }

    /// A helper function to make arbitrary edits more ergonomic.
    pub(super) fn edit<C, F, U, B>(&mut self, ctx: &mut ViewContext<Self>, edits: Edits<C, F, U, B>)
    where
        C: FnOnce(&mut EditorModel, &mut ModelContext<EditorModel>),
        F: FnOnce(&EditorModel, &mut ModelContext<EditorModel>),
        U: FnOnce(&mut EditorModel, &mut ModelContext<EditorModel>),
        B: FnOnce(&mut EditorModel, &mut ModelContext<EditorModel>),
    {
        self.editor_model
            .update(ctx, |model, ctx| model.edit(ctx, edits))
    }

    pub fn set_base_buffer_text(&mut self, base_content: String, ctx: &mut ViewContext<Self>) {
        self.base_buffer_text = base_content;
        ctx.notify();
    }

    pub fn buffer_text(&self, ctx: &AppContext) -> String {
        self.editor_model.as_ref(ctx).buffer_text(ctx)
    }

    /// Returns the buffer text before the last edit.
    /// If there weren't any edits, returns the base text.
    /// In the case of an undo / redo, the last buffer text would be the
    /// buffer text before the undo / redo.
    ///
    /// Example:
    /// 1. Suppose the buffer text starts as "a".
    /// 2. "b" is inserted.
    /// 3. Undo.
    /// The last buffer text is now "ab".
    pub fn last_buffer_text<'a>(&self, ctx: &'a AppContext) -> &'a str {
        self.editor_model.as_ref(ctx).last_buffer_text()
    }

    pub fn copy(&mut self, ctx: &mut ViewContext<Self>) {
        if self.is_password {
            return;
        }

        if self.can_select(ctx) {
            let text = self.selected_text(ctx);
            if text.is_empty() {
                ctx.emit(Event::Copy);
            } else {
                ctx.clipboard().write(ClipboardContent::plain_text(text));
            }
        }
    }

    pub fn cut(&mut self, ctx: &mut ViewContext<Self>) {
        if self.is_password {
            return;
        }
        self.copy(ctx);
        self.backspace(ctx);
    }

    pub fn paste(&mut self, ctx: &mut ViewContext<Self>) {
        // If this editor does not delegate paste handling, insert clipboard text content.
        // When paste handling is delegated, the parent view (e.g. the terminal input) is
        // responsible for processing the paste.
        if !self.delegate_paste_handling {
            // Read clipboard contents
            let content = ctx.clipboard().read();

            let clipboard_content_str = self.clipboard_text_content(content);
            self.user_initiated_insert(
                &clipboard_content_str,
                PlainTextEditorViewAction::Paste,
                ctx,
            );
        }

        ctx.emit(Event::Paste);
    }

    pub(super) fn middle_click_paste(&mut self, ctx: &mut ViewContext<Self>) {
        if !self.middle_click_paste {
            return;
        }

        let clipboard_content = self.middle_click_paste_content(ctx);
        if let Some(clipboard_content) = clipboard_content {
            self.user_initiated_insert(&clipboard_content, PlainTextEditorViewAction::Paste, ctx);
            ctx.emit(Event::MiddleClickPaste);
        }
        ctx.focus_self();
    }

    // Pastes the most recently cut text within the shell.
    pub(super) fn yank(&mut self, ctx: &mut ViewContext<Self>) {
        let text = self.internal_clipboard.clone();
        self.edit(
            ctx,
            Edits::new().with_update_buffer(
                PlainTextEditorViewAction::Yank,
                EditOrigin::UserInitiated,
                move |editor_model, ctx| {
                    editor_model.insert(text.as_str(), None, ctx);
                },
            ),
        );
    }

    // Clears editor buffer but does not clear the undo/redo stack.
    pub fn clear_buffer(&mut self, ctx: &mut ViewContext<Self>) {
        self.edit(
            ctx,
            Edits::new().with_update_buffer(
                PlainTextEditorViewAction::ClearBuffer,
                EditOrigin::UserInitiated,
                |editor_model, ctx| {
                    editor_model.clear_buffer(ctx);
                },
            ),
        );
    }

    // Clears editor buffer and conditionally resets the undo stack.
    pub fn system_clear_buffer(&mut self, reset_undo_stack: bool, ctx: &mut ViewContext<Self>) {
        self.edit(
            ctx,
            Edits::new().with_update_buffer(
                PlainTextEditorViewAction::ClearBuffer,
                EditOrigin::SystemEdit,
                |editor_model, ctx| {
                    editor_model.clear_buffer(ctx);
                },
            ),
        );

        if reset_undo_stack {
            // Reset the undo stack _after_ clearing the buffer so that the change
            // is not pushed onto the stack.
            self.editor_model.update(ctx, |model, ctx| {
                model.reset_undo_redo_stack(ctx);
            });
        }
    }

    // Clears editor buffer but also resets the undo/redo stack.
    pub fn clear_buffer_and_reset_undo_stack(&mut self, ctx: &mut ViewContext<Self>) {
        self.edit(
            ctx,
            Edits::new().with_update_buffer(
                PlainTextEditorViewAction::ClearBuffer,
                EditOrigin::UserInitiated,
                |editor_model, ctx| {
                    editor_model.clear_buffer(ctx);
                },
            ),
        );

        // Reset the undo stack _after_ clearing the buffer so that the change
        // is not pushed onto the stack.
        self.editor_model.update(ctx, |model, ctx| {
            model.reset_undo_redo_stack(ctx);
        });
    }

    // Replaces the current editor buffer with temporary contents (e.g. commands from history up).
    // This will not create new undo items in the undo/redo stack.
    pub fn set_buffer_text_ignoring_undo(&mut self, content: &str, ctx: &mut ViewContext<Self>) {
        self.edit(
            ctx,
            Edits::new().with_update_buffer_options(
                PlainTextEditorViewAction::ReplaceBuffer,
                EditOrigin::UserInitiated,
                UpdateBufferOption::IsEphemeral,
                |model, ctx| {
                    model.clear_buffer(ctx);
                    model.insert(content, None, ctx);
                },
            ),
        );
    }

    /// As a system edit, reset the buffer to the given text and clear the undo/redo stack. This is
    /// useful when new buffer contents are synced from another source.
    ///
    /// Also see [`Self::set_buffer_text`], which makes similar updates, but as a user-initiated
    /// edit visible in the undo stack.
    pub fn system_reset_buffer_text(&mut self, content: &str, ctx: &mut ViewContext<Self>) {
        let interaction_state = self.interaction_state(ctx);
        self.set_interaction_state(InteractionState::Editable, ctx);

        self.edit(
            ctx,
            Edits::new().with_update_buffer(
                PlainTextEditorViewAction::ReplaceBuffer,
                EditOrigin::SystemEdit,
                |editor_model, ctx| {
                    editor_model.clear_buffer(ctx);
                    editor_model.insert(content, None, ctx);
                },
            ),
        );

        // Reset the undo stack _after_ replacing the buffer so that the change
        // is not pushed onto the stack.
        self.editor_model.update(ctx, |model, ctx| {
            model.reset_undo_redo_stack(ctx);
        });

        self.set_interaction_state(interaction_state, ctx);
        ctx.notify();
    }

    /// Replaces the current editor buffer. This will create a new undo item in undo/redo stack.
    /// This function works regardless of the interaction state (i.e. it'll allow
    /// the contents to change even if the interaction state is disabled or selectable).
    pub fn set_buffer_text(&mut self, content: &str, ctx: &mut ViewContext<Self>) {
        let interaction_state = self.interaction_state(ctx);
        self.set_interaction_state(InteractionState::Editable, ctx);

        self.edit(
            ctx,
            Edits::new().with_update_buffer(
                PlainTextEditorViewAction::ReplaceBuffer,
                EditOrigin::UserInitiated,
                |editor_model, ctx| {
                    editor_model.clear_buffer(ctx);
                    editor_model.insert(content, None, ctx);
                },
            ),
        );

        self.set_interaction_state(interaction_state, ctx);
        ctx.notify();
    }

    pub fn set_buffer_text_with_base_buffer(&mut self, content: &str, ctx: &mut ViewContext<Self>) {
        self.set_base_buffer_text(content.to_string(), ctx);
        self.set_buffer_text(content, ctx);
    }

    /// Replaces the current editor buffer. This will create a new undo item in undo/redo stack.
    /// Specifies that the source of the change is the synced inputs feature
    pub fn set_buffer_text_for_syncing_inputs(
        &mut self,
        content: Arc<String>,
        ctx: &mut ViewContext<Self>,
    ) {
        // without this can_edit check, we'lll send text to long-running commands (e.g. vim)
        if self.can_edit(ctx) {
            self.edit(
                ctx,
                Edits::new().with_update_buffer(
                    PlainTextEditorViewAction::ReplaceBuffer,
                    EditOrigin::SyncedTerminalInput,
                    |editor_model, ctx| {
                        editor_model.clear_buffer(ctx);
                        editor_model.insert_internal(&content, None, SelectionInsertion::No, ctx);
                    },
                ),
            );
            ctx.notify();
        }
    }

    pub fn replace_first_n_characters(
        &mut self,
        n: CharOffset,
        text: &str,
        ctx: &mut ViewContext<Self>,
    ) {
        self.edit(
            ctx,
            Edits::new().with_update_buffer(
                PlainTextEditorViewAction::ReplaceBuffer,
                EditOrigin::UserInitiated,
                |editor_model, ctx| {
                    editor_model.replace_first_n_characters(n, text, ctx);
                },
            ),
        );
    }

    pub fn replace_last_n_characters(
        &mut self,
        n: CharOffset,
        text: &str,
        ctx: &mut ViewContext<Self>,
    ) {
        self.edit(
            ctx,
            Edits::new().with_update_buffer(
                PlainTextEditorViewAction::ReplaceBuffer,
                EditOrigin::UserInitiated,
                |editor_model, ctx| {
                    editor_model.replace_last_n_characters(n, text, ctx);
                },
            ),
        );
    }

    pub fn cut_word_left(&mut self, ctx: &mut ViewContext<Self>) {
        self.edit(
            ctx,
            Edits::new()
                .with_update_buffer(
                    PlainTextEditorViewAction::CutWordLeft,
                    EditOrigin::UserInitiated,
                    |editor_model, ctx| editor_model.shell_cut(ctx),
                )
                .with_change_selections(|editor_model, ctx| {
                    editor_model.select_word_left(ctx);
                }),
        );
    }

    pub fn delete_word_left(&mut self, ctx: &mut ViewContext<Self>) {
        self.edit(
            ctx,
            Edits::new()
                .with_update_buffer(
                    PlainTextEditorViewAction::DeleteWordLeft,
                    EditOrigin::UserInitiated,
                    |editor_model, ctx| editor_model.insert("", None, ctx),
                )
                .with_change_selections(|editor_model, ctx| editor_model.select_word_left(ctx)),
        );
    }

    pub fn delete_word_right(&mut self, ctx: &mut ViewContext<Self>) {
        self.edit(
            ctx,
            Edits::new()
                .with_update_buffer(
                    PlainTextEditorViewAction::DeleteWordRight,
                    EditOrigin::UserInitiated,
                    |editor_model, ctx| editor_model.insert("", None, ctx),
                )
                .with_change_selections(|editor_model, ctx| editor_model.select_word_right(ctx)),
        );
    }

    pub fn cut_word_right(&mut self, ctx: &mut ViewContext<Self>) {
        self.edit(
            ctx,
            Edits::new()
                .with_update_buffer(
                    PlainTextEditorViewAction::CutWordRight,
                    EditOrigin::UserInitiated,
                    |editor_model, ctx| editor_model.shell_cut(ctx),
                )
                .with_change_selections(|editor_model, ctx| {
                    editor_model.select_word_right(ctx);
                }),
        );
    }

    pub(super) fn tab(&mut self, ctx: &mut ViewContext<Self>) {
        if self.can_edit(ctx) {
            match self.propagate_vertical_navigation_keys {
                PropagateAndNoOpNavigationKeys::Always => {
                    ctx.emit(Event::Navigate(NavigationKey::Tab))
                }
                _ => self.handle_tab(ctx),
            };
        }
    }

    pub fn handle_tab(&mut self, ctx: &mut ViewContext<Self>) {
        let buffer = self.editor_model.as_ref(ctx).buffer(ctx);
        // In the zero-state case, we always accept any active autosuggestion, if one exists.
        // Note that this is applied even if TAB is assigned to the completions menu, since
        // there is no conflict in the zero-state case.
        if self.active_autosuggestion() && buffer.is_empty() {
            self.insert_full_autosuggestion(ctx);
            return;
        }
        let selections = self.editor_model.as_ref(ctx).selections(ctx);
        match selections.len() {
            1 => {
                let selection = selections.first();
                // Indent selection if there is a selection
                // Indent is analogous to indenting in a code editor, where we
                // want to move the selected line(s) forward, and we don't
                // want to move the cursor.
                if !selection.is_cursor_only(buffer) {
                    self.indent(ctx);
                } else {
                    self.edit(
                        ctx,
                        Edits::new().with_update_buffer(
                            PlainTextEditorViewAction::Tab,
                            EditOrigin::UserInitiated,
                            |editor_model, ctx| editor_model.insert("    ", None, ctx),
                        ),
                    );
                }
            }
            _ => self.edit(
                ctx,
                Edits::new().with_update_buffer(
                    PlainTextEditorViewAction::Tab,
                    EditOrigin::UserInitiated,
                    |editor_model, ctx| editor_model.insert("    ", None, ctx),
                ),
            ),
        }
    }

    pub(super) fn indent(&mut self, ctx: &mut ViewContext<Self>) {
        self.edit(
            ctx,
            Edits::new().with_update_buffer(
                PlainTextEditorViewAction::Indent,
                EditOrigin::UserInitiated,
                |editor_model, ctx| {
                    editor_model.indent(ctx);
                },
            ),
        );
    }

    pub(super) fn shift_tab(&mut self, ctx: &mut ViewContext<Self>) {
        if self.can_edit(ctx) {
            match self.propagate_vertical_navigation_keys {
                PropagateAndNoOpNavigationKeys::Always => {
                    ctx.emit(Event::Navigate(NavigationKey::ShiftTab))
                }
                _ => self.unindent(ctx),
            };
        }
    }

    pub fn unindent(&mut self, ctx: &mut ViewContext<Self>) {
        self.edit(
            ctx,
            Edits::new().with_update_buffer(
                PlainTextEditorViewAction::Indent,
                EditOrigin::UserInitiated,
                |editor_model, ctx| {
                    editor_model.unindent(ctx);
                },
            ),
        );
    }

    pub fn user_initiated_insert(
        &mut self,
        text: &str,
        action: PlainTextEditorViewAction,
        ctx: &mut ViewContext<Self>,
    ) {
        self.edit(
            ctx,
            Edits::new().with_update_buffer(
                action,
                EditOrigin::UserInitiated,
                |editor_model, ctx| {
                    editor_model.insert(text, None, ctx);
                },
            ),
        );
    }

    pub fn system_insert(
        &mut self,
        text: &str,
        action: PlainTextEditorViewAction,
        ctx: &mut ViewContext<Self>,
    ) {
        self.edit(
            ctx,
            Edits::new().with_update_buffer(action, EditOrigin::SystemEdit, |editor_model, ctx| {
                editor_model.insert(text, None, ctx);
            }),
        );
    }

    /// Performs a delete operation as a system edit (not user-initiated)
    /// Deletes text in the specified range
    pub fn system_delete(&mut self, range: Range<ByteOffset>, ctx: &mut ViewContext<Self>) {
        self.edit(
            ctx,
            Edits::new().with_update_buffer(
                PlainTextEditorViewAction::Delete,
                EditOrigin::SystemEdit,
                |editor_model, ctx| {
                    // Convert ByteOffset to CharOffset properly to handle multi-byte characters
                    let buffer = editor_model.buffer(ctx);
                    match (range.start.to_char_offset(buffer), range.end.to_char_offset(buffer)) {
                        (Ok(start_char), Ok(end_char)) => {
                            let char_range = start_char..end_char;
                            if let Err(error) = editor_model.buffer_edit([char_range], "", ctx) {
                                log::error!("error performing system delete: {error}");
                            }
                        }
                        (Err(error), _) | (_, Err(error)) => {
                            log::error!("error converting byte offset to char offset for system delete: {error}");
                        }
                    }
                },
            ),
        );
    }

    pub fn clear_text_style_runs(&mut self, ctx: &mut ViewContext<Self>) {
        self.editor_model.update(ctx, |model, ctx| {
            model.clear_all_styles(ctx);
        });
    }

    /// Inserts styles into the editor, rendering the ranges marked in `sorted_styles` with the
    /// necessary style.
    ///
    /// Note it up to the caller to ensure `sorted_styles` is sorted in ascending order based on the
    /// start of the range and that each range is disjoint. If a range is not disjoint, we will log a warning and skip it.
    pub fn insert_with_styles(
        &mut self,
        text: &str,
        sorted_styles: &[(Range<ByteOffset>, TextStyle)],
        action: PlainTextEditorViewAction,
        ctx: &mut ViewContext<Self>,
    ) {
        let mut final_styles = vec![];
        let mut last_range_end = ByteOffset::from(0);

        for (range, style) in sorted_styles {
            match text.get(last_range_end.as_usize()..range.start.as_usize()) {
                Some(last_range_end_to_curr_range_start) => {
                    final_styles.push((last_range_end_to_curr_range_start, TextStyle::new()));
                }
                None => log::warn!("last_range_end_to_curr_range_start is not a valid range"),
            }

            match text.get(range.start.as_usize()..range.end.as_usize()) {
                Some(curr_range_start_to_end) => {
                    final_styles.push((curr_range_start_to_end, *style));
                }
                None => log::warn!("curr_range_start_to_end is not a valid range"),
            }

            last_range_end = range.end;
        }

        match text.get(last_range_end.as_usize()..text.len()) {
            Some(remaining_text) => {
                final_styles.push((remaining_text, TextStyle::new()));
            }
            None => log::warn!("remaining_text is not a valid range"),
        }

        self.edit(
            ctx,
            Edits::new().with_update_buffer(
                action,
                EditOrigin::UserInitiated,
                move |editor_model, ctx| {
                    for (text, style) in final_styles {
                        editor_model.insert(text, Some(style), ctx);
                    }
                },
            ),
        );
    }

    pub fn user_insert(&mut self, text: &str, ctx: &mut ViewContext<Self>) {
        let should_autocomplete_symbols =
            self.autocomplete_symbols_allowed && self.autocomplete_symbols_setting;
        let action = PlainTextEditorViewAction::from_inserted_str(text);
        self.edit(
            ctx,
            Edits::new().with_update_buffer(action, EditOrigin::UserTyped, |editor_model, ctx| {
                if should_autocomplete_symbols {
                    editor_model.insert_and_maybe_autocomplete_symbols(text, ctx);
                } else {
                    editor_model.insert_internal(text, None, SelectionInsertion::No, ctx);
                }
            }),
        );
    }

    pub(super) fn ime_commit(&mut self, text: &str, ctx: &mut ViewContext<Self>) {
        self.edit(
            ctx,
            Edits::new().with_update_buffer(
                PlainTextEditorViewAction::UpdateMarkedText,
                EditOrigin::UserTyped,
                |editor_model, ctx| editor_model.clear_marked_text_and_commit(text, ctx),
            ),
        )
    }

    pub(super) fn add_non_expanding_space(&mut self, ctx: &mut ViewContext<Self>) {
        self.edit(
            ctx,
            Edits::new().with_update_buffer(
                PlainTextEditorViewAction::NonExpandingSpace,
                EditOrigin::UserTyped,
                |editor_model, ctx| {
                    editor_model.insert_internal(" ", None, SelectionInsertion::No, ctx);
                },
            ),
        );
    }

    pub(super) fn enter(&mut self, ctx: &mut ViewContext<Self>) {
        if self.can_edit(ctx) {
            match self.enter_settings.enter {
                EnterAction::InsertNewLineIfMultiLine if !self.single_line => {
                    self.newline_internal(ctx)
                }
                _ => ctx.emit(Event::Enter),
            }
        }
    }

    pub(super) fn shift_enter(&mut self, ctx: &mut ViewContext<Self>) {
        if self.can_edit(ctx) {
            match self.enter_settings.shift_enter {
                EnterAction::InsertNewLineIfMultiLine if !self.single_line => {
                    self.newline_internal(ctx)
                }
                _ => ctx.emit(Event::ShiftEnter),
            }
        }
    }

    pub(super) fn alt_enter(&mut self, ctx: &mut ViewContext<Self>) {
        if self.can_edit(ctx) {
            match self.enter_settings.alt_enter {
                EnterAction::InsertNewLineIfMultiLine if !self.single_line => {
                    self.newline_internal(ctx)
                }
                _ => ctx.emit(Event::AltEnter),
            }
        }
    }

    pub(super) fn newline_internal(&mut self, ctx: &mut ViewContext<Self>) {
        self.edit(
            ctx,
            Edits::new().with_update_buffer(
                PlainTextEditorViewAction::NewLine,
                EditOrigin::UserInitiated,
                |editor_model, ctx| editor_model.insert("\n", None, ctx),
            ),
        );
    }

    pub(super) fn newline(&mut self, ctx: &mut ViewContext<Self>) {
        if self.can_edit(ctx) {
            if self.single_line {
                // For single-line editors, inserting a newline results in us propagating the
                // shift-enter event to the parent view.
                ctx.emit(Event::ShiftEnter);
            } else {
                self.newline_internal(ctx);
            }
        }
    }

    pub(super) fn ctrl_enter(&mut self, ctx: &mut ViewContext<Self>) {
        if self.can_edit(ctx) {
            match self.enter_settings.ctrl_enter {
                EnterAction::InsertNewLineIfMultiLine if !self.single_line => {
                    self.newline_internal(ctx)
                }
                _ => (),
            }
            ctx.emit(Event::CtrlEnter)
        }
    }

    pub fn backspace(&mut self, ctx: &mut ViewContext<Self>) {
        if self.buffer_text(ctx).is_empty() {
            ctx.emit(Event::BackspaceOnEmptyBuffer);
        } else if self.single_cursor_at_buffer_start(ctx) {
            ctx.emit(Event::BackspaceAtBeginningOfBuffer);
        }

        // Only select left for empty selections
        self.edit(
            ctx,
            Edits::new().with_update_buffer(
                PlainTextEditorViewAction::Backspace,
                EditOrigin::UserInitiated,
                |editor_model, ctx| {
                    if editor_model.consecutive_autocomplete_insertion_edits_counter() > 0 {
                        editor_model.remove_before_and_after_cursor(ctx);
                    } else {
                        editor_model.backspace(ctx);
                    }
                },
            ),
        );
    }

    /// For all cursors, delete the character to the right of the cursor. For all selections, delete
    /// the characters in the selection.
    pub fn delete(&mut self, ctx: &mut ViewContext<Self>) {
        // Do not perform this edit if it would do nothing (to avoid adding to the UndoStack).
        if self.single_cursor_at_buffer_end(ctx) {
            return;
        }
        self.edit(
            ctx,
            Edits::new().with_update_buffer(
                PlainTextEditorViewAction::Delete,
                EditOrigin::UserInitiated,
                |editor_model, ctx| {
                    if editor_model.consecutive_autocomplete_insertion_edits_counter() > 0 {
                        editor_model.remove_before_and_after_cursor(ctx);
                    } else {
                        editor_model.delete(ctx);
                    }
                },
            ),
        );
    }

    pub(super) fn delete_all(
        &mut self,
        direction: CutDirection,
        cut: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        let buffer = self.editor_model.as_ref(ctx).buffer(ctx);
        let map = self.editor_model.as_ref(ctx).display_map(ctx);

        let ranges = self
            .editor_model
            .as_ref(ctx)
            .selections(ctx)
            .iter()
            .map(|selection| {
                let start = selection.start().to_display_point(map, ctx).unwrap();
                let end = selection.end().to_display_point(map, ctx).unwrap();
                match direction {
                    CutDirection::Right => {
                        start..DisplayPoint::new(end.row(), buffer.line_len(end.row()).unwrap())
                    }
                    CutDirection::Left => {
                        let mut start = DisplayPoint::new(start.row(), 0);
                        if start == end {
                            // if the line was empty, move to the previous one
                            let head = selection.head().to_char_offset(buffer).unwrap();
                            start = head
                                .saturating_sub(&1.into())
                                .to_point(buffer)
                                .expect("Head offset should exist")
                                .to_display_point(map, ctx)
                                .expect("points should exist");
                        };
                        start..end
                    }
                }
            })
            .collect::<Vec<_>>();

        if cut {
            self.edit(
                ctx,
                Edits::new()
                    .with_update_buffer(
                        PlainTextEditorViewAction::CutAll,
                        EditOrigin::UserInitiated,
                        |editor_model, ctx| {
                            editor_model.shell_cut(ctx);
                        },
                    )
                    .with_change_selections(move |editor_model, ctx| {
                        editor_model
                            .select_ranges_by_display_point(ranges, ctx)
                            .expect("points should exist");
                    }),
            );
        } else {
            let ranges = ranges
                .iter()
                .map(|range| {
                    range
                        .start
                        .to_char_offset(map, Bias::Left, buffer, ctx)
                        .unwrap()
                        .as_usize()
                        ..range
                            .end
                            .to_char_offset(map, Bias::Left, buffer, ctx)
                            .unwrap()
                            .as_usize()
                })
                .collect::<Vec<_>>();

            self.edit(
                ctx,
                Edits::new().with_update_buffer(
                    PlainTextEditorViewAction::DeleteAll,
                    EditOrigin::UserInitiated,
                    move |editor_model, ctx| {
                        if let Err(error) = editor_model.buffer_edit(
                            merge_ranges(ranges).into_iter().map(|range| {
                                CharOffset::from(range.start)..CharOffset::from(range.end)
                            }),
                            "",
                            ctx,
                        ) {
                            log::error!("error deleting all (direction {direction:?}): {error}");
                        };
                    },
                ),
            );
        }
    }

    pub fn clear_and_copy_lines(&mut self, ctx: &mut ViewContext<Self>) {
        self.edit(
            ctx,
            Edits::new()
                .with_update_buffer(
                    PlainTextEditorViewAction::ClearAndCopyLines,
                    EditOrigin::UserInitiated,
                    |editor_model, ctx| {
                        editor_model.shell_cut(ctx);
                    },
                )
                .with_change_selections(|editor_model, ctx| {
                    let map = editor_model.display_map(ctx);
                    let buffer = editor_model.buffer(ctx);

                    let ranges = editor_model
                        .selections(ctx)
                        .iter()
                        .map(|selection| {
                            let position = selection.start().to_display_point(map, ctx).unwrap();
                            let row = position.row();
                            DisplayPoint::new(row, 0)
                                ..DisplayPoint::new(row, buffer.line_len(row).unwrap())
                        })
                        .collect::<Vec<_>>();

                    editor_model
                        .select_ranges_by_display_point(ranges, ctx)
                        .expect("range should exist");
                }),
        );
    }

    pub fn clear_lines(&mut self, ctx: &mut ViewContext<Self>) {
        self.edit(
            ctx,
            Edits::new().with_update_buffer(
                PlainTextEditorViewAction::ClearLines,
                EditOrigin::UserInitiated,
                |editor_model, ctx| {
                    let buffer = editor_model.buffer(ctx);
                    let row_ranges = merge_ranges(
                        editor_model
                            .selections(ctx)
                            .iter()
                            .map(|selection| {
                                let start = selection.start().to_point(buffer).unwrap().row;
                                let end = selection.end().to_point(buffer).unwrap().row;
                                (start as usize)..(end as usize + 1)
                            })
                            .collect::<Vec<_>>(),
                    );

                    if let Err(error) = editor_model.buffer_edit(
                        row_ranges
                            .iter()
                            .map(|row_range| {
                                Point::new(row_range.start as u32, 0)
                                    .to_char_offset(buffer)
                                    .unwrap()
                                    ..Point::new(
                                        row_range.end as u32 - 1,
                                        buffer.line_len(row_range.end as u32 - 1).unwrap(),
                                    )
                                    .to_char_offset(buffer)
                                    .unwrap()
                            })
                            .collect::<Vec<_>>(),
                        "",
                        ctx,
                    ) {
                        log::error!("error clearing lines: {error}");
                    }
                },
            ),
        );
    }

    pub fn undo(&mut self, ctx: &mut ViewContext<Self>) {
        self.editor_model.update(ctx, |editor_model, ctx| {
            editor_model.undo(ctx);
        });
    }

    pub fn redo(&mut self, ctx: &mut ViewContext<Self>) {
        self.editor_model.update(ctx, |editor_model, ctx| {
            editor_model.redo(ctx);
        });
    }

    /// Mark the cursor as visible and schedule the next cursor blink at the right interval.
    pub(super) fn reset_cursor_blink_timer(&mut self, ctx: &mut ViewContext<Self>) {
        self.cursors_visible = true;
        ctx.notify();

        let epoch = self.next_blink_epoch();
        let _ = ctx.spawn(
            async move {
                Timer::after(CURSOR_BLINK_INTERVAL).await;
                epoch
            },
            Self::blink_cursors,
        );
    }

    /// Commits the currently composed text from the IME (if there is any) to properly handle one of the following:
    /// - a new selection
    /// - clicking outside of the editor
    pub(super) fn maybe_commit_incomplete_ime_text(&mut self, ctx: &mut ViewContext<Self>) {
        let marked_text_state = self
            .editor_model
            .read(ctx, |editor_model, ctx| editor_model.marked_text_state(ctx));
        if matches!(marked_text_state, MarkedTextState::Inactive) {
            return;
        }
        self.edit(
            ctx,
            Edits::new().with_update_buffer(
                PlainTextEditorViewAction::UpdateMarkedText,
                EditOrigin::UserTyped,
                |editor_model, ctx| {
                    editor_model.commit_incomplete_marked_text(ctx);
                },
            ),
        );
        ctx.notify();
    }

    pub(super) fn set_marked_text(
        &mut self,
        marked_text: &str,
        selected_range: &Range<usize>,
        ctx: &mut ViewContext<Self>,
    ) {
        if !FeatureFlag::ImeMarkedText.is_enabled() {
            return;
        }

        let cursor_colors = (self.get_cursor_colors_fn)(ctx);
        self.edit(
            ctx,
            Edits::new().with_update_buffer_options(
                PlainTextEditorViewAction::UpdateMarkedText,
                EditOrigin::UserTyped,
                // We don't want marked text updates to be sent to be a CRDT operation.
                UpdateBufferOption::IsEphemeral,
                |editor_model, ctx| {
                    editor_model.update_marked_text(
                        marked_text,
                        Some(TextStyle::new().with_underline_color(cursor_colors.cursor.into())),
                        selected_range,
                        ctx,
                    );
                },
            ),
        );
        ctx.notify();
    }

    pub(super) fn clear_marked_text(&mut self, ctx: &mut ViewContext<Self>) {
        if !FeatureFlag::ImeMarkedText.is_enabled() {
            return;
        }

        self.editor_model.update(ctx, |editor_model, ctx| {
            editor_model.clear_marked_text(ctx);
        });
    }
}
