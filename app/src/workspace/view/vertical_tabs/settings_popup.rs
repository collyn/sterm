//! The panel settings popup.

use super::*;

pub(super) fn default_compact_subtitle(
    primary: VerticalTabsPrimaryInfo,
) -> VerticalTabsCompactSubtitle {
    match primary {
        VerticalTabsPrimaryInfo::Command => VerticalTabsCompactSubtitle::Branch,
        VerticalTabsPrimaryInfo::WorkingDirectory => VerticalTabsCompactSubtitle::Branch,
        VerticalTabsPrimaryInfo::Branch => VerticalTabsCompactSubtitle::Command,
    }
}

pub(super) fn compact_subtitle_label(value: VerticalTabsCompactSubtitle) -> String {
    match value {
        VerticalTabsCompactSubtitle::Branch => crate::t!("vertical-tabs-setting-branch"),
        VerticalTabsCompactSubtitle::WorkingDirectory => {
            crate::t!("vertical-tabs-setting-working-directory")
        }
        VerticalTabsCompactSubtitle::Command => {
            crate::t!("vertical-tabs-setting-command-conversation")
        }
    }
}

pub(super) fn subtitle_options_for_primary(
    primary: VerticalTabsPrimaryInfo,
) -> [VerticalTabsCompactSubtitle; 2] {
    match primary {
        VerticalTabsPrimaryInfo::Command => [
            VerticalTabsCompactSubtitle::Branch,
            VerticalTabsCompactSubtitle::WorkingDirectory,
        ],
        VerticalTabsPrimaryInfo::WorkingDirectory => [
            VerticalTabsCompactSubtitle::Branch,
            VerticalTabsCompactSubtitle::Command,
        ],
        VerticalTabsPrimaryInfo::Branch => [
            VerticalTabsCompactSubtitle::Command,
            VerticalTabsCompactSubtitle::WorkingDirectory,
        ],
    }
}

