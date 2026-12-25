//! Moving tabs between positions and windows (drag, detach, hand-off).

use super::*;

impl Workspace {
    /// Builds a `TransferredTab` snapshot for the tab at `index`, or `None`
    /// if the index is out of bounds.
    pub(super) fn tab_transfer_info_at_index(
        &self,
        index: usize,
        ctx: &AppContext,
    ) -> Option<TransferredTab> {
        let tab = self.tabs.get(index)?;
        let pane_group = tab.pane_group.clone();
        let color = tab.color();
        let draggable_state = tab.draggable_state.clone();
        let custom_title = pane_group.read(ctx, |pg, ctx| pg.custom_title(ctx));
        let left_panel_open = pane_group.read(ctx, |pg, _| pg.left_panel_open);
        let right_panel_open = pane_group.read(ctx, |pg, _| pg.right_panel_open);
        let is_right_panel_maximized = pane_group.read(ctx, |pg, _| pg.is_right_panel_maximized);
        let vertical_tabs_panel_open = self.vertical_tabs_panel_open;

        Some(TransferredTab {
            pane_group,
            color,
            custom_title,
            left_panel_open,
            right_panel_open,
            is_right_panel_maximized,
            draggable_state,
            vertical_tabs_panel_open,
        })
    }

    pub fn get_tab_transfer_info(&self, index: usize, ctx: &AppContext) -> Option<TransferredTab> {
        if self.tabs.len() <= 1 {
            return None;
        }
        self.tab_transfer_info_at_index(index, ctx)
    }

    pub fn get_tab_transfer_info_for_attach(
        &self,
        index: usize,
        ctx: &AppContext,
    ) -> Option<TransferredTab> {
        self.tab_transfer_info_at_index(index, ctx)
    }

    /// Prepares this workspace for having a pane group transferred out by
    /// suppressing pane-detach on close and unsubscribing from the view.
    /// The suppress flag is **not** auto-restored; callers that keep the
    /// window alive must clear it via
    /// `set_suppress_detach_panes_on_window_close(false)`.
    pub fn prepare_for_transferred_tab_attach(
        &mut self,
        pane_group: &ViewHandle<PaneGroup>,
        ctx: &mut ViewContext<Self>,
    ) {
        self.set_suppress_detach_panes_on_window_close(true);
        ctx.unsubscribe_to_view(pane_group);
    }

    /// Suppresses pane-detach and closes this window with
    /// `ContentTransferred`. Called when the source window's last tab has
    /// been transferred elsewhere.
    pub(crate) fn close_window_for_content_transfer(&mut self, ctx: &mut ViewContext<Self>) {
        self.set_suppress_detach_panes_on_window_close(true);
        ctx.windows()
            .close_window(ctx.window_id(), TerminationMode::ContentTransferred);
    }

    pub(crate) fn insert_transferred_tab_at_index(
        &mut self,
        transferred_tab: TransferredTab,
        insertion_index: usize,
        ctx: &mut ViewContext<Self>,
    ) {
        let TransferredTab {
            pane_group,
            color,
            draggable_state,
            ..
        } = transferred_tab;
        ctx.subscribe_to_view(&pane_group, move |me, pane_group, event, ctx| {
            me.handle_file_tree_event(pane_group, event, ctx)
        });

        let index = insertion_index.min(self.tabs.len());
        let mut tab_data = TabData::new(pane_group);
        tab_data.selected_color = color.map_or(SelectedTabColor::Unset, SelectedTabColor::Color);
        tab_data.draggable_state = draggable_state;
        self.tabs.insert(index, tab_data);
        self.activate_tab_internal(index, ctx);
        ctx.notify();
    }

