//! Header, placeholder and state rendering.

use super::*;

impl CodeReviewView {
    #[cfg(target_family = "wasm")]
    pub(super) fn render_no_repo_for_env(
        &self,
        _app: &AppContext,
        appearance: &Appearance,
    ) -> Box<dyn Element> {
        Self::render_wsl_state(appearance, None)
    }

    #[cfg(not(target_family = "wasm"))]
    pub(super) fn render_no_repo_for_env(
        &self,
        app: &AppContext,
        appearance: &Appearance,
    ) -> Box<dyn Element> {
        match self.session_env(app) {
            Some(state)
                if matches!(
                    state.enablement,
                    CodingPanelEnablementState::RemoteSession { .. }
                ) =>
            {
                self.render_remote_state_with_buttons(appearance)
            }
            Some(state)
                if matches!(
                    state.enablement,
                    CodingPanelEnablementState::UnsupportedSession
                ) =>
            {
                self.render_wsl_state_with_buttons(appearance)
            }
            None => self.render_not_repo_state_with_buttons(appearance),
            Some(_) => self.render_not_repo_state_with_buttons(appearance),
        }
    }

    pub(super) fn render_placeholder_header(appearance: &Appearance) -> Box<dyn Element> {
        let theme = appearance.theme();

        let header_text = "Loading open changes...";
        let loading_icon = Icon::Loading
            .to_warpui_icon(warp_core::ui::theme::Fill::Solid(
                internal_colors::neutral_6(theme),
            ))
            .finish();
        let loading_icon = Container::new(
            ConstrainedBox::new(loading_icon)
                .with_height(appearance.ui_font_size())
                .with_width(appearance.ui_font_size())
                .finish(),
        )
        .with_margin_right(10.)
        .finish();

        let mut flex = Flex::row()
            .with_main_axis_alignment(MainAxisAlignment::Start)
            .with_cross_axis_alignment(CrossAxisAlignment::Center);
        flex.add_child(loading_icon);

        flex.add_child(
            Container::new(
                Text::new(
                    header_text,
                    appearance.ui_font_family(),
                    appearance.ui_font_size(),
                )
                .with_style(Properties::default().weight(Weight::Semibold))
                .with_color(theme.main_text_color(theme.background()).into())
                .finish(),
            )
            .finish(),
        );
        flex.finish()
    }

    /// Renders the loading state
    pub fn render_loading_state(appearance: &Appearance) -> Box<dyn Element> {
        let placeholder = (0..4).map(|_| {
            Shrinkable::new(
                1.,
                Container::new(CodeReviewView::render_code_diff_placeholder(appearance))
                    .with_margin_bottom(EDITOR_GAP)
                    .finish(),
            )
            .finish()
        });
        Container::new(
            Flex::column()
                .with_child(
                    Container::new(CodeReviewView::render_placeholder_header(appearance))
                        .with_padding_bottom(12.)
                        .finish(),
                )
                .with_children(placeholder)
                .finish(),
        )
        .with_uniform_padding(16.)
        .with_padding_top(CONTENT_TOP_MARGIN)
        .finish()
    }