pub(in crate::workspace::view) fn render_settings_popup(
    state: &VerticalTabsPanelState,
    app: &AppContext,
) -> Box<dyn Element> {
    const SETTINGS_POPUP_CORNER_RADIUS: f32 = 6.;
    const SETTINGS_POPUP_MENU_ITEM_FONT_SIZE: f32 = 12.;

    let appearance = Appearance::as_ref(app);
    let theme = appearance.theme();
    let current_granularity = *TabSettings::as_ref(app)
        .vertical_tabs_display_granularity
        .value();
    let current_tab_item_mode = *TabSettings::as_ref(app).vertical_tabs_tab_item_mode.value();
    let current_mode = *TabSettings::as_ref(app).vertical_tabs_view_mode.value();
    let current_primary_info = *TabSettings::as_ref(app).vertical_tabs_primary_info.value();
    let current_subtitle = resolve_compact_subtitle(
        current_primary_info,
        *TabSettings::as_ref(app)
            .vertical_tabs_compact_subtitle
            .value(),
    );
    let show_pr_link = *TabSettings::as_ref(app).vertical_tabs_show_pr_link.value();
    let show_diff_stats = *TabSettings::as_ref(app)
        .vertical_tabs_show_diff_stats
        .value();
    let show_details_on_hover = *TabSettings::as_ref(app)
        .vertical_tabs_show_details_on_hover
        .value();
    let show_tab_item_section = matches!(current_granularity, VerticalTabsDisplayGranularity::Tabs)
        && FeatureFlag::VerticalTabsSummaryMode.is_enabled();
    let show_focused_session_controls = !matches!(
        resolve_vertical_tabs_mode(app),
        VerticalTabsResolvedMode::Summary
    );
    let sub_text = theme.sub_text_color(theme.background());
    let view_as_header = Container::new(
        Text::new_inline(
            crate::t!("vertical-tabs-setting-view-as"),
            appearance.ui_font_family(),
            SETTINGS_POPUP_MENU_ITEM_FONT_SIZE,
        )
        .with_color(sub_text.into())
        .finish(),
    )
    .with_horizontal_padding(16.)
    .with_margin_bottom(4.)
    .finish();

    let view_as_segmented_control = Container::new(
        Flex::row()
            .with_main_axis_size(MainAxisSize::Max)
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_child(
                Expanded::new(
                    1.,
                    render_popup_text_segment(
                        crate::t!("vertical-tabs-setting-panes"),
                        matches!(current_granularity, VerticalTabsDisplayGranularity::Panes),
                        state.panes_segment_mouse_state.clone(),
                        VerticalTabsDisplayGranularity::Panes,
                        appearance,
                        theme,
                    ),
                )
                .finish(),
            )
            .with_child(
                Expanded::new(
                    1.,
                    render_popup_text_segment(
                        crate::t!("vertical-tabs-setting-tabs"),
                        matches!(current_granularity, VerticalTabsDisplayGranularity::Tabs),
                        state.tabs_segment_mouse_state.clone(),
                        VerticalTabsDisplayGranularity::Tabs,
                        appearance,
                        theme,
                    ),
                )
                .finish(),
            )
            .finish(),
    )
    .with_uniform_padding(4.)
    .with_background(internal_colors::fg_overlay_2(theme))
    .with_corner_radius(CornerRadius::with_all(Radius::Pixels(
        SETTINGS_POPUP_CORNER_RADIUS,
    )))
    .finish();

    let view_as_segmented_control_row = Container::new(view_as_segmented_control)
        .with_horizontal_padding(16.)
        .with_padding_bottom(4.)
        .finish();

    let tab_item_header = Container::new(
        Text::new_inline(
            crate::t!("vertical-tabs-setting-tab-item"),
            appearance.ui_font_family(),
            SETTINGS_POPUP_MENU_ITEM_FONT_SIZE,
        )
        .with_color(sub_text.into())
        .finish(),
    )
    .with_horizontal_padding(16.)
    .with_margin_bottom(4.)
    .finish();

    let focused_session_option = render_tab_item_mode_option(
        crate::t!("vertical-tabs-setting-focused-session"),
        matches!(
            current_tab_item_mode,
            VerticalTabsTabItemMode::FocusedSession
        ),
        state.focused_session_option_mouse_state.clone(),
        VerticalTabsTabItemMode::FocusedSession,
        appearance,
        theme,
    );

    let summary_option = if FeatureFlag::VerticalTabsSummaryMode.is_enabled() {
        Some(render_tab_item_mode_option(
            crate::t!("vertical-tabs-setting-summary"),
            matches!(current_tab_item_mode, VerticalTabsTabItemMode::Summary),
            state.summary_option_mouse_state.clone(),
            VerticalTabsTabItemMode::Summary,
            appearance,
            theme,
        ))
    } else {
        None
    };

    let density_header = Container::new(
        Text::new_inline(
            crate::t!("vertical-tabs-setting-density"),
            appearance.ui_font_family(),
            SETTINGS_POPUP_MENU_ITEM_FONT_SIZE,
        )
        .with_color(sub_text.into())
        .finish(),
    )
    .with_horizontal_padding(16.)
    .with_margin_bottom(4.)
    .finish();

    // Segmented control row (compact/expanded toggle)
    // Segmented control row (compact/expanded toggle) — always at the top
    let segmented_control = Container::new(
        Flex::row()
            .with_main_axis_size(MainAxisSize::Max)
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_child(
                Expanded::new(
                    1.,
                    render_popup_segment(
                        WarpIcon::Menu01,
                        matches!(current_mode, VerticalTabsViewMode::Compact),
                        state.compact_segment_mouse_state.clone(),
                        VerticalTabsViewMode::Compact,
                        theme,
                        sub_text,
                    ),
                )
                .finish(),
            )
            .with_child(
                Expanded::new(
                    1.,
                    render_popup_segment(
                        WarpIcon::Grid,
                        matches!(current_mode, VerticalTabsViewMode::Expanded),
                        state.expanded_segment_mouse_state.clone(),
                        VerticalTabsViewMode::Expanded,
                        theme,
                        sub_text,
                    ),
                )
                .finish(),
            )
            .finish(),
    )
    .with_uniform_padding(4.)
    .with_background(internal_colors::fg_overlay_2(theme))
    .with_corner_radius(CornerRadius::with_all(Radius::Pixels(
        SETTINGS_POPUP_CORNER_RADIUS,
    )))
    .finish();

    let segmented_control_row = Container::new(segmented_control)
        .with_horizontal_padding(16.)
        .with_padding_bottom(4.)
        .finish();

    // Divider between toggle and "Pane title as" section
    let make_divider = |theme: &WarpTheme| {
        Container::new(
            ConstrainedBox::new(
                Container::new(Empty::new().finish())
                    .with_background(internal_colors::fg_overlay_2(theme))
                    .finish(),
            )
            .with_height(1.)
            .finish(),
        )
        .with_margin_top(8.)
        .with_margin_bottom(8.)
        .finish()
    };

    let pane_title_header = Container::new(
        Text::new_inline(
            crate::t!("vertical-tabs-setting-pane-title-as"),
            appearance.ui_font_family(),
            SETTINGS_POPUP_MENU_ITEM_FONT_SIZE,
        )
        .with_color(sub_text.into())
        .finish(),
    )
    .with_horizontal_padding(16.)
    .with_margin_bottom(4.)
    .finish();

    let command_option = render_primary_info_option(
        crate::t!("vertical-tabs-setting-command-conversation"),
        matches!(current_primary_info, VerticalTabsPrimaryInfo::Command),
        state.command_option_mouse_state.clone(),
        VerticalTabsPrimaryInfo::Command,
        appearance,
        theme,
    );

    let directory_option = render_primary_info_option(
        crate::t!("vertical-tabs-setting-working-directory"),
        matches!(
            current_primary_info,
            VerticalTabsPrimaryInfo::WorkingDirectory
        ),
        state.directory_option_mouse_state.clone(),
        VerticalTabsPrimaryInfo::WorkingDirectory,
        appearance,
        theme,
    );

    let branch_option = render_primary_info_option(
        crate::t!("vertical-tabs-setting-branch"),
        matches!(current_primary_info, VerticalTabsPrimaryInfo::Branch),
        state.branch_option_mouse_state.clone(),
        VerticalTabsPrimaryInfo::Branch,
        appearance,
        theme,
    );

    // Assemble popup — top-level display granularity first, then density and pane-row sections.
    let mut popup_col = Flex::column()
        .with_main_axis_size(MainAxisSize::Min)
        .with_cross_axis_alignment(CrossAxisAlignment::Stretch);
    popup_col.add_child(view_as_header);
    popup_col.add_child(view_as_segmented_control_row);
    if show_tab_item_section {
        popup_col.add_child(make_divider(theme));
        popup_col.add_child(tab_item_header);
        popup_col.add_child(focused_session_option);
        if let Some(summary_option) = summary_option {
            popup_col.add_child(summary_option);
        }
    }

    if show_focused_session_controls {
        popup_col.add_child(make_divider(theme));
        popup_col.add_child(density_header);
        popup_col.add_child(segmented_control_row);
        popup_col.add_child(make_divider(theme));
        popup_col.add_child(pane_title_header);
        popup_col.add_child(command_option);
        popup_col.add_child(directory_option);
        popup_col.add_child(branch_option);

        if matches!(current_mode, VerticalTabsViewMode::Compact) {
            popup_col.add_child(make_divider(theme));

            let subtitle_header = Container::new(
                Text::new_inline(
                    crate::t!("vertical-tabs-setting-additional-metadata"),
                    appearance.ui_font_family(),
                    SETTINGS_POPUP_MENU_ITEM_FONT_SIZE,
                )
                .with_color(sub_text.into())
                .finish(),
            )
            .with_horizontal_padding(16.)
            .with_margin_bottom(4.)
            .finish();
            popup_col.add_child(subtitle_header);

            let options = subtitle_options_for_primary(current_primary_info);
            let mouse_states = [
                state.subtitle_option_1_mouse_state.clone(),
                state.subtitle_option_2_mouse_state.clone(),
            ];
            for (i, value) in options.iter().enumerate() {
                popup_col.add_child(render_compact_subtitle_option(
                    compact_subtitle_label(*value),
                    current_subtitle == *value,
                    mouse_states[i].clone(),
                    *value,
                    appearance,
                    theme,
                ));
            }
        }

        if matches!(current_mode, VerticalTabsViewMode::Expanded) {
            popup_col.add_child(make_divider(theme));

            let show_header = Container::new(
                Text::new_inline(
                    crate::t!("vertical-tabs-setting-show"),
                    appearance.ui_font_family(),
                    SETTINGS_POPUP_MENU_ITEM_FONT_SIZE,
                )
                .with_color(sub_text.into())
                .finish(),
            )
            .with_horizontal_padding(16.)
            .with_margin_bottom(4.)
            .finish();
            popup_col.add_child(show_header);
            let pr_validation_suppressed = SessionSettings::as_ref(app)
                .github_pr_chip_default_validation
                .is_suppressed();
            let pr_link_info_tooltip = if show_pr_link && pr_validation_suppressed {
                Some(ShowToggleInfoTooltip {
                    mouse_state: state.show_pr_link_info_tooltip_mouse_state.clone(),
                    tooltip_text: crate::t!("vertical-tabs-setting-pr-link-requires-gh"),
                })
            } else {
                None
            };

            popup_col.add_child(render_show_toggle_option(
                crate::t!("vertical-tabs-setting-pr-link"),
                show_pr_link,
                state.show_pr_link_mouse_state.clone(),
                WorkspaceAction::ToggleVerticalTabsShowPrLink,
                pr_link_info_tooltip,
                appearance,
                theme,
            ));
            popup_col.add_child(render_show_toggle_option(
                crate::t!("vertical-tabs-setting-diff-stats"),
                show_diff_stats,
                state.show_diff_stats_mouse_state.clone(),
                WorkspaceAction::ToggleVerticalTabsShowDiffStats,
                None,
                appearance,
                theme,
            ));
        }
    }
    popup_col.add_child(make_divider(theme));

    popup_col.add_child(render_show_toggle_option(
        crate::t!("vertical-tabs-setting-show-details-on-hover"),
        show_details_on_hover,
        state.show_details_on_hover_mouse_state.clone(),
        WorkspaceAction::ToggleVerticalTabsShowDetailsOnHover,
        None,
        appearance,
        theme,
    ));
    EventHandler::new(
        ConstrainedBox::new(
            Container::new(popup_col.finish())
                .with_vertical_padding(8.)
                .with_background(internal_colors::neutral_1(theme))
                .with_border(Border::all(1.).with_border_fill(internal_colors::fg_overlay_1(theme)))
                .with_corner_radius(CornerRadius::with_all(Radius::Pixels(
                    SETTINGS_POPUP_CORNER_RADIUS,
                )))
                .with_drop_shadow(DropShadow::default())
                .finish(),
        )
        .with_width(200.)
        .finish(),
    )
    .on_left_mouse_down(|_, _, _| DispatchEventResult::StopPropagation)
    .finish()
}

