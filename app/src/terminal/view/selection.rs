//! Block and text selection, copying and bookmarks.

use super::*;

impl TerminalView {
    pub(super) fn read_from_clipboard(
        shell_family: Option<ShellFamily>,
        ctx: &mut ViewContext<Self>,
    ) -> String {
        let content = ctx.clipboard().read();
        clipboard_content_with_escaped_paths(content, shell_family, false)
    }

    /// Gets the selected text from the terminal, if any.
    pub fn selected_text(&self, ctx: &AppContext) -> Option<String> {
        let semantic_selection = SemanticSelection::handle(ctx).as_ref(ctx);
        let input_mode = *InputModeSettings::handle(ctx)
            .as_ref(ctx)
            .input_mode
            .value();
        let inverted = input_mode.is_inverted_blocklist();
        self.model
            .lock()
            .selection_to_string(semantic_selection, inverted, ctx)
    }

    /// Gets the selected text from the terminal input editor, if any.
    pub fn selected_text_from_input(&self, ctx: &AppContext) -> Option<String> {
        let text = self
            .input
            .as_ref(ctx)
            .editor()
            .as_ref(ctx)
            .selected_text(ctx);
        if text.is_empty() {
            None
        } else {
            Some(text)
        }
    }

    pub(super) fn copy(&mut self, ctx: &mut ViewContext<Self>) {
        let semantic_selection = SemanticSelection::as_ref(ctx);
        if let Some(selected) = self.model.lock().selection_to_string(
            semantic_selection,
            self.is_inverted_blocklist(ctx),
            ctx,
        ) {
            if !selected.is_empty() {
                ctx.clipboard()
                    .write(ClipboardContent::plain_text(selected));
            }
            return;
        }
        if !self.selected_blocks.is_empty() {
            self.copy_blocks(BlockEntity::CommandAndOutput, ctx);
        }
    }

    pub(super) fn copy_commands(&mut self, ctx: &mut ViewContext<Self>) {
        if !self.selected_blocks.is_empty() {
            self.copy_blocks(BlockEntity::Command, ctx);
        }
    }

    pub(super) fn copy_outputs(&mut self, ctx: &mut ViewContext<Self>) {
        if !self.selected_blocks.is_empty() {
            self.copy_blocks(BlockEntity::FilteredOutput, ctx);
        }
    }

    pub(super) fn alt_select(&mut self, arg: &SelectAction<Point>, ctx: &mut ViewContext<Self>) {
        match arg {
            SelectAction::Begin {
                point,
                side,
                selection_type,
                ..
            } => {
                self.begin_alt_selection(*point, *side, *selection_type, ctx);
            }
            SelectAction::Update {
                point, side, delta, ..
            } => self.update_alt_selection(*point, *side, delta, ctx),
            SelectAction::End => {
                self.end_alt_selection(ctx);
            }
        }
    }

    pub(super) fn begin_alt_selection(
        &mut self,
        point: Point,
        side: Side,
        selection_type: SelectionType,
        ctx: &mut ViewContext<Self>,
    ) {
        self.model.lock().alt_screen_mut().clear_selection();
        self.model
            .lock()
            .alt_screen_mut()
            .start_selection(point, selection_type, side);
        self.is_selecting = true;

        ctx.notify();
    }

    pub(super) fn update_alt_selection(
        &mut self,
        point: Point,
        side: Side,
        _delta: &Lines,
        ctx: &mut ViewContext<Self>,
    ) {
        self.model
            .lock()
            .alt_screen_mut()
            .update_selection(point, side);
        ctx.notify();
    }

    pub(super) fn end_alt_selection(&mut self, ctx: &mut ViewContext<Self>) {
        if self.is_selecting {
            self.is_selecting = false;
            self.maybe_copy_selection_to_clipboard(ctx);
            ctx.notify();
        } else {
            log::error!("end_selection dispatched with no pending selection");
        }
    }

    pub(super) fn end_text_selection(&mut self, ctx: &mut ViewContext<Self>) {
        if self.is_selecting {
            self.is_selecting = false;
            self.block_text_selection_start_position = None;

            let selected_text = {
                let semantic_selection = SemanticSelection::as_ref(ctx);
                self.model
                    .lock()
                    .selection_to_string(semantic_selection, false, ctx)
                    // It doesn't make sense to allow empty text as AI context.
                    .filter(|text| !text.is_empty())
            };

            // A text selection might be a byproduct of a block selection.
            // If there's no renderable text selection, we should clear the text selection.
            if selected_text.is_none() {
                self.clear_selected_text(ctx);
            } else {
                self.maybe_copy_selection_to_clipboard(ctx);
                // Text and block selections are mutually exclusive context sources.
                // When the user makes a non-empty text selection, clear any block selections.
                self.clear_selected_blocks(ctx);
            }

            ctx.notify();
        } else {
            log::error!("end_selection dispatched with no pending selection");
        }
    }

