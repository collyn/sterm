//! Terminal rows: title, metadata and badges.

use super::*;

pub(super) const BADGE_ICON_SIZE: f32 = 12.;

pub(super) const VERTICAL_TABS_STATUS_BADGE_ICON_SIZE: f32 = 9.;

pub(super) const VERTICAL_TABS_STATUS_BADGE_PADDING: f32 = 1.5;

pub(super) const VERTICAL_TABS_STATUS_BADGE_OFFSET: (f32, f32) = (2., 2.);

pub(super) fn terminal_title_fallback_font(
    agent_text: &TerminalAgentText,
) -> TerminalPrimaryLineFont {
    if agent_text.cli_agent.is_some() {
        TerminalPrimaryLineFont::Ui
    } else {
        TerminalPrimaryLineFont::Monospace
    }
}

#[derive(Clone, Default)]
pub(super) struct PaneRowBadgeMouseStates {
    pub(super) diff_stats: MouseStateHandle,
    pub(super) pull_request: MouseStateHandle,
}

pub(super) fn render_passive_terminal_diff_stats_badge(
    git_line_changes: &GitLineChanges,
    appearance: &Appearance,
) -> Box<dyn Element> {
    render_badge_container(
        render_vtab_diff_stats_content(git_line_changes, appearance),
        internal_colors::fg_overlay_1(appearance.theme()),
    )
}

pub(super) fn terminal_primary_line_data(
    is_long_running: bool,
    conversation_display_title: Option<String>,
    cli_agent_title: Option<String>,
    terminal_title: &str,
    working_directory: &str,
    terminal_title_font: TerminalPrimaryLineFont,
    last_completed_command: Option<String>,
) -> TerminalPrimaryLineData {
    let trimmed_title = terminal_title.trim();
    let trimmed_working_directory = working_directory.trim();
    if let Some(cli_agent_title) = cli_agent_title {
        return TerminalPrimaryLineData::StatusText {
            text: cli_agent_title,
        };
    }

    if is_long_running && !trimmed_title.is_empty() && trimmed_title != trimmed_working_directory {
        return TerminalPrimaryLineData::Text {
            text: trimmed_title.to_string(),
            font: TerminalPrimaryLineFont::Monospace,
        };
    }

    if let Some(conversation_title) = conversation_display_title {
        return TerminalPrimaryLineData::StatusText {
            text: conversation_title,
        };
    }
    if !trimmed_title.is_empty() && trimmed_title != trimmed_working_directory {
        return TerminalPrimaryLineData::Text {
            text: trimmed_title.to_string(),
            font: terminal_title_font,
        };
    }

    if let Some(last_completed_command) = last_completed_command {
        return TerminalPrimaryLineData::Text {
            text: last_completed_command,
            font: TerminalPrimaryLineFont::Monospace,
        };
    }

    TerminalPrimaryLineData::Text {
        text: crate::t!("vertical-tabs-new-session"),
        font: TerminalPrimaryLineFont::Ui,
    }
}

