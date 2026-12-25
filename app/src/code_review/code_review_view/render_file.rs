//! File list and per-file diff rendering.

use super::*;

impl CodeReviewView {
    pub(super) fn render_diff_at_index(
        &self,
        index: usize,
        scroll_offset: ScrollOffset,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let appearance = Appearance::as_ref(app);
        let diff_state = match self.state() {
            CodeReviewViewState::Loaded(LoadedState { file_states, .. }) => file_states,
            // This should never happen--we only render the list when in the loaded state.
            _ => return Empty::new().finish(),
        };
        let Some((_, file_state)) = diff_state.get_index(index) else {
            return Empty::new().finish();
        };

        self.render_file_diff(file_state, index, scroll_offset, appearance, app)
    }

    pub(super) fn render_code_diff_placeholder(appearance: &Appearance) -> Box<dyn Element> {
        let theme = appearance.theme();

        let base_gradient_color_start = internal_colors::neutral_2(theme);

        // Make the end of gradient the same color but with 10% opacity.
        let mut base_gradient_color_end = base_gradient_color_start;
        base_gradient_color_end.a = 26;

        // Percent widths to render for each line in the diff placeholder.
        let percent_widths = vec![0.6, 0.77, 0.34, 0.88, 0.25, 0.07, 0.7];
        let lines = percent_widths.into_iter().map(|percent_width| {
            let rect = ConstrainedBox::new(
                Rect::new()
                    .with_horizontal_background_gradient(
                        base_gradient_color_start,
                        base_gradient_color_end,
                    )
                    .finish(),
            )
            .with_height(18.)
            .finish();

            let rect = Align::new(Percentage::width(percent_width, rect).finish())
                .left()
                .finish();

            Shrinkable::new(1., Container::new(rect).with_vertical_padding(1.).finish()).finish()
        });

        let lines = Flex::column().with_children(lines).finish();
        let corner_radius = Radius::Pixels(8.);

        Container::new(
            Flex::column()
                .with_main_axis_alignment(MainAxisAlignment::Center)
                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                .with_child(
                    ConstrainedBox::new(
                        Rect::new()
                            .with_horizontal_background_gradient(
                                base_gradient_color_start,
                                base_gradient_color_end,
                            )
                            .with_corner_radius(CornerRadius::with_top(corner_radius))
                            .finish(),
                    )
                    .with_height(24.)
                    .finish(),
                )
                .with_child(
                    Shrinkable::new(
                        1.,
                        Container::new(lines)
                            .with_horizontal_padding(12.)
                            .with_vertical_padding(4.)
                            .finish(),
                    )
                    .finish(),
                )
                .finish(),
        )
        .with_corner_radius(CornerRadius::with_all(corner_radius))
        .with_border(Border::all(1.).with_border_fill(base_gradient_color_start))
        .finish()
    }