    pub(super) fn render_error_state(
        &self,
        error: &str,
        appearance: &Appearance,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();

        let main_column = Flex::column()
            .with_main_axis_size(MainAxisSize::Max)
            .with_main_axis_alignment(MainAxisAlignment::Center)
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_child(
                Container::new(
                    ConstrainedBox::new(
                        Icon::AlertTriangle
                            .to_warpui_icon(warp_core::ui::theme::Fill::Solid(
                                internal_colors::neutral_6(theme),
                            ))
                            .finish(),
                    )
                    .with_width(24.)
                    .with_height(24.)
                    .finish(),
                )
                .with_margin_bottom(12.)
                .finish(),
            )
            .with_child(
                Text::new(
                    "Error loading diffs",
                    appearance.ui_font_family(),
                    appearance.ui_font_subheading(),
                )
                .with_style(Properties::default().weight(Weight::Semibold))
                .with_color(theme.sub_text_color(theme.background()).into())
                .finish(),
            )
            .with_child(
                ConstrainedBox::new(
                    Shrinkable::new(
                        1.,
                        Container::new(
                            Shrinkable::new(
                                1.,
                                Text::new(
                                    error.to_string(),
                                    appearance.ui_font_family(),
                                    appearance.ui_font_subheading(),
                                )
                                .with_color(theme.disabled_text_color(theme.background()).into())
                                .finish(),
                            )
                            .finish(),
                        )
                        .with_margin_top(4.)
                        .finish(),
                    )
                    .finish(),
                )
                .with_max_width(425.)
                .finish(),
            )
            .with_child(
                Container::new(
                    appearance
                        .ui_builder()
                        .button(
                            ButtonVariant::Secondary,
                            self.ui_state_handles.retry_button_mouse_state.clone(),
                        )
                        .with_text_and_icon_label(TextAndIcon::new(
                            TextAndIconAlignment::IconFirst,
                            " Retry".to_string(),
                            Icon::Refresh.to_warpui_icon(warp_core::ui::theme::Fill::Solid(
                                theme.main_text_color(theme.background()).into(),
                            )),
                            MainAxisSize::Min,
                            MainAxisAlignment::SpaceBetween,
                            vec2f(16., 16.),
                        ))
                        .with_style(UiComponentStyles {
                            font_weight: Some(Weight::Semibold),
                            padding: Some(Coords {
                                top: 4.,
                                bottom: 4.,
                                left: 8.,
                                right: 8.,
                            }),
                            ..Default::default()
                        })
                        .build()
                        .on_click(|ctx, _, _| {
                            ctx.dispatch_typed_action(CodeReviewAction::RefreshGitState)
                        })
                        .finish(),
                )
                .with_margin_top(12.)
                .finish(),
            )
            .finish();

        Flex::row()
            .with_main_axis_size(MainAxisSize::Max)
            .with_main_axis_alignment(MainAxisAlignment::Center)
            .with_child(main_column)
            .finish()
    }

    #[cfg(not(target_family = "wasm"))]
    pub(super) fn render_no_repo_found_state_with_buttons(
        &self,
        appearance: &Appearance,
        message: String,
        buttons: InitButtons,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();

        let main_column = Flex::column()
            .with_main_axis_size(MainAxisSize::Max)
            .with_main_axis_alignment(MainAxisAlignment::Center)
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_child(
                Container::new(
                    ConstrainedBox::new(
                        Icon::FolderClosed
                            .to_warpui_icon(warp_core::ui::theme::Fill::Solid(
                                internal_colors::neutral_6(theme),
                            ))
                            .finish(),
                    )
                    .with_width(24.)
                    .with_height(24.)
                    .finish(),
                )
                .with_margin_bottom(12.)
                .finish(),
            )
            .with_child(
                Text::new(
                    "Cannot detect diffs for this folder",
                    appearance.ui_font_family(),
                    appearance.ui_font_subheading(),
                )
                .with_style(Properties::default().weight(Weight::Semibold))
                .with_color(theme.sub_text_color(theme.background()).into())
                .finish(),
            )
            .with_child(
                Container::new(
                    Text::new(
                        message,
                        appearance.ui_font_family(),
                        appearance.ui_font_subheading(),
                    )
                    .with_color(theme.disabled_text_color(theme.background()).into())
                    .finish(),
                )
                .with_margin_top(4.)
                .finish(),
            );

        let mut buttons_row = Flex::row()
            .with_main_axis_alignment(MainAxisAlignment::Center)
            .with_cross_axis_alignment(CrossAxisAlignment::Center);

        match buttons {
            InitButtons::OpenRepository => {
                buttons_row.add_child(ChildView::new(&self.open_repository_button).finish());
            }
            InitButtons::None => {}
        }

        let main_column = main_column
            .with_child(
                Container::new(buttons_row.finish())
                    .with_margin_top(16.)
                    .finish(),
            )
            .finish();

        Flex::row()
            .with_main_axis_size(MainAxisSize::Max)
            .with_main_axis_alignment(MainAxisAlignment::Center)
            .with_child(main_column)
            .finish()
    }

