//! Cursor movement.

use super::*;

impl EditorView {
    pub fn set_propagate_vertical_navigation_keys(
        &mut self,
        propagate_vertical_navigation_keys: PropagateAndNoOpNavigationKeys,
    ) {
        self.propagate_vertical_navigation_keys = propagate_vertical_navigation_keys;
    }

    pub fn set_propagate_horizontal_navigation_keys(
        &mut self,
        propagate_horizontal_navigation_keys: PropagateHorizontalNavigationKeys,
    ) {
        self.propagate_horizontal_navigation_keys = propagate_horizontal_navigation_keys;
    }

    pub fn move_left(&mut self, stop_at_line_start: bool, ctx: &mut ViewContext<Self>) {
        self.change_selections(ctx, |editor_model, ctx| {
            let map = editor_model.display_map(ctx);
            let mut new_selections = editor_model.selections(ctx).clone();
            for selection in new_selections.iter_mut() {
                let start = selection.start().to_display_point(map, ctx).unwrap();
                let end = selection.end().to_display_point(map, ctx).unwrap();

                if start != end {
                    selection.set_end(selection.start().clone());
                } else {
                    let cursor = map
                        .anchor_before(
                            movement::left(map, start, ctx, stop_at_line_start)
                                .expect("moving left should return a valid DisplayPoint"),
                            Bias::Left,
                            ctx,
                        )
                        .expect("DisplayPoint should convert to an Anchor");
                    selection.set_start(cursor.clone());
                    selection.set_end(cursor);
                }
                selection.set_reversed(false);
                selection.goal_start_column = None;
                selection.goal_end_column = None;
                // When we are moving left, we should keep the cursor on the same line
                // in favor of the line above.
                selection.clamp_direction = ClampDirection::Down;
            }
            editor_model.change_selections(new_selections, ctx);
        });
    }

    pub fn move_to_line_start(&mut self, ctx: &mut ViewContext<Self>) {
        self.change_selections(ctx, |editor_model, ctx| {
            editor_model.cursor_line_start(false, ctx);
        });
    }

    pub fn move_to_paragraph_start(&mut self, ctx: &mut ViewContext<Self>) {
        // warp doesn't wrap the text, so basically each line is a paragraph.
        // this moves to the start of the paragraph (and the previous one if used multiple times).
        self.change_selections(ctx, |editor_model, ctx| {
            editor_model.move_cursor(
                false,
                |buffer, selection| {
                    let start = selection.head().to_point(buffer).unwrap();
                    if start.row > 0 && start.column == 0 {
                        return Point::new(start.row - 1, 0);
                    }
                    Point::new(start.row, 0)
                },
                ctx,
            );
        });
    }

    pub fn move_to_buffer_start(&mut self, ctx: &mut ViewContext<Self>) {
        self.change_selections(ctx, |editor_model, ctx| {
            editor_model.move_cursor(false, |_, _| Point::new(0, 0), ctx);
        });
    }

    pub fn cursor_home(&mut self, ctx: &mut ViewContext<Self>) {
        self.change_selections(ctx, |editor_model, ctx| {
            let map = editor_model.display_map(ctx);
            let buffer = editor_model.buffer(ctx);

            let mut new_selections = editor_model.selections(ctx).clone();
            for selection in new_selections.iter_mut() {
                let start = selection.start().to_display_point(map, ctx).unwrap();
                let string_start = buffer
                    .chars_at(
                        DisplayPoint::new(start.row(), 0)
                            .to_buffer_point(map, Bias::Left, ctx)
                            .unwrap(),
                    )
                    .unwrap()
                    .take_while(|c| c.is_whitespace())
                    .count();
                let cursor_start = {
                    if string_start == start.column() as usize {
                        0
                    } else {
                        string_start
                    }
                };
                let cursor = map
                    .anchor_before(
                        DisplayPoint::new(start.row(), cursor_start as u32),
                        Bias::Left,
                        ctx,
                    )
                    .unwrap();
                selection.set_selection(Selection {
                    start: cursor.clone(),
                    end: cursor,
                    reversed: false,
                });
                selection.goal_start_column = None;
                selection.goal_end_column = None;
            }
            editor_model.change_selections(new_selections, ctx);
        });
    }

