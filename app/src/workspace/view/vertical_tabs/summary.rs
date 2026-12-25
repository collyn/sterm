//! Tab summary rows.

use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum SummaryPaneKind {
    Terminal,
    OzAgent { is_ambient: bool },
    CLIAgent { agent: CLIAgent },
    Code { title: String },
    CodeDiff,
    File,
    Settings,
    // Zap Wave 7-3:`EnvironmentManagement` variant 随 ambient-agent UI 子系统物理删。
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum SummaryPaneKindIcons {
    Single(SummaryPaneKind),
    Pair {
        primary: SummaryPaneKind,
        secondary: SummaryPaneKind,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct VerticalTabsSummaryBranchEntry {
    pub(super) repo_path: PathBuf,
    pub(super) branch_name: String,
    pub(super) diff_stats: Option<GitLineChanges>,
    pub(super) pull_request_label: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct VerticalTabsSummaryData {
    pub(super) primary_labels: Vec<String>,
    pub(super) working_directories: Vec<String>,
    pub(super) branch_entries: Vec<VerticalTabsSummaryBranchEntry>,
}

pub(super) fn push_normalized_unique_summary_text(
    values: &mut Vec<String>,
    seen: &mut HashMap<String, ()>,
    text: &str,
) {
    let Some(normalized) = normalize_summary_text(text) else {
        return;
    };
    if seen.contains_key(&normalized) {
        return;
    }
    seen.insert(normalized.clone(), ());
    values.push(normalized);
}

pub(super) fn normalize_summary_text(text: &str) -> Option<String> {
    let normalized = text.split_whitespace().collect::<Vec<_>>().join(" ");
    (!normalized.is_empty()).then_some(normalized)
}

pub(super) fn coalesce_summary_branch_entries(
    entries: Vec<VerticalTabsSummaryBranchEntry>,
) -> Vec<VerticalTabsSummaryBranchEntry> {
    let mut coalesced: Vec<VerticalTabsSummaryBranchEntry> = Vec::new();
    let mut indices: HashMap<(PathBuf, String), usize> = HashMap::new();
    for entry in entries {
        let key = (entry.repo_path.clone(), entry.branch_name.clone());
        if let Some(index) = indices.get(&key).copied() {
            let existing = &mut coalesced[index];
            if existing.diff_stats.is_none() {
                existing.diff_stats = entry.diff_stats;
            }
            if existing.pull_request_label.is_none() {
                existing.pull_request_label = entry.pull_request_label;
            }
        } else {
            indices.insert(key, coalesced.len());
            coalesced.push(entry);
        }
    }
    coalesced
}

pub(super) fn summary_overflow_count(total_count: usize, visible_limit: usize) -> usize {
    total_count.saturating_sub(visible_limit)
}

pub(super) fn format_summary_primary_labels(
    labels: &[String],
    visible_limit: usize,
) -> Option<String> {
    const SEPARATOR: &str = " • ";
    if labels.is_empty() {
        return None;
    }

    let visible_count = labels.len().min(visible_limit);
    let mut rendered = labels[..visible_count].join(SEPARATOR);
    let overflow_count = summary_overflow_count(labels.len(), visible_limit);
    if overflow_count > 0 {
        rendered.push_str(&format!(" + {overflow_count} more"));
    }
    Some(rendered)
}

pub(super) fn summary_search_text_fragments(
    summary: &VerticalTabsSummaryData,
    title_override: Option<&str>,
) -> Vec<String> {
    let mut fragments = Vec::new();
    if let Some(title_override) = title_override.and_then(normalize_summary_text) {
        fragments.push(title_override);
    }
    fragments.extend(summary.primary_labels.iter().cloned());
    fragments.extend(summary.working_directories.iter().cloned());
    for entry in &summary.branch_entries {
        fragments.push(entry.branch_name.clone());
        if let Some(pull_request_label) = &entry.pull_request_label {
            fragments.push(pull_request_label.clone());
        }
        if let Some(diff_stats) = &entry.diff_stats {
            fragments.push(vtab_diff_stats_text(diff_stats));
        }
    }
    fragments
}

pub(super) fn select_summary_pane_kind_icons(
    pane_kinds: impl IntoIterator<Item = (EntityId, SummaryPaneKind)>,
) -> Option<SummaryPaneKindIcons> {
    let mut pane_kinds: Vec<(EntityId, SummaryPaneKind)> = pane_kinds.into_iter().collect();
    pane_kinds.sort_by_key(|(creation_order_id, _)| *creation_order_id);

    let mut unique_kinds = Vec::new();
    for (_, pane_kind) in pane_kinds {
        if !unique_kinds.contains(&pane_kind) {
            unique_kinds.push(pane_kind);
        }
        if unique_kinds.len() == 2 {
            return Some(SummaryPaneKindIcons::Pair {
                primary: unique_kinds[0].clone(),
                secondary: unique_kinds[1].clone(),
            });
        }
    }

    unique_kinds
        .first()
        .cloned()
        .map(SummaryPaneKindIcons::Single)
}

pub(super) fn resolve_summary_pane_kind_icons(
    pane_group: &PaneGroup,
    visible_pane_ids: &[PaneId],
    app: &AppContext,
) -> Option<SummaryPaneKindIcons> {
    select_summary_pane_kind_icons(visible_pane_ids.iter().filter_map(|pane_id| {
        pane_group.pane_by_id(*pane_id).map(|pane| {
            let pane_configuration = pane.pane_configuration();
            let pane_configuration = pane_configuration.as_ref(app);
            let typed = pane_group.resolve_pane_type(*pane_id, app);
            (
                pane_id.creation_order_id(),
                typed.summary_pane_kind(pane_configuration.title().trim(), app),
            )
        })
    }))
}

pub(super) fn build_vertical_tabs_summary_data(
    pane_group: &PaneGroup,
    visible_pane_ids: &[PaneId],
    app: &AppContext,
) -> VerticalTabsSummaryData {
    let mut primary_labels = Vec::new();
    let mut primary_seen = HashMap::new();
    let mut working_directories = Vec::new();
    let mut working_directory_seen = HashMap::new();
    let mut branch_entries = Vec::new();

    for pane_id in visible_pane_ids {
        let Some(pane) = pane_group.pane_by_id(*pane_id) else {
            continue;
        };
        let pane_configuration = pane.pane_configuration();
        let pane_configuration = pane_configuration.as_ref(app);
        let typed = pane_group.resolve_pane_type(*pane_id, app);
        let (pane_title, pane_subtitle) = pane_display_title_and_subtitle(
            &typed,
            pane_configuration.title().trim(),
            pane_configuration.title_secondary().trim(),
        );

        match typed {
            TypedPane::Terminal(terminal_pane) => {
                let terminal_view = terminal_pane.terminal_view(app);
                let terminal_view = terminal_view.as_ref(app);
                let title_text = terminal_view.terminal_title_from_shell();
                let working_directory = terminal_view.display_working_directory(app);
                let working_directory_text = working_directory
                    .clone()
                    .filter(|wd| !wd.trim().is_empty())
                    .unwrap_or_else(|| title_text.clone());
                let agent_text = terminal_agent_text(terminal_view, app);
                let (conversation_display_title, cli_agent_title) =
                    preferred_agent_tab_titles(&agent_text, agent_tab_text_preference(app));

                let primary_label = terminal_primary_line_data(
                    terminal_view.is_long_running_and_user_controlled(),
                    conversation_display_title,
                    cli_agent_title,
                    title_text.as_str(),
                    working_directory_text.as_str(),
                    terminal_title_fallback_font(&agent_text),
                    terminal_view.last_completed_command_text(),
                );
                push_normalized_unique_summary_text(
                    &mut primary_labels,
                    &mut primary_seen,
                    primary_label.text(),
                );

                if let Some(working_directory) = working_directory {
                    push_normalized_unique_summary_text(
                        &mut working_directories,
                        &mut working_directory_seen,
                        &working_directory,
                    );
                }

                if let (Some(repo_path), Some(branch_name)) = (
                    terminal_view.current_repo_path().cloned(),
                    terminal_view
                        .current_git_branch(app)
                        .and_then(|branch| normalize_summary_text(&branch)),
                ) {
                    branch_entries.push(VerticalTabsSummaryBranchEntry {
                        repo_path,
                        branch_name,
                        diff_stats: terminal_view.current_diff_line_changes(app),
                        pull_request_label: terminal_view
                            .current_pull_request_url(app)
                            .as_deref()
                            .map(terminal_pull_request_badge_label)
                            .and_then(|label| normalize_summary_text(&label)),
                    });
                }
            }
            TypedPane::Code(_) => {
                push_normalized_unique_summary_text(
                    &mut primary_labels,
                    &mut primary_seen,
                    &pane_title,
                );
                push_normalized_unique_summary_text(
                    &mut working_directories,
                    &mut working_directory_seen,
                    &pane_subtitle,
                );
            }
            TypedPane::CodeDiff
            | TypedPane::File
            | TypedPane::Settings
            // Zap Wave 7-3:`TypedPane::EnvironmentManagement` arm 随 variant 物理删。
            | TypedPane::Other => {
                push_normalized_unique_summary_text(
                    &mut primary_labels,
                    &mut primary_seen,
                    &pane_title,
                );
            }
        }
    }

    VerticalTabsSummaryData {
        primary_labels,
        working_directories,
        branch_entries: coalesce_summary_branch_entries(branch_entries),
    }
}

pub(super) fn render_summary_tab_item(
    props: PaneProps<'_>,
    summary: &VerticalTabsSummaryData,
    summary_pane_kind_icons: Option<SummaryPaneKindIcons>,
    app: &AppContext,
) -> Box<dyn Element> {
    const MAX_VISIBLE_PRIMARY_LABELS: usize = 4;
    const MAX_VISIBLE_BRANCH_LINES: usize = 3;

    let appearance = Appearance::as_ref(app);
    let theme = appearance.theme();
    let main_text_color = theme.main_text_color(theme.background());
    let sub_text_color = theme.sub_text_color(theme.background());
    let icon = summary_pane_kind_icons
        .map(|icons| render_summary_pane_kind_icons(icons, appearance))
        .unwrap_or_else(|| {
            render_pane_icon_with_status(
                resolve_icon_with_status_variant(&props.typed, &props.title, appearance, app),
                theme,
            )
        });
    let primary_line_text =
        format_summary_primary_labels(&summary.primary_labels, MAX_VISIBLE_PRIMARY_LABELS)
            .unwrap_or_else(|| props.title.clone());

    let mut text_col = Flex::column()
        .with_main_axis_size(MainAxisSize::Min)
        .with_cross_axis_alignment(CrossAxisAlignment::Start);
    text_col.add_child(
        render_title_override(
            &props,
            12.,
            main_text_color,
            ClipConfig::end(),
            appearance,
            app,
        )
        .unwrap_or_else(|| {
            render_text_line(
                &primary_line_text,
                main_text_color,
                ClipConfig::end(),
                appearance,
            )
        }),
    );

    if !summary.working_directories.is_empty() {
        text_col.add_child(
            Container::new(render_text_line(
                &summary.working_directories.join(" • "),
                sub_text_color,
                ClipConfig::start(),
                appearance,
            ))
            .with_margin_top(1.)
            .finish(),
        );
    }

    for branch_entry in summary.branch_entries.iter().take(MAX_VISIBLE_BRANCH_LINES) {
        text_col.add_child(
            Container::new(render_summary_branch_line(branch_entry, appearance))
                .with_margin_top(4.)
                .finish(),
        );
    }

    let hidden_branch_count =
        summary_overflow_count(summary.branch_entries.len(), MAX_VISIBLE_BRANCH_LINES);
    if hidden_branch_count > 0 {
        text_col.add_child(
            Container::new(
                Text::new_inline(
                    format!("+ {hidden_branch_count} more"),
                    appearance.ui_font_family(),
                    10.,
                )
                .with_clip(ClipConfig::end())
                .with_color(sub_text_color.into())
                .finish(),
            )
            .with_margin_top(4.)
            .finish(),
        );
    }

    let content = Flex::row()
        .with_main_axis_size(MainAxisSize::Max)
        .with_cross_axis_alignment(CrossAxisAlignment::Start)
        .with_spacing(ICON_WITH_STATUS_GAP)
        .with_child(icon)
        .with_child(Shrinkable::new(1., text_col.finish()).finish())
        .finish();

    render_pane_row_element(props, Padding::uniform(8.), true, content, theme)
}

pub(super) fn render_summary_pane_kind_icons(
    icons: SummaryPaneKindIcons,
    appearance: &Appearance,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    match icons {
        SummaryPaneKindIcons::Single(kind) => render_summary_pane_kind_icon_circle(
            kind,
            VERTICAL_TABS_SIZING.icon_size,
            VERTICAL_TABS_SIZING.padding,
            appearance,
        ),
        SummaryPaneKindIcons::Pair { primary, secondary } => {
            let sizing = &VERTICAL_TABS_AGENT_SIZING;
            let circle_size = sizing.icon_size + sizing.padding * 2.;
            let overall_size = sizing.overall_size_override.unwrap_or(circle_size);
            let primary_icon = render_summary_pane_kind_icon_circle(
                primary,
                sizing.icon_size,
                sizing.padding,
                appearance,
            );
            let secondary_icon = render_summary_pane_kind_icon_circle(
                secondary,
                sizing.badge_icon_size,
                sizing.badge_padding,
                appearance,
            );
            let secondary_with_ring = Container::new(secondary_icon)
                .with_uniform_padding(sizing.badge_padding)
                .with_background(theme.background())
                .with_corner_radius(CornerRadius::with_all(Radius::Percentage(50.)))
                .finish();

            let mut stack = Stack::new().with_child(
                ConstrainedBox::new(primary_icon)
                    .with_width(overall_size)
                    .with_height(overall_size)
                    .finish(),
            );
            stack.add_positioned_child(
                secondary_with_ring,
                OffsetPositioning::offset_from_parent(
                    vec2f(sizing.badge_offset.0, sizing.badge_offset.1),
                    ParentOffsetBounds::ParentBySize,
                    ParentAnchor::BottomRight,
                    ChildAnchor::BottomRight,
                ),
            );
            ConstrainedBox::new(stack.finish())
                .with_width(overall_size)
                .with_height(overall_size)
                .finish()
        }
    }
}

pub(super) fn render_summary_pane_kind_icon_circle(
    kind: SummaryPaneKind,
    icon_size: f32,
    padding: f32,
    appearance: &Appearance,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    let (icon_element, background): (Box<dyn Element>, ElementFill) = match kind {
        SummaryPaneKind::OzAgent { is_ambient } => {
            let icon = if is_ambient {
                WarpIcon::OzCloud
            } else {
                WarpIcon::Oz
            };
            (
                icon.to_warpui_icon(oz_icon_fill(theme)).finish(),
                theme.background().into(),
            )
        }
        SummaryPaneKind::CLIAgent { agent } => {
            let icon_color = agent.brand_icon_color();
            let icon_element = render_cli_agent_logo(
                agent,
                WarpThemeFill::Solid(icon_color),
                theme.sub_text_color(theme.background()),
            );
            (
                icon_element,
                if matches!(agent, CLIAgent::DeepSeek) {
                    theme.background().into()
                } else {
                    ThemeFill::Solid(
                        agent
                            .brand_color()
                            .unwrap_or(ColorU::new(100, 100, 100, 255)),
                    )
                    .into()
                },
            )
        }
        SummaryPaneKind::Code { title } => (
            icon_from_file_path(&title, appearance).unwrap_or_else(|| {
                WarpIcon::Code2
                    .to_warpui_icon(theme.sub_text_color(theme.background()))
                    .finish()
            }),
            internal_colors::fg_overlay_2(theme).into(),
        ),
        SummaryPaneKind::Terminal
        | SummaryPaneKind::CodeDiff
        | SummaryPaneKind::File
        | SummaryPaneKind::Settings
        // Zap Wave 7-3:`SummaryPaneKind::EnvironmentManagement` arm 随 variant 物理删。
        | SummaryPaneKind::Other => {
            let (icon, icon_color) = summary_pane_kind_icon(kind, appearance);
            (
                icon.to_warpui_icon(icon_color).finish(),
                internal_colors::fg_overlay_2(theme).into(),
            )
        }
    };
    Container::new(
        ConstrainedBox::new(icon_element)
            .with_width(icon_size)
            .with_height(icon_size)
            .finish(),
    )
    .with_uniform_padding(padding)
    .with_background(background)
    .with_corner_radius(CornerRadius::with_all(Radius::Pixels(
        (icon_size + padding * 2.) / 2.,
    )))
    .finish()
}

pub(super) fn summary_pane_kind_icon(
    kind: SummaryPaneKind,
    appearance: &Appearance,
) -> (WarpIcon, WarpThemeFill) {
    let theme = appearance.theme();
    let main_text = theme.main_text_color(theme.background());
    let sub_text = theme.sub_text_color(theme.background());
    match kind {
        SummaryPaneKind::Terminal => (WarpIcon::Terminal, main_text),
        SummaryPaneKind::OzAgent { is_ambient } => (
            if is_ambient {
                WarpIcon::OzCloud
            } else {
                WarpIcon::Oz
            },
            main_text,
        ),
        SummaryPaneKind::CLIAgent { agent } => (
            agent.icon().unwrap_or(WarpIcon::Terminal),
            WarpThemeFill::Solid(agent.brand_icon_color()),
        ),
        SummaryPaneKind::Code { .. } => (WarpIcon::Code2, sub_text),
        SummaryPaneKind::CodeDiff => (WarpIcon::Diff, sub_text),
        SummaryPaneKind::File => (WarpIcon::File, sub_text),
        SummaryPaneKind::Settings => (WarpIcon::Gear, main_text),
        // Zap Wave 7-3:`SummaryPaneKind::EnvironmentManagement` arm 随 variant 物理删。
        SummaryPaneKind::Other => (WarpIcon::File, sub_text),
    }
}

pub(super) fn render_summary_branch_line(
    entry: &VerticalTabsSummaryBranchEntry,
    appearance: &Appearance,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    let sub_text_color = theme.sub_text_color(theme.background());
    let mut row = Flex::row()
        .with_main_axis_size(MainAxisSize::Max)
        .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
        .with_cross_axis_alignment(CrossAxisAlignment::Center)
        .with_child(
            Shrinkable::new(
                1.,
                render_git_branch_text(&entry.branch_name, sub_text_color, 10., appearance),
            )
            .finish(),
        );

    let mut right_badges = Flex::row()
        .with_cross_axis_alignment(CrossAxisAlignment::Center)
        .with_spacing(4.);
    let mut has_right_badges = false;
    if let Some(diff_stats) = &entry.diff_stats {
        right_badges.add_child(render_passive_terminal_diff_stats_badge(
            diff_stats, appearance,
        ));
        has_right_badges = true;
    }
    if let Some(pull_request_label) = &entry.pull_request_label {
        right_badges.add_child(render_passive_terminal_pull_request_badge(
            pull_request_label,
            appearance,
        ));
        has_right_badges = true;
    }
    if has_right_badges {
        row.add_child(
            Container::new(right_badges.finish())
                .with_padding_left(4.)
                .finish(),
        );
    }

    ConstrainedBox::new(row.finish())
        .with_height(METADATA_ROW_HEIGHT)
        .finish()
}
