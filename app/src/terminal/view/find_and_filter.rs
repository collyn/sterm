//! Find bar and block filters.

use super::*;

impl TerminalView {
    pub fn find_bar(&self) -> &ViewHandle<Find<TerminalFindModel>> {
        &self.find_bar
    }

    pub(super) fn open_block_filter_editor(
        &mut self,
        block_index: BlockIndex,
        opened_from_click: OpenedFromClick,
        ctx: &mut ViewContext<Self>,
    ) {
        self.active_filter_editor_block_index = Some(block_index);
        {
            let model = self.model.lock();
            let active_filter_query = model
                .block_list()
                .block_at(block_index)
                .and_then(|block| block.current_filter())
                .filter(|query| query.is_active)
                .cloned();
            let num_matched_lines = model
                .block_list()
                .num_matched_lines_in_filter_for_block(block_index);
            self.block_filter_editor
                .update(ctx, |block_filter_editor, ctx| {
                    block_filter_editor.open_and_set_filter(
                        active_filter_query,
                        num_matched_lines,
                        ctx,
                    );
                });
        }
        self.focus_block_filter_editor(ctx);
        if matches!(opened_from_click, OpenedFromClick::Yes) {
            send_telemetry_from_ctx!(TelemetryEvent::BlockFilterToolbeltButtonClicked, ctx);
        }
    }

    pub(super) fn close_block_filter_editor(&mut self, ctx: &mut ViewContext<Self>) {
        self.active_filter_editor_block_index = None;
        self.block_filter_editor.update(ctx, |block_filter, ctx| {
            block_filter.reset(ctx);
        });
        ctx.notify();
    }

    pub(super) fn find_within_block(&mut self, ctx: &mut ViewContext<Self>) {
        self.update_find_selection(ctx);
        self.show_find_bar(ctx);
    }

    pub(super) fn show_find_bar(&mut self, ctx: &mut ViewContext<Self>) {
        let model = self.model.lock();
        let inverted_blocklist = self.is_inverted_blocklist(ctx);
        // Emit a telemetry event depending on whether the find bar is opened in blocklist or alt screen.
        if model.is_alt_screen_active() {
            send_telemetry_from_ctx!(TelemetryEvent::OpenedAltScreenFind, ctx);
        } else {
            send_telemetry_from_ctx!(
                TelemetryEvent::ContextMenuFindWithinBlocks(self.selected_blocks.cardinality()),
                ctx
            );
        }
        self.find_bar.update(ctx, |view, ctx| {
            let semantic_selection = SemanticSelection::as_ref(ctx);
            if let Some(selected) =
                model.selection_to_string(semantic_selection, inverted_blocklist, ctx)
            {
                if !selected.is_empty() {
                    view.set_query_text(selected.as_str(), ctx);
                }
            }

            // If the alt screen is not active and there are selected blocks, enable the find_within_block.
            view.display_find_within_block = match (
                model.is_alt_screen_active(),
                self.selected_blocks.is_empty(),
            ) {
                (false, false) => FindWithinBlockState::Enabled,
                (false, true) => FindWithinBlockState::Disabled,
                (true, _) => FindWithinBlockState::Hidden,
            };

            ctx.notify();
        });
        drop(model);

        self.find_model.update(ctx, |find_model, _ctx| {
            find_model.set_is_find_bar_open(true);
        });

        let options = self
            .find_model
            .as_ref(ctx)
            .active_find_options()
            .cloned()
            .unwrap_or_default();
        // Start find using the previous query.
        self.run_find(options, ctx);
        self.focus_find_bar(ctx);
    }

    pub(super) fn close_find_bar(&mut self, ctx: &mut ViewContext<Self>) {
        self.find_model.update(ctx, |find_model, _ctx| {
            find_model.set_is_find_bar_open(false);
        });
        ctx.notify();
    }

    pub(super) fn toggle_find_within_block(
        &mut self,
        ctx: &mut ViewContext<Self>,
        enable_find_in_block: bool,
    ) {
        if enable_find_in_block && self.selected_blocks.is_empty() {
            // If a block isn't selected, auto select the most recent block
            self.select_most_recent_blocks(1, ctx);
        } else {
            self.update_find_selection(ctx);
        }
    }

