//! The detail card shown when hovering a row.

use super::*;

pub(super) const DETAIL_SIDECAR_SECTION_PADDING: f32 = 12.;

pub(super) const DETAIL_SIDECAR_SECTION_GAP: f32 = 4.;

pub(super) const DETAIL_SIDECAR_DEFAULT_WIDTH: f32 = 320.;

pub(super) const DETAIL_SIDECAR_MIN_WIDTH: f32 = 240.;

pub(super) const DETAIL_SIDECAR_CORNER_RADIUS: f32 = 4.;

pub(in crate::workspace::view) const VERTICAL_TABS_DETAIL_SIDECAR_POSITION_ID: &str =
    "vertical_tabs:detail_sidecar";

pub(super) fn supports_vertical_tabs_detail_sidecar(typed: &TypedPane<'_>) -> bool {
    typed.supports_vertical_tabs_detail_sidecar()
}

pub(super) fn detail_target_for_hovered_row(
    pane_group_id: EntityId,
    pane_id: PaneId,
    granularity: VerticalTabsDisplayGranularity,
) -> VerticalTabsDetailTarget {
    match granularity {
        VerticalTabsDisplayGranularity::Panes => VerticalTabsDetailTarget::Pane {
            pane_group_id,
            pane_id,
        },
        VerticalTabsDisplayGranularity::Tabs => VerticalTabsDetailTarget::Tab {
            pane_group_id,
            source_pane_id: pane_id,
        },
    }
}

pub(super) fn detail_target_kind(target: VerticalTabsDetailTarget) -> VerticalTabsDetailTargetKind {
    match target {
        VerticalTabsDetailTarget::Pane { .. } => VerticalTabsDetailTargetKind::Pane,
        VerticalTabsDetailTarget::Tab { .. } => VerticalTabsDetailTargetKind::Tab,
    }
}

/// Returns whether the current pointer geometry still justifies keeping the vertical-tabs detail
/// sidecar visible, independent of potentially stale element-local hover state.
pub(super) fn should_keep_detail_sidecar_visible_for_mouse_position(
    position: Vector2F,
    row_rect: Option<RectF>,
    sidecar_rect: Option<RectF>,
    safe_triangle: &mut SafeTriangle,
) -> bool {
    safe_triangle.set_target_rect(sidecar_rect);

    if row_rect.is_some_and(|rect| rect.contains_point(position)) {
        safe_triangle.update_position(position);
        return true;
    }

    let Some(sidecar_rect) = sidecar_rect else {
        safe_triangle.update_position(position);
        return true;
    };

    if sidecar_rect.contains_point(position) {
        safe_triangle.update_position(position);
        return true;
    }

    let suppress_hover = safe_triangle.should_suppress_hover(position);
    safe_triangle.update_position(position);
    suppress_hover
}

pub(super) fn visible_pane_ids_for_detail_target<F>(
    visible_pane_ids: &[PaneId],
    source_pane_id: PaneId,
    target_kind: VerticalTabsDetailTargetKind,
    mut is_supported: F,
) -> Option<Vec<PaneId>>
where
    F: FnMut(PaneId) -> bool,
{
    if !visible_pane_ids.contains(&source_pane_id) {
        return None;
    }

    match target_kind {
        VerticalTabsDetailTargetKind::Pane => {
            is_supported(source_pane_id).then_some(vec![source_pane_id])
        }
        VerticalTabsDetailTargetKind::Tab => visible_pane_ids
            .iter()
            .copied()
            .all(&mut is_supported)
            .then(|| visible_pane_ids.to_vec()),
    }
}