    pub fn render_no_repo_found_state(
        appearance: &Appearance,
        message: String,
        open_repo_button: Option<Box<dyn Element>>,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();

        let main_column = Flex::column()
            .with_main_axis_size(MainAxisSize::Max)
            .with_main_axis_alignment(MainAxisAlignment::Center)
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_child(
                Container::new(
                    ConstrainedBox::new(
                        Icon::FolderClosed
                            .to_warpui_icon(warp_core::ui::theme::Fill::Solid(
                                internal_colors::neutral_6(theme),
                            ))
                            .finish(),
                    )
                    .with_width(24.)
                    .with_height(24.)
                    .finish(),
                )
                .with_margin_bottom(12.)
                .finish(),
            )
            .with_child(
                Text::new(
                    "Cannot detect diffs for this folder",
                    appearance.ui_font_family(),
                    appearance.ui_font_subheading(),
                )
                .with_style(Properties::default().weight(Weight::Semibold))
                .with_color(theme.sub_text_color(theme.background()).into())
                .finish(),
            )
            .with_child(
                Container::new(
                    Text::new(
                        message,
                        appearance.ui_font_family(),
                        appearance.ui_font_subheading(),
                    )
                    .with_color(theme.disabled_text_color(theme.background()).into())
                    .finish(),
                )
                .with_margin_top(4.)
                .finish(),
            );

        let main_column = if let Some(button) = open_repo_button {
            main_column
                .with_child(Container::new(button).with_margin_top(16.).finish())
                .finish()
        } else {
            main_column.finish()
        };

        Flex::row()
            .with_main_axis_size(MainAxisSize::Max)
            .with_main_axis_alignment(MainAxisAlignment::Center)
            .with_child(main_column)
            .finish()
    }

    pub fn render_remote_state(
        appearance: &Appearance,
        open_repo_button: Option<Box<dyn Element>>,
    ) -> Box<dyn Element> {
        Self::render_no_repo_found_state(
            appearance,
            crate::t!("code-review-diffs-local-workspaces-only"),
            open_repo_button,
        )
    }

    pub fn render_wsl_state(
        appearance: &Appearance,
        open_repo_button: Option<Box<dyn Element>>,
    ) -> Box<dyn Element> {
        Self::render_no_repo_found_state(
            appearance,
            crate::t!("code-review-diffs-wsl-unsupported"),
            open_repo_button,
        )
    }

    pub fn render_not_repo_state(
        appearance: &Appearance,
        open_repo_button: Option<Box<dyn Element>>,
    ) -> Box<dyn Element> {
        Self::render_no_repo_found_state(
            appearance,
            crate::t!("code-review-diffs-git-repositories-only"),
            open_repo_button,
        )
    }

    #[cfg(not(target_family = "wasm"))]
    pub(super) fn render_remote_state_with_buttons(
        &self,
        appearance: &Appearance,
    ) -> Box<dyn Element> {
        self.render_no_repo_found_state_with_buttons(
            appearance,
            crate::t!("code-review-diffs-local-workspaces-only"),
            InitButtons::OpenRepository,
        )
    }

    #[cfg(not(target_family = "wasm"))]
    pub(super) fn render_wsl_state_with_buttons(
        &self,
        appearance: &Appearance,
    ) -> Box<dyn Element> {
        self.render_no_repo_found_state_with_buttons(
            appearance,
            crate::t!("code-review-diffs-wsl-unsupported"),
            InitButtons::OpenRepository,
        )
    }

    #[cfg(not(target_family = "wasm"))]
    pub(super) fn render_not_repo_state_with_buttons(
        &self,
        appearance: &Appearance,
    ) -> Box<dyn Element> {
        self.render_no_repo_found_state_with_buttons(
            appearance,
            crate::t!("code-review-diffs-git-repositories-only"),
            InitButtons::OpenRepository,
        )
    }

    pub(super) fn render_loaded_state(
        &self,
        state: &LoadedState,
        appearance: &Appearance,
        is_in_split_pane: bool,
        app: &warpui::AppContext,
    ) -> Box<dyn Element> {
        let top_section = Flex::column()
            .with_cross_axis_alignment(CrossAxisAlignment::Start)
            .with_main_axis_alignment(MainAxisAlignment::Start)
            .with_child(self.render_header(state, appearance, is_in_split_pane, app))
            .with_child(self.render_content(state, appearance, app));

        let top_section_with_margin = ConstrainedBox::new(
            Container::new(Shrinkable::new(1., top_section.finish()).finish())
                .with_margin_left(CONTENT_LEFT_MARGIN)
                .with_margin_right(CONTENT_RIGHT_MARGIN)
                .with_margin_bottom(5.)
                .finish(),
        )
        .with_min_width(180.)
        .finish();

        // Bottom section: comment list view
        // The view handles its own resizable logic internally
        let bottom_section = ChildView::new(&self.comment_list_view).finish();

        // Wrap all sections in a vertical flex that takes full height
        Flex::column()
            .with_main_axis_size(MainAxisSize::Max)
            .with_child(Shrinkable::new(1., top_section_with_margin).finish())
            .with_child(bottom_section)
            .finish()
    }