    pub fn cmd_up(&mut self, ctx: &mut ViewContext<Self>) {
        if self.can_edit(ctx) {
            let point = Point::new(0, 0);
            let buffer = self.editor_model.as_ref(ctx).buffer(ctx);
            if self.single_cursor_on_first_row(ctx)
                && self.first_selection(ctx).start().to_point(buffer).unwrap() == point
            {
                ctx.emit(Event::CmdUpOnFirstRow);
            } else {
                self.cursor_top(ctx);
            }
        }
    }

    pub fn cursor_top(&mut self, ctx: &mut ViewContext<Self>) {
        self.change_selections(ctx, |editor_model, ctx| {
            let point = Point::new(0, 0);
            editor_model.reset_selections_to_point(&point, ctx);
        });
    }

    pub fn cursor_bottom(&mut self, ctx: &mut ViewContext<Self>) {
        self.change_selections(ctx, |editor_model, ctx| {
            let buffer = editor_model.buffer(ctx);
            let row = buffer.max_point().row;
            let col = buffer.line_len(row).unwrap();
            let point = Point::new(row, col);
            editor_model.reset_selections_to_point(&point, ctx);
        });
    }

    pub fn move_to_line_end(&mut self, ctx: &mut ViewContext<Self>) {
        if self.single_cursor_at_autosuggestion_beginning(ctx) {
            self.insert_full_autosuggestion(ctx);
        } else {
            self.change_selections(ctx, |editor_model, ctx| {
                editor_model.cursor_line_end(false, ctx);
            });
        }
    }

    pub fn move_to_buffer_end(&mut self, ctx: &mut ViewContext<Self>) {
        self.change_selections(ctx, |editor_model, ctx| {
            editor_model.move_to_buffer_end(false /* keep_selection */, ctx);
        });
    }

    pub fn move_to_paragraph_end(&mut self, ctx: &mut ViewContext<Self>) {
        self.change_selections(ctx, |editor_model, ctx| {
            editor_model.move_cursor(
                false,
                |buffer, selection| {
                    let end = selection.end().to_point(buffer).unwrap();
                    let paragraph_end = buffer.line_len(end.row).unwrap();
                    let max_point = buffer.max_point();
                    // we're at the end of paragraph, but not at the end of the text
                    if end.column == paragraph_end && end.row < max_point.row {
                        return Point::new(end.row + 1, buffer.line_len(end.row + 1).unwrap());
                    }
                    Point::new(end.row, buffer.line_len(end.row).unwrap())
                },
                ctx,
            );
        });
    }

    pub fn move_and_select_to_buffer_start(&mut self, ctx: &mut ViewContext<Self>) {
        self.change_selections(ctx, |editor_model, ctx| {
            editor_model.move_cursor(true, |_, _| Point::new(0, 0), ctx);
        });
    }

    pub fn move_and_select_to_buffer_end(&mut self, ctx: &mut ViewContext<Self>) {
        self.change_selections(ctx, |editor_model, ctx| {
            editor_model.move_cursor(true, |buffer, _| buffer.max_point(), ctx);
        });
    }

    pub fn cursor_end(&mut self, ctx: &mut ViewContext<Self>) {
        if self.single_cursor_at_autosuggestion_beginning(ctx) {
            self.insert_full_autosuggestion(ctx);
        } else {
            self.change_selections(ctx, |editor_model, ctx| {
                let map = editor_model.display_map(ctx);
                let mut new_selections = editor_model.selections(ctx).clone();
                for selection in new_selections.iter_mut() {
                    let end = selection
                        .end()
                        .to_display_point(map, ctx)
                        .expect("Should be able to get end point of selection.");
                    let cursor = map
                        .anchor_before(
                            DisplayPoint::new(
                                end.row(),
                                map.line_len(end.row(), ctx).expect(
                                    "Should be able to get length of line at selection end.",
                                ),
                            ),
                            Bias::Right,
                            ctx,
                        )
                        .unwrap();
                    selection.set_selection(Selection::single_cursor(cursor));
                    selection.goal_start_column = None;
                    selection.goal_end_column = None;
                }
                editor_model.change_selections(new_selections, ctx);
            });
        }
    }

