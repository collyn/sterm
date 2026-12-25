//! Selections.

use super::*;

impl EditorView {
    pub fn set_remote_peer_selection_data(
        &mut self,
        replica_id: &ReplicaId,
        selection_data: PeerSelectionData,
        ctx: &mut ViewContext<Self>,
    ) {
        self.model().update(ctx, |model, ctx| {
            model.set_remote_peer_selection_data(replica_id, selection_data, ctx);
        });

        ctx.notify();
    }

    /// A helper function to make bare selection changes more ergonomic.
    pub(super) fn change_selections<C>(&mut self, ctx: &mut ViewContext<Self>, change_selections: C)
    where
        C: FnOnce(&mut EditorModel, &mut ModelContext<EditorModel>),
    {
        self.edit(ctx, Edits::new().with_change_selections(change_selections))
    }

    pub fn can_select<C: ModelAsRef>(&self, ctx: &C) -> bool {
        self.model().as_ref(ctx).can_select()
    }

    pub(super) fn select(&mut self, arg: &SelectAction, ctx: &mut ViewContext<Self>) {
        self.maybe_commit_incomplete_ime_text(ctx);
        if self.can_select(ctx) {
            if let SelectAction::Update { .. } | SelectAction::Extend { .. } = arg {}
            match arg {
                SelectAction::Begin { position, add } => {
                    self.begin_selection(position.point, position.clamp_direction, *add, ctx)
                }
                SelectAction::Update {
                    position,
                    scroll_position,
                } => self.update_selection(*position, *scroll_position, ctx),
                SelectAction::Extend {
                    position,
                    scroll_position,
                } => self.extend_selection(*position, *scroll_position, ctx),
                SelectAction::End => self.end_selection(ctx),
            }
        }
    }

    pub(super) fn begin_selection(
        &mut self,
        position: DisplayPoint,
        clamp_direction: ClampDirection,
        add: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        if !self.focused {
            ctx.focus_self();
            ctx.emit(Event::Activate);
            if self.select_all_on_focus {
                self.select_all(ctx);
                return;
            }
        }

        self.change_selections(ctx, |editor_model, ctx| {
            let cursor = display_point_to_anchor_clamped(editor_model, position, Bias::Left, ctx);

            let selection = LocalSelection {
                selection: Selection {
                    start: cursor.clone(),
                    end: cursor,
                    reversed: false,
                },
                clamp_direction,
                goal_start_column: None,
                goal_end_column: None,
            };

            let pending = Some(LocalPendingSelection {
                selection: selection.clone(),
                selection_mode: SelectionMode::Chars,
                starting_selection: selection.clone(),
                is_single_selection: !add,
            });

            let selections = if !add {
                vec1![selection]
            } else {
                editor_model.selections(ctx).clone()
            };

            editor_model.change_selections(
                LocalSelections {
                    pending,
                    selections,
                    marked_text_state: Default::default(),
                },
                ctx,
            );
        });
    }