pub(super) fn render_compact_subtitle_option(
    label: String,
    is_selected: bool,
    mouse_state: MouseStateHandle,
    value: VerticalTabsCompactSubtitle,
    appearance: &Appearance,
    theme: &WarpTheme,
) -> Box<dyn Element> {
    const ICON_SIZE: f32 = 16.;
    const FONT_SIZE: f32 = 12.;
    const GAP: f32 = 8.;

    let main_text = theme.main_text_color(theme.background());
    Hoverable::new(mouse_state, move |hover_state| {
        let check_icon: Box<dyn Element> = if is_selected {
            ConstrainedBox::new(WarpIcon::Check.to_warpui_icon(main_text).finish())
                .with_width(ICON_SIZE)
                .with_height(ICON_SIZE)
                .finish()
        } else {
            ConstrainedBox::new(Empty::new().finish())
                .with_width(ICON_SIZE)
                .with_height(ICON_SIZE)
                .finish()
        };

        let row = Flex::row()
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_spacing(GAP)
            .with_child(check_icon)
            .with_child(
                Text::new_inline(label.clone(), appearance.ui_font_family(), FONT_SIZE)
                    .with_color(main_text.into())
                    .finish(),
            )
            .finish();

        let mut container = Container::new(row)
            .with_horizontal_padding(16.)
            .with_vertical_padding(2.);
        if hover_state.is_hovered() {
            container = container.with_background(internal_colors::fg_overlay_1(theme));
        }
        container.finish()
    })
    .on_click(move |ctx, _, _| {
        ctx.dispatch_typed_action(WorkspaceAction::SetVerticalTabsCompactSubtitle(value));
    })
    .with_cursor(Cursor::PointingHand)
    .finish()
}