    /// Returns the tab-bar index where a dragged tab would be inserted for
    /// the given cursor position. Skips tabs clipped by the overflow area
    /// (width below `MIN_VISIBLE_TAB_WIDTH`), and picks between horizontal
    /// and vertical layout by comparing the spread of tab centers on each
    /// axis.
    pub(crate) fn tab_insertion_index_for_cursor(
        &self,
        window_id: WindowId,
        cursor_position_on_screen: Vector2F,
        ctx: &AppContext,
    ) -> usize {
        const MIN_VISIBLE_TAB_WIDTH: f32 = 1.0;

        let Some(window_bounds) = ctx.window_bounds(&window_id) else {
            return self.tabs.len();
        };

        // Pre-compute the bounding rects of the tab bar / vertical tabs panel
        // so we can defensively reject `tab_position_<index>` cache entries
        // that don't lie within either of them. This guards
        // `tab_insertion_index_for_cursor` against any future overlay /
        // chip / preview that accidentally shares a SavePosition key with
        // a real tab — see the `for_drag_ghost` flag on `TabComponent` and
        // `vertical_tabs::render_tab_group_internal` for the original
        // offender (the cross-window drag ghost chip).
        let tab_bar_rects = tab_bar_rects_for_window(window_id, ctx);

        let cursor_in_window = cursor_position_on_screen - window_bounds.origin();
        let mut visible_tabs = Vec::new();
        for index in 0..self.tabs.len() {
            if let Some(tab_position) =
                ctx.element_position_by_id_at_last_frame(window_id, tab_position_id(index))
            {
                if tab_position.width() <= MIN_VISIBLE_TAB_WIDTH {
                    continue;
                }
                // If we have at least one tab-bar-equivalent rect, require
                // that the candidate tab position be (mostly) inside one of
                // them. Use the rect center as the membership test — a tab
                // that's been rendered partway off-screen due to overflow
                // is fine to keep, but a rect that has nothing to do with
                // the tab bar (e.g. the floating chip that follows the
                // cursor anywhere in the window) gets rejected.
                if !tab_bar_rects.is_empty()
                    && !tab_bar_rects
                        .iter()
                        .any(|tb| tb.contains_point(tab_position.center()))
                {
                    continue;
                }
                visible_tabs.push((index, tab_position));
            }
        }

        if visible_tabs.is_empty() {
            return self.tabs.len();
        }

        // Detect orientation from the axis with the larger spread between
        // first and last tab centers (vertical panels stack along Y).
        // With only one tab there is no spread to compare, so fall back to
        // whether the vertical-tabs panel is open.
        let is_vertical = if visible_tabs.len() >= 2 {
            let first = visible_tabs[0].1.center();
            let last = visible_tabs.last().expect("non-empty").1.center();
            (last.y() - first.y()).abs() > (last.x() - first.x()).abs()
        } else {
            self.vertical_tabs_panel_open
        };

        if is_vertical {
            for (index, tab_position) in &visible_tabs {
                if cursor_in_window.y() < tab_position.center().y() {
                    return *index;
                }
            }
        } else {
            for (index, tab_position) in &visible_tabs {
                if cursor_in_window.x() < tab_position.center().x() {
                    return *index;
                }
            }
        }

        visible_tabs
            .last()
            .map(|(index, _)| index + 1)
            .unwrap_or(self.tabs.len())
    }

    pub fn remove_tab_without_undo(&mut self, index: usize, ctx: &mut ViewContext<Self>) {
        self.remove_tab(index, false, false, ctx);
    }