    // Additionally handles side effects of changing block selections (i.e. CMD + F results,
    // Agent Mode context, etc.). The field `self.selected_blocks` should only be mutated as part of
    // a `change_block_selections` or `change_block_selections_to_match_ai_context` invocation.
    pub(super) fn change_block_selections<F>(
        &mut self,
        change_selection: F,
        ctx: &mut ViewContext<Self>,
    ) where
        F: FnOnce(&mut SelectedBlocks),
    {
        change_selection(&mut self.selected_blocks);
        self.update_find_selection(ctx);

        ctx.emit(Event::SelectedBlocksChanged);
    }

    pub fn integration_test_change_block_selection_to_single(
        &mut self,
        block_index: BlockIndex,
        ctx: &mut ViewContext<Self>,
    ) {
        self.reset_selection_to_single_block(block_index, ctx);
    }

    pub(super) fn block_select(
        &mut self,
        block_action: &BlockSelectAction,
        should_redetermine_focus: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        // If the input suggestions are showing, remove them and don't update block selection.
        // The mouse up event is excluded here as scrollbar and text selection in input suggestion
        // could cause it to misfire (see WAR-274 and WAR-407).
        if self.selected_blocks.is_empty()
            && self
                .input
                .as_ref(ctx)
                .suggestions_mode_model()
                .as_ref(ctx)
                .mode()
                .is_visible()
            && !matches!(block_action, BlockSelectAction::MouseUp { .. })
        {
            self.input
                .update(ctx, |input, ctx| input.close_input_suggestions(true, ctx));
            return;
        }

        // If the context menu is open, clicking somewhere on the block list
        // should only close the context menu, and NOT update block selections.
        if self.is_context_menu_open() {
            self.close_context_menu(ctx, true);
            return;
        }

        match block_action {
            BlockSelectAction::ClearAllBlocks => {
                self.clear_selected_blocks(ctx);
            }
            BlockSelectAction::MouseDown(maybe_block_index) => {
                if let Some(block_index) = maybe_block_index {
                    self.mouse_down_block_index = Some(*block_index);

                    send_telemetry_from_ctx!(
                        TelemetryEvent::BlockSelection(BlockSelectionDetails {
                            cardinality: self.selected_blocks.cardinality(),
                            delta: BlockSelectionDelta::New,
                            is_cmd_down: false,
                            is_shift_down: false,
                        }),
                        ctx
                    );
                } else {
                    // Clear the current block selection upon clicking on a rich content block
                    self.clear_selected_blocks(ctx);

                    self.focus_terminal(ctx);
                }
            }
            BlockSelectAction::MouseUp {
                block_index,
                is_ctrl_down,
                is_cmd_down,
                is_shift_down,
            } => {
                if let Some(mouse_down_block_index) = self.mouse_down_block_index.take() {
                    // There is a highlighted url and cmd key is held -- don't process this as a block selection.
                    if self.highlighted_link.is_some() && *is_cmd_down {
                        return;
                    }

                    let semantic_selection = SemanticSelection::as_ref(ctx);
                    // Only allow a block to be selected if it's the same block as the mouse down event
                    // and if there's currently no block text selection
                    if mouse_down_block_index == *block_index
                        && self
                            .model
                            .lock()
                            .block_list()
                            .renderable_selection(
                                semantic_selection,
                                self.is_inverted_blocklist(ctx),
                            )
                            .is_none()
                    {
                        let should_toggle_block_selected = if cfg!(target_os = "macos") {
                            *is_cmd_down
                        } else {
                            *is_ctrl_down
                        };

                        if should_toggle_block_selected {
                            // We need to use the next and prev non-hidden indices to
                            // ensure that the tail/pivot of a range selection will never
                            // be a hidden index.
                            let next = self
                                .model
                                .lock()
                                .block_list()
                                .next_non_hidden_block_from_index(*block_index);
                            let prior = self
                                .model
                                .lock()
                                .block_list()
                                .prev_non_hidden_block_from_index(*block_index);

                            // This block's selection needs to be toggled.
                            // If it was already selected, then it will be unselected.
                            // If it wasn't already selected, it will be a new, disjoint selection.
                            self.change_block_selections(
                                |selected_blocks| {
                                    selected_blocks.toggle(*block_index, next, prior);
                                },
                                ctx,
                            );
                        } else if *is_shift_down && !self.selected_blocks.is_empty() {
                            self.change_block_selections(
                                |selected_blocks| {
                                    selected_blocks.range_select(*block_index);
                                },
                                ctx,
                            );
                        } else {
                            self.reset_selection_to_single_block(*block_index, ctx);
                        }

                        send_telemetry_from_ctx!(
                            TelemetryEvent::BlockSelection(BlockSelectionDetails {
                                cardinality: self.selected_blocks.cardinality(),
                                delta: BlockSelectionDelta::New,
                                is_cmd_down: *is_cmd_down,
                                is_shift_down: *is_shift_down
                            }),
                            ctx
                        );
                    }
                }
            }
        }

        if should_redetermine_focus {
            self.redetermine_global_focus(ctx);
        }
    }