    pub fn move_right(&mut self, stop_at_line_end: bool, ctx: &mut ViewContext<Self>) {
        if self.single_cursor_at_autosuggestion_beginning(ctx) {
            self.insert_full_autosuggestion(ctx);
        } else {
            self.change_selections(ctx, |editor_model, ctx| {
                let map = editor_model.display_map(ctx);
                let mut new_selections = editor_model.selections(ctx).clone();
                for selection in new_selections.iter_mut() {
                    let start = selection.start().to_display_point(map, ctx).unwrap();
                    let end = selection.end().to_display_point(map, ctx).unwrap();

                    if start != end {
                        selection.set_start(selection.end().clone());
                    } else {
                        let cursor = map
                            .anchor_before(
                                movement::right(map, end, ctx, stop_at_line_end)
                                    .expect("moving right should return a valid DisplayPoint"),
                                Bias::Right,
                                ctx,
                            )
                            .expect("DisplayPoint should convert to an Anchor");
                        selection.set_start(cursor.clone());
                        selection.set_end(cursor);
                    }
                    selection.set_reversed(false);
                    selection.goal_start_column = None;
                    selection.goal_end_column = None;
                    // When moving right, we should keep the cursor on the
                    // same line in favor of the line below.
                    selection.clamp_direction = ClampDirection::Up;
                }
                editor_model.change_selections(new_selections, ctx);
            });
        }
    }

    pub fn escape(&mut self, ctx: &mut ViewContext<Self>) {
        if self.can_select(ctx) {
            if FeatureFlag::ClearAutosuggestionOnEscape.is_enabled() {
                self.clear_autosuggestion(ctx);
            }

            if self.editor_model.as_ref(ctx).is_single_cursor_only(ctx) {
                ctx.emit(Event::Escape);
            } else {
                self.change_selections(ctx, |editor_model, ctx| {
                    editor_model.clear_selections(ctx);
                });
            }
        }
    }

    pub(super) fn cursor_forward_one_word(&mut self, select: bool, ctx: &mut ViewContext<Self>) {
        if self.single_cursor_at_autosuggestion_beginning(ctx) {
            self.insert_autosuggestion(move_single_word, ctx);
        } else {
            self.change_selections(ctx, |editor_model, ctx| {
                let buffer = editor_model.buffer(ctx);
                let map = editor_model.display_map(ctx);

                let mut new_selections = editor_model.selections(ctx).clone();
                for selection in new_selections.iter_mut() {
                    let end_position = if select {
                        selection.head().to_point(buffer).unwrap()
                    } else {
                        selection.end().to_point(buffer).unwrap()
                    };
                    if let Ok(mut boundaries) = buffer.word_ends_from_offset_exclusive(end_position)
                    {
                        let word_start = boundaries.next().unwrap_or(end_position);
                        let cursor = map
                            .anchor_before(
                                word_start.to_display_point(map, ctx).unwrap(),
                                Bias::Right,
                                ctx,
                            )
                            .unwrap();
                        if select {
                            selection.set_head(buffer, cursor);
                        } else {
                            selection.set_selection(Selection::single_cursor(cursor));
                        }
                        selection.goal_start_column = None;
                        selection.goal_end_column = None;
                    }
                }
                editor_model.change_selections(new_selections, ctx);
            });
        }
    }

    pub(super) fn cursor_backward_one_word(&mut self, select: bool, ctx: &mut ViewContext<Self>) {
        self.change_selections(ctx, |editor_model, ctx| {
            let buffer = editor_model.buffer(ctx);
            let map = editor_model.display_map(ctx);
            let mut new_selections = editor_model.selections(ctx).clone();
            for selection in new_selections.iter_mut() {
                let start_position = if select {
                    selection.head().to_point(buffer).unwrap()
                } else {
                    selection.start().to_point(buffer).unwrap()
                };
                if let Ok(mut word_starts) =
                    buffer.word_starts_backward_from_offset_exclusive(start_position)
                {
                    let word_start = word_starts.next().unwrap_or(start_position);
                    let cursor = map
                        .anchor_before(
                            word_start.to_display_point(map, ctx).unwrap(),
                            Bias::Left,
                            ctx,
                        )
                        .unwrap_or(Anchor::Start);
                    if select {
                        selection.set_head(buffer, cursor);
                    } else {
                        selection.set_selection(Selection::single_cursor(cursor));
                    }
                    selection.goal_start_column = None;
                    selection.goal_end_column = None;
                }
            }
            editor_model.change_selections(new_selections, ctx);
        });
    }