    /// Replaces the placeholder pane group (created by
    /// `create_transferred_window`) with the real pane group transferred from
    /// the source window, detaching and dropping the placeholder.
    pub fn adopt_transferred_pane_group(
        &mut self,
        new_pane_group: ViewHandle<PaneGroup>,
        ctx: &mut ViewContext<Self>,
    ) {
        if !self.pending_pane_group_transfer {
            debug_assert!(
                false,
                "adopt_transferred_pane_group called without pending transfer"
            );
            return;
        }

        if self.tabs.is_empty() {
            debug_assert!(false, "adopt_transferred_pane_group called with no tabs");
            return;
        }
        let Some(placeholder_tab) = self.tabs.last_mut() else {
            debug_assert!(
                false,
                "adopt_transferred_pane_group missing placeholder tab"
            );
            return;
        };

        // Swap the placeholder's pane group with the real one, then tear down
        // the placeholder so its terminals are properly detached.
        let placeholder_pane_group =
            std::mem::replace(&mut placeholder_tab.pane_group, new_pane_group.clone());

        // Re-route pane-group event subscriptions from the placeholder onto
        // the transferred pane group. The workspace was subscribed to the
        // placeholder in `add_tab_with_pane_layout` (via
        // `NewWorkspaceSource::TransferredTab`), but after this swap the
        // placeholder is dropped and any events we need to react to — most
        // notably `PaneGroup::Event::Exited` fired by cmd-W — come from
        // `new_pane_group` instead. Without this, `close_pane` emits
        // `Exited` but `handle_file_tree_event` is never invoked, so the
        // workspace never calls `close_tab` and cmd-W appears to do nothing.
        ctx.unsubscribe_to_view(&placeholder_pane_group);
        ctx.subscribe_to_view(&new_pane_group, move |me, pane_group, event, ctx| {
            me.handle_file_tree_event(pane_group, event, ctx)
        });

        let working_directories_model = self.working_directories_model.clone();
        placeholder_pane_group.update(ctx, |pg, ctx| {
            pg.detach_panes_for_close(&working_directories_model, ctx);
        });
        self.pending_pane_group_transfer = false;
        ctx.dispatch_global_action("workspace:save_app", ());
        ctx.notify();
    }

