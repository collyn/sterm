//! Autosuggestions and placeholder text.

use super::*;

impl EditorView {
    /// Set an autosuggestion that is rendered natively within the editor as "ghosted" text. This
    /// autosuggestion will continue to be displayed as long as the text in the editor stays the
    /// same or a user inserts a prefix of autosuggestion text.
    pub fn set_autosuggestion(
        &mut self,
        text: impl Into<String>,
        location: AutosuggestionLocation,
        autosuggestion_type: AutosuggestionType,
        ctx: &mut ViewContext<Self>,
    ) {
        let buffer_snapshot = self.autosuggestion_basis(location, ctx);

        if let Some(buffer_text) = buffer_snapshot {
            let text = text.into();
            let full_suggestion = format!("{buffer_text}{text}");

            self.autosuggestion_state = Some(Arc::new(AutosuggestionState {
                buffer_snapshot: buffer_text,
                original_autosuggestion_text: text.clone(),
                current_autosuggestion_text: Some(text),
                autosuggestion_type,
                location,
            }));

            self.autosuggestion_ignore_view.update(ctx, |view, _ctx| {
                view.set_current_autosuggestion(Some(full_suggestion));
            });

            ctx.notify();
        }
    }

    /// Set placeholder text that appears when buffer matches the given prefix.
    /// Use empty string prefix "" for the default placeholder (shown when buffer is empty).
    pub fn set_placeholder_text_with_prefix(
        &mut self,
        prefix: impl Into<String>,
        text: impl Into<String>,
        ctx: &mut ViewContext<Self>,
    ) {
        Arc::make_mut(&mut self.placeholder_texts).insert(prefix.into(), text.into());
        ctx.notify();
    }

    /// Convenience method for setting the default placeholder (empty prefix).
    pub fn set_placeholder_text(&mut self, text: impl Into<String>, ctx: &mut ViewContext<Self>) {
        self.set_placeholder_text_with_prefix("", text, ctx);
    }

    #[cfg(test)]
    pub fn placeholder_text(&self, prefix: &str) -> Option<&str> {
        self.placeholder_texts.get(prefix).map(String::as_str)
    }

    /// Sets the current command x-ray state.  Even though the x-ray rendering is
    /// handled at the level of the input, the x-ray description needs to be cached
    /// on the editor view so that the editor element can do hit testing on the token
    /// boundaries when there is a mouse move.
    pub fn set_command_x_ray(&mut self, description: Arc<Description>) {
        self.command_x_ray_state = Some(description);
    }

    /// Returns the current command x ray description, if there is one set.
    pub fn get_command_x_ray(&self) -> Option<Arc<Description>> {
        self.command_x_ray_state.clone()
    }

    /// Clears any current command x-ray state, and marks the
    pub fn clear_command_x_ray(&mut self) {
        let state = &mut *self
            .command_x_ray_mouse_handle
            .lock()
            .expect("should get mouse handle lock");
        if let Some(state) = state {
            state.user_dismissed = true;
        }
        self.command_x_ray_state = None;
    }

    /// Clears the current autosuggestion (ghosted text).
    /// Next command state is not cleared so it may be used to populate an autosuggestion again.
    pub fn clear_autosuggestion(&mut self, ctx: &mut ViewContext<Self>) {
        self.autosuggestion_state.take();

        // Clear the current autosuggestion from the ignore view
        self.autosuggestion_ignore_view.update(ctx, |view, _ctx| {
            view.set_current_autosuggestion(None);
        });

        ctx.notify();
    }

    /// Remove a specific placeholder by prefix.
    pub fn clear_placeholder_text_with_prefix(
        &mut self,
        prefix: &str,
        ctx: &mut ViewContext<Self>,
    ) {
        Arc::make_mut(&mut self.placeholder_texts).remove(prefix);
        ctx.notify();
    }

    /// Convenience method for clearing the default placeholder (empty prefix).
    pub fn clear_placeholder_text(&mut self, ctx: &mut ViewContext<Self>) {
        self.clear_placeholder_text_with_prefix("", ctx);
    }

    /// Clear all placeholder texts.
    pub fn clear_all_placeholder_text(&mut self) {
        self.placeholder_texts = Arc::new(HashMap::new());
    }

    pub fn move_to_line_end_no_autosuggestions(&mut self, ctx: &mut ViewContext<Self>) {
        self.change_selections(ctx, |editor_model, ctx| {
            editor_model.cursor_line_end(false, ctx);
        });
    }