    /// Starts finding the matches for the given query string from the most recent block.
    /// Sets the focused match to the first match in the terminal or doesn't update it.
    /// Note that the meaning of "first" varies depending on whether the block list is inverted
    /// or not.
    pub(super) fn run_find(&mut self, mut options: FindOptions, ctx: &mut ViewContext<Self>) {
        let blocks_to_include_in_results = matches!(
            self.find_bar.as_ref(ctx).display_find_within_block,
            FindWithinBlockState::Enabled
        )
        .then(|| self.selected_blocks.block_indices());
        options = options.with_blocks_to_include_in_results(blocks_to_include_in_results);

        self.find_model
            .update(ctx, |find_model, ctx| find_model.run_find(options, ctx));

        // Scroll terminal view to the focused match, if any.
        self.scroll_to_match(ctx);

        ctx.notify();
    }

    pub(super) fn goto_next_find_match(
        &mut self,
        direction: &FindDirection,
        ctx: &mut ViewContext<Self>,
    ) {
        self.find_model.update(ctx, |find_model, ctx| {
            find_model.focus_next_find_match(*direction, ctx);
        });
        self.scroll_to_match(ctx);
        ctx.notify();
    }

    pub(super) fn focus_find_bar(&mut self, ctx: &mut ViewContext<Self>) {
        ctx.focus(&self.find_bar);
        ctx.notify();
    }

    pub(super) fn focus_block_filter_editor(&mut self, ctx: &mut ViewContext<Self>) {
        ctx.focus(&self.block_filter_editor);
        ctx.notify();
    }

    pub(super) fn handle_find_event(&mut self, event: &FindEvent, ctx: &mut ViewContext<Self>) {
        match event {
            FindEvent::CloseFindBar => {
                self.close_find_bar(ctx);
                self.redetermine_global_focus(ctx);
            }
            FindEvent::Update { query } => {
                let options = self
                    .find_model
                    .as_ref(ctx)
                    .active_find_options()
                    .cloned()
                    .unwrap_or_default()
                    .with_query(query.clone());
                self.run_find(options, ctx)
            }
            FindEvent::NextMatch { direction } => self.goto_next_find_match(direction, ctx),
            FindEvent::ToggleFindInBlock { value } => self.toggle_find_within_block(ctx, *value),
            FindEvent::ToggleCaseSensitivity { is_case_sensitive } => {
                let options = self
                    .find_model
                    .as_ref(ctx)
                    .active_find_options()
                    .cloned()
                    .unwrap_or_default()
                    .with_is_case_sensitive(*is_case_sensitive);
                self.run_find(options, ctx)
            }
            FindEvent::ToggleRegexSearch { is_regex_enabled } => {
                let options = self
                    .find_model
                    .as_ref(ctx)
                    .active_find_options()
                    .cloned()
                    .unwrap_or_default()
                    .with_is_regex_enabled(*is_regex_enabled);
                self.run_find(options, ctx)
            }
        }
    }

    pub(super) fn update_block_filter_for_block_with_active_editor(
        &mut self,
        block_filter_query: &BlockFilterQuery,
        ctx: &mut ViewContext<Self>,
    ) {
        let Some(active_filter_editor_block_index) = self.active_filter_editor_block_index else {
            log::warn!(
                "Tried to update block filter query without active_filter_editor_block_index set"
            );
            return;
        };

        let model = self.model.lock();
        let previous_filter = model.get_filter_on_block(active_filter_editor_block_index);
        if (previous_filter.is_none()
            || previous_filter
                .is_some_and(|previous_filter| !previous_filter.is_active_and_nonempty()))
            && block_filter_query.is_active_and_nonempty()
        {
            send_telemetry_from_ctx!(TelemetryEvent::UpdateBlockFilterQuery, ctx);
        }
        drop(model);

        self.update_block_filter_for_block(
            active_filter_editor_block_index,
            block_filter_query,
            ctx,
        );
    }

    /// Caches the scroll position before a filter is applied, if the filter is
    /// being applied from a zero-state. This cached scroll position is used to
    /// return users to their original scroll position when the filter is removed.
    pub(super) fn maybe_cache_scroll_position_before_filter(
        &self,
        block_index: BlockIndex,
        ctx: &mut ViewContext<Self>,
    ) {
        let mut model = self.model.lock();

        let prev_filter_query = model.get_filter_on_block(block_index);
        // Only cache the scroll position when applying a filter from a zero state.
        if !prev_filter_query.is_some_and(|query| query.is_active_and_nonempty()) {
            let input_mode = *InputModeSettings::as_ref(ctx).input_mode.value();
            let viewport = self.viewport_state(model.block_list(), input_mode, ctx);
            let top_of_viewport = viewport.scroll_top_in_lines();
            let top_of_block = viewport.top_of_block_in_lines(block_index);
            let bottom_of_block = viewport.bottom_of_block_in_lines(block_index);
            // Only cache the position if the block is in the viewport.
            if height_in_range_approx(top_of_viewport, top_of_block, bottom_of_block) {
                let offset_from_block_top = top_of_viewport - top_of_block;
                model
                    .block_list_mut()
                    .set_scroll_position_before_filter(block_index, offset_from_block_top);
            }
        }
    }