    /// Transfers a dragged tab into the attach target's window by delegating
    /// to the appropriate `CrossWindowTabDrag::execute_handoff_*` variant.
    pub(super) fn perform_handoff(&mut self, target: AttachTarget, ctx: &mut ViewContext<Self>) {
        let caller_window_id = ctx.window_id();

        let has_dedicated_preview = CrossWindowTabDrag::as_ref(ctx).has_dedicated_preview_window();
        let source_tab_index = CrossWindowTabDrag::as_ref(ctx)
            .transferred_tab_index()
            .unwrap_or(0);
        let source_was_single_tab = CrossWindowTabDrag::as_ref(ctx).source_was_single_tab();

        log::info!(
            "tab_drag: perform_handoff caller_wid={caller_window_id} target_wid={} insertion_index={} has_dedicated_preview={has_dedicated_preview} source_tab_index={source_tab_index} source_was_single_tab={source_was_single_tab}",
            target.window_id,
            target.insertion_index
        );

        // Put-back: multi-tab drag whose target is the original source. The
        // pane group is transferred back from the preview into the caller
        // and the preview window is closed.
        if target.window_id == caller_window_id {
            log::info!(
                "tab_drag: perform_handoff branch=target==caller (put-back) caller_wid={caller_window_id}"
            );
            if !has_dedicated_preview {
                log::warn!(
                    "tab_drag: perform_handoff target==caller without dedicated preview -> reset_to_floating (no-op)"
                );
                CrossWindowTabDrag::handle(ctx).update(ctx, |drag, _| {
                    drag.reset_to_floating();
                });
                return;
            }

            // A prior put-back already committed the tab back into the
            // source. `source_tab_index` now points at an unrelated tab, so
            // running `execute_handoff_back_to_caller` + `remove_tab` here
            // would corrupt that bystander and leave the pane group attached
            // to two windows. This is the Overlap A case from the TECH.md
            // at `pei/tab-dragging/put-back-plus-new-window-overlap`.
            // `on_drop` is supposed to filter these drops out before they
            // reach `DropInto`; bail out defensively if something slips
            // through.
            if CrossWindowTabDrag::as_ref(ctx).source_placeholder_consumed() {
                log::warn!(
                    "tab_drag: perform_handoff target==caller called with source_placeholder_consumed=true -> reset_to_floating"
                );
                CrossWindowTabDrag::handle(ctx).update(ctx, |drag, _| {
                    drag.reset_to_floating();
                });
                return;
            }

            let caller_draggable_state = self
                .tabs
                .get(source_tab_index)
                .map(|tab| tab.draggable_state.clone());

            let Some(caller_draggable_state) = caller_draggable_state else {
                CrossWindowTabDrag::handle(ctx).update(ctx, |drag, _| {
                    drag.reset_to_floating();
                });
                return;
            };

            let result = CrossWindowTabDrag::handle(ctx).update(ctx, |drag, ctx| {
                drag.execute_handoff_back_to_caller(
                    target,
                    caller_draggable_state,
                    caller_window_id,
                    ctx,
                )
            });

            if let Some(info) = result {
                if let Some(tab) = self.tabs.get(source_tab_index) {
                    ctx.unsubscribe_to_view(&tab.pane_group);
                }
                if source_was_single_tab {
                    self.close_window_for_content_transfer(ctx);
                } else {
                    self.remove_tab_without_undo(source_tab_index, ctx);
                }
                // The source placeholder is now removed, so `source_tab_index`
                // is stale. Mark it consumed so a later reverse_handoff +
                // empty-space drop falls into `NoOp` instead of trying to
                // remove a non-existent tab. See the field doc on
                // `ActiveDrag::source_placeholder_consumed`.
                CrossWindowTabDrag::handle(ctx).update(ctx, |drag, _| {
                    drag.mark_source_placeholder_consumed();
                });
                self.insert_transferred_tab_at_index(
                    info.transferred_tab,
                    info.insertion_index,
                    ctx,
                );
                self.current_workspace_state.is_tab_being_dragged = true;
                self.focus_active_tab(ctx);
            }
            return;
        }

        if !has_dedicated_preview {
            log::info!(
                "tab_drag: perform_handoff branch=single_tab_source->other target_wid={} caller_wid={caller_window_id}",
                target.window_id
            );
            let Some(mut transfer_info) =
                self.get_tab_transfer_info_for_attach(source_tab_index, ctx)
            else {
                log::warn!(
                    "tab_drag: perform_handoff single_tab could not get transfer info source_tab_index={source_tab_index} -> reset_to_floating"
                );
                CrossWindowTabDrag::handle(ctx).update(ctx, |drag, _| {
                    drag.reset_to_floating();
                });
                return;
            };
            transfer_info.draggable_state = DraggableState::default();
            self.prepare_for_transferred_tab_attach(&transfer_info.pane_group, ctx);
            CrossWindowTabDrag::handle(ctx).update(ctx, |drag, ctx| {
                drag.execute_handoff_single_tab_to_other(
                    target,
                    transfer_info,
                    caller_window_id,
                    ctx,
                );
            });
            return;
        }

        log::info!(
            "tab_drag: perform_handoff branch=multi_tab_source->other target_wid={} caller_wid={caller_window_id}",
            target.window_id
        );
        CrossWindowTabDrag::handle(ctx).update(ctx, |drag, ctx| {
            drag.execute_handoff_multi_tab_to_other(target, ctx);
        });
    }