    pub(super) fn update_selection(
        &mut self,
        position: DisplayPoint,
        scroll_position: Vector2F,
        ctx: &mut ViewContext<Self>,
    ) {
        self.change_selections(ctx, |editor_model, ctx| {
            if let Some(mut pending_selection) = editor_model.pending_selection(ctx).cloned() {
                let cursor =
                    display_point_to_anchor_clamped(editor_model, position, Bias::Left, ctx);

                pending_selection
                    .selection
                    .set_head(editor_model.buffer(ctx), cursor.clone());

                let new_selections = if pending_selection.is_single_selection {
                    let buffer = editor_model.buffer(ctx);
                    let mut selection = editor_model.first_selection(ctx).clone();
                    let selection_mode = pending_selection.selection_mode;
                    let starting_selection = pending_selection.starting_selection.clone();

                    // Variables used to compare position of current cursor relative to starting_selection
                    let ordering = cursor
                        .cmp(starting_selection.head(), buffer)
                        .expect("Anchors should be comparable");

                    let is_cursor_in_range = starting_selection.range(buffer).contains(
                        &cursor
                            .to_point(buffer)
                            .expect("Should be able to get point from cursor"),
                    );

                    // Update current selection based on head and tails of cursor and starting_selection,
                    // extending to nearby words or lines based on selection mode
                    let mut head = starting_selection.head().clone();
                    let mut tail = starting_selection.tail().clone();

                    match selection_mode {
                        SelectionMode::Lines => {
                            if ordering == Ordering::Greater {
                                // Select next line(s)
                                match buffer.line_len(position.row()) {
                                    Ok(end_col) => {
                                        head = buffer
                                            .anchor_before(Point::new(position.row(), end_col))
                                            .expect("Anchor should exist")
                                    }
                                    Err(_) => log::error!(
                                        "Update selection is called with invalid position"
                                    ),
                                }
                            } else if is_cursor_in_range || ordering == Ordering::Equal {
                                selection = starting_selection.clone();
                            } else {
                                // Select previous line(s)
                                tail = starting_selection.head().clone();
                                head = buffer
                                    .anchor_before(Point::new(position.row(), 0))
                                    .expect("Anchor should exist");
                            }
                        }
                        SelectionMode::Words => {
                            let selection_model = SemanticSelection::as_ref(ctx);
                            if ordering == Ordering::Greater {
                                // Select next word(s)
                                head = editor_model.get_word_end(
                                    position,
                                    selection_model.word_boundary_policy(),
                                    ctx,
                                );
                            } else if is_cursor_in_range || ordering == Ordering::Equal {
                                selection = starting_selection.clone();
                            } else {
                                // Select previous word(s)
                                tail = starting_selection.head().clone();
                                head = editor_model.get_word_start(
                                    position,
                                    selection_model.word_boundary_policy(),
                                    ctx,
                                );
                            }
                        }
                        SelectionMode::Chars => {
                            head = cursor;
                        }
                    }

                    selection.set_head(buffer, head);
                    selection.set_tail(buffer, tail);

                    // Update the current selection to display the correct selection while dragging.
                    // And update the pending selection to display the correct selection after release.
                    LocalSelections {
                        selections: vec1![selection.clone()],
                        pending: Some(LocalPendingSelection {
                            selection,
                            selection_mode,
                            starting_selection,
                            is_single_selection: true,
                        }),
                        marked_text_state: Default::default(),
                    }
                } else {
                    LocalSelections {
                        pending: Some(pending_selection.clone()),
                        selections: editor_model.selections(ctx).clone(),
                        marked_text_state: Default::default(),
                    }
                };

                editor_model.change_selections(new_selections, ctx);
            } else {
                log::error!("update_selection dispatched with no pending selection");
            }
        });

        *self.scroll_position.lock() = scroll_position;
    }

    pub(super) fn extend_selection(
        &mut self,
        position: DisplayPoint,
        scroll_position: Vector2F,
        ctx: &mut ViewContext<Self>,
    ) {
        if !self.focused {
            ctx.focus_self();
            ctx.emit(Event::Activate);
        }

        self.change_selections(ctx, |editor_model, ctx| {
            let cursor = display_point_to_anchor_clamped(editor_model, position, Bias::Left, ctx);

            let mut selection = editor_model.first_selection(ctx).clone();
            selection.set_head(editor_model.buffer(ctx), cursor);
            editor_model.change_selections(vec1![selection], ctx);
        });

        *self.scroll_position.lock() = scroll_position;
        ctx.notify();
    }

    pub(super) fn end_selection(&mut self, ctx: &mut ViewContext<Self>) {
        self.change_selections(ctx, |editor_model, ctx| {
            if let Some(pending_selection) = editor_model.pending_selection(ctx).cloned() {
                // Insert the starting selection.
                let new_selections = if pending_selection.is_single_selection {
                    vec1![pending_selection.starting_selection]
                } else {
                    let mut new_selections = editor_model.selections(ctx).clone();
                    let ix = editor_model.selection_insertion_index(
                        pending_selection.starting_selection.start(),
                        ctx,
                    );
                    new_selections.insert(ix, pending_selection.starting_selection);
                    new_selections
                };
                // This will also clear the pending selection.
                editor_model.change_selections(new_selections, ctx);

                // Insert the pending selection itself.
                let mut new_selections = editor_model.selections(ctx).clone();
                let ix = editor_model
                    .selection_insertion_index(pending_selection.selection.start(), ctx);
                new_selections.insert(ix, pending_selection.selection);
                editor_model.change_selections(new_selections, ctx);
            } else {
                log::error!("end_selection dispatched with no pending selection");
            }
        });
    }

