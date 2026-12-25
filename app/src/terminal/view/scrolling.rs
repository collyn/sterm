//! Scrolling and keyboard navigation.

use super::*;

impl TerminalView {
    pub(super) fn update_scroll_position_locking(
        &mut self,
        update: ScrollPositionUpdate,
        ctx: &mut ViewContext<Self>,
    ) {
        let mut model = self.model.lock();
        // Clear the cached pre-filter scroll position if a non-filter user
        // event is detected.
        if !matches!(
            update,
            ScrollPositionUpdate::AfterFilter { .. } | ScrollPositionUpdate::AfterResize
        ) {
            model.block_list_mut().clear_scroll_position_before_filter();
        }
        let input_mode = *InputModeSettings::as_ref(ctx).input_mode.value();
        let viewport = self.viewport_state(model.block_list(), input_mode, ctx);
        if self.scroll_position.update(viewport, update, ctx) {
            ctx.notify();
            // Dismiss any visible tooltips when the scroll position changes
            drop(model);
            self.dismiss_tooltips(ctx);
        }
    }

    pub(super) fn alt_scroll_cmd_sequence(&self, lines_to_scroll: i32) -> Vec<u8> {
        let cmd = if lines_to_scroll > 0 {
            EscCodes::ARROW_UP
        } else {
            EscCodes::ARROW_DOWN
        };
        EscCodes::build_escape_sequence_with_c1(C1::SS3, &[cmd])
    }

    pub(super) fn alt_scroll_sequences(&mut self, lines_to_scroll: i32) -> Vec<u8> {
        let cmd = self.alt_scroll_cmd_sequence(lines_to_scroll);
        let lines = lines_to_scroll.unsigned_abs();
        let mut content = Vec::with_capacity(lines as usize * 3);

        for _ in 0..lines {
            content.extend_from_slice(&cmd);
        }
        content
    }

    pub(super) fn alt_scroll(&mut self, lines_to_scroll: i32, ctx: &mut ViewContext<Self>) {
        // Scrolling on the alt screen can cause the grid content to change, so any link highlights are
        // no longer valid.
        self.highlighted_link.invalidate();

        let content = self.alt_scroll_sequences(lines_to_scroll);
        self.write_user_bytes_to_pty(content, ctx);
        ctx.notify();
    }