    /// Handles a tab drag event from the `Draggable` element. Dispatches to
    /// one of three modes: forward to an in-progress cross-window drag,
    /// initiate a new cross-window drag when the drag leaves the tab bar
    /// (or from a single-tab window), or reorder within the current window.
    pub(crate) fn on_tab_drag(
        &mut self,
        current_index: usize,
        position: RectF,
        ctx: &mut ViewContext<Self>,
    ) {
        const DETACH_SENSITIVITY: f32 = 10.0;
        // Only detach when the drag leaves every tab-bar presentation on its
        // perpendicular axis. Windows with vertical tabs still render the
        // horizontal bar, so checking only the horizontal rect would make
        // vertical reorders (which move along Y) spuriously trip the detach.
        let drag_center = position.center();
        let rects = tab_bar_rects_for_window(ctx.window_id(), ctx);
        let is_drag_outside_tab_bar = if rects.is_empty() {
            // No rect laid out yet (first frame); fall back to the horizontal
            // bar's hardcoded height.
            let drag_y = position.min_y();
            !(-DETACH_SENSITIVITY..=TAB_BAR_HEIGHT + DETACH_SENSITIVITY).contains(&drag_y)
        } else {
            rects.into_iter().all(|rect| {
                let is_vertical = rect.height() > rect.width();
                if is_vertical {
                    drag_center.x() < rect.min_x() - DETACH_SENSITIVITY
                        || drag_center.x() > rect.max_x() + DETACH_SENSITIVITY
                } else {
                    drag_center.y() < rect.min_y() - DETACH_SENSITIVITY
                        || drag_center.y() > rect.max_y() + DETACH_SENSITIVITY
                }
            })
        };

        if CrossWindowTabDrag::as_ref(ctx).is_active() {
            let window_id = ctx.window_id();
            let drag_result = CrossWindowTabDrag::handle(ctx)
                .update(ctx, |drag, ctx| drag.on_drag(window_id, position, ctx));
            match drag_result {
                DragResult::Handled => {}
                DragResult::AdjustDraggable { adjustment } => {
                    if let Some(tab) = self.tabs.get(current_index) {
                        tab.draggable_state.adjust_mouse_position(adjustment);
                    }
                }
                DragResult::HandoffNeeded { target } => {
                    self.perform_handoff(target, ctx);
                }
            }
            return;
        }

        if let Some(tab_data) = self.tabs.get(current_index) {
            if tab_data.detached {
                return;
            }
        }

        let source_is_single_tab = self.tabs.len() == 1;
        if (is_drag_outside_tab_bar || source_is_single_tab)
            && FeatureFlag::DragTabsToWindows.is_enabled()
        {
            let source_was_single_tab = source_is_single_tab;
            if !source_was_single_tab {
                if let Some(tab_data) = self.tabs.get_mut(current_index) {
                    tab_data.detached = true;
                }
            }

            let window_bounds = match ctx.window_bounds(&ctx.window_id()) {
                Some(bounds) => bounds,
                None => return,
            };
            let source_window_origin = window_bounds.origin();
            let drag_origin_in_window = vec2f(position.min_x(), position.min_y());
            let drag_origin_on_screen = vec2f(
                source_window_origin.x() + drag_origin_in_window.x(),
                source_window_origin.y() + drag_origin_in_window.y(),
            );
            let last_known_target_tab_origin_in_window = ctx
                .element_position_by_id(tab_position_id(0))
                .map(|rect| vec2f(rect.min_x(), rect.min_y()))
                .unwrap_or_else(|| vec2f(0.0, 0.0));
            let window_position = drag_origin_on_screen - last_known_target_tab_origin_in_window;
            let window_size = window_bounds.size();
            let initial_drag_center_offset =
                position.center() - vec2f(position.min_x(), position.min_y());
            let source_window_id = ctx.window_id();

            // Capture the source layout (vertical tabs panel vs horizontal
            // tab bar) and the rendered tab's element size at drag-start.
            // Both are frozen for the duration of the drag so the floating
            // ghost chip mirrors what was on screen when the drag began,
            // even if the user toggles their layout mid-drag.
            let was_vertical_layout = uses_vertical_tabs(ctx);
            let source_element_size = ctx
                .element_position_by_id(tab_position_id(current_index))
                .map(|rect| rect.size())
                .unwrap_or_else(|| vec2f(120., 34.));

            if source_was_single_tab {
                let new_bounds = RectF::new(window_position, window_size);
                ctx.set_and_cache_window_bounds(source_window_id, new_bounds);
                ctx.windows().cancel_synthetic_drag(source_window_id);
                if let Some(tab) = self.tabs.get(current_index) {
                    tab.draggable_state.set_suppress_overlay_paint(true);
                    tab.draggable_state
                        .adjust_mouse_position(source_window_origin - window_position);
                }

                CrossWindowTabDrag::handle(ctx).update(ctx, |drag, _ctx| {
                    drag.begin_single_tab_drag(
                        source_window_id,
                        initial_drag_center_offset,
                        window_size,
                        last_known_target_tab_origin_in_window,
                        was_vertical_layout,
                        source_element_size,
                    );
                });
            } else {
                let Some(transferred_tab) =
                    self.get_tab_transfer_info_for_attach(current_index, ctx)
                else {
                    return;
                };

                let preview_window_id = crate::root_view::create_transferred_window(
                    transferred_tab,
                    source_window_id,
                    window_size,
                    window_position,
                    true,
                    ctx,
                );
                ctx.set_suppress_focus_for_window(Some(preview_window_id));

                CrossWindowTabDrag::handle(ctx).update(ctx, |drag, _ctx| {
                    drag.begin_multi_tab_drag(
                        source_window_id,
                        current_index,
                        initial_drag_center_offset,
                        window_size,
                        last_known_target_tab_origin_in_window,
                        preview_window_id,
                        was_vertical_layout,
                        source_element_size,
                    );
                });
            }

            if !source_was_single_tab && current_index == self.active_tab_index {
                let adjacent = if current_index + 1 < self.tabs.len() {
                    current_index + 1
                } else {
                    current_index.saturating_sub(1)
                };
                self.set_active_tab_index(adjacent, ctx);
            }

            ctx.notify();
            return;
        }

        let new_index = if FeatureFlag::VerticalTabs.is_enabled()
            && *TabSettings::as_ref(ctx).use_vertical_tabs
        {
            self.calculate_updated_tab_index_vertical(current_index, position, ctx)
        } else {
            self.calculate_updated_tab_index(current_index, position, ctx)
        };

        if new_index != current_index {
            self.tabs.swap(new_index, current_index);

            if current_index == self.active_tab_index {
                self.set_active_tab_index(new_index, ctx);
            } else if new_index == self.active_tab_index {
                self.set_active_tab_index(current_index, ctx);
            }

            ctx.notify();
        }
    }