    pub fn select_line(&mut self, position: &DisplayPoint, ctx: &mut ViewContext<Self>) {
        let row = position.row();

        self.change_selections(ctx, |editor_model, ctx| {
            let buffer = editor_model.buffer(ctx);
            match buffer.line_len(row) {
                Ok(end_col) => {
                    let selection = LocalSelection {
                        selection: Selection {
                            start: buffer
                                .anchor_after(Point::new(row, 0))
                                .expect("Anchor should exist"),
                            end: buffer
                                .anchor_before(Point::new(row, end_col))
                                .expect("Anchor should exist"),
                            reversed: false,
                        },
                        clamp_direction: Default::default(),
                        goal_start_column: None,
                        goal_end_column: None,
                    };

                    // Continue expecting selection
                    editor_model.change_selections(
                        LocalSelections {
                            pending: Some(LocalPendingSelection {
                                selection: selection.clone(),
                                selection_mode: SelectionMode::Lines,
                                starting_selection: selection.clone(),
                                is_single_selection: true,
                            }),
                            selections: vec1![selection],
                            marked_text_state: Default::default(),
                        },
                        ctx,
                    );
                }
                Err(_) => {
                    log::error!("select_line is called with invalid position");
                }
            }
        });
    }

    /// This method connects the Editor to the SemanticSelection to implement smart-select. There
    /// is also a GridHandler::smart_search equivalent. As the SemanticSelection operates on a
    /// string and a byte index, we need some glue code to extract a string from the Editor's
    /// Buffer and convert the position of the click into a byte position. Smart-select is based
    /// on regex and that crate returns matches as byte offsets, not char offsets.
    /// The steps are as follows:
    ///
    /// 1. Get the "window", the consecutive non-space characters next to the cursor that might
    ///    contain a smart-select pattern, and extract as a string.
    /// 2. Convert the start of that window to a byte offset.
    /// 3. Convert the click position from a DisplayPoint to a byte offset.
    /// 4. Pass to SemanticSelection::smart_search to see if a smart-select patterns exist.
    /// 5. If a pattern is found, it will be returned as a range of byte offsets, which need to be
    ///    converted to Anchors so the Editor can turn it into a selection.
    pub(super) fn smart_select(
        click_point: DisplayPoint,
        editor: &mut EditorModel,
        ctx: &mut ModelContext<EditorModel>,
    ) -> Option<(Anchor, Anchor)> {
        let word_start =
            editor.get_word_start(click_point, WordBoundariesPolicy::OnlyWhitespace, ctx);
        let word_end = editor.get_word_end(click_point, WordBoundariesPolicy::OnlyWhitespace, ctx);

        let buffer = editor.buffer(ctx);
        let nonblank_word = buffer.text_for_range(word_start.clone()..word_end).ok()?;
        let start_offset = word_start.to_byte_offset(buffer).ok()?;

        let map = editor.display_map(ctx);
        let click_offset = map
            .anchor_before(click_point, Bias::Left, ctx)
            .ok()?
            .to_byte_offset(buffer)
            .ok()?;

        SemanticSelection::as_ref(ctx)
            .smart_search(&nonblank_word, click_offset - start_offset)
            .and_then(|range| {
                let match_start = buffer.point_for_offset(start_offset + range.start).ok()?;
                let match_end = buffer.point_for_offset(start_offset + range.end).ok()?;
                Some((
                    map.anchor_before(
                        match_start.to_display_point(map, ctx).ok()?,
                        Bias::Left,
                        ctx,
                    )
                    .ok()?,
                    map.anchor_before(match_end.to_display_point(map, ctx).ok()?, Bias::Right, ctx)
                        .ok()?,
                ))
            })
    }

    /// This method is triggered by the initial double-click selection (not a drag). The way the
    /// selection range expands depends on user settings stored in SemanticSelection. Smart-select may
    /// be enabled, and if not, the word-breaking characters may have been overridden.
    pub fn select_word(&mut self, position: &DisplayPoint, ctx: &mut ViewContext<Self>) {
        let position = *position;

        self.change_selections(ctx, |editor_model, ctx| {
            // SemanticSelection determines the editor's word definition via the policy
            let policy = SemanticSelection::as_ref(ctx).word_boundary_policy();

            // first, get the normal, non-smart-selection
            let mut start = editor_model.get_word_start(position, policy.clone(), ctx);
            let mut end = editor_model.get_word_end(position, policy, ctx);

            // run smart-select. reassign the selection start/end only if the results are a
            // LARGER bound than normal selection. this is because smart-selection might
            // sometimes match smaller parts that shouldn't actually override normal selection
            if let Some((smart_start, smart_end)) = Self::smart_select(position, editor_model, ctx)
            {
                if let Ok(Ordering::Less) = smart_start.cmp(&start, editor_model.buffer(ctx)) {
                    start = smart_start
                }
                if let Ok(Ordering::Greater) = smart_end.cmp(&end, editor_model.buffer(ctx)) {
                    end = smart_end
                }
            }

            let selection = LocalSelection {
                selection: Selection {
                    start,
                    end,
                    reversed: false,
                },
                clamp_direction: Default::default(),
                goal_start_column: None,
                goal_end_column: None,
            };

            // Update selections to select word
            editor_model.change_selections(
                LocalSelections {
                    pending: Some(LocalPendingSelection {
                        selection: selection.clone(),
                        selection_mode: SelectionMode::Words,
                        starting_selection: selection.clone(),
                        is_single_selection: true,
                    }),
                    selections: vec1![selection],
                    marked_text_state: Default::default(),
                },
                ctx,
            );
        });
    }