    pub(super) fn block_text_select(
        &mut self,
        arg: &BlockTextSelectAction,
        ctx: &mut ViewContext<Self>,
    ) {
        match arg {
            BlockTextSelectAction::Begin {
                point,
                side,
                selection_type,
                position,
            } => self.begin_block_text_selection(*point, *side, *selection_type, *position, ctx),
            BlockTextSelectAction::Update {
                point,
                side,
                delta,
                position,
            } => self.update_block_text_selection(*point, *side, *delta, *position, ctx),
            BlockTextSelectAction::End => {
                self.end_text_selection(ctx);
            }
        }
    }

    pub(super) fn maybe_copy_selection_to_clipboard(&mut self, ctx: &mut ViewContext<Self>) {
        let selection_settings = SelectionSettings::handle(ctx);
        let semantic_selection = SemanticSelection::as_ref(ctx);
        let model = self.model.lock();
        if let Some(selected) =
            model.selection_to_string(semantic_selection, self.is_inverted_blocklist(ctx), ctx)
        {
            selection_settings.update(ctx, |selection_settings, ctx| {
                selection_settings
                    .maybe_copy_on_select(ClipboardContent::plain_text(selected), ctx);
            });
        }
    }

    pub(super) fn terminal_is_selecting(
        &self,
        model: &TerminalModel,
        ctx: &mut ViewContext<Self>,
    ) -> bool {
        let semantic_selection = SemanticSelection::as_ref(ctx);
        (!model.is_alt_screen_active()
            && model
                .block_list()
                .renderable_selection(semantic_selection, self.is_inverted_blocklist(ctx))
                .is_some())
            || model
                .alt_screen()
                .selection_range(semantic_selection)
                .is_some()
    }

    pub(super) fn copy_grid_secret(
        &mut self,
        secret_handle: &WithinModel<SecretHandle>,
        ctx: &mut ViewContext<Self>,
    ) {
        {
            let model = self.model.lock();
            if let Some(secret) = model.secret_from_handle(secret_handle) {
                let secret_in_model = secret_handle.replace_inner(secret);
                let text = model.string_at_range(&secret_in_model, RespectObfuscatedSecrets::No);
                ctx.clipboard().write(ClipboardContent::plain_text(text));
            }
        }
        send_telemetry_from_ctx!(TelemetryEvent::CopySecret, ctx);
        self.dismiss_tooltips(ctx);
        ctx.notify();
    }

    pub(super) fn copy_rich_content_secret(
        &mut self,
        tooltip_info: RichContentSecretTooltipInfo,
        ctx: &mut ViewContext<Self>,
    ) {
        ctx.clipboard()
            .write(ClipboardContent::plain_text(tooltip_info.secret));
        send_telemetry_from_ctx!(TelemetryEvent::CopySecret, ctx);
        self.dismiss_tooltips(ctx);
        ctx.notify();
    }

    pub(super) fn begin_block_text_selection(
        &mut self,
        point: BlockListPoint,
        side: Side,
        selection_type: SelectionType,
        position: Vector2F,
        ctx: &mut ViewContext<Self>,
    ) {
        self.block_text_selection_start_position = Some(position);

        self.model
            .lock()
            .block_list_mut()
            .start_selection(point, selection_type, side);
        self.is_selecting = true;

        ctx.notify();
    }

    pub(super) fn update_block_text_selection(
        &mut self,
        point: BlockListPoint,
        side: Side,
        delta: Lines,
        position: Vector2F,
        ctx: &mut ViewContext<Self>,
    ) {
        // When selecting blocks, there is too much noise with the mouse_dragged event,
        // causing a block selection to be mis-interpreted as a text selection. Hence,
        // we check if the move is non-trivial before resetting the block selections.
        if let Some(start_position) = self.block_text_selection_start_position {
            let (start_col, start_row) = (start_position.x(), start_position.y());
            let (curr_col, curr_row) = (position.x(), position.y());
            if (start_col - curr_col).abs() <= MIN_DELTA_FOR_TEXT_SELECTION
                && (start_row - curr_row).abs() <= MIN_DELTA_FOR_TEXT_SELECTION
            {
                return;
            } else {
                self.block_text_selection_start_position = None;
            }
        }

        self.scroll(delta, ctx);

        // Clear the selected block index on mouse drag.
        self.clear_selected_blocks(ctx);
        self.model
            .lock()
            .block_list_mut()
            .update_selection(point, side);

        ctx.notify();
    }

    pub fn is_selecting(&self) -> bool {
        self.is_selecting
    }

    pub(super) fn scroll_to_top_of_topmost_selected_block(&mut self, ctx: &mut ViewContext<Self>) {
        let input_mode = *InputModeSettings::as_ref(ctx).input_mode.value();
        let block_sort_direction = input_mode.block_sort_direction();
        let sorted_ranges = self.selected_blocks.sorted_ranges(block_sort_direction);
        if let Some(block_index) = sorted_ranges
            .first()
            .and_then(|r| r.range(Some(block_sort_direction)).next())
        {
            self.update_scroll_position_locking(
                ScrollPositionUpdate::ScrollToTopOfBlock { block_index },
                ctx,
            );
        }
    }