    /// Performs the source-workspace cleanup indicated by `DropResult`.
    /// Cross-workspace mutations (preview/target updates, focus) happen inside
    /// `CrossWindowTabDrag::on_drop`; this method only touches `self`.
    pub(crate) fn handle_drop_result(&mut self, result: DropResult, ctx: &mut ViewContext<Self>) {
        match result {
            DropResult::NoOp => {}
            DropResult::FocusSelf => {
                if let Some(tab) = self.tabs.first() {
                    tab.draggable_state.set_suppress_overlay_paint(false);
                }
                self.focus_active_tab(ctx);
            }
            DropResult::CloseSourceWindow {
                transferred_tab_index,
            } => {
                if let Some(tab) = self.tabs.get(transferred_tab_index) {
                    ctx.unsubscribe_to_view(&tab.pane_group);
                }
                self.close_window_for_content_transfer(ctx);
            }
            DropResult::RemoveSourceTab {
                transferred_tab_index,
            } => {
                if let Some(tab) = self.tabs.get(transferred_tab_index) {
                    ctx.unsubscribe_to_view(&tab.pane_group);
                }
                self.remove_tab_without_undo(transferred_tab_index, ctx);
            }
            DropResult::RemoveSourceTabAndClosePreview {
                transferred_tab_index,
                preview_window_id,
            } => {
                if let Some(tab) = self.tabs.get(transferred_tab_index) {
                    ctx.unsubscribe_to_view(&tab.pane_group);
                }
                self.remove_tab_without_undo(transferred_tab_index, ctx);
                ctx.windows()
                    .close_window(preview_window_id, TerminationMode::ContentTransferred);
            }
            DropResult::ClosePreviewOnly { preview_window_id } => {
                // `Floating` drop after a prior put-back: the source already
                // owns the tab, but the preview still carries a `TabData`
                // pointing at the same pane group. Close the preview
                // asynchronously; `finalize` has already registered the
                // pending close so `is_active()` keeps persistence paused
                // until `on_window_closed` fires.
                ctx.windows()
                    .close_window(preview_window_id, TerminationMode::ContentTransferred);
            }
            DropResult::DropInto { target } => {
                // Drop landed on a tab bar that hadn't yet triggered a
                // handoff in-flight. Commit the handoff now, then finalize
                // to close the preview and clean up the source. Fixes the
                // "empty ghost window" bug when the mouse is released back
                // over the source (or any other) tab bar at drop time.
                self.perform_handoff(target, ctx);
                let final_result =
                    CrossWindowTabDrag::handle(ctx).update(ctx, |drag, ctx| drag.finalize(ctx));
                self.handle_drop_result(final_result, ctx);
            }
        }
    }