    pub fn is_selecting(&self, ctx: &AppContext) -> bool {
        self.editor_model.as_ref(ctx).is_selecting(ctx)
    }

    #[cfg(test)]
    pub fn select_ranges<T>(&mut self, ranges: T, ctx: &mut ViewContext<Self>) -> Result<()>
    where
        T: IntoIterator<Item = Range<DisplayPoint>>,
    {
        self.change_selections(ctx, |editor_model, ctx| {
            editor_model
                .select_ranges_by_display_point(ranges, ctx)
                .unwrap();
        });

        Ok(())
    }

    pub fn selected_text<C: ModelAsRef>(&self, ctx: &C) -> String {
        self.editor_model.as_ref(ctx).selected_text(ctx)
    }

    pub fn selected_text_strings(&self, ctx: &mut ViewContext<Self>) -> Vec<String> {
        self.editor_model.as_ref(ctx).selected_text_strings(ctx)
    }

    pub fn start_byte_index_of_first_selection<A: ModelAsRef>(&self, ctx: &A) -> ByteOffset {
        let model = self.model().as_ref(ctx);
        let buffer = model.buffer(ctx);
        model
            .first_selection(ctx)
            .head()
            .to_byte_offset(buffer)
            .expect("Selection must be convertible to byte offset")
    }

    /// Returns the starting byte index position of the last selection.
    pub fn start_byte_index_of_last_selection<A: ModelAsRef>(&self, ctx: &A) -> ByteOffset {
        let model = self.model().as_ref(ctx);
        let buffer = model.buffer(ctx);
        model.last_selection(ctx).to_byte_offset(buffer).sorted().0
    }

    /// Returns the ending byte index position of the last selection.
    pub fn end_byte_index_of_last_selection<A: ModelAsRef>(&self, ctx: &A) -> ByteOffset {
        let model = self.model().as_ref(ctx);
        let buffer = model.buffer(ctx);
        model.last_selection(ctx).to_byte_offset(buffer).sorted().1
    }

    // Inserts selected text into buffer, without creating new undo items.
    pub fn insert_selected_text_to_buffer_ignoring_undo(
        &mut self,
        content: &str,
        ctx: &mut ViewContext<Self>,
    ) {
        self.edit(
            ctx,
            Edits::new().with_update_buffer_options(
                PlainTextEditorViewAction::InsertSelectedText,
                EditOrigin::UserInitiated,
                UpdateBufferOption::IsEphemeral,
                |model, ctx| {
                    model.insert_selected_text(content, ctx);
                },
            ),
        );
    }

    /// Clear any selections, leaving the cursor at the end of the first selection.
    pub fn clear_selections(&mut self, ctx: &mut ViewContext<Self>) {
        self.change_selections(ctx, |editor_model, ctx| {
            editor_model.clear_selections(ctx);
        });
    }

    pub fn insert_selected_text(&mut self, text: &str, ctx: &mut ViewContext<Self>) {
        self.edit(
            ctx,
            Edits::new().with_update_buffer(
                PlainTextEditorViewAction::InsertSelectedText,
                EditOrigin::UserInitiated,
                |editor_model, ctx| {
                    editor_model.insert_selected_text(text, ctx);
                },
            ),
        );
    }

    /// Selects the given ranges and replaces the text at the selection with the given `text`.
    pub fn select_and_replace(
        &mut self,
        text: &str,
        selection_ranges: impl IntoIterator<Item = Range<ByteOffset>>,
        action: PlainTextEditorViewAction,
        ctx: &mut ViewContext<Self>,
    ) {
        self.edit(
            ctx,
            Edits::new()
                .with_update_buffer(action, EditOrigin::UserInitiated, |editor_model, ctx| {
                    editor_model.insert(text, None /* text_style */, ctx);
                })
                .with_change_selections(|editor_model, ctx| {
                    editor_model
                        .select_ranges_by_offset(selection_ranges, ctx)
                        .expect("byte index selection should be insertable")
                }),
        );
    }