    pub(super) fn insert_autosuggestion_from_action(&mut self, ctx: &mut ViewContext<Self>) {
        // This method is only called from an `InsertAutosuggestion` action, so if
        // this boolean is true, then this method was triggered by a Tab keypress.
        let is_insert_autosuggestion_bound_to_tab =
            keybinding_name_to_keystroke(ACCEPT_AUTOSUGGESTION_KEYBINDING_NAME, ctx)
                .map(|keystroke| keystroke.key == "tab")
                .unwrap_or_default();

        // If there is an active autosuggestion, we always insert it. Otherwise,
        // if a Tab keypress triggered this handler, we fall back to the handler
        // for Tab. We need to do this so setting Tab to insert autosuggestions
        // doesn't prevent users from using Tab to navigate between editor fields.
        //
        // Ideally we would handle the InsertAutosuggestion action in the Input
        // view to avoid this, but limitations in the UI Framework prevent this
        // from being a valid solution currently.
        if self.active_autosuggestion() {
            self.insert_full_autosuggestion(ctx);
        } else if is_insert_autosuggestion_bound_to_tab {
            self.tab(ctx);
        }
    }

    /// Wrapper method around insert_autosuggestion to accept the whole suggestion.
    pub(super) fn insert_full_autosuggestion(&mut self, ctx: &mut ViewContext<Self>) {
        self.insert_autosuggestion(|text| text.chars().count(), ctx);
    }

    /// Inserts autosuggestion text into the buffer.
    /// The insert_fn closure is used to determine how much of the autosuggestion should get
    /// accepted. Usually this is the whole thing, but it may be less for word-based navigation.
    /// Note the insert_full_autosuggestion wrapper method for accepting the full autosuggestion.
    pub(super) fn insert_autosuggestion<F, B>(&mut self, insert_fn: F, ctx: &mut ViewContext<Self>)
    where
        B: Into<CharOffset>,
        F: Fn(&str) -> B,
    {
        if !self.can_edit(ctx) {
            return;
        }
        let Some(current_autosuggestion_state) = self.autosuggestion_state.take() else {
            return;
        };
        let Some(current_autosuggestion_text) = current_autosuggestion_state
            .current_autosuggestion_text
            .as_ref()
        else {
            return;
        };

        // Ensure the cursor is at the end of the line before inserting
        self.move_to_buffer_end(ctx);

        let split_char_offset = insert_fn(current_autosuggestion_text).into();

        let (insertion_text, remaining_autosuggestion): (String, String) =
            current_autosuggestion_text
                .chars()
                .enumerate()
                .partition_map(|(i, c)| {
                    if i < split_char_offset.as_usize() {
                        Either::Left(c)
                    } else {
                        Either::Right(c)
                    }
                });

        if !remaining_autosuggestion.is_empty() {
            let new_autosuggestion_state = AutosuggestionState {
                buffer_snapshot: current_autosuggestion_state.buffer_snapshot.clone(),
                original_autosuggestion_text: current_autosuggestion_state
                    .original_autosuggestion_text
                    .clone(),
                current_autosuggestion_text: Some(remaining_autosuggestion.to_owned()),
                location: current_autosuggestion_state.location,
                autosuggestion_type: current_autosuggestion_state.autosuggestion_type.clone(),
            };
            self.autosuggestion_state = Some(Arc::new(new_autosuggestion_state));
        }

        let buffer_char_length = self.buffer_text(ctx).chars().count();
        ctx.emit(Event::AutosuggestionAccepted {
            insertion_length: insertion_text.len(),
            buffer_char_length,
            autosuggestion_type: current_autosuggestion_state.autosuggestion_type.clone(),
        });

        self.edit(
            ctx,
            Edits::new().with_update_buffer(
                PlainTextEditorViewAction::AutoSuggestion,
                EditOrigin::UserInitiated,
                move |editor_model, ctx| {
                    editor_model.insert_internal(
                        &insertion_text,
                        None,
                        SelectionInsertion::No,
                        ctx,
                    );
                },
            ),
        );
    }

    /// If the autosuggestion is location-less (e.g., the input view), the autosuggestion beginning is the
    /// very end of the buffer. If the autosuggestion has a location (e.g., notebooks), it's
    /// the end of the line that is the basis for the autosuggestion.
    pub fn single_cursor_at_autosuggestion_beginning(&mut self, ctx: &AppContext) -> bool {
        if let Some(location) = self.autosuggestion_location() {
            match location {
                AutosuggestionLocation::EndOfBuffer => self.single_cursor_at_buffer_end(ctx),
                AutosuggestionLocation::Inline(line_ix) => {
                    if self.editor_model.as_ref(ctx).is_single_cursor_only(ctx) {
                        let buffer = self.editor_model.as_ref(ctx).buffer(ctx);
                        let line_length = buffer
                            .line_len(line_ix as u32)
                            .expect("line should contain a length");
                        let cursor = self
                            .first_selection(ctx)
                            .end()
                            .to_point(buffer)
                            .expect("selection anchor should convert to point");
                        cursor.row == line_ix as u32 && cursor.column == line_length
                    } else {
                        false
                    }
                }
            }
        } else {
            false
        }
    }

    /// Font family of this editor's placeholder text.
    pub fn placeholder_font_family(&self, appearance: &Appearance) -> FamilyId {
        self.text_options
            .font_family_override
            .unwrap_or_else(|| appearance.monospace_font_family())
    }