    /// Renders the state when there are no changes on the current branch.
    pub(super) fn render_no_changes_state(
        &self,
        appearance: &Appearance,
        _app: &AppContext,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();

        let mut main_row = Flex::row()
            .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_main_axis_size(MainAxisSize::Max);

        let zero_state_column = Flex::column()
            .with_main_axis_alignment(MainAxisAlignment::Center)
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_child(
                Container::new(
                    ConstrainedBox::new(
                        Icon::Diff
                            .to_warpui_icon(warp_core::ui::theme::Fill::Solid(
                                internal_colors::neutral_6(theme),
                            ))
                            .finish(),
                    )
                    .with_width(48.)
                    .with_height(48.)
                    .finish(),
                )
                .with_margin_bottom(16.)
                .finish(),
            )
            .with_child(
                Text::new(
                    crate::t!("code-review-no-open-changes"),
                    appearance.ui_font_family(),
                    16.,
                )
                .with_style(Properties::default().weight(Weight::Semibold))
                .with_color(theme.main_text_color(theme.surface_2()).into())
                .finish(),
            )
            .with_child(
                Container::new(
                    Text::new(
                        "As you or the Agent make changes, you'll be able to track them here.",
                        appearance.ui_font_family(),
                        14.,
                    )
                    .with_color(theme.sub_text_color(theme.surface_2()).into())
                    .finish(),
                )
                .with_margin_top(8.)
                .finish(),
            );

        let zero_state_content = Container::new(zero_state_column.finish()).finish();

        // Add expandable spacers on left and right to center the content and force full width.
        main_row.add_child(Shrinkable::new(1., Empty::new().finish()).finish());
        main_row.add_child(zero_state_content);
        main_row.add_child(Shrinkable::new(1., Empty::new().finish()).finish());

        Shrinkable::new(
            1.,
            Container::new(Clipped::new(main_row.finish()).finish())
                .with_border(Border::new(1.0).with_border_fill(theme.outline()))
                .with_corner_radius(CornerRadius::with_all(Radius::Pixels(8.)))
                .with_uniform_padding(16.)
                .with_margin_bottom(16.)
                .finish(),
        )
        .finish()
    }

    /// Renders the header with diff mode dropdown and overflow menu.
    pub(super) fn render_header(
        &self,
        state: &LoadedState,
        appearance: &Appearance,
        is_in_split_pane: bool,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let has_menu_flags = FeatureFlag::DiscardPerFileAndAllChanges.is_enabled()
            || FeatureFlag::DiffSetAsContext.is_enabled()
            || FeatureFlag::FileAndDiffSetComments.is_enabled();
        let has_changes = matches!(self.state(), CodeReviewViewState::Loaded(loaded) if !loaded.to_diff_stats().has_no_changes());
        let has_header_menu_items =
            has_menu_flags && (!FeatureFlag::GitOperationsInCodeReview.is_enabled() || has_changes);

        let code_review_header_fields = CodeReviewHeaderFields {
            is_in_split_pane,
            maximize_button: self.maximize_button.clone(),
            diff_selector: self.diff_selector.clone(),
            header_menu: self.header_menu.clone(),
            header_menu_open: self.header_menu_open,
            diff_state_model: self.diff_state_model.clone(),
            header_dropdown_button: self.header_dropdown_button.clone(),
            has_header_menu_items,
            file_nav_button: if FeatureFlag::GitOperationsInCodeReview.is_enabled()
                && self.has_file_states()
            {
                Some(self.file_nav_button.clone())
            } else {
                None
            },
            primary_git_action_mode: self.primary_git_action_mode(app),
            git_primary_action_button: self.git_primary_action_button.clone(),
            git_operations_chevron: self.git_operations_chevron.clone(),
            git_operations_menu: self.git_operations_menu.clone(),
            git_operations_menu_open: self.git_operations_menu_open,
        };

        let header = if FeatureFlag::GitOperationsInCodeReview.is_enabled() {
            self.header
                .render_new(appearance, &code_review_header_fields)
        } else {
            self.header
                .render(state, appearance, &code_review_header_fields, app)
        };
        SavePosition::new(header, &self.header_position_id).finish()
    }

    /// Renders additions and deletions counts
    pub fn render_additions_and_deletions(
        stats: &DiffStats,
        appearance: &Appearance,
        minus_px: f32,
    ) -> Flex {
        let mut counts_row = Flex::row().with_cross_axis_alignment(CrossAxisAlignment::Center);

        // Add additions count
        counts_row.add_child(
            Container::new(
                Text::new(
                    format!("+{}", stats.total_additions),
                    appearance.ui_font_family(),
                    appearance.ui_font_size() - minus_px,
                )
                .with_color(add_color(appearance))
                .finish(),
            )
            .with_margin_right(4.)
            .finish(),
        );

        // Add deletions count
        counts_row.add_child(
            Container::new(
                Text::new(
                    format!("-{}", stats.total_deletions),
                    appearance.ui_font_family(),
                    appearance.ui_font_size() - minus_px,
                )
                .with_color(remove_color(appearance))
                .finish(),
            )
            .finish(),
        );

        counts_row
    }