    pub(super) fn cursor_forward_one_subword(&mut self, select: bool, ctx: &mut ViewContext<Self>) {
        if self.single_cursor_at_autosuggestion_beginning(ctx) {
            self.insert_autosuggestion(
                |text| {
                    SubwordBoundaries::forward_subword_ends_exclusive(
                        CharOffset::zero(),
                        text.chars(),
                        text,
                    )
                    .next()
                    // Note that we're using a plain-old str as the [`TextBuffer`] so
                    // there is only one row (even if the str contains newlines).
                    .map(|point| CharOffset::from(point.column as usize))
                    .unwrap_or(CharOffset::zero())
                },
                ctx,
            );
        } else {
            self.change_selections(ctx, |editor_model, ctx| {
                let buffer = editor_model.buffer(ctx);
                let map = editor_model.display_map(ctx);

                let mut new_selections = editor_model.selections(ctx).clone();
                for selection in new_selections.iter_mut() {
                    let end_position = if select {
                        selection
                            .head()
                            .to_point(buffer)
                            .expect("Selection head must be convertible to a Point")
                    } else {
                        selection
                            .end()
                            .to_point(buffer)
                            .expect("Selection end must be convertible to a Point")
                    };
                    if let Ok(mut boundaries) =
                        buffer.subword_ends_from_offset_exclusive(end_position)
                    {
                        let subword_start = boundaries.next().unwrap_or(end_position);
                        let cursor = map
                            .anchor_before(
                                subword_start
                                    .to_display_point(map, ctx)
                                    .expect("Subword start must be convertible to a DisplayPoint"),
                                Bias::Right,
                                ctx,
                            )
                            .unwrap_or(Anchor::End);
                        if select {
                            selection.set_head(buffer, cursor);
                        } else {
                            selection.set_selection(Selection::single_cursor(cursor));
                        }
                        selection.goal_start_column = None;
                        selection.goal_end_column = None;
                    }
                }
                editor_model.change_selections(new_selections, ctx);
            });
        }
    }

    pub(super) fn cursor_backward_one_subword(
        &mut self,
        select: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        self.change_selections(ctx, |editor_model, ctx| {
            let buffer = editor_model.buffer(ctx);
            let map = editor_model.display_map(ctx);

            let mut new_selections = editor_model.selections(ctx).clone();
            for selection in new_selections.iter_mut() {
                let start_position = if select {
                    selection
                        .head()
                        .to_point(buffer)
                        .expect("Selection head must be convertible to a Point")
                } else {
                    selection
                        .start()
                        .to_point(buffer)
                        .expect("Selection start must be convertible to a Point")
                };
                if let Ok(mut boundaries) =
                    buffer.subword_backward_starts_from_offset_exclusive(start_position)
                {
                    let subword_start = boundaries.next().unwrap_or(start_position);
                    let cursor = map
                        .anchor_before(
                            subword_start
                                .to_display_point(map, ctx)
                                .expect("Subword start must be convertible to a DisplayPoint"),
                            Bias::Left,
                            ctx,
                        )
                        .unwrap_or(Anchor::Start);
                    if select {
                        selection.set_head(buffer, cursor);
                    } else {
                        selection.set_selection(Selection::single_cursor(cursor));
                    }
                    selection.goal_start_column = None;
                    selection.goal_end_column = None;
                }
            }
            editor_model.change_selections(new_selections, ctx);
        });
    }

    /// Determine if an upward navigation command (i.e. `Up` or `PageUp`) should be propagated
    /// to the parent View
    pub(super) fn should_propagate_upward_navigation(&self, ctx: &mut ViewContext<Self>) -> bool {
        match self.propagate_vertical_navigation_keys {
            PropagateAndNoOpNavigationKeys::Always => true,
            PropagateAndNoOpNavigationKeys::Never => false,
            PropagateAndNoOpNavigationKeys::AtBoundary => self.single_cursor_on_first_row(ctx),
        }
    }

    /// Determine if a downward navigation command (i.e. `Down` or `PageDown`) should be propagated
    /// to the parent View
    pub(super) fn should_propagate_downward_navigation(&self, ctx: &mut ViewContext<Self>) -> bool {
        match self.propagate_vertical_navigation_keys {
            PropagateAndNoOpNavigationKeys::Always => true,
            PropagateAndNoOpNavigationKeys::Never => false,
            PropagateAndNoOpNavigationKeys::AtBoundary => self.single_cursor_on_last_row(ctx),
        }
    }