    pub fn placeholder_text_exists(&self) -> bool {
        !self.placeholder_texts.is_empty()
    }

    pub fn active_autosuggestion(&self) -> bool {
        self.autosuggestion_state
            .as_ref()
            .is_some_and(|s| s.is_active())
    }

    pub fn active_autosuggestion_type(&self) -> Option<&AutosuggestionType> {
        self.autosuggestion_state
            .as_ref()
            .map(|s| &s.autosuggestion_type)
    }

    pub fn current_autosuggestion_text(&self) -> Option<&str> {
        self.autosuggestion_state
            .as_ref()
            .and_then(|state| state.current_autosuggestion_text.as_deref())
    }

    pub fn autosuggestion_location(&self) -> Option<AutosuggestionLocation> {
        self.autosuggestion_state
            .as_ref()
            .map(|state| state.location)
    }

    /// Returns an option around the string that represents the current state of whatever content
    /// was used to generate the autosuggestion. Either the entire buffer OR one line of it.
    pub(super) fn autosuggestion_basis(
        &self,
        location: AutosuggestionLocation,
        ctx: &mut ViewContext<Self>,
    ) -> Option<String> {
        match location {
            AutosuggestionLocation::EndOfBuffer => Some(self.buffer_text(ctx)),
            AutosuggestionLocation::Inline(line_ix) => {
                let buffer = self.model().as_ref(ctx).buffer(ctx);
                buffer.line(line_ix as u32).ok()
            }
        }
    }

    /// Update autosuggestion state based on the result of an edit. First check if the buffer text
    /// when the autosuggestion was initially inserted is still in the buffer. If so, remove the
    /// characters from the end of the buffer that weren't in the buffer at the time the
    /// autosuggestion was set. If these characters are a prefix of the original autosuggestion,
    /// update the current autosuggestion text to be the original autosuggestion text minus the
    /// prefix that is already inserted in the buffer.
    pub(super) fn update_autosuggestion_state(&mut self, ctx: &mut ViewContext<EditorView>) {
        if let Some(autosuggestion_state) = self.autosuggestion_state.take() {
            // Retrieve the current state of the buffer. If the autosuggestion is location-less,
            // the buffer is the entire buffer text. If the autosuggestion belongs to a line,
            // the buffer is just that line
            let autosuggestion_basis =
                self.autosuggestion_basis(autosuggestion_state.location, ctx);
            if autosuggestion_basis.is_none() {
                return;
            }
            let current_buffer_text_for_autosuggestion =
                autosuggestion_basis.expect("autosuggestion basis should exist");

            // Ensure the buffer text at the time the autosuggestion was sent is still in the
            // buffer.
            if let Some(added_buffer_text) = current_buffer_text_for_autosuggestion
                .strip_prefix(autosuggestion_state.buffer_snapshot.as_str())
            {
                // Update the current autosuggestion text if any of text added to the buffer is a
                // prefix of the autosuggestion.
                let mut new_autosuggestion_text = None;
                // For PowerShell, the prefix may be case-insensitive since PowerShell
                // values/commands are case-insensitive.
                if self.shell_family == Some(ShellFamily::PowerShell)
                    && autosuggestion_state
                        .original_autosuggestion_text
                        .to_lowercase()
                        .starts_with(&added_buffer_text.to_lowercase())
                {
                    let suffix = &autosuggestion_state.original_autosuggestion_text
                        [added_buffer_text.len()..];
                    new_autosuggestion_text = Some(suffix.to_owned());
                }
                // For other shells, do case-sensitive prefix match.
                else if let Some(suffix) = autosuggestion_state
                    .original_autosuggestion_text
                    .strip_prefix(added_buffer_text)
                {
                    new_autosuggestion_text = Some(suffix.to_owned());
                }

                if let Some(new_autosuggestion_text) = new_autosuggestion_text {
                    let new_autosuggestion_state = AutosuggestionState {
                        buffer_snapshot: autosuggestion_state.buffer_snapshot.clone(),
                        original_autosuggestion_text: autosuggestion_state
                            .original_autosuggestion_text
                            .clone(),
                        current_autosuggestion_text: Some(new_autosuggestion_text.to_owned()),
                        location: autosuggestion_state.location,
                        autosuggestion_type: autosuggestion_state.autosuggestion_type.clone(),
                    };
                    self.autosuggestion_state = Some(Arc::new(new_autosuggestion_state));
                    return;
                }
            }

            self.autosuggestion_state = Some(Arc::new(AutosuggestionState {
                buffer_snapshot: autosuggestion_state.buffer_snapshot.clone(),
                original_autosuggestion_text: autosuggestion_state
                    .original_autosuggestion_text
                    .clone(),
                current_autosuggestion_text: None,
                location: autosuggestion_state.location,
                autosuggestion_type: autosuggestion_state.autosuggestion_type.clone(),
            }))
        }
    }
}