pub(super) fn pane_ids_for_detail_target(
    pane_group: &PaneGroup,
    target: VerticalTabsDetailTarget,
    app: &AppContext,
) -> Option<Vec<PaneId>> {
    let visible_pane_ids = pane_group.visible_pane_ids();
    visible_pane_ids_for_detail_target(
        &visible_pane_ids,
        target.source_pane_id(),
        detail_target_kind(target),
        |pane_id| {
            pane_group
                .pane_by_id(pane_id)
                .map(|_| {
                    supports_vertical_tabs_detail_sidecar(
                        &pane_group.resolve_pane_type(pane_id, app),
                    )
                })
                .unwrap_or(false)
        },
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum VerticalTabsDetailTarget {
    Pane {
        pane_group_id: EntityId,
        pane_id: PaneId,
    },
    Tab {
        pane_group_id: EntityId,
        source_pane_id: PaneId,
    },
}

impl VerticalTabsDetailTarget {
    pub(super) fn pane_group_id(&self) -> EntityId {
        match self {
            Self::Pane { pane_group_id, .. } | Self::Tab { pane_group_id, .. } => *pane_group_id,
        }
    }

    pub(super) fn source_pane_id(&self) -> PaneId {
        match self {
            Self::Pane { pane_id, .. } => *pane_id,
            Self::Tab { source_pane_id, .. } => *source_pane_id,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum VerticalTabsDetailTargetKind {
    Pane,
    Tab,
}

pub(super) struct VerticalTabsDetailOverlayState {
    pub(super) active_target: Option<VerticalTabsDetailTarget>,
    pub(super) safe_triangle: SafeTriangle,
}

impl Default for VerticalTabsDetailOverlayState {
    fn default() -> Self {
        Self {
            active_target: None,
            safe_triangle: SafeTriangle::new(),
        }
    }
}

#[derive(Clone)]
pub(in crate::workspace::view) struct VerticalTabsDetailHoverState {
    pub(super) overlay_state: Arc<Mutex<VerticalTabsDetailOverlayState>>,
    pub(super) sidecar_mouse_state: MouseStateHandle,
    pub(super) window_id: WindowId,
}

impl VerticalTabsDetailHoverState {
    pub(in crate::workspace::view) fn reconcile_visibility_for_mouse_position(
        &self,
        position: Vector2F,
        app: &AppContext,
    ) -> bool {
        let mut overlay_state = self
            .overlay_state
            .lock()
            .expect("vertical tabs detail overlay lock poisoned");
        let Some(active_target) = overlay_state.active_target else {
            return false;
        };

        let row_rect = app.element_position_by_id_at_last_frame(
            self.window_id,
            vtab_pane_row_position_id(
                active_target.pane_group_id(),
                active_target.source_pane_id(),
            ),
        );
        let sidecar_rect = app.element_position_by_id_at_last_frame(
            self.window_id,
            VERTICAL_TABS_DETAIL_SIDECAR_POSITION_ID,
        );
        if should_keep_detail_sidecar_visible_for_mouse_position(
            position,
            row_rect,
            sidecar_rect,
            &mut overlay_state.safe_triangle,
        ) {
            return false;
        }

        overlay_state.active_target = None;
        overlay_state.safe_triangle.set_target_rect(None);
        drop(overlay_state);

        if let Ok(mut mouse_state) = self.sidecar_mouse_state.lock() {
            mouse_state.reset_interaction_state();
        }

        true
    }
}

pub(super) fn render_detail_kind_badge_icon(
    props: &PaneProps<'_>,
    appearance: &Appearance,
    app: &AppContext,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    let sub_text = theme.sub_text_color(theme.background());
    let disabled_text = detail_sidecar_text_colors(theme).disabled;
    match &props.typed {
        TypedPane::Terminal(terminal_pane) => {
            let terminal_view = terminal_pane.terminal_view(app);
            let terminal_view = terminal_view.as_ref(app);
            let cli_agent_session = CLIAgentSessionsModel::as_ref(app).session(terminal_view.id());
            if let Some(session) = cli_agent_session {
                let color = session
                    .agent
                    .brand_color()
                    .map(WarpThemeFill::Solid)
                    .unwrap_or_else(|| theme.accent());
                return render_cli_agent_logo(session.agent, color, disabled_text);
            }

            let icon = WarpIcon::Terminal;
            let color = match icon {
                WarpIcon::Oz | WarpIcon::OzCloud => oz_icon_fill(theme),
                WarpIcon::Terminal => disabled_text,
                _ => sub_text,
            };
            icon.to_warpui_icon(color).finish()
        }
        TypedPane::Code(_) => icon_from_file_path(&props.title, appearance)
            .unwrap_or_else(|| WarpIcon::Code2.to_warpui_icon(sub_text).finish()),
        typed => typed.icon().to_warpui_icon(sub_text).finish(),
    }
}

pub(super) fn detail_sidecar_offset_and_max_height(
    anchor_position_id: &str,
    side: super::super::PanelPosition,
    window_id: WindowId,
    app: &AppContext,
) -> (
    pathfinder_geometry::vector::Vector2F,
    f32,
    f32,
    PositionedElementOffsetBounds,
    PositionedElementAnchor,
    ChildAnchor,
) {
    const DETAIL_SIDECAR_MAX_HEIGHT: f32 = 420.;
    const DETAIL_SIDECAR_HORIZONTAL_GAP: f32 = 12.;
    const DETAIL_SIDECAR_WINDOW_MARGIN: f32 = 16.;

    // When the panel is on the left, the sidecar opens to the right and vice versa.
    let (top_anchors, bottom_anchors, gap_x) = match side {
        super::super::PanelPosition::Left => (
            (PositionedElementAnchor::TopRight, ChildAnchor::TopLeft),
            (
                PositionedElementAnchor::BottomRight,
                ChildAnchor::BottomLeft,
            ),
            DETAIL_SIDECAR_HORIZONTAL_GAP,
        ),
        super::super::PanelPosition::Right => (
            (PositionedElementAnchor::TopLeft, ChildAnchor::TopRight),
            (
                PositionedElementAnchor::BottomLeft,
                ChildAnchor::BottomRight,
            ),
            -DETAIL_SIDECAR_HORIZONTAL_GAP,
        ),
    };

    let Some(window) = app.windows().platform_window(window_id) else {
        return (
            vec2f(gap_x, 0.),
            DETAIL_SIDECAR_MAX_HEIGHT,
            DETAIL_SIDECAR_DEFAULT_WIDTH,
            PositionedElementOffsetBounds::WindowBySize,
            top_anchors.0,
            top_anchors.1,
        );
    };
    let max_height = (window.size().y() - DETAIL_SIDECAR_WINDOW_MARGIN * 2.)
        .clamp(0., DETAIL_SIDECAR_MAX_HEIGHT);
    let previous_sidecar_height = app
        .element_position_by_id_at_last_frame(window_id, VERTICAL_TABS_DETAIL_SIDECAR_POSITION_ID)
        .map(|sidecar_rect| sidecar_rect.height())
        .unwrap_or(max_height)
        .min(max_height);

    let Some(anchor_rect) = app.element_position_by_id_at_last_frame(window_id, anchor_position_id)
    else {
        return (
            vec2f(gap_x, 0.),
            max_height,
            DETAIL_SIDECAR_DEFAULT_WIDTH,
            PositionedElementOffsetBounds::WindowBySize,
            top_anchors.0,
            top_anchors.1,
        );
    };
    let window_width = window.size().x();
    let available_width =
        (window_width - anchor_rect.max_x() - DETAIL_SIDECAR_HORIZONTAL_GAP).max(0.);
    let (width, positioned_bounds) = detail_sidecar_width_and_bounds(available_width);

    let window_bottom = window.size().y() - DETAIL_SIDECAR_WINDOW_MARGIN;
    let should_anchor_to_bottom = anchor_rect.min_y() + previous_sidecar_height > window_bottom;

    if should_anchor_to_bottom {
        let min_bottom = DETAIL_SIDECAR_WINDOW_MARGIN + previous_sidecar_height;
        let offset_y = (min_bottom - anchor_rect.max_y()).max(0.);
        (
            vec2f(gap_x, offset_y),
            max_height,
            width,
            positioned_bounds,
            bottom_anchors.0,
            bottom_anchors.1,
        )
    } else {
        let offset_y = (DETAIL_SIDECAR_WINDOW_MARGIN - anchor_rect.min_y()).max(0.);
        (
            vec2f(gap_x, offset_y),
            max_height,
            width,
            positioned_bounds,
            top_anchors.0,
            top_anchors.1,
        )
    }
}

pub(super) fn detail_sidecar_width_and_bounds(
    available_width: f32,
) -> (f32, PositionedElementOffsetBounds) {
    if available_width >= DETAIL_SIDECAR_DEFAULT_WIDTH {
        (
            DETAIL_SIDECAR_DEFAULT_WIDTH,
            PositionedElementOffsetBounds::WindowBySize,
        )
    } else if available_width >= DETAIL_SIDECAR_MIN_WIDTH {
        (available_width, PositionedElementOffsetBounds::WindowBySize)
    } else {
        (
            DETAIL_SIDECAR_MIN_WIDTH,
            PositionedElementOffsetBounds::Unbounded,
        )
    }
}

pub(super) struct DetailSidecarTextColors {
    pub(super) main: WarpThemeFill,
    pub(super) sub: WarpThemeFill,
    pub(super) disabled: WarpThemeFill,
}

pub(super) fn detail_sidecar_background(theme: &WarpTheme) -> ColorU {
    theme
        .background()
        .blend(&internal_colors::fg_overlay_2(theme))
        .into_solid()
}

pub(super) fn detail_sidecar_border_fill(theme: &WarpTheme) -> ThemeFill {
    theme
        .background()
        .blend(&internal_colors::fg_overlay_4(theme))
}

pub(super) fn detail_sidecar_text_colors(theme: &WarpTheme) -> DetailSidecarTextColors {
    let bg = ThemeFill::Solid(detail_sidecar_background(theme));
    DetailSidecarTextColors {
        main: theme.main_text_color(bg),
        sub: theme.sub_text_color(bg),
        disabled: theme.disabled_text_color(bg),
    }
}

pub(super) fn render_detail_badge(
    label: impl Into<String>,
    icon: Option<Box<dyn Element>>,
    background: Option<ThemeFill>,
    text_color: WarpThemeFill,
    appearance: &Appearance,
) -> Box<dyn Element> {
    let mut content = Flex::row()
        .with_main_axis_size(MainAxisSize::Min)
        .with_cross_axis_alignment(CrossAxisAlignment::Center)
        .with_spacing(4.);
    if let Some(icon) = icon {
        content.add_child(
            ConstrainedBox::new(icon)
                .with_width(12.)
                .with_height(12.)
                .finish(),
        );
    }
    content.add_child(
        Text::new_inline(label.into(), appearance.ui_font_family(), 10.)
            .with_color(text_color.into())
            .finish(),
    );

    let mut badge = Container::new(content.finish())
        .with_corner_radius(CornerRadius::with_all(Radius::Pixels(3.)));
    if let Some(background) = background {
        badge = badge
            .with_padding(Padding::uniform(2.).with_left(6.).with_right(6.))
            .with_background(background);
    }
    badge.finish()
}

pub(super) fn render_detail_wrapping_text(
    text: impl Into<String>,
    font_size: f32,
    color: WarpThemeFill,
    style: Option<Properties>,
    appearance: &Appearance,
) -> Box<dyn Element> {
    let mut text = Text::new(text.into(), appearance.ui_font_family(), font_size)
        .soft_wrap(true)
        .with_color(color.into());
    if let Some(style) = style {
        text = text.with_style(style);
    }
    text.finish()
}

pub(super) fn render_terminal_detail_primary_line(
    primary_line: &TerminalPrimaryLineData,
    color: WarpThemeFill,
    appearance: &Appearance,
) -> Box<dyn Element> {
    let font_family = match primary_line {
        TerminalPrimaryLineData::StatusText { .. } => appearance.ui_font_family(),
        TerminalPrimaryLineData::Text { font, .. } => match font {
            TerminalPrimaryLineFont::Ui => appearance.ui_font_family(),
            TerminalPrimaryLineFont::Monospace => appearance.monospace_font_family(),
        },
    };

    Text::new(primary_line.text().to_string(), font_family, 12.)
        .soft_wrap(true)
        .with_color(color.into())
        .finish()
}

pub(super) fn detail_pane_props<'a>(
    state: &VerticalTabsPanelState,
    workspace: &Workspace,
    pane_group: &'a PaneGroup,
    pane_group_id: EntityId,
    pane_id: PaneId,
    app: &AppContext,
) -> Option<PaneProps<'a>> {
    let badge_mouse_states = state
        .detail_pane_badge_mouse_states
        .borrow_mut()
        .entry(pane_id)
        .or_default()
        .clone();
    PaneProps::new(
        pane_group,
        pane_id,
        pane_group_id,
        false,
        PaneRowState {
            mouse_state: MouseStateHandle::default(),
            title_mouse_state: None,
            pane_color: None,
            badge_mouse_states,
        },
        state.detail_hover_state(workspace.window_id),
        *TabSettings::as_ref(app)
            .vertical_tabs_display_granularity
            .value(),
        false,
        None,
        None,
        None,
        false,
        None,
        false,
        None,
        app,
    )
}

pub(super) fn render_terminal_detail_section(
    props: &PaneProps<'_>,
    terminal_view: &TerminalView,
    appearance: &Appearance,
    app: &AppContext,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    let text_colors = detail_sidecar_text_colors(theme);
    let working_directory = terminal_view.display_working_directory(app);
    let git_branch = terminal_view.current_git_branch(app);
    let agent_text = terminal_agent_text(terminal_view, app);
    let (conversation_display_title, cli_agent_title) =
        preferred_agent_tab_titles(&agent_text, agent_tab_text_preference(app));
    let kind_label = terminal_kind_badge_label(agent_text.is_oz_agent, agent_text.cli_agent);

    let title_text = terminal_view.terminal_title_from_shell();
    let primary_line = terminal_primary_line_data(
        terminal_view.is_long_running_and_user_controlled(),
        conversation_display_title,
        cli_agent_title,
        title_text.as_str(),
        working_directory.as_deref().unwrap_or(title_text.as_str()),
        terminal_title_fallback_font(&agent_text),
        terminal_view.last_completed_command_text(),
    );

    let mut section = Flex::column()
        .with_cross_axis_alignment(CrossAxisAlignment::Start)
        .with_spacing(DETAIL_SIDECAR_SECTION_GAP);

    if let Some(working_directory) = working_directory.filter(|wd| !wd.trim().is_empty()) {
        section.add_child(render_detail_wrapping_text(
            working_directory,
            12.,
            text_colors.main,
            None,
            appearance,
        ));
    }
    if let Some(branch) = git_branch.filter(|branch| !branch.trim().is_empty()) {
        section.add_child(render_git_branch_text(
            &branch,
            text_colors.main,
            12.,
            appearance,
        ));
    }
    section.add_child(render_terminal_detail_primary_line(
        &primary_line,
        text_colors.sub,
        appearance,
    ));

    let mut metadata_row = Flex::row()
        .with_main_axis_size(MainAxisSize::Max)
        .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
        .with_cross_axis_alignment(CrossAxisAlignment::Center);
    metadata_row.add_child(render_detail_badge(
        kind_label,
        Some(render_detail_kind_badge_icon(props, appearance, app)),
        None,
        text_colors.disabled,
        appearance,
    ));

    let mut right_badges = Flex::row()
        .with_cross_axis_alignment(CrossAxisAlignment::Center)
        .with_spacing(4.);
    let mut has_right_badges = false;
    if let Some(git_line_changes) = terminal_view.current_diff_line_changes(app) {
        right_badges.add_child(render_terminal_diff_stats_badge(
            &git_line_changes,
            props.pane_group_id,
            props.pane_id,
            VerticalTabsChipEntrypoint::DetailsSidecar,
            props.badge_mouse_states.diff_stats.clone(),
            appearance,
        ));
        has_right_badges = true;
    }
    if let Some(pull_request_url) = terminal_view.current_pull_request_url(app) {
        right_badges.add_child(render_terminal_pull_request_badge(
            terminal_pull_request_badge_label(&pull_request_url),
            pull_request_url,
            VerticalTabsChipEntrypoint::DetailsSidecar,
            props.badge_mouse_states.pull_request.clone(),
            appearance,
        ));
        has_right_badges = true;
    }
    if has_right_badges {
        metadata_row.add_child(right_badges.finish());
    }
    section.add_child(metadata_row.finish());

    Container::new(section.finish())
        .with_padding(Padding::uniform(DETAIL_SIDECAR_SECTION_PADDING))
        .finish()
}

pub(super) fn render_code_detail_section(
    props: &PaneProps<'_>,
    appearance: &Appearance,
    app: &AppContext,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    let text_colors = detail_sidecar_text_colors(theme);
    let TypedPane::Code(code_pane) = &props.typed else {
        return Empty::new().finish();
    };
    let code_view = code_pane.file_view(app);
    let code_view = code_view.as_ref(app);
    let extra_open_tabs = code_view.tab_count().saturating_sub(1);

    let mut section = Flex::column()
        .with_cross_axis_alignment(CrossAxisAlignment::Start)
        .with_spacing(DETAIL_SIDECAR_SECTION_GAP);
    section.add_child(render_detail_wrapping_text(
        props.title.clone(),
        12.,
        text_colors.main,
        None,
        appearance,
    ));

    if !props.subtitle.trim().is_empty() {
        section.add_child(render_detail_wrapping_text(
            props.subtitle.clone(),
            12.,
            text_colors.sub,
            None,
            appearance,
        ));
    }

    if extra_open_tabs > 0 {
        section.add_child(render_detail_wrapping_text(
            format!("and {extra_open_tabs} more"),
            12.,
            text_colors.sub,
            None,
            appearance,
        ));
    }

    if let Some(language_name) = code_detail_kind_label(&props.title) {
        let mut metadata_row = Flex::row()
            .with_main_axis_size(MainAxisSize::Max)
            .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .with_cross_axis_alignment(CrossAxisAlignment::Center);
        metadata_row.add_child(render_detail_badge(
            language_name,
            Some(render_detail_kind_badge_icon(props, appearance, app)),
            None,
            text_colors.disabled,
            appearance,
        ));
        if let Some(badge) = props.typed.badge(app) {
            metadata_row.add_child(render_detail_badge(
                badge,
                None,
                Some(internal_colors::fg_overlay_1(theme)),
                text_colors.sub,
                appearance,
            ));
        }
        section.add_child(metadata_row.finish());
    }

    Container::new(section.finish())
        .with_padding(Padding::uniform(DETAIL_SIDECAR_SECTION_PADDING))
        .finish()
}

pub(super) fn code_detail_kind_label(file_name: &str) -> Option<String> {
    language_by_filename(Path::new(file_name)).map(|language| language.display_name().to_string())
}

pub(super) fn render_detail_section(
    props: &PaneProps<'_>,
    appearance: &Appearance,
    app: &AppContext,
) -> Box<dyn Element> {
    match &props.typed {
        TypedPane::Terminal(terminal_pane) => render_terminal_detail_section(
            props,
            terminal_pane.terminal_view(app).as_ref(app),
            appearance,
            app,
        ),
        TypedPane::Code(_) => render_code_detail_section(props, appearance, app),
        TypedPane::CodeDiff
        | TypedPane::File
        | TypedPane::Settings
        // Zap Wave 7-3:`TypedPane::EnvironmentManagement` arm 随 variant 物理删。
        | TypedPane::Other => Empty::new().finish(),
    }
}

pub(in crate::workspace::view) struct DetailSidecarOverlay {
    pub(in crate::workspace::view) anchor_position_id: String,
    pub(in crate::workspace::view) offset: pathfinder_geometry::vector::Vector2F,
    pub(in crate::workspace::view) bounds: PositionedElementOffsetBounds,
    pub(in crate::workspace::view) parent_anchor: PositionedElementAnchor,
    pub(in crate::workspace::view) child_anchor: ChildAnchor,
    pub(in crate::workspace::view) sidecar: Box<dyn Element>,
}

pub(in crate::workspace::view) fn render_detail_sidecar(
    state: &VerticalTabsPanelState,
    workspace: &Workspace,
    side: super::super::PanelPosition,
    app: &AppContext,
) -> Option<DetailSidecarOverlay> {
    if !*TabSettings::as_ref(app)
        .vertical_tabs_show_details_on_hover
        .value()
    {
        state.clear_detail_sidecar();
        return None;
    }
    let active_target = state
        .detail_overlay_state
        .lock()
        .ok()
        .and_then(|overlay_state| overlay_state.active_target)?;
    let Some(tab) = workspace
        .tabs
        .iter()
        .find(|tab| tab.pane_group.id() == active_target.pane_group_id())
    else {
        state.clear_detail_sidecar();
        return None;
    };
    let context_menu_open_for_tab = workspace
        .tabs
        .iter()
        .position(|tab| tab.pane_group.id() == active_target.pane_group_id())
        .and_then(|tab_index| {
            workspace
                .show_tab_right_click_menu
                .map(|(open_tab_index, _)| open_tab_index == tab_index)
        })
        .unwrap_or(false);
    if context_menu_open_for_tab {
        state.clear_detail_sidecar();
        return None;
    }
    let pane_group = tab.pane_group.as_ref(app);
    let Some(pane_ids) = pane_ids_for_detail_target(pane_group, active_target, app) else {
        state.clear_detail_sidecar();
        return None;
    };
    if pane_ids.is_empty() {
        state.clear_detail_sidecar();
        return None;
    }

    let appearance = Appearance::as_ref(app);
    let theme = appearance.theme();
    let sidecar_background = detail_sidecar_background(theme);
    let anchor_position_id = vtab_pane_row_position_id(
        active_target.pane_group_id(),
        active_target.source_pane_id(),
    );
    let (offset, max_height, width, bounds, parent_anchor, child_anchor) =
        detail_sidecar_offset_and_max_height(&anchor_position_id, side, workspace.window_id, app);
    let source_row_mouse_state = state
        .pane_row_mouse_states
        .borrow()
        .get(&active_target.source_pane_id())
        .cloned();
    let detail_overlay_state = state.detail_overlay_state.clone();
    let window_id = workspace.window_id;

    let mut sections = Flex::column().with_cross_axis_alignment(CrossAxisAlignment::Stretch);
    for (index, pane_id) in pane_ids.iter().enumerate() {
        let Some(props) = detail_pane_props(
            state,
            workspace,
            pane_group,
            active_target.pane_group_id(),
            *pane_id,
            app,
        ) else {
            state.clear_detail_sidecar();
            return None;
        };
        if index > 0 {
            sections.add_child(
                ConstrainedBox::new(
                    Container::new(Empty::new().finish())
                        .with_background(detail_sidecar_border_fill(theme))
                        .finish(),
                )
                .with_height(1.)
                .finish(),
            );
        }
        sections.add_child(render_detail_section(&props, appearance, app));
    }

    let scrollable = ConstrainedBox::new(
        ClippedScrollable::vertical(
            state.detail_scroll_state.clone(),
            sections.finish(),
            ScrollbarWidth::Auto,
            theme.nonactive_ui_detail().into(),
            theme.active_ui_detail().into(),
            ElementFill::None,
        )
        .with_overlayed_scrollbar()
        .finish(),
    )
    .with_max_height(max_height)
    .finish();

    let sidecar = Hoverable::new(state.detail_sidecar_mouse_state.clone(), move |_| {
        SavePosition::new(
            Container::new(scrollable)
                .with_background(sidecar_background)
                .with_border(Border::all(1.).with_border_fill(detail_sidecar_border_fill(theme)))
                .with_corner_radius(CornerRadius::with_all(Radius::Pixels(
                    DETAIL_SIDECAR_CORNER_RADIUS,
                )))
                .with_drop_shadow(DropShadow::default())
                .finish(),
            VERTICAL_TABS_DETAIL_SIDECAR_POSITION_ID,
        )
        .finish()
    })
    .on_hover(move |is_hovered, ctx, app, position| {
        let mut overlay_state = detail_overlay_state
            .lock()
            .expect("vertical tabs detail overlay lock poisoned");
        overlay_state
            .safe_triangle
            .set_target_rect(app.element_position_by_id_at_last_frame(
                window_id,
                VERTICAL_TABS_DETAIL_SIDECAR_POSITION_ID,
            ));
        overlay_state.safe_triangle.update_position(position);

        if !is_hovered {
            let row_hovered = source_row_mouse_state.as_ref().is_some_and(|mouse_state| {
                mouse_state
                    .lock()
                    .expect("vertical tabs source row hover lock poisoned")
                    .is_mouse_over_element()
            });
            if !row_hovered && overlay_state.active_target == Some(active_target) {
                overlay_state.active_target = None;
                overlay_state.safe_triangle.set_target_rect(None);
                ctx.notify();
            }
        }
    })
    .finish();

    Some(DetailSidecarOverlay {
        anchor_position_id,
        offset,
        bounds,
        parent_anchor,
        child_anchor,
        sidecar: ConstrainedBox::new(sidecar).with_width(width).finish(),
    })
}