    pub(super) fn render_file_sidebar(
        &self,
        state: &LoadedState,
        appearance: &Appearance,
    ) -> Box<dyn Element> {
        let mut column = Flex::column()
            .with_main_axis_alignment(MainAxisAlignment::Start)
            .with_cross_axis_alignment(CrossAxisAlignment::Start);

        for (file_index, file_state) in state.file_states.values().enumerate() {
            let file_row = self.render_file_sidebar_row(file_state, appearance);
            column.add_child(
                Hoverable::new(file_state.sidebar_mouse_state.clone(), |mouse_state| {
                    let mut container = Container::new(Shrinkable::new(1., file_row).finish())
                        .with_vertical_padding(5.)
                        .with_horizontal_padding(8.)
                        .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.)));

                    if mouse_state.is_hovered() {
                        container = container.with_background(warp_core::ui::theme::Fill::Solid(
                            internal_colors::neutral_3(appearance.theme()),
                        ))
                    }
                    container.finish()
                })
                .on_click(move |ctx, _, _| {
                    ctx.dispatch_typed_action(CodeReviewAction::FileSelected(file_index));
                })
                .with_cursor(Cursor::PointingHand)
                .finish(),
            );
        }

        let scrollable_content = NewScrollable::vertical(
            SingleAxisConfig::Clipped {
                handle: self.ui_state_handles.sidebar_scroll_state.clone(),
                child: column.finish(),
            },
            appearance.theme().nonactive_ui_detail().into(),
            appearance.theme().active_ui_detail().into(),
            warpui::elements::Fill::None,
        )
        .with_vertical_scrollbar(ScrollableAppearance::new(ScrollbarWidth::Auto, false))
        .finish();

        // We need an Align to ensure the Resizable takes up the full height of the sidebar.
        // This way, the click target for resizing doesn't shrink with a short or empty file list.
        let sidebar_on_right = FeatureFlag::GitOperationsInCodeReview.is_enabled();
        let sidebar_content = if sidebar_on_right {
            Container::new(scrollable_content)
                .with_padding_left(8.)
                .finish()
        } else {
            Container::new(scrollable_content)
                .with_padding_right(8.)
                .finish()
        };
        let mut resizable = Resizable::new(
            self.ui_state_handles.sidebar_resizable_state.clone(),
            sidebar_content,
        );
        if sidebar_on_right {
            resizable = resizable.with_dragbar_side(DragBarSide::Left);
        }
        resizable
            .on_resize(move |ctx, _| {
                ctx.notify();
            })
            .with_bounds_callback(Box::new(Self::file_sidebar_bounds_callback))
            .finish()
    }

    pub(super) fn file_sidebar_bounds_callback(_window_bounds: Vector2F) -> (f32, f32) {
        (FILE_SIDEBAR_MIN_WIDTH, FILE_SIDEBAR_MAX_WIDTH)
    }

    pub(super) fn render_file_sidebar_row(
        &self,
        file_state: &FileState,
        appearance: &Appearance,
    ) -> Box<dyn Element> {
        let file_name = file_state
            .file_diff
            .file_path
            .file_name()
            .and_then(|file_name| file_name.to_str())
            .unwrap_or_default();
        let dir_path = file_state
            .file_diff
            .file_path
            .parent()
            .and_then(|parent| parent.to_str())
            .unwrap_or_default();
        let additions = file_state.file_diff.additions();
        let deletions = file_state.file_diff.deletions();

        // Create the main row for the file entry
        let mut file_row = Flex::row()
            .with_main_axis_size(MainAxisSize::Max)
            .with_main_axis_alignment(MainAxisAlignment::SpaceBetween);

        let mut file_and_directory = Flex::row();

        const SMALLER_TEXT_RATIO: f32 = 0.9;

        // File name (prominent)
        file_and_directory.add_child(
            Container::new(
                ConstrainedBox::new(
                    Text::new(
                        file_name.to_string(),
                        appearance.ui_font_family(),
                        appearance.ui_font_size(),
                    )
                    .with_color(
                        appearance
                            .theme()
                            .main_text_color(appearance.theme().surface_2())
                            .into(),
                    )
                    .soft_wrap(false)
                    .finish(),
                )
                .with_max_width(190.)
                .finish(),
            )
            .with_margin_right(4.)
            .finish(),
        );

        // Directory path (muted and smaller)
        if !dir_path.is_empty() {
            file_and_directory.add_child(
                Shrinkable::new(
                    1.,
                    Text::new(
                        dir_path.to_string(),
                        appearance.ui_font_family(),
                        appearance.ui_font_size() * SMALLER_TEXT_RATIO, // Slightly smaller
                    )
                    .with_color(
                        appearance
                            .theme()
                            .sub_text_color(appearance.theme().surface_2())
                            .into(),
                    )
                    .with_clip(ClipConfig::end())
                    .soft_wrap(false)
                    .with_line_height_ratio(DEFAULT_UI_LINE_HEIGHT_RATIO / SMALLER_TEXT_RATIO)
                    .with_compute_baseline_position_fn(Box::new(|args| {
                        // Calculate baseline position as if we were using the larger font size.
                        // This ensures both text elements have the same baseline.
                        let larger_font_size = args.font_size / SMALLER_TEXT_RATIO;
                        default_compute_baseline_position(
                            larger_font_size,
                            DEFAULT_UI_LINE_HEIGHT_RATIO,
                            args.ascent * (larger_font_size / args.font_size),
                            args.descent * (larger_font_size / args.font_size),
                        )
                    }))
                    .finish(),
                )
                .finish(),
            );
        }

        file_row.add_child(
            Shrinkable::new(1., Clipped::new(file_and_directory.finish()).finish()).finish(),
        );

        // Right side: additions/deletions
        let mut changes_text = Text::new(
            "",
            appearance.ui_font_family(),
            appearance.ui_font_size() * SMALLER_TEXT_RATIO,
        )
        .with_line_height_ratio(DEFAULT_UI_LINE_HEIGHT_RATIO / SMALLER_TEXT_RATIO)
        .with_compute_baseline_position_fn(Box::new(|args| {
            // Calculate baseline position as if we were using the larger font size.
            // This ensures all text elements have the same baseline.
            let larger_font_size = args.font_size / SMALLER_TEXT_RATIO;
            default_compute_baseline_position(
                larger_font_size,
                DEFAULT_UI_LINE_HEIGHT_RATIO,
                args.ascent * (larger_font_size / args.font_size),
                args.descent * (larger_font_size / args.font_size),
            )
        }));
        if additions > 0 {
            changes_text.add_text_with_highlights(
                format!("+{additions}"),
                add_color(appearance),
                Properties::default(),
            );
        }
        if deletions > 0 {
            if !changes_text.text().is_empty() {
                changes_text.add_text_with_highlights(
                    " ",
                    remove_color(appearance),
                    Properties::default(),
                );
            }
            changes_text.add_text_with_highlights(
                format!("-{deletions}"),
                remove_color(appearance),
                Properties::default(),
            );
        }

        if !changes_text.text().is_empty() {
            file_row.add_child(
                Container::new(changes_text.finish())
                    .with_margin_left(8.)
                    .finish(),
            );
        }

        file_row.finish()
    }

    pub(super) fn file_index_position(&self, file_index: usize) -> String {
        format!("CodeReviewView-{}-{file_index}", self.position_id_prefix)
    }

    pub(super) fn file_diff_header_position(&self, file_index: usize) -> String {
        format!(
            "CodeReviewView-{}-DiffHeader-{file_index}",
            self.position_id_prefix
        )
    }

    /// Renders a single file's diff
    pub(super) fn render_file_diff(
        &self,
        file: &FileState,
        file_index: usize,
        scroll_offset_from_top: ScrollOffset,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let is_item_being_scrolled = file_index == scroll_offset_from_top.list_item_index();
        // This helps us avoid rendering the sticky header for the first time when scrolled to the very top.
        let is_first_item_with_no_scroll = file_index == 0
            && scroll_offset_from_top.list_item_index() == 0
            && scroll_offset_from_top.offset_from_start().as_f32() < 1.;

        let file_header =
            if is_item_being_scrolled && file.is_expanded && !is_first_item_with_no_scroll {
                Empty::new().finish()
            } else {
                let header = SavePosition::new(
                    self.render_file_header(file, appearance, app),
                    &self.file_diff_header_position(file_index),
                )
                .finish();
                if file.is_expanded {
                    header
                } else {
                    // The file header is saved as the position if the diff is not expanded.
                    SavePosition::new(header, &self.file_index_position(file_index)).finish()
                }
            };

        let mut content = Flex::column().with_child(file_header);

        let mut stack = Stack::new().with_constrain_absolute_children();
        // Only show file content if expanded.
        if file.is_expanded {
            stack.add_child(
                SavePosition::new(
                    Container::new(self.render_file_content(file, appearance))
                        .with_margin_top(
                            if is_item_being_scrolled && !is_first_item_with_no_scroll {
                                // This is the height of the header bar needs to be present. Otherwise,
                                // the file contents shift up by this amount.
                                if let Some(header_rect) = app.element_position_by_id_at_last_frame(
                                    self.window_id,
                                    self.file_diff_header_position(file_index),
                                ) {
                                    header_rect.height()
                                } else {
                                    FILE_HEADER_HEIGHT
                                }
                            } else {
                                0.
                            },
                        )
                        .finish(),
                    &self.file_index_position(file_index),
                )
                .finish(),
            );
            if is_item_being_scrolled && !is_first_item_with_no_scroll {
                let sticky_file_header = self.render_file_header(file, appearance, app);
                stack.add_positioned_child(
                    sticky_file_header,
                    // We effectively make this an absolutely positioned header.
                    OffsetPositioning::offset_from_parent(
                        vec2f(0., scroll_offset_from_top.offset_from_start().as_f32()),
                        warpui::elements::ParentOffsetBounds::ParentByPosition,
                        warpui::elements::ParentAnchor::TopMiddle,
                        warpui::elements::ChildAnchor::TopMiddle,
                    ),
                );
            }
            content.add_child(stack.finish());
        }

        Container::new(Shrinkable::new(1., content.finish()).finish())
            .with_corner_radius(CornerRadius::with_all(Radius::Pixels(8.)))
            .with_margin_bottom(EDITOR_GAP)
            .finish()
    }

    /// Renders the file header with name and status
    pub(super) fn render_file_header(
        &self,
        file: &FileState,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();

        let file_name = file.file_diff.file_path.display().to_string();

        let mut left_section = Flex::row()
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_main_axis_size(MainAxisSize::Min)
            .with_child(
                Container::new(ChildView::new(&file.chevron_button).finish())
                    .with_margin_right(8.)
                    .finish(),
            );
        if let GitFileStatus::Renamed { old_path } = &file.file_diff.status {
            left_section.add_children([
                Shrinkable::new(
                    1.,
                    Text::new(
                        old_path.clone(),
                        appearance.ui_font_family(),
                        appearance.ui_font_subheading(),
                    )
                    .with_color(theme.main_text_color(theme.surface_2()).into())
                    .with_clip(ClipConfig::start())
                    .soft_wrap(false)
                    .finish(),
                )
                .finish(),
                Text::new(
                    " → ",
                    appearance.ui_font_family(),
                    appearance.ui_font_subheading(),
                )
                .with_color(theme.main_text_color(theme.surface_2()).into())
                .finish(),
                Shrinkable::new(
                    1.,
                    Container::new(
                        Text::new(
                            file_name,
                            appearance.ui_font_family(),
                            appearance.ui_font_subheading(),
                        )
                        .with_color(theme.main_text_color(theme.surface_2()).into())
                        .with_clip(ClipConfig::start())
                        .soft_wrap(false)
                        .finish(),
                    )
                    .with_margin_right(8.)
                    .finish(),
                )
                .finish(),
            ]);
        } else {
            left_section.add_child(
                Shrinkable::new(
                    1.,
                    Container::new(
                        Shrinkable::new(
                            1.,
                            Text::new(
                                file_name,
                                appearance.ui_font_family(),
                                appearance.ui_font_subheading(),
                            )
                            .with_color(theme.main_text_color(theme.surface_2()).into())
                            .with_clip(ClipConfig::start())
                            .soft_wrap(false)
                            .finish(),
                        )
                        .finish(),
                    )
                    .with_margin_right(8.)
                    .finish(),
                )
                .finish(),
            );
        }

        left_section.add_child(if let Some(editor_state) = &file.editor_state {
            if editor_state.has_unsaved_changes(app) {
                let save_keystroke = Keystroke::parse("cmdorctrl-s").unwrap_or_default();
                let save_shortcut = save_keystroke.displayed();
                let tooltip_text =
                    format!("This file has unsaved changes. {save_shortcut} to save");
                render_unsaved_circle_with_tooltip(
                    editor_state.unsaved_changes_mouse_state(),
                    tooltip_text,
                    10.67,
                    8.,
                    appearance,
                )
            } else {
                Empty::new().finish()
            }
        } else {
            Empty::new().finish()
        });
        left_section.add_child(
            EventHandler::new(
                Container::new(ChildView::new(&file.copy_path_button).finish())
                    .with_margin_right(8.)
                    .finish(),
            )
            .on_left_mouse_up(|_, _, _| DispatchEventResult::StopPropagation)
            .on_left_mouse_down(|_, _, _| DispatchEventResult::StopPropagation)
            .finish(),
        );
        left_section.add_child(self.render_file_stats(&file.file_diff, appearance));

        let mut right_row = Flex::row()
            .with_main_axis_alignment(MainAxisAlignment::End)
            .with_cross_axis_alignment(CrossAxisAlignment::Center);

        if FeatureFlag::DiscardPerFileAndAllChanges.is_enabled() {
            right_row.add_child(
                EventHandler::new(
                    Container::new(ChildView::new(&file.discard_button).finish())
                        .with_margin_left(4.)
                        .finish(),
                )
                .on_left_mouse_up(|_, _, _| DispatchEventResult::StopPropagation)
                .on_left_mouse_down(|_, _, _| DispatchEventResult::StopPropagation)
                .finish(),
            );
        }

        right_row.add_child(
            EventHandler::new(
                Container::new(ChildView::new(&file.open_in_tab_button).finish())
                    .with_margin_left(4.)
                    .finish(),
            )
            .on_left_mouse_up(|_, _, _| DispatchEventResult::StopPropagation)
            .on_left_mouse_down(|_, _, _| DispatchEventResult::StopPropagation)
            .finish(),
        );

        let right_section = right_row.finish();

        let file_path_for_toggle = file.file_diff.file_path.clone();

        let outer_bg = theme.background();
        let inner_corner_radius = if file.is_expanded {
            CornerRadius::with_top(Radius::Pixels(8.))
        } else {
            CornerRadius::with_all(Radius::Pixels(8.))
        };

        let inner_header = Hoverable::new(file.header_mouse_state.clone(), |mouse_state| {
            let header_bg = if mouse_state.is_hovered() {
                neutral_3(appearance.theme())
            } else {
                neutral_2(appearance.theme())
            };
            Container::new(
                Clipped::new(
                    Shrinkable::new(
                        1.,
                        Flex::row()
                            .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
                            .with_main_axis_size(MainAxisSize::Max)
                            .with_cross_axis_alignment(CrossAxisAlignment::Center)
                            .with_child(Shrinkable::new(1., left_section.finish()).finish())
                            .with_child(right_section)
                            .finish(),
                    )
                    .finish(),
                )
                .finish(),
            )
            .with_background(header_bg)
            .with_vertical_padding(8.)
            .with_horizontal_padding(16.)
            .with_corner_radius(inner_corner_radius)
            .with_border(
                Border::new(1.)
                    .with_sides(
                        true,  /* top */
                        true,  /* left */
                        false, /* bottom */
                        true,  /* right */
                    )
                    .with_border_fill(theme.surface_3()),
            )
            .finish()
        })
        .on_click(move |ctx, _, _| {
            ctx.dispatch_typed_action(CodeReviewAction::ToggleFileExpanded(
                file_path_for_toggle.clone(),
            ))
        })
        .with_defer_events_to_children()
        .finish();

        Container::new(inner_header)
            .with_background(outer_bg)
            .finish()
    }

    /// Renders file-specific statistics
    pub(super) fn render_file_stats(
        &self,
        file: &FileDiff,
        appearance: &Appearance,
    ) -> Box<dyn Element> {
        let mut row = Flex::row().with_cross_axis_alignment(CrossAxisAlignment::Center);

        let no_line_changes_present = file.additions() == 0 && file.deletions() == 0;
        if file.is_binary || no_line_changes_present {
            row.add_child(
                Container::new(
                    Text::new("0", appearance.ui_font_family(), appearance.ui_font_size())
                        .with_color(
                            appearance
                                .theme()
                                .disabled_text_color(appearance.theme().background())
                                .into(),
                        )
                        .finish(),
                )
                .finish(),
            )
        } else {
            row.add_children([
                Container::new(
                    Text::new(
                        format!("+{}", file.additions()),
                        appearance.ui_font_family(),
                        appearance.ui_font_size(),
                    )
                    .with_color(add_color(appearance))
                    .finish(),
                )
                .with_margin_right(4.)
                .finish(),
                Container::new(
                    Text::new("•", appearance.ui_font_family(), appearance.ui_font_size())
                        .with_style(Properties::default().weight(Weight::Bold))
                        .with_color(
                            warp_core::ui::theme::Fill::Solid(internal_colors::neutral_6(
                                appearance.theme(),
                            ))
                            .into(),
                        )
                        .finish(),
                )
                .with_margin_right(4.)
                .finish(),
                Container::new(
                    Text::new(
                        format!("-{}", file.deletions()),
                        appearance.ui_font_family(),
                        appearance.ui_font_size(),
                    )
                    .with_color(remove_color(appearance))
                    .finish(),
                )
                .with_margin_left(4.)
                .finish(),
            ]);
        }
        Container::new(row.finish())
            .with_background(appearance.theme().background())
            .with_corner_radius(CornerRadius::with_all(Radius::Pixels(2.)))
            .with_horizontal_padding(8.)
            .with_vertical_padding(4.)
            .with_border(
                Border::all(1.).with_border_fill(warp_core::ui::theme::Fill::Solid(
                    internal_colors::neutral_4(appearance.theme()),
                )),
            )
            .finish()
    }

    pub(super) fn styled_file_content_container(
        content: Box<dyn Element>,
        theme: &WarpTheme,
    ) -> Box<dyn Element> {
        Container::new(
            Flex::row()
                .with_main_axis_size(MainAxisSize::Max)
                .with_child(Shrinkable::new(1., content).finish())
                .finish(),
        )
        .with_corner_radius(CornerRadius::with_bottom(Radius::Pixels(8.)))
        .with_background(theme.background())
        .with_vertical_padding(8.)
        .with_horizontal_padding(16.)
        .with_border(
            Border::new(1.)
                .with_sides(
                    false, /* top */
                    true,  /* left */
                    true,  /* bottom */
                    true,  /* right */
                )
                .with_border_fill(theme.surface_3()),
        )
        .finish()
    }

    /// Renders the file content (hunks for text files using LocalCodeEditorView, placeholder for binary)
    pub(super) fn render_file_content(
        &self,
        file: &FileState,
        appearance: &Appearance,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();

        let diff_size = file.file_diff.size;
        if diff_size == DiffSize::Unrenderable {
            return Self::styled_file_content_container(
                Text::new(
                    "Diff is too large to render",
                    appearance.monospace_font_family(),
                    appearance.monospace_font_size(),
                )
                .with_color(remove_color(appearance))
                .finish(),
                theme,
            );
        }

        if file.file_diff.is_binary {
            Self::styled_file_content_container(
                Text::new(
                    "Binary file - no diff available",
                    appearance.monospace_font_family(),
                    appearance.monospace_font_size(),
                )
                .with_color(theme.main_text_color(theme.background()).into())
                .finish(),
                theme,
            )
        } else if file.file_diff.status.is_renamed() && file.file_diff.is_empty() {
            Self::styled_file_content_container(
                Text::new(
                    "File renamed without changes",
                    appearance.monospace_font_family(),
                    appearance.monospace_font_size(),
                )
                .with_color(theme.main_text_color(theme.background()).into())
                .finish(),
                theme,
            )
        } else if file.file_diff.status.is_new_file() && file.file_diff.is_empty() {
            Self::styled_file_content_container(
                Text::new(
                    "New empty file",
                    appearance.monospace_font_family(),
                    appearance.monospace_font_size(),
                )
                .with_color(theme.main_text_color(theme.background()).into())
                .finish(),
                theme,
            )
        } else if let Some(editor_state) = file.editor_state.as_ref() {
            Hoverable::new(editor_state.editor_mouse_state.clone(), |_| {
                Container::new(ChildView::new(&editor_state.editor).finish())
                    .with_corner_radius(CornerRadius::with_bottom(Radius::Pixels(8.)))
                    .with_background(theme.background())
                    .with_border(
                        Border::new(1.)
                            .with_sides(
                                false, /* top */
                                true,  /* left */
                                true,  /* bottom */
                                true,  /* right */
                            )
                            .with_border_fill(theme.surface_3()),
                    )
                    .finish()
            })
            .with_cursor(Cursor::IBeam)
            .finish()
        } else {
            Self::styled_file_content_container(
                Text::new(
                    "Unable to load file content",
                    appearance.ui_font_family(),
                    appearance.ui_font_size(),
                )
                .with_color(theme.sub_text_color(theme.background()).into())
                .finish(),
                theme,
            )
        }
    }

    pub(super) fn render_stats_fallback(appearance: &Appearance) -> Box<dyn Element> {
        Container::new(
            Text::new("0", appearance.ui_font_family(), appearance.ui_font_size())
                .with_color(
                    appearance
                        .theme()
                        .disabled_text_color(appearance.theme().background())
                        .into(),
                )
                .finish(),
        )
        .finish()
    }

    /// If checkbox_element is Some, it will be rendered on the left
    pub(super) fn render_single_file_row(
        file_path: &Path,
        stats: Box<dyn Element>,
        checkbox_element: Option<Box<dyn Element>>,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let file_path_element = render_file_search_row(
            file_path,
            FileSearchRowOptions {
                ..Default::default()
            },
            app,
        );

        let mut left = Flex::row().with_cross_axis_alignment(CrossAxisAlignment::Center);
        if let Some(checkbox) = checkbox_element {
            left.add_child(checkbox);
        }
        left.add_child(Shrinkable::new(1., file_path_element).finish());

        Flex::row()
            .with_main_axis_size(MainAxisSize::Max)
            .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_child(Shrinkable::new(1., left.finish()).finish())
            .with_child(stats)
            .finish()
    }

    pub(super) fn render_file_row(&self, app: &AppContext) -> Box<dyn Element> {
        let appearance = Appearance::as_ref(app);

        if self.discard_dialog_state.discard_file_paths.is_empty() {
            return Text::new(
                "No file selected",
                appearance.ui_font_family(),
                appearance.ui_font_size(),
            )
            .with_color(
                appearance
                    .theme()
                    .sub_text_color(appearance.theme().background())
                    .into(),
            )
            .finish();
        }

        let CodeReviewViewState::Loaded(loaded) = self.state() else {
            return Text::new(
                "No files to discard",
                appearance.ui_font_family(),
                appearance.ui_font_size(),
            )
            .with_color(
                appearance
                    .theme()
                    .sub_text_color(appearance.theme().background())
                    .into(),
            )
            .finish();
        };

        let is_discard_all = matches!(
            self.discard_dialog_state.operation_type,
            DiscardOperationType::AllUncommittedChanges
                | DiscardOperationType::AllChangesAgainstBranch(_)
        );

        if is_discard_all {
            // Removing all files: show list of all files with individual stats and checkboxes
            let mut file_list = Flex::column();

            for file_path in &self.discard_dialog_state.discard_file_paths {
                let file_stats = Self::get_file_stats(file_path, loaded, appearance);
                let is_selected = self
                    .discard_dialog_state
                    .selected_files
                    .get(file_path)
                    .copied()
                    .unwrap_or(true);
                let mouse_state = self
                    .discard_dialog_state
                    .file_checkbox_mouse_states
                    .get(file_path)
                    .cloned()
                    .unwrap_or_default();
                let file_path_for_closure = file_path.clone();

                let checkbox = appearance
                    .ui_builder()
                    .checkbox(mouse_state, Some(10.5))
                    .check(is_selected)
                    .build()
                    .on_click(move |ctx, _, _| {
                        ctx.dispatch_typed_action(CodeReviewAction::ToggleFileSelection(
                            file_path_for_closure.clone(),
                        ));
                    })
                    .finish();

                let row = Self::render_single_file_row(file_path, file_stats, Some(checkbox), app);
                file_list.add_child(row);
            }

            file_list.finish()
        } else {
            // Removing single file: show that file with individual stats (no checkbox)
            let file_path = &self.discard_dialog_state.discard_file_paths[0];
            let file_stats = Self::get_file_stats(file_path, loaded, appearance);
            Self::render_single_file_row(file_path, file_stats, None, app)
        }
    }
}