    /// Determine if a rightward navigation command (i.e. `Right`) should be propagated
    /// to the parent View
    pub(super) fn should_propagate_rightward_navigation(
        &self,
        ctx: &mut ViewContext<Self>,
    ) -> bool {
        match self.propagate_horizontal_navigation_keys {
            PropagateHorizontalNavigationKeys::Always => true,
            PropagateHorizontalNavigationKeys::Never => false,
            PropagateHorizontalNavigationKeys::AtBoundary => self.single_cursor_at_buffer_end(ctx),
        }
    }

    pub fn up(&mut self, ctx: &mut ViewContext<Self>) {
        if self.can_edit(ctx) {
            if self.should_propagate_upward_navigation(ctx) {
                ctx.emit(Event::Navigate(NavigationKey::Up));
            } else {
                self.move_up(ctx);
            }
        }
    }

    pub fn down(&mut self, ctx: &mut ViewContext<Self>) {
        if self.can_edit(ctx) {
            if self.should_propagate_downward_navigation(ctx) {
                ctx.emit(Event::Navigate(NavigationKey::Down));
            } else {
                self.move_down(ctx);
            }
        }
    }

    pub fn right(&mut self, ctx: &mut ViewContext<Self>) {
        if self.can_edit(ctx) {
            if self.should_propagate_rightward_navigation(ctx) {
                ctx.emit(Event::Navigate(NavigationKey::Right));
            }
            self.move_right(/* stop at line end */ false, ctx);
        }
    }

    pub fn single_cursor_to_point(&self, ctx: &AppContext) -> Option<Point> {
        let model = self.editor_model.as_ref(ctx);
        if !model.is_single_cursor_only(ctx) {
            None
        } else {
            let buffer = model.buffer(ctx);
            Some(model.first_selection(ctx).start().to_point(buffer).unwrap())
        }
    }

    /// Return the end position of the first selection, used for positioning argument suggestions in the editor input
    pub fn first_selection_end_to_point(&self, ctx: &AppContext) -> Point {
        let model = self.editor_model.as_ref(ctx);
        let buffer = model.buffer(ctx);
        model.first_selection(ctx).end().to_point(buffer).unwrap()
    }

    pub fn single_cursor_at_buffer_start(&self, ctx: &AppContext) -> bool {
        let buffer = self.editor_model.as_ref(ctx).buffer(ctx);
        self.editor_model.as_ref(ctx).is_single_cursor_only(ctx)
            && self.first_selection(ctx).end().to_point(buffer).unwrap() == Point::new(0, 0)
    }

    /// Check if there is only one cursor and if it is at the end of the editor.
    pub fn single_cursor_at_buffer_end(&self, ctx: &AppContext) -> bool {
        let single_cursor = self.editor_model.as_ref(ctx).is_single_cursor_only(ctx);
        if !single_cursor {
            return false;
        }
        let buffer = self.editor_model.as_ref(ctx).buffer(ctx);
        let max_point = buffer.max_point();
        let cursor = self
            .first_selection(ctx)
            .end()
            .to_point(buffer)
            .expect("There is always at least one selection");
        let at_max_row = max_point.row == cursor.row;
        let at_max_col = max_point.column == cursor.column;
        single_cursor && at_max_row && at_max_col
    }

    /// Whether the cursor appears on the first visual row, taking into account the line's
    /// current soft-wrapping.
    pub fn single_cursor_on_first_row(&self, ctx: &AppContext) -> bool {
        let map = self.editor_model.as_ref(ctx).display_map(ctx);
        if self.editor_model.as_ref(ctx).is_single_cursor_only(ctx) {
            let selection = self.first_selection(ctx);
            let display_point = selection
                .start()
                .to_display_point(map, ctx)
                .expect("Should be able to convert selection to display point");
            map.to_soft_wrap_point(display_point, selection.clamp_direction)
                .map(|soft_wrap_point| soft_wrap_point.row() == 0)
                .unwrap_or(false)
        } else {
            false
        }
    }