pub(super) fn render_tab_item_mode_option(
    label: String,
    is_selected: bool,
    mouse_state: MouseStateHandle,
    value: VerticalTabsTabItemMode,
    appearance: &Appearance,
    theme: &WarpTheme,
) -> Box<dyn Element> {
    const ICON_SIZE: f32 = 16.;
    const FONT_SIZE: f32 = 12.;
    const GAP: f32 = 8.;

    let main_text = theme.main_text_color(theme.background());
    Hoverable::new(mouse_state, move |hover_state| {
        let check_icon: Box<dyn Element> = if is_selected {
            ConstrainedBox::new(WarpIcon::Check.to_warpui_icon(main_text).finish())
                .with_width(ICON_SIZE)
                .with_height(ICON_SIZE)
                .finish()
        } else {
            ConstrainedBox::new(Empty::new().finish())
                .with_width(ICON_SIZE)
                .with_height(ICON_SIZE)
                .finish()
        };

        let row = Flex::row()
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_spacing(GAP)
            .with_child(check_icon)
            .with_child(
                Text::new_inline(label.clone(), appearance.ui_font_family(), FONT_SIZE)
                    .with_color(main_text.into())
                    .finish(),
            )
            .finish();

        let mut container = Container::new(row)
            .with_horizontal_padding(16.)
            .with_vertical_padding(2.);
        if hover_state.is_hovered() {
            container = container.with_background(internal_colors::fg_overlay_1(theme));
        }
        container.finish()
    })
    .on_click(move |ctx, _, _| {
        ctx.dispatch_typed_action(WorkspaceAction::SetVerticalTabsTabItemMode(value));
    })
    .with_cursor(Cursor::PointingHand)
    .finish()
}