    /// Renders the diff statistics
    pub fn render_diff_stats(stats: &DiffStats, appearance: &Appearance) -> Box<dyn Element> {
        let theme = appearance.theme();

        // Create diff stats chip content
        let mut counts_row = Flex::row().with_cross_axis_alignment(CrossAxisAlignment::Center);

        // Add file icon
        let file_icon = Icon::File
            .to_warpui_icon(warp_core::ui::theme::Fill::Solid(
                internal_colors::neutral_6(theme),
            ))
            .finish();
        counts_row.add_child(
            Container::new(
                ConstrainedBox::new(file_icon)
                    .with_height(appearance.ui_font_size())
                    .with_width(appearance.ui_font_size())
                    .finish(),
            )
            .with_margin_right(4.)
            .finish(),
        );

        // Add file count
        counts_row.add_child(
            Container::new(
                Text::new_inline(
                    stats.files_changed.to_string(),
                    appearance.ui_font_family(),
                    appearance.ui_font_size(),
                )
                .with_color(
                    warp_core::ui::theme::Fill::Solid(internal_colors::neutral_6(theme)).into(),
                )
                .with_line_height_ratio(appearance.line_height_ratio())
                .with_style(Properties::default().weight(Weight::Semibold))
                .finish(),
            )
            .with_margin_right(4.)
            .finish(),
        );

        if stats.has_no_changes() {
            return counts_row.finish();
        }

        // Add separator
        counts_row.add_child(
            Container::new(
                Text::new(
                    " • ",
                    appearance.ui_font_family(),
                    appearance.ui_font_size(),
                )
                .with_style(Properties::default().weight(Weight::Bold))
                .with_color(
                    warp_core::ui::theme::Fill::Solid(internal_colors::neutral_6(theme)).into(),
                )
                .finish(),
            )
            .with_margin_right(4.)
            .finish(),
        );

        counts_row.add_child(Self::render_additions_and_deletions(stats, appearance, 0.).finish());

        counts_row.finish()
    }

    /// Renders the content area with all file diffs
    pub(super) fn render_content(
        &self,
        state: &LoadedState,
        appearance: &Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        if state.file_states.is_empty() {
            return self.render_no_changes_state(appearance, app);
        }

        let mut sidebar_and_diffs_row =
            Flex::row().with_cross_axis_alignment(CrossAxisAlignment::Stretch);

        let sidebar_on_right = FeatureFlag::GitOperationsInCodeReview.is_enabled();

        // When the flag is off, sidebar goes on the left (legacy).
        if !sidebar_on_right && self.file_sidebar_expanded && !state.file_states.is_empty() {
            sidebar_and_diffs_row
                .add_child(Container::new(self.render_file_sidebar(state, appearance)).finish());

            let vertical_separator = ConstrainedBox::new(
                Rect::new()
                    .with_background(appearance.theme().outline())
                    .finish(),
            )
            .with_width(1.)
            .finish();

            sidebar_and_diffs_row.add_child(vertical_separator);
        }

        let axis_config = SingleAxisConfig::Manual {
            handle: self.scroll_state.clone(),
            child: NewScrollableElement::finish_scrollable(List::new(
                self.viewported_list_state.clone(),
            )),
        };
        let scrollable_diffs = NewScrollable::vertical(
            axis_config,
            appearance.theme().nonactive_ui_detail().into(),
            appearance.theme().active_ui_detail().into(),
            warpui::elements::Fill::None,
        )
        .with_vertical_scrollbar(ScrollableAppearance::new(ScrollbarWidth::Auto, false))
        .with_propagate_mousewheel_if_not_handled(true)
        .with_always_handle_events_first(false)
        .finish();
        let scrollable_diffs =
            SavePosition::new(scrollable_diffs, &self.code_review_list_position_id).finish();

        let diffs_container = if self.file_sidebar_expanded && !state.file_states.is_empty() {
            let margin = if sidebar_on_right {
                Container::new(scrollable_diffs).with_margin_right(15.)
            } else {
                Container::new(scrollable_diffs).with_margin_left(15.)
            };
            margin.finish()
        } else {
            scrollable_diffs
        };

        sidebar_and_diffs_row.add_child(Shrinkable::new(1., diffs_container).finish());

        // When the flag is on, sidebar goes on the right (new layout).
        if sidebar_on_right && self.file_sidebar_expanded && !state.file_states.is_empty() {
            let vertical_separator = ConstrainedBox::new(
                Rect::new()
                    .with_background(appearance.theme().outline())
                    .finish(),
            )
            .with_width(1.)
            .finish();

            sidebar_and_diffs_row.add_child(vertical_separator);
            sidebar_and_diffs_row
                .add_child(Container::new(self.render_file_sidebar(state, appearance)).finish());
        }

        Shrinkable::new(1., sidebar_and_diffs_row.finish()).finish()
    }