    /// Selects ranges by `ByteOffset`. Note if the selections specified in `ranges` are empty, the
    /// selections are not set since there must be at least one selection.
    pub fn select_ranges_by_byte_offset(
        &mut self,
        selection_ranges: impl IntoIterator<Item = Range<ByteOffset>>,
        ctx: &mut ViewContext<Self>,
    ) {
        self.change_selections(ctx, |editor_model, ctx| {
            editor_model
                .select_ranges_by_offset(selection_ranges, ctx)
                .expect("byte index selection should be insertable");
        });
    }

    pub fn select_to_line_start(&mut self, ctx: &mut ViewContext<Self>) {
        self.change_selections(ctx, |editor_model, ctx| {
            editor_model.cursor_line_start(true, ctx);
        });
    }

    pub fn reset_selections_to_point(&mut self, point: &Point, ctx: &mut ViewContext<Self>) {
        self.change_selections(ctx, |editor_model, ctx| {
            editor_model.reset_selections_to_point(point, ctx);
        });
    }

    pub fn select_to_line_end(&mut self, ctx: &mut ViewContext<Self>) {
        self.change_selections(ctx, |editor_model, ctx| {
            editor_model.cursor_line_end(true, ctx);
        });
    }

    pub fn select_left(&mut self, ctx: &mut ViewContext<Self>) {
        self.change_selections(ctx, |editor_model, ctx| {
            let buffer = editor_model.buffer(ctx);
            let map = editor_model.display_map(ctx);
            let mut new_selections = editor_model.selections(ctx).clone();
            for selection in new_selections.iter_mut() {
                let head = selection.head().to_display_point(map, ctx).unwrap();
                let cursor = map
                    .anchor_before(
                        movement::left(map, head, ctx, /* stop at line start */ false).unwrap(),
                        Bias::Left,
                        ctx,
                    )
                    .unwrap();
                selection.set_head(buffer, cursor);
                selection.goal_start_column = None;
                selection.goal_end_column = None;
            }
            editor_model.change_selections(new_selections, ctx);
        });
    }

    pub fn select_right(&mut self, ctx: &mut ViewContext<Self>) {
        self.change_selections(ctx, |editor_model, ctx| {
            let buffer = editor_model.buffer(ctx);
            let map = editor_model.display_map(ctx);

            let mut new_selections = editor_model.selections(ctx).clone();
            for selection in new_selections.iter_mut() {
                let head = selection.head().to_display_point(map, ctx).unwrap();
                let cursor = map
                    .anchor_before(
                        movement::right(map, head, ctx, false).unwrap(),
                        Bias::Right,
                        ctx,
                    )
                    .unwrap();
                selection.set_head(buffer, cursor);
                selection.goal_start_column = None;
                selection.goal_end_column = None;
            }
            editor_model.change_selections(new_selections, ctx);
        });
    }

    pub fn select_up(&mut self, ctx: &mut ViewContext<Self>) {
        if !self.single_line {
            self.change_selections(ctx, |editor_model, ctx| {
                let buffer = editor_model.buffer(ctx);
                let map = editor_model.display_map(ctx);
                let mut new_selections = editor_model.selections(ctx).clone();
                for selection in new_selections.iter_mut() {
                    let head = selection
                        .head()
                        .to_display_point(map, ctx)
                        .expect("Should be able to convert Anchor to DisplayPoint");

                    match map.up(head, selection.goal_end_column, selection.clamp_direction) {
                        Ok(result) => {
                            // We can't assume the display point is always valid because in the very rare case,
                            // two editor actions could be dispatched so close together that the re-render hasn't
                            // started for the first action. This would cause the SoftWrappedState to fall behind
                            // the FoldMap which is updated immediately upon buffer change and subsequently cause
                            // the returned MovementResult to be invalid.
                            //
                            // TODO: We should fix this synchronization issue eventually.
                            let cursor = match map.anchor_before(
                                result.point_and_clamp_direction.point,
                                Bias::Left,
                                ctx,
                            ) {
                                Ok(cursor) => cursor,
                                Err(e) => {
                                    log::warn!("Couldn't convert display point to anchor: {e}");
                                    return;
                                }
                            };

                            selection.set_head(buffer, cursor);
                            selection.goal_start_column = Some(result.goal_column);
                            selection.goal_end_column = Some(result.goal_column);
                            selection.clamp_direction =
                                result.point_and_clamp_direction.clamp_direction;
                        }
                        Err(err) => {
                            log::warn!("Failed to call DisplayMap#up {err:?}");
                        }
                    }
                }
                editor_model.change_selections(new_selections, ctx);
            });
        }
    }