pub(super) fn render_primary_info_option(
    label: String,
    is_selected: bool,
    mouse_state: MouseStateHandle,
    value: VerticalTabsPrimaryInfo,
    appearance: &Appearance,
    theme: &WarpTheme,
) -> Box<dyn Element> {
    const ICON_SIZE: f32 = 16.;
    const FONT_SIZE: f32 = 12.;
    const GAP: f32 = 8.;

    let main_text = theme.main_text_color(theme.background());
    Hoverable::new(mouse_state, move |hover_state| {
        let check_icon: Box<dyn Element> = if is_selected {
            ConstrainedBox::new(WarpIcon::Check.to_warpui_icon(main_text).finish())
                .with_width(ICON_SIZE)
                .with_height(ICON_SIZE)
                .finish()
        } else {
            ConstrainedBox::new(Empty::new().finish())
                .with_width(ICON_SIZE)
                .with_height(ICON_SIZE)
                .finish()
        };

        let row = Flex::row()
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_spacing(GAP)
            .with_child(check_icon)
            .with_child(
                Text::new_inline(label.clone(), appearance.ui_font_family(), FONT_SIZE)
                    .with_color(main_text.into())
                    .finish(),
            )
            .finish();

        let mut container = Container::new(row)
            .with_horizontal_padding(16.)
            .with_vertical_padding(2.);
        if hover_state.is_hovered() {
            container = container.with_background(internal_colors::fg_overlay_1(theme));
        }
        container.finish()
    })
    .on_click(move |ctx, _, _| {
        ctx.dispatch_typed_action(WorkspaceAction::SetVerticalTabsPrimaryInfo(value));
    })
    .with_cursor(Cursor::PointingHand)
    .finish()
}

pub(super) struct ShowToggleInfoTooltip {
    pub(super) mouse_state: MouseStateHandle,
    pub(super) tooltip_text: String,
}