    pub(super) fn scroll_to_bottom_of_bottommost_selected_block(
        &mut self,
        ctx: &mut ViewContext<Self>,
    ) {
        let input_mode = *InputModeSettings::as_ref(ctx).input_mode.value();
        let block_sort_direction = input_mode.block_sort_direction();
        let sorted_ranges = self.selected_blocks.sorted_ranges(block_sort_direction);
        if let Some(block_index) = sorted_ranges
            .last()
            .and_then(|r| r.range(Some(block_sort_direction)).last())
        {
            self.update_scroll_position_locking(
                ScrollPositionUpdate::ScrollToBottomOfBlock { block_index },
                ctx,
            );
        }
    }

    pub(super) fn cut_selected_text_from_input(&mut self, ctx: &mut ViewContext<Self>) {
        let selected_input_text = self.input.read(ctx, |input, ctx| {
            input
                .editor()
                .read(ctx, |editor, ctx| editor.selected_text(ctx))
        });

        self.input.update(ctx, |input, ctx| {
            input.editor().update(ctx, |editor, ctx| {
                editor.backspace(ctx);
            })
        });

        if !selected_input_text.is_empty() {
            ctx.clipboard()
                .write(ClipboardContent::plain_text(selected_input_text));
        }
        send_telemetry_from_ctx!(TelemetryEvent::InputCutSelectedText, ctx);
    }

    pub(super) fn copy_selected_text_from_input(&mut self, ctx: &mut ViewContext<Self>) {
        let selected_input_text = self.input.read(ctx, |input, ctx| {
            input
                .editor()
                .read(ctx, |editor, ctx| editor.selected_text(ctx))
        });

        if !selected_input_text.is_empty() {
            ctx.clipboard()
                .write(ClipboardContent::plain_text(selected_input_text));
        }
        send_telemetry_from_ctx!(TelemetryEvent::InputCopySelectedText, ctx);
    }

    pub(super) fn select_all_text_from_input(&mut self, ctx: &mut ViewContext<Self>) {
        self.input.update(ctx, |input, ctx| {
            input.editor().update(ctx, |editor, ctx| {
                editor.handle_action(&EditorAction::SelectAll, ctx)
            })
        });
        send_telemetry_from_ctx!(TelemetryEvent::InputSelectAll, ctx);
    }

    pub(super) fn copy_prompt(
        &mut self,
        position: &PromptPosition,
        part: &PromptPart,
        ctx: &mut ViewContext<Self>,
    ) {
        let to_copy = match part {
            PromptPart::EntirePrompt => match position {
                PromptPosition::Block(block_index) => {
                    Self::block_prompt(&self.model.lock(), self.sessions.as_ref(ctx), *block_index)
                }
                PromptPosition::Input => self.input.as_ref(ctx).prompt_and_rprompt_text(ctx).0,
            },
            PromptPart::GitBranch => position
                .block(&self.model.lock())
                .and_then(Block::git_branch)
                .cloned()
                .unwrap_or_default(),
            PromptPart::CondaContext => position
                .block(&self.model.lock())
                .and_then(Block::conda_env)
                .cloned()
                .unwrap_or_default(),
            PromptPart::Pwd => position
                .block(&self.model.lock())
                .and_then(Block::pwd)
                .cloned()
                .unwrap_or_default(),
            PromptPart::VirtualEnv => position
                .block(&self.model.lock())
                .and_then(Block::virtual_env_short_name)
                .unwrap_or_default(),
            PromptPart::ContextChip(kind) => match position {
                PromptPosition::Input => self
                    .current_prompt
                    .as_ref(ctx)
                    .latest_chip_value(kind, ctx)
                    .map(|v| v.to_string())
                    .unwrap_or_default(),
                PromptPosition::Block(_) => position
                    .block(&self.model.lock())
                    .and_then(Block::prompt_snapshot)
                    .and_then(|snapshot| snapshot.chip_value(kind))
                    .map(|v| v.to_string())
                    .unwrap_or_default(),
            },
        };
        ctx.clipboard().write(ClipboardContent::plain_text(to_copy));

        send_telemetry_from_ctx!(
            TelemetryEvent::ContextMenuCopyPrompt { part: part.clone() },
            ctx
        );
        self.close_context_menu(ctx, true);
    }

    pub(super) fn copy_rprompt(&mut self, ctx: &mut ViewContext<Self>) {
        let rprompt_text_option = self.input.as_ref(ctx).prompt_and_rprompt_text(ctx).1;

        if let Some(rprompt_text) = rprompt_text_option {
            ctx.clipboard()
                .write(ClipboardContent::plain_text(rprompt_text));
        }
    }

    pub(super) fn update_find_selection(&mut self, ctx: &mut ViewContext<Self>) {
        if self.find_model.as_ref(ctx).is_find_bar_open()
            && !self.model.lock().is_alt_screen_active()
        {
            let mut find_options = self
                .find_model
                .as_ref(ctx)
                .active_find_options()
                .cloned()
                .unwrap_or_default();

            let new_blocks_to_include_in_results = matches!(
                self.find_bar.as_ref(ctx).display_find_within_block,
                FindWithinBlockState::Enabled
            )
            .then(|| self.selected_blocks.block_indices().collect_vec());

            if find_options.blocks_to_include_in_results.as_ref()
                != new_blocks_to_include_in_results.as_ref()
            {
                self.find_bar.update(ctx, |view, ctx| {
                    if new_blocks_to_include_in_results.is_none() {
                        // If there aren't any selected blocks, turn off find in block
                        view.display_find_within_block = FindWithinBlockState::Disabled;
                    }

                    find_options = find_options
                        .with_blocks_to_include_in_results(new_blocks_to_include_in_results);

                    self.find_model.update(ctx, |find_model, ctx| {
                        find_model.run_find(find_options, ctx)
                    });
                    ctx.notify();
                });
            }
        }
    }