    /// Set the scroll position after a filter is applied/updated. If the block
    /// is returning to a non-filtered state, we try to return the user to their
    /// original scroll position. Otherwise, we make a best effort to show the
    /// users the same lines they were seeing before a filter.
    pub(super) fn update_scroll_position_after_filter(
        &mut self,
        block_index: BlockIndex,
        block_filter_query: &BlockFilterQuery,
        prev_top_of_viewport: Lines,
        prev_bottom_of_block: Lines,
        prev_first_visible_original_row: Option<usize>,
        ctx: &mut ViewContext<Self>,
    ) {
        if !block_filter_query.is_active_and_nonempty() {
            let cached_scroll_position = self
                .model
                .lock()
                .block_list()
                .scroll_position_before_filter();
            if let Some(scroll_position) = cached_scroll_position {
                self.update_scroll_position_locking(
                    ScrollPositionUpdate::AfterFilterClear {
                        block_index: scroll_position.block_index,
                        offset_from_block_top: scroll_position.offset_from_block_top,
                    },
                    ctx,
                );
                self.model
                    .lock()
                    .block_list_mut()
                    .clear_scroll_position_before_filter();
                return;
            }
        }

        self.update_scroll_position_locking(
            ScrollPositionUpdate::AfterFilter {
                block_index,
                prev_top_of_viewport,
                prev_bottom_of_block,
                prev_first_visible_original_row,
            },
            ctx,
        );
    }

    pub(super) fn update_block_filter_for_block(
        &mut self,
        block_index: BlockIndex,
        block_filter_query: &BlockFilterQuery,
        ctx: &mut ViewContext<Self>,
    ) {
        self.maybe_cache_scroll_position_before_filter(block_index, ctx);

        let input_mode = *InputModeSettings::as_ref(ctx).input_mode.value();
        // Fetch some state of the current viewport before the filter is applied.
        let (prev_top_of_viewport, prev_bottom_of_block, prev_first_visible_original_row) = {
            let model = self.model.lock();
            let viewport = self.viewport_state(model.block_list(), input_mode, ctx);
            (
                viewport.scroll_top_in_lines(),
                viewport.bottom_of_block_in_lines(block_index),
                viewport.get_first_visible_output_row(block_index),
            )
        };

        if block_filter_query.query.is_empty() {
            self.model.lock().clear_filter_on_block(block_index);
        } else {
            self.model
                .lock()
                .update_filter_on_block(block_index, block_filter_query.clone());
        };
        self.find_model.update(ctx, |find_model, ctx| {
            log::info!("Updating matches for filtered block.");
            find_model.update_matches_for_filtered_block(block_index, ctx);
        });

        let num_matched_lines = self
            .model
            .lock()
            .block_list()
            .num_matched_lines_in_filter_for_block(block_index);

        self.block_filter_editor.update(ctx, |filter_editor, ctx| {
            filter_editor.set_num_matched_lines(num_matched_lines);
            ctx.notify();
        });

        self.update_scroll_position_after_filter(
            block_index,
            block_filter_query,
            prev_top_of_viewport,
            prev_bottom_of_block,
            prev_first_visible_original_row,
            ctx,
        );

        ctx.notify();
    }

    pub(super) fn handle_block_filter_event(
        &mut self,
        event: &BlockFilterEditorEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            BlockFilterEditorEvent::UpdateFilter(block_filter_state) => {
                self.update_block_filter_for_block_with_active_editor(block_filter_state, ctx);
            }
            BlockFilterEditorEvent::Close => {
                self.close_block_filter_editor(ctx);
                self.redetermine_global_focus(ctx);
            }
        }
    }

    #[cfg(any(test, feature = "integration_tests"))]
    pub fn is_find_bar_open(&self, app: &AppContext) -> bool {
        self.find_model.as_ref(app).is_find_bar_open()
    }

    pub fn is_find_bar_focused(&self, ctx: &AppContext) -> bool {
        self.find_bar.as_ref(ctx).is_editor_focused(ctx)
    }

    #[cfg(feature = "integration_tests")]
    pub fn active_filter_editor_block_index(&self) -> Option<BlockIndex> {
        self.active_filter_editor_block_index
    }
}