pub(super) fn render_show_toggle_option(
    label: String,
    is_enabled: bool,
    mouse_state: MouseStateHandle,
    action: WorkspaceAction,
    info_tooltip: Option<ShowToggleInfoTooltip>,
    appearance: &Appearance,
    theme: &WarpTheme,
) -> Box<dyn Element> {
    const ICON_SIZE: f32 = 16.;
    const FONT_SIZE: f32 = 12.;
    const GAP: f32 = 8.;
    const INFO_ICON_SIZE: f32 = 12.;
    const INFO_GAP: f32 = 4.;

    let main_text = theme.main_text_color(theme.background());
    let info_color = theme.sub_text_color(theme.background());
    let ui_builder = appearance.ui_builder().clone();

    let info_mouse_state = info_tooltip.as_ref().map(|t| t.mouse_state.clone());
    let info_tooltip_text = info_tooltip.as_ref().map(|t| t.tooltip_text.to_string());

    Hoverable::new(mouse_state, move |hover_state| {
        let check_icon: Box<dyn Element> = if is_enabled {
            ConstrainedBox::new(WarpIcon::Check.to_warpui_icon(main_text).finish())
                .with_width(ICON_SIZE)
                .with_height(ICON_SIZE)
                .finish()
        } else {
            ConstrainedBox::new(Empty::new().finish())
                .with_width(ICON_SIZE)
                .with_height(ICON_SIZE)
                .finish()
        };

        let mut row = Flex::row().with_cross_axis_alignment(CrossAxisAlignment::Center);
        row.add_child(Container::new(check_icon).with_margin_right(GAP).finish());
        row.add_child(
            Text::new_inline(label.clone(), appearance.ui_font_family(), FONT_SIZE)
                .with_color(main_text.into())
                .finish(),
        );
        if let (Some(info_ms), Some(info_text)) =
            (info_mouse_state.clone(), info_tooltip_text.clone())
        {
            let builder = ui_builder.clone();
            let info_icon = Hoverable::new(info_ms, move |info_hover| {
                let icon = ConstrainedBox::new(UiIcon::Info.to_warpui_icon(info_color).finish())
                    .with_width(INFO_ICON_SIZE)
                    .with_height(INFO_ICON_SIZE)
                    .finish();

                if info_hover.is_hovered() {
                    let tooltip = builder.tool_tip(info_text.clone()).build().finish();
                    let mut stack = Stack::new().with_child(icon);
                    stack.add_positioned_overlay_child(
                        tooltip,
                        OffsetPositioning::offset_from_parent(
                            vec2f(0., -4.),
                            ParentOffsetBounds::WindowByPosition,
                            ParentAnchor::TopMiddle,
                            ChildAnchor::BottomMiddle,
                        ),
                    );
                    stack.finish()
                } else {
                    icon
                }
            })
            .finish();
            row.add_child(
                Container::new(info_icon)
                    .with_padding_left(INFO_GAP)
                    .finish(),
            );
        }
        let row = row.finish();

        let mut container = Container::new(row)
            .with_horizontal_padding(16.)
            .with_vertical_padding(2.);
        if hover_state.is_hovered() {
            container = container.with_background(internal_colors::fg_overlay_1(theme));
        }
        container.finish()
    })
    .on_click(move |ctx, _, _| {
        ctx.dispatch_typed_action(action.clone());
    })
    .with_cursor(Cursor::PointingHand)
    .finish()
}

pub(super) fn render_popup_segment(
    icon: WarpIcon,
    is_selected: bool,
    mouse_state: MouseStateHandle,
    mode: VerticalTabsViewMode,
    theme: &WarpTheme,
    icon_color: WarpThemeFill,
) -> Box<dyn Element> {
    Hoverable::new(mouse_state, move |hover_state| {
        let background = if is_selected {
            internal_colors::fg_overlay_3(theme)
        } else if hover_state.is_hovered() {
            internal_colors::fg_overlay_1(theme)
        } else {
            ThemeFill::Solid(ColorU::transparent_black())
        };

        Container::new(
            Align::new(
                ConstrainedBox::new(icon.to_warpui_icon(icon_color).finish())
                    .with_width(COMPACT_ICON_SIZE)
                    .with_height(COMPACT_ICON_SIZE)
                    .finish(),
            )
            .finish(),
        )
        .with_background(background)
        .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.)))
        .with_vertical_padding(2.)
        .finish()
    })
    .on_click(move |ctx, _, _| {
        ctx.dispatch_typed_action(WorkspaceAction::SetVerticalTabsViewMode(mode));
    })
    .with_cursor(Cursor::PointingHand)
    .finish()
}

pub(super) fn render_popup_text_segment(
    label: String,
    is_selected: bool,
    mouse_state: MouseStateHandle,
    granularity: VerticalTabsDisplayGranularity,
    appearance: &Appearance,
    theme: &WarpTheme,
) -> Box<dyn Element> {
    let main_text = theme.main_text_color(theme.background());
    let sub_text = theme.sub_text_color(theme.background());
    Hoverable::new(mouse_state, move |hover_state| {
        let background = if is_selected {
            internal_colors::fg_overlay_3(theme)
        } else if hover_state.is_hovered() {
            internal_colors::fg_overlay_1(theme)
        } else {
            ThemeFill::Solid(ColorU::transparent_black())
        };

        Container::new(
            Align::new(
                Text::new_inline(label.clone(), appearance.ui_font_family(), 14.)
                    .with_color(if is_selected { main_text } else { sub_text }.into())
                    .finish(),
            )
            .finish(),
        )
        .with_background(background)
        .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.)))
        .with_vertical_padding(2.)
        .finish()
    })
    .on_click(move |ctx, _, _| {
        ctx.dispatch_typed_action(WorkspaceAction::SetVerticalTabsDisplayGranularity(
            granularity,
        ));
    })
    .with_cursor(Cursor::PointingHand)
    .finish()
}