    pub fn select_down(&mut self, ctx: &mut ViewContext<Self>) {
        if !self.single_line {
            self.change_selections(ctx, |editor_model, ctx| {
                let buffer = editor_model.buffer(ctx);
                let map = editor_model.display_map(ctx);

                let mut new_selections = editor_model.selections(ctx).clone();
                for selection in new_selections.iter_mut() {
                    let head = selection
                        .head()
                        .to_display_point(map, ctx)
                        .expect("Should be able to convert Anchor to DisplayPoint");
                    match map.down(head, selection.goal_end_column, selection.clamp_direction) {
                        Ok(result) => {
                            // We can't assume the display point is always valid because in the very rare case,
                            // two editor actions could be dispatched so close together that the re-render hasn't
                            // started for the first action. This would cause the SoftWrappedState to fall behind
                            // the FoldMap which is updated immediately upon buffer change and subsequently cause
                            // the returned MovementResult to be invalid.
                            //
                            // TODO: We should fix this synchronization issue eventually.
                            let cursor = match map.anchor_before(
                                result.point_and_clamp_direction.point,
                                Bias::Right,
                                ctx,
                            ) {
                                Ok(cursor) => cursor,
                                Err(e) => {
                                    log::warn!("Couldn't convert display point to anchor: {e}");
                                    return;
                                }
                            };

                            selection.set_head(buffer, cursor);
                            selection.goal_start_column = Some(result.goal_column);
                            selection.goal_end_column = Some(result.goal_column);
                            selection.clamp_direction =
                                result.point_and_clamp_direction.clamp_direction;
                        }
                        Err(err) => log::error!("Failed to call DisplayMap#down {err:?}"),
                    }
                }
                editor_model.change_selections(new_selections, ctx);
            });
        }
    }

    pub fn select_all(&mut self, ctx: &mut ViewContext<Self>) {
        ctx.emit(Event::EmacsBindingUsed);

        self.change_selections(ctx, |editor_model, ctx| {
            editor_model
                .select_ranges_by_offset([CharOffset::zero()..editor_model.buffer_len(ctx)], ctx)
                .unwrap();
        });
    }

    pub(super) fn expand_selections(&mut self, ctx: &mut ViewContext<Self>) {
        self.change_selections(ctx, |editor_model, ctx| {
            let buffer = editor_model.buffer(ctx);
            let map = editor_model.display_map(ctx);
            let mut new_selections = Vec::new();
            for selection in editor_model.selections(ctx).clone().iter_mut() {
                // Keep non-cursor-only selections the same
                if !selection.is_cursor_only(buffer) {
                    new_selections.push(selection.clone());
                    continue;
                }
                let start = selection.tail();
                let position = start
                    .to_display_point(map, ctx)
                    .unwrap()
                    .to_buffer_point(map, Bias::Left, ctx)
                    .unwrap();
                let word_end = buffer
                    .word_ends_from_offset_inclusive(position)
                    .unwrap()
                    .next();
                let word_start = buffer
                    .word_starts_backward_from_offset_inclusive(position)
                    .unwrap()
                    .next();
                if let (Some(start), Some(end)) = (word_start, word_end) {
                    new_selections.push(LocalSelection {
                        selection: Selection {
                            start: buffer.anchor_before(start).unwrap(),
                            end: buffer.anchor_before(end).unwrap(),
                            reversed: false,
                        },
                        clamp_direction: selection.clamp_direction,
                        goal_start_column: None,
                        goal_end_column: None,
                    });
                }
            }

            if let Ok(new_selections) = Vec1::try_from_vec(new_selections) {
                editor_model.change_selections(new_selections, ctx);
            }
        });
    }