    /// Determines the appropriate index for a tab that is being dragged, based on its current
    /// index and drag position
    ///
    /// We check if the midpoint of the dragged tab has crossed into the boundary of either
    /// surrounding tab. For the tab immediately to the left, this means checking against the
    /// rightmost boundary, while for the tab immediately to the right, we check against the
    /// leftmost boundary.
    ///
    /// If the midpoint is not in either location, then we return the current index, as the tab has
    /// not moved out of its position
    pub(super) fn calculate_updated_tab_index(
        &self,
        current_index: usize,
        drag_position: RectF,
        ctx: &mut ViewContext<Self>,
    ) -> usize {
        let midpoint_drag_x = (drag_position.min_x() + drag_position.max_x()) / 2.;

        let maybe_left_tab = if current_index > 0 {
            ctx.element_position_by_id(tab_position_id(current_index - 1))
        } else {
            None
        };
        if let Some(tab_position) = maybe_left_tab {
            if midpoint_drag_x < tab_position.max_x() {
                return current_index - 1;
            }
        }

        let maybe_right_tab = if current_index < self.tabs.len() - 1 {
            ctx.element_position_by_id(tab_position_id(current_index + 1))
        } else {
            None
        };
        if let Some(tab_position) = maybe_right_tab {
            if midpoint_drag_x > tab_position.min_x() {
                return current_index + 1;
            }
        }

        current_index
    }

    /// Y-axis variant of `calculate_updated_tab_index` for vertical tab layout.
    ///
    /// Uses midpoint-of-neighbor thresholds rather than edge thresholds to prevent
    /// oscillation when groups have different heights.
    pub(super) fn calculate_updated_tab_index_vertical(
        &self,
        current_index: usize,
        drag_position: RectF,
        ctx: &mut ViewContext<Self>,
    ) -> usize {
        let midpoint_drag_y = (drag_position.min_y() + drag_position.max_y()) / 2.;

        let maybe_above_tab = if current_index > 0 {
            ctx.element_position_by_id(tab_position_id(current_index - 1))
        } else {
            None
        };
        if let Some(tab_position) = maybe_above_tab {
            let neighbor_midpoint_y = (tab_position.min_y() + tab_position.max_y()) / 2.;
            if midpoint_drag_y < neighbor_midpoint_y {
                return current_index - 1;
            }
        }

        let maybe_below_tab = if current_index < self.tabs.len() - 1 {
            ctx.element_position_by_id(tab_position_id(current_index + 1))
        } else {
            None
        };
        if let Some(tab_position) = maybe_below_tab {
            let neighbor_midpoint_y = (tab_position.min_y() + tab_position.max_y()) / 2.;
            if midpoint_drag_y > neighbor_midpoint_y {
                return current_index + 1;
            }
        }

        current_index
    }
}