    /// Whether the cursor is on the first logical line, regardless of the line's
    /// current soft-wrapping.
    pub fn single_cursor_on_first_line(&self, ctx: &AppContext) -> bool {
        let buffer = self.editor_model.as_ref(ctx).buffer(ctx);
        if self.editor_model.as_ref(ctx).is_single_cursor_only(ctx) {
            let selection = self.first_selection(ctx);
            let point = selection
                .start()
                .to_point(buffer)
                .expect("Should be able to convert selection to point");
            point.row == 0
        } else {
            false
        }
    }

    /// Whether the cursor is on the last visual row, taking into account the line's
    /// current soft-wrapping.
    pub fn single_cursor_on_last_row(&self, ctx: &AppContext) -> bool {
        let map = self.editor_model.as_ref(ctx).display_map(ctx);
        self.editor_model.as_ref(ctx).is_single_cursor_only(ctx)
            && self
                .first_selection(ctx)
                .start()
                .to_display_point(map, ctx)
                .expect("Should be able to convert selection to display point")
                .row()
                == map.max_point(ctx).row()
    }

    /// Whether the cursor is on the last logical line, regardless of the line's
    /// current soft-wrapping.
    pub fn single_cursor_on_last_line(&self, ctx: &AppContext) -> bool {
        let buffer = self.editor_model.as_ref(ctx).buffer(ctx);
        self.editor_model.as_ref(ctx).is_single_cursor_only(ctx)
            && self
                .first_selection(ctx)
                .start()
                .to_point(buffer)
                .expect("Should be able to convert selection to point")
                .row
                == buffer.max_point().row
    }

    /// Returns the line number where the single cursor exists. If there's more than one selection
    /// or the selection is more than just a cursor, returns None.
    pub fn single_cursor_line_index(&self, ctx: &AppContext) -> Option<u32> {
        let model = self.editor_model.as_ref(ctx);
        if model.selections(ctx).len() == 1 {
            let selection = model.first_selection(ctx);
            let buffer = model.buffer(ctx);
            selection.is_cursor_only(buffer).then(|| {
                let cursor = selection.end();
                cursor
                    .to_point(buffer)
                    .expect("cursor should convert to point")
                    .row
            })
        } else {
            None
        }
    }