    pub(super) fn select_most_recent_blocks(&mut self, count: usize, ctx: &mut ViewContext<Self>) {
        if count == 0 {
            self.clear_selected_blocks(ctx);
            return;
        }

        let indices = {
            let terminal_model = self.model.lock();
            (
                terminal_model
                    .block_list()
                    .first_non_hidden_block_by_index(),
                terminal_model.block_list().last_non_hidden_block_by_index(),
            )
        };
        let (Some(first_block_index), Some(last_block_index)) = indices else {
            return;
        };

        let start_index = usize::from(last_block_index)
            .saturating_sub(count - 1)
            .max(usize::from(first_block_index));
        let last_index = usize::from(last_block_index);
        self.change_block_selections(
            |selected_blocks| {
                selected_blocks
                    .reset_to_block_indices((start_index..=last_index).map(BlockIndex::from));
            },
            ctx,
        );

        send_telemetry_from_ctx!(
            TelemetryEvent::BlockSelection(BlockSelectionDetails {
                cardinality: self.selected_blocks.cardinality(),
                delta: BlockSelectionDelta::New,
                is_cmd_down: false,
                is_shift_down: false
            }),
            ctx
        );

        self.focus_terminal(ctx);

        self.scroll_to_if_not_visible(last_block_index, ctx);

        if let Some(accessibility_contents) =
            self.selected_block_accessibility_content(last_block_index)
        {
            ctx.emit_a11y_content(accessibility_contents);
        }
        ctx.notify();
    }

    pub(super) fn select_less_recent_block(
        &mut self,
        is_shift_down: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        if self.is_context_menu_open() {
            self.close_context_menu(ctx, true);
        }

        if let Some(selected_block_index) = self.selected_blocks.tail() {
            let new_block_index = self
                .model
                .lock()
                .block_list()
                .prev_non_hidden_block_from_index(selected_block_index /* from_index */)
                .unwrap_or(selected_block_index);

            if is_shift_down {
                self.change_block_selections(
                    |selected_blocks| {
                        selected_blocks.range_select(new_block_index);
                    },
                    ctx,
                );
            } else {
                self.reset_selection_to_single_block(new_block_index, ctx);
            }

            self.scroll_to_if_not_visible(new_block_index, ctx);
            ctx.notify();

            send_telemetry_from_ctx!(
                TelemetryEvent::BlockSelection(BlockSelectionDetails {
                    delta: BlockSelectionDelta::Previous,
                    is_cmd_down: false,
                    is_shift_down,
                    cardinality: self.selected_blocks.cardinality(),
                }),
                ctx
            );
        } else {
            self.select_most_recent_blocks(1, ctx);
        }
    }

    pub(super) fn select_more_recent_block(
        &mut self,
        is_cmd_down: bool,
        is_shift_down: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        if self.is_context_menu_open() {
            self.close_context_menu(ctx, true);
        }
        let input_mode = *InputModeSettings::as_ref(ctx).input_mode.value();
        let is_inverted_blocklist = input_mode.is_inverted_blocklist();
        let is_most_recent_block_visible = {
            let model = self.model.lock();
            let block_list = model.block_list();
            let viewport = self.viewport_state(block_list, input_mode, ctx);
            if is_inverted_blocklist {
                viewport.is_most_recent_block_in_view(BlockVisibilityMode::TopOfBlockVisible)
            } else {
                viewport.is_most_recent_block_in_view(BlockVisibilityMode::BottomOfBlockVisible)
            }
        };
        let is_long_running_command = {
            self.model
                .lock()
                .block_list()
                .active_block()
                .is_active_and_long_running()
        };
        if let Some(selected_block_index) = self.selected_blocks.tail() {
            let new_block_index = {
                self.model
                    .lock()
                    .block_list()
                    .next_non_hidden_block_from_index(selected_block_index /* from_index */)
                    .unwrap_or(selected_block_index)
            };

            if new_block_index != selected_block_index {
                if is_shift_down {
                    self.change_block_selections(
                        |selected_blocks| {
                            selected_blocks.range_select(new_block_index);
                        },
                        ctx,
                    );
                } else {
                    self.reset_selection_to_single_block(new_block_index, ctx);
                }
                self.scroll_to_if_not_visible(new_block_index, ctx);
                send_telemetry_from_ctx!(
                    TelemetryEvent::BlockSelection(BlockSelectionDetails {
                        cardinality: self.selected_blocks.cardinality(),
                        delta: BlockSelectionDelta::Next,
                        is_cmd_down,
                        is_shift_down,
                    }),
                    ctx
                );
            } else if !is_most_recent_block_visible {
                // Scroll to the bottom if the index hasn't changed.
                // This happens when there is a second arrow down when the bottom
                // block is selected.
                self.update_scroll_position_locking(
                    ScrollPositionUpdate::ScrollMostRecentBlockIntoView,
                    ctx,
                );
            } else if is_cmd_down && !is_long_running_command {
                // Focus the input box if the keystroke is cmd-down and we are already at the
                // most recent block (unless it's a long running command, in which case we leave
                // the selection as is.
                self.clear_selected_blocks(ctx);
                ctx.focus(&self.input);
            }
            ctx.notify();
        }
    }