    pub(super) fn select_next_occurrence(
        &mut self,
        ctx: &mut ViewContext<Self>,
        selected_text: String,
        start_offset: ByteOffset,
    ) {
        self.change_selections(ctx, |editor_model, ctx| {
            let buffer = editor_model.buffer(ctx);
            let map = editor_model.display_map(ctx);

            let buffer_text: String = buffer.text();
            let len = selected_text.len();
            let (before, after): (Vec<_>, Vec<_>) = buffer_text
                .match_indices(selected_text.as_str())
                .partition(|s| s.0 < start_offset.as_usize());

            for (i, _) in after.iter().chain(before.iter()) {
                let Ok(start) = buffer
                    .point_for_offset(ByteOffset::from(*i))
                    .and_then(|p| p.to_display_point(map, ctx))
                else {
                    log::warn!("Failed to convert start offset to point");
                    return;
                };
                let Ok(anchor_before_start) = map.anchor_before(start, Bias::Left, ctx) else {
                    log::warn!("Failed to find anchor before start point");
                    return;
                };

                let Ok(end) = buffer
                    .point_for_offset(ByteOffset::from(*i + len))
                    .and_then(|p| p.to_display_point(map, ctx))
                else {
                    log::warn!("Failed to convert end offset to point");
                    return;
                };
                let Ok(anchor_before_end) = map.anchor_before(end, Bias::Left, ctx) else {
                    log::warn!("Failed to find anchor before end point");
                    return;
                };

                if editor_model
                    .local_selections_intersecting_range(start..end, ctx)
                    .next()
                    .is_none()
                {
                    let selection = LocalSelection {
                        selection: Selection {
                            start: anchor_before_start,
                            end: anchor_before_end,
                            reversed: false,
                        },
                        clamp_direction: Default::default(),
                        goal_start_column: None,
                        goal_end_column: None,
                    };

                    let ix = editor_model.selection_insertion_index(selection.start(), ctx);
                    let mut new_selections = editor_model.selections(ctx).clone();
                    new_selections.insert(ix, selection);
                    editor_model.change_selections(new_selections, ctx);
                    return;
                }
            }

            // If we get there, then we didn't find a next occurrence.
            log::warn!("Unable to select next occurrence");
        });
    }

    pub(super) fn should_select_next_occurrence(&mut self, ctx: &ViewContext<Self>) -> bool {
        let buffer = self.editor_model.as_ref(ctx).buffer(ctx);
        let mut last_selected_text: Option<String> = None;

        for selection in self.selections(ctx).iter() {
            if selection.is_cursor_only(buffer) {
                return false;
            }
            let start = selection.start().to_char_offset(buffer).unwrap();
            let end = selection.end().to_char_offset(buffer).unwrap();
            let selected_text: String = buffer
                .chars_at(start)
                .unwrap()
                .take(end.as_usize() - start.as_usize())
                .collect();
            if last_selected_text.is_none() {
                last_selected_text = Some(selected_text.clone());
            }
            if last_selected_text != Some(selected_text) {
                return false;
            }
        }
        last_selected_text.is_some()
    }

    pub fn add_next_occurrence(&mut self, ctx: &mut ViewContext<Self>) {
        let buffer = self.editor_model.as_ref(ctx).buffer(ctx);
        if self.should_select_next_occurrence(ctx) {
            let first_selection = self.first_selection(ctx);
            let start_offset = first_selection.start().to_byte_offset(buffer).unwrap();
            let start = first_selection.start().to_char_offset(buffer).unwrap();
            let end = first_selection.end().to_char_offset(buffer).unwrap();
            let selected_text: String = buffer
                .chars_at(start)
                .unwrap()
                .take(end.as_usize() - start.as_usize())
                .collect();

            self.select_next_occurrence(ctx, selected_text, start_offset);
        } else {
            self.expand_selections(ctx);
        }
    }

    /// Adds a cursor above/below all existing selections.
    ///
    /// For non-empty selections [s..e], the characters above/below [s..e] (if any) become
    /// a new selection [s'..e'] and the new cursor is anchored to the end of e'.
    pub(super) fn add_cursor(
        &mut self,
        direction: NewCursorDirection,
        ctx: &mut ViewContext<Self>,
    ) {
        self.change_selections(ctx, |editor_model, ctx| {
            let map = editor_model.display_map(ctx);
            let mut new_selections = Vec::new();

            for selection in editor_model.selections(ctx).iter() {
                // Find the endpoints of selection as DPs.
                let start = selection
                    .start()
                    .to_display_point(map, ctx)
                    .expect("Should be able to get start point of selection.");
                let end = selection
                    .end()
                    .to_display_point(map, ctx)
                    .expect("Should be able to get end point of selection");

                // Determine the new start and end cursors after the vertical move.
                let start_result = match direction.move_cursor(
                    map,
                    start,
                    selection.goal_start_column,
                    selection.clamp_direction,
                ) {
                    Some(values) => values,
                    None => continue,
                };
                let end_result = match direction.move_cursor(
                    map,
                    end,
                    selection.goal_end_column,
                    selection.clamp_direction,
                ) {
                    Some(values) => values,
                    None => continue,
                };

                let new_start_cursor = map
                    .anchor_before(
                        start_result.point_and_clamp_direction.point,
                        Bias::Left,
                        ctx,
                    )
                    .expect("Should be able to get new start cursor based on new start point.");
                let new_end_cursor = map
                    .anchor_before(end_result.point_and_clamp_direction.point, Bias::Left, ctx)
                    .expect("Should be able to get new end cursor based on new end point");

                // Create a new selection at (new_start, new_end).
                new_selections.push(LocalSelection {
                    selection: Selection {
                        start: new_start_cursor,
                        end: new_end_cursor,
                        reversed: selection.reversed(),
                    },
                    clamp_direction: end_result.point_and_clamp_direction.clamp_direction,
                    goal_start_column: Some(start_result.goal_column),
                    goal_end_column: Some(end_result.goal_column),
                });
            }

            // Add all the new selections to the existing selections.
            for new_selection in new_selections {
                let ix = editor_model.selection_insertion_index(new_selection.start(), ctx);
                let mut new_selections = editor_model.selections(ctx).clone();
                new_selections.insert(ix, new_selection);
                editor_model.change_selections(new_selections, ctx);
            }
        });
    }

