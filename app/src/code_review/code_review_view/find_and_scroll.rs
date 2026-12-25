//! Find bar and scrolling.

use super::*;

impl CodeReviewView {
    pub(super) fn handle_find_event(
        &mut self,
        _find_bar: ViewHandle<Find<CodeReviewFindModel>>,
        event: &FindViewEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            FindViewEvent::CloseFindBar => {
                self.close_find_bar(ctx);
                ctx.focus_self();
            }
            FindViewEvent::Update { query } => {
                self.find_model.update(ctx, |model, model_ctx| {
                    model.update_query(query.clone(), self.editor_handles(), model_ctx);
                });
            }
            #[cfg_attr(target_family = "wasm", allow(unused_variables))]
            FindViewEvent::NextMatch { direction } => {
                #[cfg(not(target_family = "wasm"))]
                self.find_model.update(ctx, |model, model_ctx| {
                    model.focus_next_find_match(*direction, self.editor_handles(), model_ctx);
                });
            }
            FindViewEvent::ToggleCaseSensitivity { is_case_sensitive } => {
                self.find_model.update(ctx, |model, model_ctx| {
                    model.set_case_sensitive(*is_case_sensitive, self.editor_handles(), model_ctx);
                });
            }
            FindViewEvent::ToggleRegexSearch { is_regex_enabled } => {
                self.find_model.update(ctx, |model, model_ctx| {
                    model.set_regex(*is_regex_enabled, self.editor_handles(), model_ctx);
                });
            }
            FindViewEvent::ToggleFindInBlock { .. } => {
                log::warn!("Toggle find in block is not supported for code review");
            }
        }
    }

    pub(super) fn handle_find_model_event(
        &mut self,
        event: &FindEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            FindEvent::RanFind => {
                self.update_search_decorations(ctx);
            }
            FindEvent::UpdatedFocusedMatch => {
                self.update_search_decorations(ctx);
                self.scroll_to_selected_match(ctx);
            }
        }
    }

    #[cfg(not(target_family = "wasm"))]
    pub(super) fn update_search_decorations(&mut self, ctx: &mut ViewContext<Self>) {
        let CodeReviewViewState::Loaded(state) = self.state() else {
            return;
        };

        let mut matches_by_editor = self.find_model.as_ref(ctx).matches_by_editor();
        let selected_match = self.find_model.as_ref(ctx).selected_match_info();

        for file_state in state.file_states.values() {
            let Some(editor_state) = &file_state.editor_state else {
                continue;
            };

            let editor_id = editor_state.editor.id();
            let ranges = matches_by_editor.remove(&editor_id).unwrap_or_default();
            let selected_range_index = selected_match
                .as_ref()
                .filter(|info| info.editor_id == editor_id)
                .map(|info| info.index_within_editor);

            editor_state.editor.update(ctx, |local_editor, ctx| {
                local_editor.editor().update(ctx, |editor, ctx| {
                    editor.set_find_highlights(ranges, selected_range_index, ctx);
                });
            });
        }
    }

    #[cfg(target_family = "wasm")]
    pub(super) fn update_search_decorations(&mut self, _ctx: &mut ViewContext<Self>) {
        unreachable!("Code review is not available on wasm")
    }

    pub(super) fn scroll_to_line(
        &mut self,
        editor_index: usize,
        line: &EditorLineLocation,
        buffer: f32,
        ctx: &mut ViewContext<Self>,
    ) {
        let CodeReviewViewState::Loaded(state) = self.state() else {
            return;
        };

        let Some(editor_state) = state
            .file_states
            .get_index(editor_index)
            .map(|(_, fs)| fs)
            .and_then(|fs| fs.editor_state.as_ref())
        else {
            log::warn!("No editor state found for index {editor_index}");
            return;
        };

        let (start_offset, end_offset) = editor_state
            .editor
            .as_ref(ctx)
            .editor()
            .read(ctx, |code_editor_view, ctx| {
                code_editor_view.line_location_to_offsets(line, ctx)
            });

        self.scroll_to_position(editor_index, start_offset, end_offset, buffer, ctx);
    }

    pub(super) fn scroll_to_selected_match(&mut self, ctx: &mut ViewContext<Self>) {
        let CodeReviewViewState::Loaded(state) = self.state() else {
            return;
        };

        let Some(selected_match_info) = self.find_model.as_ref(ctx).selected_match_info() else {
            return;
        };

        let Some(editor_index) = state.file_states.values().position(|file_state| {
            file_state
                .editor_state
                .as_ref()
                .map(|es| es.editor.id() == selected_match_info.editor_id)
                .unwrap_or(false)
        }) else {
            return;
        };

        // Buffer is 3 times the editor line height
        let buffer = Appearance::as_ref(ctx).monospace_font_size()
            * CODE_REVIEW_EDITOR_LINE_HEIGHT_RATIO
            * 3.;

        self.scroll_to_position(
            editor_index,
            selected_match_info.start_offset,
            selected_match_info.end_offset,
            buffer,
            ctx,
        )
    }

    pub(super) fn scroll_to_position(
        &mut self,
        editor_index: usize,
        start_offset: CharOffset,
        end_offset: CharOffset,
        buffer: f32,
        ctx: &mut ViewContext<Self>,
    ) {
        if let Some((start_top_y, end_bottom_y)) =
            self.get_match_character_bounds(editor_index, start_offset, end_offset, ctx)
        {
            // Bounds are available - apply scrolling immediately
            self.vertically_scroll_to_match(editor_index, start_top_y, end_bottom_y, buffer);
            self.horizontally_scroll_to_match(editor_index, start_offset, end_offset, ctx);
        } else {
            // Character bounds aren't available, editor hasn't been laid out yet
            // Scroll conservatively to trigger layout without overshooting
            if editor_index > self.viewported_list_state.get_scroll_index() {
                // Moving DOWN - scroll until the file header is a bit above the bottom of the viewport
                self.viewported_list_state.scroll_to_with_offset(
                    editor_index,
                    Pixels::new(FILE_HEADER_HEIGHT)
                        - self.viewported_list_state.get_viewport_height()
                        + Pixels::new(5.0),
                );
            } else {
                // Moving UP - scroll until the editor beneath target is a bit below the top of the viewport
                self.viewported_list_state.scroll_to_with_offset(
                    editor_index + 1,
                    -Pixels::new(EDITOR_GAP) - Pixels::new(5.0),
                );
            }

            // Scroll to the precise position once the editor is laid out
            self.pending_precise_scroll = Some(PendingPreciseScroll {
                editor_index,
                start_offset,
                end_offset,
                buffer,
            });

            #[cfg(not(target_family = "wasm"))]
            {
                let CodeReviewViewState::Loaded(state) = self.state() else {
                    return;
                };

                ctx.subscribe_to_view(
                    &state.file_states[editor_index]
                        .editor_state
                        .as_ref()
                        .unwrap()
                        .editor,
                    move |view, editor_view, event, ctx| {
                        if let LocalCodeEditorEvent::ViewportUpdated = event {
                            let Some(pending) = view.pending_precise_scroll.take() else {
                                return;
                            };

                            let CodeReviewViewState::Loaded(state) = view.state() else {
                                // Put it back if we're not in the right state yet.
                                view.pending_precise_scroll = Some(pending);
                                return;
                            };

                            let firing_editor_index =
                                state.file_states.values().position(|file_state| {
                                    file_state
                                        .editor_state
                                        .as_ref()
                                        .map(|es| es.editor.id() == editor_view.id())
                                        .unwrap_or(false)
                                });

                            // Only apply if the firing editor matches the pending target to avoid race conditions
                            if firing_editor_index == Some(pending.editor_index) {
                                // Character bounds are available now after layout
                                if let Some((start_top_y, end_bottom_y)) = view
                                    .get_match_character_bounds(
                                        pending.editor_index,
                                        pending.start_offset,
                                        pending.end_offset,
                                        ctx,
                                    )
                                {
                                    view.vertically_scroll_to_match(
                                        pending.editor_index,
                                        start_top_y,
                                        end_bottom_y,
                                        pending.buffer,
                                    );
                                    view.horizontally_scroll_to_match(
                                        pending.editor_index,
                                        pending.start_offset,
                                        pending.end_offset,
                                        ctx,
                                    );
                                }
                            } else {
                                // Wrong editor fired - put pending back
                                view.pending_precise_scroll = Some(pending);
                            }
                        }
                    },
                );
            }
        }
    }

    #[cfg(target_family = "wasm")]
    pub(super) fn get_match_character_bounds(
        &self,
        _editor_index: usize,
        _start_offset: CharOffset,
        _end_offset: CharOffset,
        _ctx: &ViewContext<Self>,
    ) -> Option<(Pixels, Pixels)> {
        unreachable!("get_match_character_bounds should not run on wasm");
    }

    #[cfg(not(target_family = "wasm"))]
    pub(super) fn get_match_character_bounds(
        &self,
        editor_index: usize,
        start_offset: CharOffset,
        end_offset: CharOffset,
        ctx: &ViewContext<Self>,
    ) -> Option<(Pixels, Pixels)> {
        let CodeReviewViewState::Loaded(state) = self.state() else {
            return None;
        };

        let render_state = state
            .file_states
            .get_index(editor_index)
            .map(|(_, fs)| fs)
            .and_then(|file_state| file_state.editor_state.as_ref())
            .map(|editor_state| {
                editor_state
                    .editor
                    .as_ref(ctx)
                    .editor()
                    .as_ref(ctx)
                    .model
                    .as_ref(ctx)
                    .render_state()
                    .as_ref(ctx)
            })?;

        if let (Some((start_top_y, _)), Some((_, end_bottom_y))) = (
            render_state.character_vertical_bounds(start_offset),
            render_state.character_vertical_bounds(end_offset.saturating_sub(&CharOffset::from(1))),
        ) {
            Some((start_top_y, end_bottom_y))
        } else {
            None
        }
    }

    /// Applies vertical scrolling to bring a match into view vertically
    pub(super) fn vertically_scroll_to_match(
        &mut self,
        editor_index: usize,
        start_top_y: Pixels,
        end_bottom_y: Pixels,
        buffer: f32,
    ) {
        // Don't scroll if match is already visible (check without buffer)
        if self.viewported_list_state.is_vertical_range_visible(
            editor_index,
            start_top_y,
            Pixels::new(FILE_HEADER_HEIGHT) + end_bottom_y,
        ) {
            return;
        }

        let current_item = self.viewported_list_state.get_scroll_index();
        if (current_item == editor_index
            && start_top_y < self.viewported_list_state.get_scroll_offset())
            || editor_index < current_item
        {
            // Scroll to top: same file with match above, or moving up to higher file
            self.viewported_list_state
                .scroll_to_with_offset(editor_index, start_top_y - Pixels::new(buffer));
        } else {
            // Scroll to bottom: same file with match below, or moving down to lower file
            self.viewported_list_state.scroll_to_with_offset(
                editor_index,
                Pixels::new(FILE_HEADER_HEIGHT) + end_bottom_y + Pixels::new(buffer)
                    - self.viewported_list_state.get_viewport_height(),
            );
        }
    }

    #[cfg(target_family = "wasm")]
    pub(super) fn horizontally_scroll_to_match(
        &self,
        _editor_index: usize,
        _start_offset: CharOffset,
        _end_offset: CharOffset,
        _ctx: &mut ViewContext<Self>,
    ) {
        unreachable!("horizontally_scroll_to_match should not run on wasm");
    }

    #[cfg(not(target_family = "wasm"))]
    pub(super) fn horizontally_scroll_to_match(
        &self,
        editor_index: usize,
        start_offset: CharOffset,
        end_offset: CharOffset,
        ctx: &mut ViewContext<Self>,
    ) {
        let CodeReviewViewState::Loaded(state) = self.state() else {
            return;
        };

        let Some(editor_state) = state
            .file_states
            .get_index(editor_index)
            .map(|(_, fs)| fs)
            .and_then(|fs| fs.editor_state.as_ref())
        else {
            return;
        };

        editor_state.editor.update(ctx, |local_editor, ctx| {
            local_editor.editor().update(ctx, |editor, ctx| {
                editor
                    .model
                    .as_ref(ctx)
                    .render_state()
                    .clone()
                    .update(ctx, |render, _| {
                        render.request_autoscroll_to(AutoScrollMode::ScrollOffsetsIntoViewport(
                            start_offset..end_offset,
                        ));
                    });
            });
        });
    }

    pub(super) fn show_find_bar(&mut self, ctx: &mut ViewContext<Self>) {
        let selected_text = self.editor_handles().find_map(|editor_handle| {
            editor_handle
                .as_ref(ctx)
                .editor()
                .as_ref(ctx)
                .selected_text(ctx)
                .filter(|text| !text.contains('\n'))
        });

        self.find_model.update(ctx, |model, _| {
            model.set_is_find_bar_open(true);
        });

        if let Some(text) = selected_text {
            self.find_bar.update(ctx, |find_bar, ctx| {
                find_bar.set_query_text(&text, ctx);
            });
            self.find_model.update(ctx, |model, model_ctx| {
                model.update_query(Some(text), self.editor_handles(), model_ctx);
            });
        } else {
            self.find_model.update(ctx, |model, model_ctx| {
                model.run_search(self.editor_handles(), model_ctx);
            });
        }

        send_telemetry_from_ctx!(
            CodeReviewTelemetryEvent::FindBarToggled { is_open: true },
            ctx
        );
        ctx.focus(&self.find_bar);
        self.update_search_decorations(ctx);
        ctx.notify();
    }

    pub(super) fn close_find_bar(&mut self, ctx: &mut ViewContext<Self>) {
        self.find_model.update(ctx, |model, _| {
            model.set_is_find_bar_open(false);
            model.clear_results();
        });

        send_telemetry_from_ctx!(
            CodeReviewTelemetryEvent::FindBarToggled { is_open: false },
            ctx
        );

        // Clear finder match decorations
        #[cfg(not(target_family = "wasm"))]
        if let CodeReviewViewState::Loaded(state) = self.state() {
            for file_state in state.file_states.values() {
                if let Some(editor_state) = &file_state.editor_state {
                    editor_state.editor.update(ctx, |local_editor, ctx| {
                        local_editor.editor().update(ctx, |editor, ctx| {
                            editor.set_find_highlights(Vec::new(), None, ctx)
                        });
                    });
                }
            }
        }

        ctx.notify();
    }
}