    pub(super) fn select_all_blocks(&mut self, ctx: &mut ViewContext<Self>) {
        let first_block_index = self
            .model
            .lock()
            .block_list()
            .first_non_hidden_block_by_index();
        let last_block_index = self
            .model
            .lock()
            .block_list()
            .last_non_hidden_block_by_index();

        if let Some(start_index) = first_block_index {
            if let Some(end_index) = last_block_index {
                self.change_block_selections(
                    |selected_blocks| {
                        selected_blocks.reset_to_single(start_index);
                        selected_blocks.range_select(end_index);
                    },
                    ctx,
                );
            }
        }
        ctx.focus_self();
        ctx.notify();
    }

    pub(super) fn reset_selection_to_single_block(
        &mut self,
        block_index: BlockIndex,
        ctx: &mut ViewContext<Self>,
    ) {
        self.change_block_selections(
            |selected_blocks| {
                selected_blocks.reset_to_single(block_index);
            },
            ctx,
        );
        ctx.notify();
    }

    pub(super) fn clear_selected_blocks(&mut self, ctx: &mut ViewContext<Self>) {
        self.change_block_selections(
            |selected_blocks| {
                selected_blocks.reset();
            },
            ctx,
        );
        ctx.notify();
    }

    /// Clears selected text across all types of blocks and handles side effects (i.e. Agent Mode
    /// context, etc.). Never invoke `block_list_mut().clear_selection()` elsewhere on its own.
    pub(super) fn clear_selected_text(&mut self, ctx: &mut ViewContext<Self>) {
        self.clear_selected_text_except(None, ctx);
    }

    /// Clears selected text across all types of blocks and handles side effects (i.e. Agent Mode
    /// context, etc.). Never invoke `block_list_mut().clear_selection()` elsewhere on its own.
    ///
    /// Provides the option of keeping the existing text selection for one rich content view, whose
    /// view ID must be passed in via `exempt_rich_content_view_id`. This is helpful for ensuring that
    /// text selections don't simultaneously exist on unrelated views (i.e. a regular command block
    /// and a suggested plan).
    pub(super) fn clear_selected_text_except(
        &mut self,
        exempt_rich_content_view_id: Option<EntityId>,
        ctx: &mut ViewContext<Self>,
    ) {
        // The below function clears all text selections within the underlying `TerminalModel`:
        // - Text selection rendering on regular blocks is tied to the underlying model.
        // - Text selection rendering on rich content blocks is **not** tied to the underlying model.
        //
        // Thus, not only is invoking `clear_selection()` on its own insufficient for clearing all
        // on-screen text selections, but the invocation must also be followed by supplementary logic
        // to clear visual text selections on rich content views.
        //
        // This also explains why we don't invoke this function unless we're attempting to clear
        // **all** selected text; because rich content text copying will stop working otherwise.
        if exempt_rich_content_view_id.is_none() {
            self.model.lock().block_list_mut().clear_selection();
        }

        // When this function is invoked because of an ongoing text selection within a nested
        // rich content view component (i.e. `CodeEditorView`), setting `is_selecting` to false
        // will prevent the selection from "spilling" into neighbouring blocks.
        self.is_selecting = false;

        // TODO(Simon): This doesn't work as intended for nested inline SelectableAreas.
        // This includes inline action headers, requested commands, and env var collection blocks.
        // The reasoning behind this is that `SelectableArea`s don't produce selected text until
        // the selection is **complete**, but `clear_selected_text_except` is only invoked while
        // nested selections are **ongoing**.
        self.maybe_copy_selection_to_clipboard(ctx);
    }

    pub(super) fn clear_selections_when_shell_mode(&mut self, ctx: &mut ViewContext<Self>) {
        self.clear_selected_blocks(ctx);
        self.clear_selected_text(ctx);

        self.focus_input_box(ctx);
        ctx.notify();
    }

    pub(super) fn focus_input_and_clear_selections(&mut self, ctx: &mut ViewContext<Self>) {
        self.clear_selected_text(ctx);
        self.focus_input_box(ctx);
        ctx.notify();
    }

    #[cfg_attr(not(windows), allow(dead_code))]
    pub(super) fn clear_selections_when_shell_mode_without_focusing_input(
        &mut self,
        ctx: &mut ViewContext<Self>,
    ) {
        self.clear_selected_blocks(ctx);
        self.clear_selected_text(ctx);
        ctx.notify();
    }