    pub fn fold_selected_ranges(&mut self, ctx: &mut ViewContext<Self>) {
        self.editor_model.update(ctx, |model, ctx| {
            model.fold_selected_ranges(ctx);
        });
        *self.autoscroll_requested.lock() = true;
    }

    pub(super) fn first_selection<'a, C: ModelAsRef>(&'a self, ctx: &'a C) -> &'a LocalSelection {
        self.editor_model.as_ref(ctx).first_selection(ctx)
    }

    pub(super) fn selections<'a, C: ModelAsRef>(&'a self, ctx: &'a C) -> &'a Vec1<LocalSelection> {
        self.editor_model.as_ref(ctx).selections(ctx)
    }

    pub fn num_selections<C: ModelAsRef>(&self, ctx: &C) -> usize {
        self.selections(ctx).len()
    }

    pub fn any_selections_span_entire_buffer<C: ModelAsRef>(&self, ctx: &C) -> bool {
        self.editor_model
            .as_ref(ctx)
            .any_selections_span_entire_buffer(ctx)
    }

    /// For every selection, we return an iterator of the chars preceding that selection.
    pub fn chars_preceding_selections<'a, C: ModelAsRef>(
        &'a self,
        ctx: &'a C,
    ) -> impl Iterator<Item = Chars<'a>> + 'a {
        self.editor_model
            .as_ref(ctx)
            .chars_preceding_selections(ctx)
    }

    /// Returns drawable selections data for local and remote peers.
    pub fn all_drawable_selections_data(
        &self,
        font_size: f32,
        avatar_size: f32,
        ctx: &AppContext,
    ) -> (
        LocalDrawableSelectionData,
        HashMap<ReplicaId, RemoteDrawableSelectionData>,
    ) {
        let local_selection_data = LocalDrawableSelectionData {
            colors: (self.get_cursor_colors_fn)(ctx),
            should_draw_cursors: self.should_draw_cursors(ctx),
        };

        // Convert a remote peer's selection data into an avatar component
        let appearance = Appearance::as_ref(ctx);
        let avatar_styles = UiComponentStyles {
            width: Some(avatar_size),
            height: Some(avatar_size),
            border_radius: Some(CornerRadius::with_all(Radius::Percentage(50.))),
            border_width: Some(1.),
            font_color: Some(ColorU::black()),
            font_family_id: Some(appearance.ui_font_family()),
            font_weight: Some(Weight::Bold),
            font_size: Some(font_size),
            ..Default::default()
        };

        let remote_selections_data = self
            .editor_model
            .as_ref(ctx)
            .registered_peers(ctx)
            .iter()
            .map(|(replica_id, peer)| {
                let color = peer.selection_data.colors.cursor;
                let avatar = Avatar::new(
                    peer.selection_data
                        .image_url
                        .clone()
                        .map(|url| AvatarContent::Image {
                            url,
                            display_name: peer.selection_data.display_name.clone(),
                        })
                        .unwrap_or(AvatarContent::DisplayName(
                            peer.selection_data.display_name.clone(),
                        )),
                    UiComponentStyles {
                        border_color: Some(color.into()),
                        background: Some(color.into()),
                        ..avatar_styles
                    },
                );

                let drawable_selections_data = RemoteDrawableSelectionData {
                    colors: peer.selection_data.colors,
                    should_draw_cursors: peer.selection_data.should_draw_cursors,
                    avatar,
                };

                (replica_id.clone(), drawable_selections_data)
            })
            .collect::<HashMap<_, _>>();

        (local_selection_data, remote_selections_data)
    }
}