    pub fn viewport_state<'a>(
        &self,
        block_list: &'a BlockList,
        input_mode: InputMode,
        app: &AppContext,
    ) -> ViewportState<'a> {
        let content_element_size =
            element_size_at_last_frame(&self.content_element_position_id, self.window_id, app)
                .unwrap_or(self.size_info.pane_size_px());
        ViewportState::new(
            block_list,
            self.snackbar_header_state.clone(),
            input_mode,
            *self.size_info,
            self.scroll_position.position(),
            None,
            self.horizontal_clipped_scroll_state.clone(),
            content_element_size,
            self.input_size_at_last_frame(app).unwrap_or_default(),
            AutoscrollBehavior::Always,
            self.inline_menu_positioner.clone(),
        )
    }

    pub(super) fn scroll(&mut self, delta: Lines, ctx: &mut ViewContext<Self>) {
        self.dismiss_tooltips(ctx);
        self.update_scroll_position_locking(
            ScrollPositionUpdate::AfterScrollEvent {
                scroll_delta: delta,
            },
            ctx,
        );
        ctx.notify();
    }

    pub fn scroll_position(&self) -> ScrollPosition {
        self.scroll_position.position()
    }

    pub(super) fn scroll_to_bottom_of_overhanging_block(
        &mut self,
        overhanging_block: &OverhangingBlock,
        ctx: &mut ViewContext<Self>,
    ) {
        send_telemetry_from_ctx!(TelemetryEvent::JumpToBottomofBlockButtonClicked, ctx);
        self.update_scroll_position_locking(
            ScrollPositionUpdate::ScrollToBottomOfBlock {
                block_index: overhanging_block.block_index(),
            },
            ctx,
        );
    }

    pub(super) fn terminal_up(&mut self, ctx: &mut ViewContext<Self>) {
        if !self.selected_blocks.is_empty() {
            let input_mode = *InputModeSettings::as_ref(ctx).input_mode.value();
            match input_mode {
                InputMode::PinnedToBottom | InputMode::Waterfall => {
                    self.select_less_recent_block(false /* is_shift_down */, ctx);
                }
                InputMode::PinnedToTop => {
                    self.select_more_recent_block(
                        false, /* is_cmd_down */
                        false, /* is_shift_down */
                        ctx,
                    );
                }
            }
        } else if self.is_long_running() {
            self.on_ssh_warpification_key_event(None, ctx);
            let sequence =
                EscCodes::build_escape_sequence(self.model.lock().deref(), &[EscCodes::ARROW_UP]);
            self.write_user_bytes_to_pty(sequence, ctx);
        }
    }

    pub(super) fn terminal_down(&mut self, ctx: &mut ViewContext<Self>) {
        if !self.selected_blocks.is_empty() {
            let input_mode = *InputModeSettings::as_ref(ctx).input_mode.value();
            match input_mode {
                InputMode::PinnedToBottom | InputMode::Waterfall => {
                    self.select_more_recent_block(
                        false, /* is_cmd_down */
                        false, /* is_shift_down */
                        ctx,
                    );
                }
                InputMode::PinnedToTop => {
                    self.select_less_recent_block(false /* is_cmd_down */, ctx);
                }
            }
        } else if self.is_long_running() {
            let sequence =
                EscCodes::build_escape_sequence(self.model.lock().deref(), &[EscCodes::ARROW_DOWN]);
            self.write_user_bytes_to_pty(sequence, ctx);
        }
    }

    pub(super) fn page_up(&mut self, ctx: &mut ViewContext<Self>) {
        if self.is_long_running() {
            // Note: We explicitly use the CSI prefix, as the terminal we are impersonating
            // (`xterm-256color`) has the escape sequence for page up defined with that prefix
            let sequence = EscCodes::build_escape_sequence_with_c1(C1::CSI, EscCodes::PAGE_UP);
            self.write_user_bytes_to_pty(sequence, ctx);
        } else {
            self.update_scroll_position_locking(ScrollPositionUpdate::AfterPageUp, ctx);
        }
    }

    pub(super) fn page_down(&mut self, ctx: &mut ViewContext<Self>) {
        if self.is_long_running() {
            // Note: We explicitly use the CSI prefix, as the terminal we are impersonating
            // (`xterm-256color`) has the escape sequence for page down defined with that prefix
            let sequence = EscCodes::build_escape_sequence_with_c1(C1::CSI, EscCodes::PAGE_DOWN);
            self.write_user_bytes_to_pty(sequence, ctx);
        } else {
            self.update_scroll_position_locking(ScrollPositionUpdate::AfterPageDown, ctx);
        }
    }

    pub(super) fn move_home(&mut self, ctx: &mut ViewContext<Self>) {
        if self.is_long_running() {
            let sequence = EscCodes::build_escape_sequence(self.model.lock().deref(), b"H");
            self.write_user_bytes_to_pty(sequence, ctx);
        } else {
            self.update_scroll_position_locking(ScrollPositionUpdate::AfterHome, ctx);
        }
    }

    pub(super) fn move_end(&mut self, ctx: &mut ViewContext<Self>) {
        if self.is_long_running() {
            let sequence = EscCodes::build_escape_sequence(self.model.lock().deref(), b"F");
            self.write_user_bytes_to_pty(sequence, ctx);
        } else {
            self.update_scroll_position_locking(ScrollPositionUpdate::AfterEnd, ctx);
        }
    }

    /// Takes a row in the blocklist coordinate space.
    pub(super) fn scroll_to_row_if_not_visible(&mut self, row: Lines, ctx: &mut ViewContext<Self>) {
        self.update_scroll_position_locking(
            ScrollPositionUpdate::ScrollToBlocklistRowIfNotVisible { row },
            ctx,
        );
    }

    pub(super) fn scroll_to_if_not_visible(
        &mut self,
        block_index: BlockIndex,
        ctx: &mut ViewContext<Self>,
    ) {
        let input_mode = *InputModeSettings::as_ref(ctx).input_mode.value();
        if !self.is_block_visible_locking(
            block_index,
            BlockVisibilityMode::TopOfBlockVisible,
            input_mode,
            ctx,
        ) {
            self.scroll_to(block_index, ctx);
        }
    }

    pub(super) fn jump_to_previous_command(
        &mut self,
        topmost_block_index: BlockIndex,
        ctx: &mut ViewContext<Self>,
    ) {
        send_telemetry_from_ctx!(TelemetryEvent::JumpToPreviousCommand, ctx);
        self.scroll_to_if_not_visible(topmost_block_index, ctx);
    }

    /// Scrolls to the focused match
    pub(super) fn scroll_to_match(&mut self, ctx: &mut ViewContext<Self>) {
        // Scrolling to matches is not done for the alt screen.
        if self.model.lock().is_alt_screen_active() {
            return;
        }

        let Some(focused_match) = self
            .find_model
            .as_ref(ctx)
            .block_list_find_run()
            .and_then(|run| run.focused_match())
        else {
            return;
        };

        let find_match_location = match focused_match {
            BlockListMatch::RichContent { index, .. } => {
                FindMatchScrollLocation::RichContent { index: *index }
            }
            BlockListMatch::CommandBlock(BlockGridMatch {
                block_index,
                range,
                grid_type,
                ..
            }) => {
                let focused_match_row = range.start().row;

                let block_section = match grid_type {
                    GridType::PromptAndCommand => {
                        BlockSection::PromptAndCommandGrid(focused_match_row.into_lines())
                    }
                    GridType::Output => BlockSection::OutputGrid(focused_match_row.into_lines()),
                    _ => {
                        // Find matches never occur in other grid types.
                        return;
                    }
                };
                FindMatchScrollLocation::Block {
                    block_index: *block_index,
                    section: block_section,
                }
            }
        };

        self.update_scroll_position_locking(
            ScrollPositionUpdate::ScrollToFindMatchIfNotVisible(find_match_location),
            ctx,
        );
    }

    /// Scrolls the view to the top of the block at `block_index`.
    pub(super) fn scroll_to(&mut self, block_index: BlockIndex, ctx: &mut ViewContext<Self>) {
        self.update_scroll_position_locking(
            ScrollPositionUpdate::ScrollToTopOfBlock { block_index },
            ctx,
        );
    }

    pub(super) fn is_jump_to_bottom_of_block_element_hovered(&self) -> bool {
        self.mouse_states
            .jump_to_bottom_of_block_button
            .lock()
            .is_ok_and(|handle| handle.is_hovered())
    }
}