    pub(super) fn reinput_commands(&mut self, as_root: bool, ctx: &mut ViewContext<Self>) {
        if !self.selected_blocks.is_empty() {
            let mut commands = vec![];
            self.with_non_hidden_selected_blocks(
                |block| {
                    let command_str = block.command_to_string();
                    if !command_str.trim().is_empty() {
                        if as_root {
                            commands.push(format!("sudo {command_str}"));
                        } else {
                            commands.push(command_str);
                        }
                    }
                },
                ctx,
            );
            self.input_command(ctx, commands.join("\n"));
            self.focus_input_box(ctx);
        }
    }

    pub(super) fn num_non_hidden_selected_blocks(&self) -> usize {
        let model = self.model.lock();
        self.selected_blocks
            .ranges()
            .iter()
            .flat_map(|range| range.range(None))
            .filter(|block_index| {
                model
                    .block_list()
                    .block_at(*block_index)
                    .is_some_and(|block| !block.is_empty())
            })
            .count()
    }

    pub(super) fn with_non_hidden_selected_blocks<T>(
        &mut self,
        mut action: T,
        ctx: &mut ViewContext<Self>,
    ) where
        T: FnMut(&Block),
    {
        let input_mode = *InputModeSettings::as_ref(ctx).input_mode.value();
        let sort_direction = input_mode.block_sort_direction();
        let model = self.model.lock();
        let sorted_ranges = self.selected_blocks.sorted_ranges(sort_direction);
        for selection_range in sorted_ranges {
            for block_index in selection_range.range(Some(sort_direction)) {
                if let Some(block) = model
                    .block_list()
                    .block_at(block_index)
                    .filter(|block| !block.is_empty())
                {
                    action(block);
                }
            }
        }
    }

    pub(super) fn copy_blocks(&mut self, entity: BlockEntity, ctx: &mut ViewContext<Self>) {
        send_telemetry_from_ctx!(
            TelemetryEvent::ContextMenuCopy(entity, self.selected_blocks.cardinality()),
            ctx
        );

        let selected_block_contents = self.selected_block_contents_as_string(entity, "\n", ctx);
        ctx.clipboard()
            .write(ClipboardContent::plain_text(selected_block_contents));
        self.close_context_menu(ctx, true);
    }

    pub(super) fn selected_block_contents_as_string(
        &mut self,
        entity: BlockEntity,
        separator: &str,
        ctx: &mut ViewContext<Self>,
    ) -> String {
        let mut block_strs = vec![];
        self.with_non_hidden_selected_blocks(
            |block| {
                let block_str = match entity {
                    BlockEntity::Command => block.command_to_string(),
                    BlockEntity::Output => block.output_to_string_force_full_grid_contents(),
                    BlockEntity::CommandAndOutput => format!(
                        "{}\n{}",
                        block.command_to_string(),
                        block.output_to_string(),
                    ),
                    BlockEntity::FilteredOutput => block.output_to_string(),
                };

                if !block_str.trim().is_empty() {
                    block_strs.push(block_str);
                }
            },
            ctx,
        );

        block_strs.join(separator)
    }

    pub(super) fn bookmark_selected_block(&mut self, ctx: &mut ViewContext<Self>) {
        if let Some(selected_block_index) = self.selected_blocks.tail() {
            self.bookmark_block(&selected_block_index, ctx);
            ctx.notify();
        }
    }

    pub(super) fn bookmark_block(&mut self, index: &BlockIndex, ctx: &mut ViewContext<Self>) {
        let enable_bookmark = match self.bookmarked_blocks.entry(*index) {
            Entry::Occupied(occupied) => {
                occupied.remove();
                false
            }
            Entry::Vacant(vacant) => {
                vacant.insert(Default::default());
                true
            }
        };

        send_telemetry_from_ctx!(
            TelemetryEvent::BookmarkBlockToggled { enable_bookmark },
            ctx
        );

        ctx.notify();
    }

    pub(super) fn bookmark_up(&mut self, ctx: &mut ViewContext<Self>) {
        let next_index = self
            .selected_blocks
            .tail()
            .and_then(|selected_block_index| {
                let mut maximum_index_above_bookmark = None;
                for index in self.bookmarked_blocks.keys() {
                    if *index < selected_block_index {
                        if let Some(max_ind) = maximum_index_above_bookmark {
                            if *index > max_ind {
                                maximum_index_above_bookmark = Some(*index);
                            }
                        } else {
                            maximum_index_above_bookmark = Some(*index);
                        }
                    }
                }
                maximum_index_above_bookmark
            })
            .or_else(|| self.bookmarked_blocks.keys().max().copied());

        if let Some(index) = next_index {
            self.reset_selection_to_single_block(index, ctx);
            self.jump_to_previous_command(index, ctx);
            send_telemetry_from_ctx!(TelemetryEvent::JumpToBookmark, ctx);
            ctx.notify();
        }
    }