    pub(super) fn render_discard_confirm_dialog(&self, app: &AppContext) -> Box<dyn Element> {
        let appearance = Appearance::as_ref(app);

        let discard_button = Container::new(
            ChildView::new(&self.discard_dialog_state.discard_confirm_button).finish(),
        )
        .with_margin_left(8.)
        .finish();
        let cancel_button =
            ChildView::new(&self.discard_dialog_state.discard_cancel_button).finish();

        let file_row_content = self.render_file_row(app);
        let scrollable_file_row = NewScrollable::vertical(
            SingleAxisConfig::Clipped {
                handle: self.discard_dialog_state.file_list_scroll_state.clone(),
                child: file_row_content,
            },
            appearance.theme().nonactive_ui_detail().into(),
            appearance.theme().active_ui_detail().into(),
            warpui::elements::Fill::None,
        )
        .with_vertical_scrollbar(ScrollableAppearance::new(ScrollbarWidth::Auto, false))
        .finish();
        let file_row = ConstrainedBox::new(scrollable_file_row)
            .with_max_height(200.0)
            .finish();

        let (title, description) = (
            self.discard_dialog_state.operation_type.title(),
            self.discard_dialog_state.operation_type.description(),
        );

        let mut dialog_builder = Dialog::new(
            title,
            description,
            UiComponentStyles {
                width: Some(460.),
                padding: Some(Coords::uniform(24.).bottom(12.)),
                ..dialog_styles(appearance)
            },
        )
        .with_child(Container::new(file_row).finish())
        .with_separator();

        // hide stash option entirely if there's no HEAD (git doesn't let you stash with no HEAD)
        let can_stash = self.diff_state_model.as_ref(app).has_head();

        if self
            .discard_dialog_state
            .operation_type
            .is_uncommitted_changes()
            && can_stash
        {
            let stash_checkbox = Container::new(
                appearance
                    .ui_builder()
                    .checkbox(
                        self.discard_dialog_state
                            .stash_changes_checkbox_mouse_state
                            .clone(),
                        Some(16.),
                    )
                    .check(self.discard_dialog_state.stash_changes_enabled)
                    .with_label(
                        appearance
                            .ui_builder()
                            .span(crate::t!("code-review-stash-changes"))
                            .with_style(UiComponentStyles {
                                font_size: Some(appearance.ui_font_size()),
                                font_color: Some(
                                    appearance
                                        .theme()
                                        .main_text_color(appearance.theme().background())
                                        .into(),
                                ),
                                ..Default::default()
                            }),
                    )
                    .build()
                    .on_click(|ctx, _, _| {
                        ctx.dispatch_typed_action(CodeReviewAction::ToggleStashChanges);
                    })
                    .finish(),
            )
            .finish();
            dialog_builder = dialog_builder.with_bottom_row_left_child(stash_checkbox);
        }

        let dialog = Container::new(
            dialog_builder
                .with_bottom_row_child(cancel_button)
                .with_bottom_row_child(discard_button)
                .build()
                .finish(),
        )
        .with_margin_top(35.)
        .finish();

        // Stack needed so that dialog can get bounds information,
        // specifically to ensure no overlap with the window's traffic lights
        let mut stack = Stack::new();
        stack.add_positioned_child(
            dialog,
            OffsetPositioning::offset_from_parent(
                vec2f(0., 0.),
                ParentOffsetBounds::WindowByPosition,
                ParentAnchor::Center,
                ChildAnchor::Center,
            ),
        );

        // This blurs the background and makes it uninteractable
        Container::new(Align::new(stack.finish()).finish())
            .with_background_color(appearance.theme().blurred_background_overlay().into())
            .with_corner_radius(app.windows().window_corner_radius())
            .finish()
    }
}