pub(super) fn terminal_kind_badge_label(is_oz_agent: bool, cli_agent: Option<CLIAgent>) -> String {
    if let Some(cli_agent) = cli_agent {
        cli_agent.display_name().to_string()
    } else if is_oz_agent {
        crate::t!("vertical-tabs-terminal-kind-oz")
    } else {
        crate::t!("vertical-tabs-pane-kind-terminal")
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct TerminalAgentText {
    pub(super) conversation_display_title: Option<String>,
    pub(super) conversation_latest_user_prompt: Option<String>,
    pub(super) cli_agent_title: Option<String>,
    pub(super) cli_agent_latest_user_prompt: Option<String>,
    pub(super) is_oz_agent: bool,
    pub(super) cli_agent: Option<CLIAgent>,
}

pub(super) fn agent_tab_text_preference(app: &AppContext) -> AgentTabTextPreference {
    if *TabSettings::as_ref(app).use_latest_user_prompt_as_conversation_title_in_tab_names {
        AgentTabTextPreference::LatestUserPrompt
    } else {
        AgentTabTextPreference::ConversationTitle
    }
}

pub(super) fn preferred_agent_tab_titles(
    agent_text: &TerminalAgentText,
    preference: AgentTabTextPreference,
) -> (Option<String>, Option<String>) {
    let conversation_title = match preference {
        AgentTabTextPreference::ConversationTitle => agent_text
            .conversation_display_title
            .clone()
            .or_else(|| agent_text.conversation_latest_user_prompt.clone()),
        AgentTabTextPreference::LatestUserPrompt => agent_text
            .conversation_latest_user_prompt
            .clone()
            .or_else(|| agent_text.conversation_display_title.clone()),
    };
    let cli_agent_title = match preference {
        AgentTabTextPreference::ConversationTitle => agent_text.cli_agent_title.clone(),
        AgentTabTextPreference::LatestUserPrompt => agent_text
            .cli_agent_latest_user_prompt
            .clone()
            .or_else(|| agent_text.cli_agent_title.clone()),
    };

    (conversation_title, cli_agent_title)
}

pub(super) fn terminal_agent_text(
    terminal_view: &TerminalView,
    app: &AppContext,
) -> TerminalAgentText {
    let cli_agent_session = CLIAgentSessionsModel::as_ref(app).session(terminal_view.id());
    let is_plugin_backed = cli_agent_session.is_some_and(|session| session.listener.is_some());
    let mut agent_text = TerminalAgentText {
        is_oz_agent: false,
        cli_agent: cli_agent_session.map(|session| session.agent),
        ..Default::default()
    };

    if cli_agent_session.is_some() && !is_plugin_backed {
        return agent_text;
    }

    if let Some(session) = cli_agent_session {
        agent_text.cli_agent_title = session.session_context.title_like_text();
        agent_text.cli_agent_latest_user_prompt = session.session_context.latest_user_prompt();
    }

    agent_text
}

pub(super) fn terminal_pull_request_badge_label(pull_request_url: &str) -> String {
    github_pr_display_text_from_url(pull_request_url)
        .map(|label| label.strip_prefix("PR ").unwrap_or(&label).to_string())
        .unwrap_or_else(|| pull_request_url.to_string())
}

pub(super) fn vtab_diff_stats_tokens(line_changes: &GitLineChanges) -> Vec<String> {
    let mut tokens = Vec::new();
    if line_changes.lines_added > 0 {
        tokens.push(format!("+{}", line_changes.lines_added));
    }
    if line_changes.lines_removed > 0 {
        tokens.push(format!("-{}", line_changes.lines_removed));
    }
    if tokens.is_empty() {
        tokens.push("0".to_string());
    }
    tokens
}

pub(super) fn vtab_diff_stats_text(line_changes: &GitLineChanges) -> String {
    vtab_diff_stats_tokens(line_changes).join(" ")
}

pub(super) fn render_terminal_row_content(
    props: &PaneProps<'_>,
    terminal_view: &TerminalView,
    appearance: &Appearance,
    app: &AppContext,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    let main_text_color = theme.main_text_color(theme.background());
    let sub_text_color = theme.sub_text_color(theme.background());
    let primary_info = *TabSettings::as_ref(app).vertical_tabs_primary_info.value();

    let title_text = terminal_view.terminal_title_from_shell();
    let working_directory = terminal_view
        .display_working_directory(app)
        .filter(|wd| !wd.trim().is_empty())
        .unwrap_or_else(|| title_text.clone());

    let git_branch = terminal_view.current_git_branch(app);

    // Line 1 and line 2 depend on the "Pane title as" setting.
    // Line 3 (metadata) shows context data on the left + badges on the right.
    //
    // | Setting          | Line 1 (title)       | Line 2 (description)   | Line 3 left          |
    // |------------------|----------------------|------------------------|----------------------|
    // | Command          | command/conversation | working directory       | git branch           |
    // | WorkingDirectory | working directory    | command/conversation    | git branch           |
    // | Branch           | git branch           | command/conversation    | working directory    |
    let (first_line, second_line, metadata_left) = match primary_info {
        VerticalTabsPrimaryInfo::Command => (
            render_pane_title_slot(
                props,
                || {
                    render_terminal_primary_line_for_view(
                        terminal_view,
                        appearance,
                        main_text_color,
                        app,
                    )
                },
                12.,
                main_text_color,
                ClipConfig::ellipsis(),
                appearance,
                app,
            ),
            render_text_line(
                &working_directory,
                sub_text_color,
                ClipConfig::start(),
                appearance,
            ),
            MetadataLeftContent::GitBranch(git_branch),
        ),
        VerticalTabsPrimaryInfo::WorkingDirectory => (
            render_pane_title_slot(
                props,
                || {
                    render_text_line(
                        &working_directory,
                        main_text_color,
                        ClipConfig::start(),
                        appearance,
                    )
                },
                12.,
                main_text_color,
                ClipConfig::ellipsis(),
                appearance,
                app,
            ),
            render_terminal_primary_line_for_view(terminal_view, appearance, sub_text_color, app),
            MetadataLeftContent::GitBranch(git_branch),
        ),
        VerticalTabsPrimaryInfo::Branch => {
            let (branch_text, show_branch_icon) =
                branch_label_display(git_branch.as_deref(), working_directory.as_str());
            (
                render_pane_title_slot(
                    props,
                    || {
                        if show_branch_icon {
                            render_git_branch_text(&branch_text, main_text_color, 12., appearance)
                        } else {
                            render_text_line(
                                &branch_text,
                                main_text_color,
                                ClipConfig::start(),
                                appearance,
                            )
                        }
                    },
                    12.,
                    main_text_color,
                    ClipConfig::ellipsis(),
                    appearance,
                    app,
                ),
                render_terminal_primary_line_for_view(
                    terminal_view,
                    appearance,
                    sub_text_color,
                    app,
                ),
                MetadataLeftContent::WorkingDirectory(working_directory),
            )
        }
    };

    let first_line_element = if has_unread_activity(&props.typed, app) {
        Flex::row()
            .with_main_axis_size(MainAxisSize::Max)
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .with_child(Shrinkable::new(1., first_line).finish())
            .with_child(
                Container::new(render_title_indicator(theme))
                    .with_margin_left(4.)
                    .finish(),
            )
            .finish()
    } else {
        first_line
    };

    let mut content = Flex::column()
        .with_main_axis_size(MainAxisSize::Min)
        .with_cross_axis_alignment(CrossAxisAlignment::Start);
    content.add_child(first_line_element);
    content.add_child(Container::new(second_line).with_margin_top(2.).finish());
    content.add_child(
        Container::new(render_terminal_metadata_line(
            terminal_view,
            props.pane_group_id,
            props.pane_id,
            metadata_left,
            chip_entrypoint_for_granularity(props.display_granularity),
            &props.badge_mouse_states,
            appearance,
            app,
        ))
        .with_margin_top(2.)
        .finish(),
    );
    content.finish()
}

pub(super) fn branch_label_display(git_branch: Option<&str>, fallback: &str) -> (String, bool) {
    match git_branch.filter(|branch| !branch.trim().is_empty()) {
        Some(branch) => (branch.to_string(), true),
        None => (fallback.to_string(), false),
    }
}

pub(super) fn compact_branch_subtitle_display(
    git_branch: Option<&str>,
    working_directory: Option<&str>,
) -> Option<(String, bool)> {
    git_branch
        .filter(|branch| !branch.trim().is_empty())
        .map(|branch| (branch.to_string(), true))
        .or_else(|| {
            working_directory
                .filter(|wd| !wd.trim().is_empty())
                .map(|wd| (wd.to_string(), false))
        })
}

pub(super) fn render_git_branch_text(
    branch: &str,
    text_color: WarpThemeFill,
    font_size: f32,
    appearance: &Appearance,
) -> Box<dyn Element> {
    Flex::row()
        .with_cross_axis_alignment(CrossAxisAlignment::Center)
        .with_spacing(2.)
        .with_child(
            ConstrainedBox::new(UiIcon::GitBranch.to_warpui_icon(text_color).finish())
                .with_width(font_size - 2.)
                .with_height(font_size - 2.)
                .finish(),
        )
        .with_child(
            Shrinkable::new(
                1.,
                Text::new_inline(branch.to_string(), appearance.ui_font_family(), font_size)
                    .with_clip(ClipConfig::ellipsis())
                    .with_color(text_color.into())
                    .finish(),
            )
            .finish(),
        )
        .finish()
}

pub(super) fn render_terminal_primary_line_for_view(
    terminal_view: &TerminalView,
    appearance: &Appearance,
    text_color: WarpThemeFill,
    app: &AppContext,
) -> Box<dyn Element> {
    let title_text = terminal_view.terminal_title_from_shell();
    let working_directory = terminal_view
        .display_working_directory(app)
        .filter(|wd| !wd.trim().is_empty())
        .unwrap_or_else(|| title_text.clone());
    let agent_text = terminal_agent_text(terminal_view, app);
    let (conversation_display_title, cli_agent_title) =
        preferred_agent_tab_titles(&agent_text, agent_tab_text_preference(app));

    render_terminal_primary_line(
        terminal_primary_line_data(
            terminal_view.is_long_running_and_user_controlled(),
            conversation_display_title,
            cli_agent_title,
            title_text.as_str(),
            working_directory.as_str(),
            terminal_title_fallback_font(&agent_text),
            terminal_view.last_completed_command_text(),
        ),
        terminal_view,
        appearance,
        text_color,
    )
}

/// Primary line for terminal pane rows. Precedence:
/// 1. CLI agent session with plugin data (query/summary) + status
/// 2. Oz agent conversation title + status
/// 3. Terminal title
pub(super) fn render_terminal_primary_line(
    primary_line: TerminalPrimaryLineData,
    terminal_view: &TerminalView,
    appearance: &Appearance,
    text_color: WarpThemeFill,
) -> Box<dyn Element> {
    let theme = appearance.theme();

    let is_errored = terminal_view.current_state().state == TerminalViewState::Errored;
    let error_color = theme.ui_error_color();

    let wrap_with_error_indicator = |title_element: Box<dyn Element>| -> Box<dyn Element> {
        if !is_errored {
            return title_element;
        }
        Flex::row()
            .with_main_axis_size(MainAxisSize::Max)
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_spacing(4.)
            .with_child(
                ConstrainedBox::new(
                    UiIcon::AlertTriangle
                        .to_warpui_icon(error_color.into())
                        .finish(),
                )
                .with_width(BADGE_ICON_SIZE)
                .with_height(BADGE_ICON_SIZE)
                .finish(),
            )
            .with_child(Shrinkable::new(1., title_element).finish())
            .finish()
    };
    match primary_line {
        TerminalPrimaryLineData::StatusText { text, .. } => {
            Text::new_inline(text, appearance.ui_font_family(), 12.)
                .with_clip(ClipConfig::ellipsis())
                .with_color(text_color.into())
                .finish()
        }
        TerminalPrimaryLineData::Text { text, font } => {
            let font_family = match font {
                TerminalPrimaryLineFont::Ui => appearance.ui_font_family(),
                TerminalPrimaryLineFont::Monospace => appearance.monospace_font_family(),
            };
            let title_el = Text::new_inline(text, font_family, 12.)
                .with_clip(ClipConfig::ellipsis())
                .with_color(text_color.into())
                .finish();
            wrap_with_error_indicator(title_el)
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_terminal_metadata_line(
    terminal_view: &TerminalView,
    pane_group_id: EntityId,
    pane_id: PaneId,
    left_content: MetadataLeftContent,
    row_entrypoint: VerticalTabsChipEntrypoint,
    badge_mouse_states: &PaneRowBadgeMouseStates,
    appearance: &Appearance,
    app: &AppContext,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    let sub_text_color = theme.sub_text_color(theme.background());

    let mut meta = Flex::row()
        .with_main_axis_size(MainAxisSize::Max)
        .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
        .with_cross_axis_alignment(CrossAxisAlignment::Center);

    // Left: Shrinkable so it clips before reaching the right-side badges.
    let left_element: Box<dyn Element> = match left_content {
        MetadataLeftContent::GitBranch(Some(branch)) if !branch.trim().is_empty() => {
            Shrinkable::new(
                1.,
                render_git_branch_text(&branch, sub_text_color, 10., appearance),
            )
            .finish()
        }
        MetadataLeftContent::WorkingDirectory(wd) if !wd.trim().is_empty() => Shrinkable::new(
            1.,
            Text::new_inline(wd, appearance.ui_font_family(), 10.)
                .with_clip(ClipConfig::start())
                .with_color(sub_text_color.into())
                .finish(),
        )
        .finish(),
        _ => Empty::new().finish(),
    };
    meta.add_child(left_element);

    // Right: wrap badges in a container with left padding equal to the inter-chip gap (4px).
    // SpaceBetween treats this padding as part of the right element's natural width, so when the
    // panel is narrow and the Shrinkable text has fully collapsed, there is still a guaranteed
    // 4px gap between the text and the first chip — matching the spacing between chips.
    if let Some(right_badges) = render_terminal_right_badges(
        terminal_view,
        pane_group_id,
        pane_id,
        row_entrypoint,
        badge_mouse_states,
        appearance,
        app,
    ) {
        meta.add_child(Container::new(right_badges).with_padding_left(4.).finish());
    }

    // Constrain to a fixed height so toggling badges on/off doesn't change the row height.
    ConstrainedBox::new(meta.finish())
        .with_height(METADATA_ROW_HEIGHT)
        .finish()
}

pub(super) fn render_terminal_right_badges(
    terminal_view: &TerminalView,
    pane_group_id: EntityId,
    pane_id: PaneId,
    entrypoint: VerticalTabsChipEntrypoint,
    badge_mouse_states: &PaneRowBadgeMouseStates,
    appearance: &Appearance,
    app: &AppContext,
) -> Option<Box<dyn Element>> {
    let show_diff_stats = *TabSettings::as_ref(app)
        .vertical_tabs_show_diff_stats
        .value();
    let show_pr_link = *TabSettings::as_ref(app).vertical_tabs_show_pr_link.value();

    let mut right_badges = Flex::row()
        .with_cross_axis_alignment(CrossAxisAlignment::Center)
        .with_spacing(4.);
    let mut has_badges = false;

    if show_diff_stats {
        if let Some(git_line_changes) = terminal_view.current_diff_line_changes(app) {
            right_badges.add_child(render_terminal_diff_stats_badge(
                &git_line_changes,
                pane_group_id,
                pane_id,
                entrypoint,
                badge_mouse_states.diff_stats.clone(),
                appearance,
            ));
            has_badges = true;
        }
    }

    if show_pr_link {
        if let Some(pull_request_url) = terminal_view.current_pull_request_url(app) {
            let label = terminal_pull_request_badge_label(&pull_request_url);
            right_badges.add_child(render_terminal_pull_request_badge(
                label,
                pull_request_url,
                entrypoint,
                badge_mouse_states.pull_request.clone(),
                appearance,
            ));
            has_badges = true;
        }
    }

    has_badges.then(|| right_badges.finish())
}

pub(super) fn render_terminal_diff_stats_badge(
    git_line_changes: &GitLineChanges,
    pane_group_id: EntityId,
    pane_id: PaneId,
    entrypoint: VerticalTabsChipEntrypoint,
    mouse_state: MouseStateHandle,
    appearance: &Appearance,
) -> Box<dyn Element> {
    let theme = appearance.theme();

    Hoverable::new(mouse_state, move |state| {
        let bg = if state.is_hovered() {
            internal_colors::fg_overlay_2(theme)
        } else {
            internal_colors::fg_overlay_1(theme)
        };
        render_badge_container(
            render_vtab_diff_stats_content(git_line_changes, appearance),
            bg,
        )
    })
    .on_click(move |ctx, app, _| {
        send_telemetry_from_app_ctx!(
            VerticalTabsTelemetryEvent::DiffStatsChipClicked { entrypoint },
            app
        );
        let locator = PaneViewLocator {
            pane_group_id,
            pane_id,
        };
        ctx.dispatch_typed_action(WorkspaceAction::FocusPane(locator));
        ctx.dispatch_typed_action(WorkspaceAction::OpenCodeReviewPanel(locator));
    })
    .with_cursor(Cursor::PointingHand)
    .finish()
}

pub(super) fn render_terminal_pull_request_badge(
    label: String,
    url: String,
    entrypoint: VerticalTabsChipEntrypoint,
    mouse_state: MouseStateHandle,
    appearance: &Appearance,
) -> Box<dyn Element> {
    let theme = appearance.theme();

    Hoverable::new(mouse_state, move |state| {
        let bg = if state.is_hovered() {
            internal_colors::fg_overlay_2(theme)
        } else {
            internal_colors::fg_overlay_1(theme)
        };
        render_badge_container(render_pull_request_badge_content(&label, appearance), bg)
    })
    .on_click(move |ctx, app, _| {
        send_telemetry_from_app_ctx!(
            VerticalTabsTelemetryEvent::PrChipClicked { entrypoint },
            app
        );
        ctx.dispatch_typed_action(WorkspaceAction::OpenLink(url.clone()));
    })
    .with_cursor(Cursor::PointingHand)
    .finish()
}

pub(super) fn render_passive_terminal_pull_request_badge(
    label: &str,
    appearance: &Appearance,
) -> Box<dyn Element> {
    render_badge_container(
        render_pull_request_badge_content(label, appearance),
        internal_colors::fg_overlay_1(appearance.theme()),
    )
}

pub(super) fn render_compact_non_terminal_title(
    title: &str,
    typed: &TypedPane<'_>,
    appearance: &Appearance,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    let clip_config = if matches!(typed, TypedPane::Code(_)) {
        ClipConfig::start()
    } else {
        ClipConfig::ellipsis()
    };
    Text::new_inline(title.to_string(), appearance.ui_font_family(), 12.)
        .with_clip(clip_config)
        .with_color(theme.main_text_color(theme.background()).into())
        .finish()
}

pub(super) fn render_vtab_diff_stats_content(
    line_changes: &GitLineChanges,
    appearance: &Appearance,
) -> Box<dyn Element> {
    let font_family = appearance.ui_font_family();
    let font_size = 10.;
    let mut row = Flex::row().with_cross_axis_alignment(CrossAxisAlignment::Center);

    for (index, token) in vtab_diff_stats_tokens(line_changes).iter().enumerate() {
        if index > 0 {
            row.add_child(Text::new_inline(" ", font_family, font_size).finish());
        }

        let color = if token.starts_with('+') {
            add_color(appearance)
        } else if token.starts_with('-') {
            remove_color(appearance)
        } else {
            internal_colors::neutral_6(appearance.theme())
        };

        row.add_child(
            Text::new_inline(token.clone(), font_family, font_size)
                .with_color(color)
                .with_style(Properties::default().weight(Weight::Semibold))
                .finish(),
        );
    }

    row.finish()
}

pub(super) fn render_badge_container(
    content: Box<dyn Element>,
    background: ThemeFill,
) -> Box<dyn Element> {
    Container::new(content)
        .with_padding(Padding::uniform(1.).with_left(4.).with_right(4.))
        .with_background(background)
        .with_corner_radius(CornerRadius::with_all(Radius::Pixels(3.)))
        .finish()
}

pub(super) fn render_pull_request_badge_content(
    label: &str,
    appearance: &Appearance,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    let main_text_color = theme.main_text_color(theme.background());
    let sub_text_color = theme.sub_text_color(theme.background());
    Flex::row()
        .with_cross_axis_alignment(CrossAxisAlignment::Center)
        .with_spacing(4.)
        .with_child(
            ConstrainedBox::new(UiIcon::Github.to_warpui_icon(main_text_color).finish())
                .with_width(BADGE_ICON_SIZE)
                .with_height(BADGE_ICON_SIZE)
                .finish(),
        )
        .with_child(
            Text::new_inline(label.to_string(), appearance.ui_font_family(), 10.)
                .with_color(sub_text_color.into())
                .finish(),
        )
        .finish()
}