    pub(super) fn bookmark_down(&mut self, ctx: &mut ViewContext<Self>) {
        let next_index = self
            .selected_blocks
            .tail()
            .and_then(|selected_block_index| {
                let mut minimum_index_below_bookmark = None;
                for index in self.bookmarked_blocks.keys() {
                    if *index > selected_block_index {
                        if let Some(min_ind) = minimum_index_below_bookmark {
                            if *index < min_ind {
                                minimum_index_below_bookmark = Some(*index);
                            }
                        } else {
                            minimum_index_below_bookmark = Some(*index);
                        }
                    }
                }
                minimum_index_below_bookmark
            })
            .or_else(|| self.bookmarked_blocks.keys().min().copied());

        if let Some(index) = next_index {
            self.reset_selection_to_single_block(index, ctx);
            self.jump_to_previous_command(index, ctx);
            send_telemetry_from_ctx!(TelemetryEvent::JumpToBookmark, ctx);
            ctx.notify();
        }
    }

    pub(super) fn keyboard_select_text(
        &mut self,
        ctx: &mut ViewContext<Self>,
        direction: &SelectionDirection,
    ) {
        let semantic_selection = SemanticSelection::as_ref(ctx);
        let selection_result = self.model.lock().block_list_mut().move_selection_tail(
            direction,
            semantic_selection,
            self.is_inverted_blocklist(ctx),
        );

        if let Some(new_tail) = selection_result {
            // Because standardized endpoints fall in the vertical center of their row,
            // subtracting 0.5 positions us at the top of the row, where we'd like to scroll to.
            let row = new_tail.row - 0.5.into_lines();
            self.scroll_to_row_if_not_visible(row.into_lines(), ctx);
        }

        self.maybe_copy_selection_to_clipboard(ctx);

        ctx.notify();
    }

    pub(super) fn jump_to_bookmark(&mut self, index: BlockIndex, ctx: &mut ViewContext<Self>) {
        self.reset_selection_to_single_block(index, ctx);
        self.jump_to_previous_command(index, ctx);

        send_telemetry_from_ctx!(TelemetryEvent::JumpToBookmark, ctx);

        ctx.notify();
    }

    #[cfg(any(test, feature = "integration_tests"))]
    pub fn selected_blocks_tail_index(&self) -> Option<BlockIndex> {
        self.selected_blocks.tail()
    }

    #[cfg(any(test, feature = "integration_tests"))]
    pub fn selected_blocks_pivot_index(&self) -> Option<BlockIndex> {
        self.selected_blocks
            .ranges()
            .last()
            .map(|range| range.pivot())
    }

    pub(super) fn selected_block_accessibility_content(
        &mut self,
        index: BlockIndex,
    ) -> Option<AccessibilityContent> {
        let model = self.model.lock();
        model.block_list().block_at(index).map(|block| {
            let status = if block.has_failed() {
                format!("failed, status code {}", block.exit_code().value())
            } else if block.is_background() {
                "background".to_string()
            } else if block.is_done() {
                "succeeded".to_string()
            } else {
                "in progress".to_string()
            };
            AccessibilityContent::new(
                format!("Block {index}: {}, {}.\n", block.command_to_string(), status),
                // TODO (a11y) Keybindings should be taken from the actual user's
                // configuration
                "Press cmd-C to read and copy both command and output, and cmd-option-shift-C to read and copy output only. Press cmd-B to bookmark the block: you could navigate between bookmarked blocks quickly using option-up and option-down.",
                WarpA11yRole::TextRole,
            )
        })
    }

    /// Toggles the block filter on the last selected block, or the last non-hidden
    /// block if none are selected.
    ///
    /// When a filter is toggled off, it is set as inactive but the query remains
    /// saved on the block. It can be reactivated by toggling on. If there is no
    /// inactive query, toggling on a filter will simply open the filter editor.
    pub(super) fn toggle_block_filter_on_selected_or_last_block(
        &mut self,
        source: ToggleBlockFilterSource,
        ctx: &mut ViewContext<Self>,
    ) {
        let model = self.model.lock();
        let Some(selected_or_last_block_index) = self
            .selected_blocks
            .tail()
            .or_else(|| model.block_list().last_non_hidden_block_by_index())
        else {
            log::info!("No block found to toggle block filter on");
            return;
        };

        let Some(block_filter_query) = model
            .block_list()
            .block_at(selected_or_last_block_index)
            .map(|block| block.current_filter().cloned())
        else {
            log::warn!("No block found at given block index when toggling filter");
            return;
        };
        drop(model);

        if let Some(block_filter_query) = block_filter_query {
            let new_block_filter_query = BlockFilterQuery {
                is_active: !block_filter_query.is_active,
                ..block_filter_query
            };

            send_telemetry_from_ctx!(
                TelemetryEvent::ToggleBlockFilterQuery {
                    enabled: new_block_filter_query.is_active,
                    source
                },
                ctx
            );

            self.update_block_filter_for_block(
                selected_or_last_block_index,
                &new_block_filter_query,
                ctx,
            );
            if new_block_filter_query.is_active {
                self.open_block_filter_editor(
                    selected_or_last_block_index,
                    OpenedFromClick::No,
                    ctx,
                );
            } else {
                self.close_block_filter_editor(ctx);
                self.redetermine_global_focus(ctx);
            }
        } else {
            self.open_block_filter_editor(selected_or_last_block_index, OpenedFromClick::No, ctx);
        }
    }
}