    pub fn move_up(&mut self, ctx: &mut ViewContext<Self>) {
        if !self.single_line {
            self.change_selections(ctx, |editor_model, ctx| {
                let map = editor_model.display_map(ctx);

                let mut new_selections = editor_model.selections(ctx).clone();
                for selection in new_selections.iter_mut() {
                    let start = selection.start().to_display_point(map, ctx).unwrap();
                    let end = selection.end().to_display_point(map, ctx).unwrap();
                    if start != end {
                        selection.goal_start_column = None;
                        selection.goal_end_column = None;
                    }

                    match map.up(end, selection.goal_end_column, selection.clamp_direction) {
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

                            selection.set_selection(Selection::single_cursor(cursor));
                            selection.goal_start_column = Some(result.goal_column);
                            selection.goal_end_column = Some(result.goal_column);
                            selection.clamp_direction =
                                result.point_and_clamp_direction.clamp_direction;
                        }
                        Err(err) => {
                            log::error!("Failed to call DisplayMap#up {err:?}");
                        }
                    }
                }
                editor_model.change_selections(new_selections, ctx);
            });
        }
    }

    pub fn move_down(&mut self, ctx: &mut ViewContext<Self>) {
        if !self.single_line {
            self.change_selections(ctx, |editor_model, ctx| {
                let map = editor_model.display_map(ctx);

                let mut new_selections = editor_model.selections(ctx).clone();
                for selection in new_selections.iter_mut() {
                    let start = selection.start().to_display_point(map, ctx).unwrap();
                    let end = selection.end().to_display_point(map, ctx).unwrap();
                    if start != end {
                        selection.goal_start_column = None;
                        selection.goal_end_column = None;
                    }
                    match map.down(end, selection.goal_end_column, selection.clamp_direction) {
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
                            selection.set_selection(Selection::single_cursor(cursor));
                            selection.goal_start_column = Some(result.goal_column);
                            selection.goal_end_column = Some(result.goal_column);
                            selection.clamp_direction =
                                result.point_and_clamp_direction.clamp_direction;
                        }
                        Err(err) => {
                            log::warn!("Failed to call DisplayMap#down {err:?}");
                        }
                    }
                }
                editor_model.change_selections(new_selections, ctx);
            });
        }
    }

    pub fn page_up(&mut self, ctx: &mut ViewContext<Self>) {
        if self.can_edit(ctx) {
            if self.should_propagate_upward_navigation(ctx) {
                ctx.emit(Event::Navigate(NavigationKey::PageUp));
            } else {
                self.move_page_up(ctx);
            }
        }
    }

    pub fn page_down(&mut self, ctx: &mut ViewContext<Self>) {
        if self.can_edit(ctx) {
            if self.should_propagate_downward_navigation(ctx) {
                ctx.emit(Event::Navigate(NavigationKey::PageDown));
            } else {
                self.move_page_down(ctx);
            }
        }
    }

    pub fn move_page_up(&mut self, ctx: &mut ViewContext<Self>) {
        let model = self.model().as_ref(ctx);
        let buffer = model.buffer(ctx);
        let first_cursor_col: u32 = model
            .first_selection(ctx)
            .start()
            .to_point(buffer)
            .unwrap()
            .column;
        let first_row_new_col: u32 = cmp::min(buffer.line_len(0).unwrap(), first_cursor_col);

        // Single Cursor
        if model.is_single_cursor_only(ctx) {
            let cursor_row = model
                .first_selection(ctx)
                .start()
                .to_point(buffer)
                .unwrap()
                .row;

            if cursor_row == 0 {
                // Move to line start
                self.move_to_line_start(ctx)
            } else {
                // Move to col min(first_cursor_col, length of first row) on first row
                self.change_selections(ctx, |editor_model, ctx| {
                    let point = Point::new(0, first_row_new_col);
                    editor_model.reset_selections_to_point(&point, ctx);
                });
            }
            return;
        }

        // Multiple Cursors
        if model.selections(ctx).iter().all(|selection| {
            let is_cursor = selection.is_cursor_only(buffer);
            let same_col = selection.start().to_point(buffer).unwrap().column == first_cursor_col;
            is_cursor && same_col
        }) {
            // Multiple cursors, all same column
            self.change_selections(ctx, |editor_model, ctx| {
                let point = Point::new(0, first_row_new_col);
                editor_model.reset_selections_to_point(&point, ctx);
            });
        } else {
            // Multiple cursors, different columns
            self.cursor_top(ctx);
        }
    }

    pub fn move_page_down(&mut self, ctx: &mut ViewContext<Self>) {
        let model = self.model().as_ref(ctx);
        let buffer = model.buffer(ctx);
        let map = self.editor_model.as_ref(ctx).display_map(ctx);
        let last_row = map.max_point(ctx).row();
        let first_cursor_col: u32 = model
            .first_selection(ctx)
            .start()
            .to_point(buffer)
            .unwrap()
            .column;
        let last_row_new_col: u32 = cmp::min(buffer.line_len(last_row).unwrap(), first_cursor_col);

        // Single Cursor
        if model.is_single_cursor_only(ctx) {
            let cursor_row = model
                .first_selection(ctx)
                .start()
                .to_point(buffer)
                .unwrap()
                .row;

            if cursor_row == last_row {
                // Move to line end
                self.move_to_line_end(ctx)
            } else {
                // Move to col min(first_cursor_col, length of last row) on last row
                self.change_selections(ctx, |editor_model, ctx| {
                    let point = Point::new(last_row, last_row_new_col);
                    editor_model.reset_selections_to_point(&point, ctx);
                });
            }
            return;
        }

        // Multiple Cursors
        if model.selections(ctx).iter().all(|selection| {
            let is_cursor = selection.is_cursor_only(buffer);
            let same_col = selection.start().to_point(buffer).unwrap().column == first_cursor_col;
            is_cursor && same_col
        }) {
            // Multiple cursors, all same column
            self.change_selections(ctx, |editor_model, ctx| {
                let point = Point::new(last_row, last_row_new_col);
                editor_model.reset_selections_to_point(&point, ctx);
            });
        } else {
            // Multiple cursors, different column
            self.cursor_bottom(ctx);
        }
    }

    pub fn is_single_cursor_only<C: ModelAsRef>(&self, ctx: &C) -> bool {
        self.editor_model.as_ref(ctx).is_single_cursor_only(ctx)
    }
}
