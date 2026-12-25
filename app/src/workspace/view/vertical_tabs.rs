pub mod telemetry;

mod detail_sidecar;
mod groups;
mod search;
mod settings_popup;
mod summary;
mod terminal_row;

use crate::code::editor::{add_color, remove_color};
use crate::code::icon_from_file_path;
use crate::safe_triangle::SafeTriangle;
use crate::send_telemetry_from_app_ctx;
use crate::terminal::cli_agent_sessions::CLIAgentSessionsModel;
use crate::terminal::view::TerminalViewState;
use crate::terminal::CLIAgent;
use crate::ui_components::icon_with_status::{
    render_cli_agent_logo, render_icon_with_status, IconWithStatusSizing, IconWithStatusVariant,
};
use crate::workspace::view::vertical_tabs::telemetry::{
    VerticalTabsChipEntrypoint, VerticalTabsTelemetryEvent,
};
use crate::FeatureFlag;
use detail_sidecar::*;
pub(super) use detail_sidecar::{render_detail_sidecar, DetailSidecarOverlay};
pub(super) use groups::render_tab_group_for_drag_ghost;
pub(super) use groups::VERTICAL_TABS_SETTINGS_BUTTON_POSITION_ID;
use groups::*;
use search::*;
pub(super) use settings_popup::render_settings_popup;
use settings_popup::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use summary::*;
use terminal_row::*;

use crate::appearance::Appearance;
use crate::context_chips::display_chip::GitLineChanges;
use crate::context_chips::github_pr_display_text_from_url;
use crate::editor::EditorView;
use crate::pane_group::pane::IPaneType;
use crate::pane_group::TerminalPane;
use crate::pane_group::{CodePane, PaneGroup, PaneId, TabBarHoverIndex};
use crate::tab::{tab_position_id, SelectedTabColor, TabData};
use crate::terminal::session_settings::SessionSettings;
use crate::terminal::TerminalView;
use crate::themes::theme::Fill as ThemeFill;
use crate::ui_components::buttons::combo_inner_button;
use crate::ui_components::icons::Icon as UiIcon;
use crate::util::color::Opacity;
use crate::workspace::action::WorkspaceAction;
use crate::workspace::cross_window_tab_drag::CrossWindowTabDrag;
use crate::workspace::tab_settings::{
    TabSettings, VerticalTabsCompactSubtitle, VerticalTabsDisplayGranularity,
    VerticalTabsPrimaryInfo, VerticalTabsTabItemMode, VerticalTabsViewMode,
};
use crate::workspace::{
    PaneViewLocator, TabBarLocation, TabContextMenuAnchor, VerticalTabsPaneContextMenuTarget,
    VerticalTabsPaneDropTargetData, Workspace,
};
use languages::language_by_filename;

use pathfinder_color::ColorU;
use pathfinder_geometry::rect::RectF;
use pathfinder_geometry::vector::{vec2f, Vector2F};
use settings::Setting as _;
use std::path::{Path, PathBuf};
use warp_core::context_flag::ContextFlag;
use warp_core::ui::color::blend::Blend;
use warp_core::ui::theme::color::internal_colors;
use warp_core::ui::theme::{AnsiColorIdentifier, Fill as WarpThemeFill, WarpTheme};
use warp_core::ui::Icon as WarpIcon;
use warpui::elements::DispatchEventResult;
use warpui::elements::{
    resizable_state_handle, Border, ChildAnchor, Clipped, ClippedScrollStateHandle,
    ClippedScrollable, ConstrainedBox, Container, CornerRadius, CrossAxisAlignment, DragAxis,
    DragBarSide, Draggable, DropShadow, DropTarget, Element, Empty, EventHandler, Expanded,
    Fill as ElementFill, Flex, Hoverable, MainAxisAlignment, MainAxisSize, MouseStateHandle,
    OffsetPositioning, Padding, ParentAnchor, ParentElement, ParentOffsetBounds,
    PositionedElementAnchor, PositionedElementOffsetBounds, Radius, Resizable,
    ResizableStateHandle, SavePosition, ScrollTarget, ScrollToPositionMode, ScrollbarWidth,
    Shrinkable, Stack, Text,
};
use warpui::fonts::{Properties, Weight};
use warpui::platform::Cursor;
use warpui::prelude::Align;
use warpui::text_layout::ClipConfig;
use warpui::ui_components::components::{UiComponent, UiComponentStyles};
use warpui::ui_components::text_input::TextInput;
use warpui::{AppContext, EntityId, SingletonEntity, ViewHandle, WindowId};

const PANEL_WIDTH: f32 = 248.;
const MIN_PANEL_WIDTH: f32 = 200.;
const MAX_PANEL_WIDTH_RATIO: f32 = 0.5;
const TABS_MODE_ITEM_SPACING: f32 = 4.;
const ROW_CORNER_RADIUS: f32 = 4.;
/// Fixed height of the metadata row (line 3 in expanded mode). Matches the passive badge height
/// so the row doesn't resize when badges are toggled.
const METADATA_ROW_HEIGHT: f32 = BADGE_ICON_SIZE + 2.;
const TAB_COLOR_OPACITY: Opacity = 15;
const TAB_COLOR_HOVER_OPACITY: Opacity = 50;

// Circular icon constants
const ICON_WITH_STATUS_GAP: f32 = 8.;

const VERTICAL_TABS_SIZING: IconWithStatusSizing = IconWithStatusSizing {
    icon_size: 16.,
    padding: 4.,
    badge_icon_size: VERTICAL_TABS_STATUS_BADGE_ICON_SIZE,
    badge_padding: VERTICAL_TABS_STATUS_BADGE_PADDING,
    overall_size_override: None,
    badge_offset: VERTICAL_TABS_STATUS_BADGE_OFFSET,
};

const VERTICAL_TABS_AGENT_SIZING: IconWithStatusSizing = IconWithStatusSizing {
    icon_size: 10.,
    padding: 5.,
    badge_icon_size: VERTICAL_TABS_STATUS_BADGE_ICON_SIZE,
    badge_padding: VERTICAL_TABS_STATUS_BADGE_PADDING,
    overall_size_override: Some(24.),
    badge_offset: VERTICAL_TABS_STATUS_BADGE_OFFSET,
};

fn vtab_pane_row_position_id(pane_group_id: EntityId, pane_id: PaneId) -> String {
    format!("vertical_tabs:pane_row:{pane_group_id:?}:{pane_id}")
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TerminalPrimaryLineFont {
    Ui,
    Monospace,
}

fn oz_icon_fill(theme: &WarpTheme) -> WarpThemeFill {
    theme.main_text_color(theme.background())
}

fn render_pane_icon_with_status(
    variant: IconWithStatusVariant,
    theme: &WarpTheme,
) -> Box<dyn Element> {
    let sizing = &VERTICAL_TABS_SIZING;
    render_icon_with_status(variant, sizing, theme)
}

fn pane_row_background(
    pane_color: Option<ThemeFill>,
    is_selected: bool,
    is_hovered: bool,
    is_being_dragged: bool,
    theme: &WarpTheme,
) -> Option<ThemeFill> {
    if let Some(color) = pane_color {
        let opacity = if is_selected || is_hovered {
            TAB_COLOR_HOVER_OPACITY
        } else {
            TAB_COLOR_OPACITY
        };
        Some(color.with_opacity(opacity))
    } else if is_selected {
        Some(internal_colors::fg_overlay_2(theme))
    } else if is_being_dragged || is_hovered {
        Some(internal_colors::fg_overlay_1(theme))
    } else {
        None
    }
}

fn render_pane_row_element(
    props: PaneProps<'_>,
    padding: Padding,
    defer_events_to_children: bool,
    content: Box<dyn Element>,
    theme: &WarpTheme,
) -> Box<dyn Element> {
    let detail_target = supports_vertical_tabs_detail_sidecar(&props.typed).then(|| {
        detail_target_for_hovered_row(
            props.pane_group_id,
            props.pane_id,
            props.display_granularity,
        )
    });
    let row_position_id = vtab_pane_row_position_id(props.pane_group_id, props.pane_id);
    let PaneProps {
        pane_id,
        pane_group_id,
        is_active_tab,
        mouse_state,
        title_mouse_state: _,
        title: _,
        subtitle: _,
        custom_vertical_tabs_title: _,
        display_title_override: _,
        is_focused,
        typed: _,
        is_being_dragged,
        pane_color,
        badge_mouse_states: _,
        detail_hover_state,
        display_granularity: _,
        renamable_tab_index,
        pane_context_menu_tab_index,
        is_tab_being_renamed,
        rename_editor: _,
        is_pane_being_renamed,
        pane_rename_editor: _,
    } = props;
    let is_selected = is_active_tab && is_focused;
    let mut row = Hoverable::new(mouse_state, move |state| {
        let mut container = Container::new(Clipped::new(content).finish())
            .with_padding(padding)
            .with_corner_radius(CornerRadius::with_all(Radius::Pixels(ROW_CORNER_RADIUS)));

        if let Some(background) = pane_row_background(
            pane_color,
            is_selected,
            state.is_hovered(),
            is_being_dragged,
            theme,
        ) {
            container = container.with_background(background);
        }

        container
            .with_border(Border::all(1.).with_border_fill(if is_selected {
                internal_colors::fg_overlay_3(theme).into()
            } else {
                ElementFill::None
            }))
            .finish()
    })
    .on_click(move |ctx, _, _| {
        ctx.dispatch_typed_action(WorkspaceAction::FocusPane(PaneViewLocator {
            pane_group_id,
            pane_id,
        }));
    })
    .on_hover(move |is_hovered, ctx, app, position| {
        let show_details_on_hover = *TabSettings::as_ref(app)
            .vertical_tabs_show_details_on_hover
            .value();
        let mut overlay_state = detail_hover_state
            .overlay_state
            .lock()
            .expect("vertical tabs detail overlay lock poisoned");
        if !show_details_on_hover {
            if overlay_state.active_target.is_some() {
                overlay_state.active_target = None;
                overlay_state.safe_triangle.set_target_rect(None);
                ctx.notify();
            }
            return;
        }
        let sidecar_rect = app.element_position_by_id_at_last_frame(
            detail_hover_state.window_id,
            VERTICAL_TABS_DETAIL_SIDECAR_POSITION_ID,
        );
        let sidecar_hovered = detail_hover_state
            .sidecar_mouse_state
            .lock()
            .expect("detail sidecar hover state lock poisoned")
            .is_mouse_over_element();
        overlay_state.safe_triangle.set_target_rect(sidecar_rect);

        let suppress_hover = overlay_state.safe_triangle.should_suppress_hover(position);
        overlay_state.safe_triangle.update_position(position);

        let mut changed = false;
        if is_hovered {
            if !suppress_hover && overlay_state.active_target != detail_target {
                overlay_state.active_target = detail_target;
                if detail_target.is_none() {
                    overlay_state.safe_triangle.set_target_rect(None);
                }
                changed = true;
            }
        } else if !suppress_hover
            && !sidecar_hovered
            && overlay_state.active_target == detail_target
        {
            overlay_state.active_target = None;
            overlay_state.safe_triangle.set_target_rect(None);
            changed = true;
        }

        if changed {
            ctx.notify();
        }
    })
    .with_skip_synthetic_hover_out()
    .with_cursor(Cursor::PointingHand);

    if let Some(tab_index) = renamable_tab_index.filter(|_| !is_tab_being_renamed) {
        row = row.on_double_click(move |ctx, _, _| {
            ctx.dispatch_typed_action(WorkspaceAction::RenameTab(tab_index));
        });
    }
    let pane_locator = PaneViewLocator {
        pane_group_id,
        pane_id,
    };
    if pane_context_menu_tab_index.is_some() && !is_pane_being_renamed {
        row = row.on_double_click(move |ctx, _, _| {
            ctx.dispatch_typed_action(WorkspaceAction::RenamePane(pane_locator));
        });
    }
    if let Some(tab_index) = pane_context_menu_tab_index {
        row = row.on_right_click(move |ctx, _, position| {
            ctx.dispatch_typed_action(WorkspaceAction::ToggleVerticalTabsPaneContextMenu {
                tab_index,
                target: VerticalTabsPaneContextMenuTarget::ClickedPane(pane_locator),
                position,
            });
        });
    }

    if defer_events_to_children {
        row = row.with_defer_events_to_children();
    }
    SavePosition::new(row.finish(), &row_position_id).finish()
}

pub(super) struct VerticalTabsPanelState {
    scroll_state: ClippedScrollStateHandle,
    resizable_state: ResizableStateHandle,
    group_mouse_states: RefCell<HashMap<EntityId, PaneGroupStateHandles>>,
    pane_row_mouse_states: RefCell<HashMap<PaneId, MouseStateHandle>>,
    pane_title_mouse_states: RefCell<HashMap<PaneId, MouseStateHandle>>,
    pane_badge_mouse_states: RefCell<HashMap<PaneId, PaneRowBadgeMouseStates>>,
    detail_pane_badge_mouse_states: RefCell<HashMap<PaneId, PaneRowBadgeMouseStates>>,
    detail_scroll_state: ClippedScrollStateHandle,
    detail_sidecar_mouse_state: MouseStateHandle,
    detail_overlay_state: Arc<Mutex<VerticalTabsDetailOverlayState>>,
    new_tab_hover_state: MouseStateHandle,
    new_tab_button_state: MouseStateHandle,
    pub(super) search_query: String,
    settings_button_mouse_state: MouseStateHandle,
    panes_segment_mouse_state: MouseStateHandle,
    tabs_segment_mouse_state: MouseStateHandle,
    focused_session_option_mouse_state: MouseStateHandle,
    summary_option_mouse_state: MouseStateHandle,
    compact_segment_mouse_state: MouseStateHandle,
    expanded_segment_mouse_state: MouseStateHandle,
    command_option_mouse_state: MouseStateHandle,
    directory_option_mouse_state: MouseStateHandle,
    branch_option_mouse_state: MouseStateHandle,
    subtitle_option_1_mouse_state: MouseStateHandle,
    subtitle_option_2_mouse_state: MouseStateHandle,
    show_pr_link_mouse_state: MouseStateHandle,
    show_pr_link_info_tooltip_mouse_state: MouseStateHandle,
    show_diff_stats_mouse_state: MouseStateHandle,
    show_details_on_hover_mouse_state: MouseStateHandle,
    pub(super) show_settings_popup: bool,
}

impl Default for VerticalTabsPanelState {
    fn default() -> Self {
        Self {
            scroll_state: ClippedScrollStateHandle::default(),
            resizable_state: resizable_state_handle(PANEL_WIDTH),
            group_mouse_states: RefCell::default(),
            pane_row_mouse_states: RefCell::default(),
            pane_title_mouse_states: RefCell::default(),
            pane_badge_mouse_states: RefCell::default(),
            detail_pane_badge_mouse_states: RefCell::default(),
            detail_scroll_state: ClippedScrollStateHandle::default(),
            detail_sidecar_mouse_state: Default::default(),
            detail_overlay_state: Arc::new(Mutex::new(VerticalTabsDetailOverlayState::default())),
            new_tab_hover_state: Default::default(),
            new_tab_button_state: Default::default(),
            search_query: String::new(),
            settings_button_mouse_state: Default::default(),
            panes_segment_mouse_state: Default::default(),
            tabs_segment_mouse_state: Default::default(),
            focused_session_option_mouse_state: Default::default(),
            summary_option_mouse_state: Default::default(),
            compact_segment_mouse_state: Default::default(),
            expanded_segment_mouse_state: Default::default(),
            command_option_mouse_state: Default::default(),
            directory_option_mouse_state: Default::default(),
            branch_option_mouse_state: Default::default(),
            subtitle_option_1_mouse_state: Default::default(),
            subtitle_option_2_mouse_state: Default::default(),
            show_pr_link_mouse_state: Default::default(),
            show_pr_link_info_tooltip_mouse_state: Default::default(),
            show_diff_stats_mouse_state: Default::default(),
            show_details_on_hover_mouse_state: Default::default(),
            show_settings_popup: false,
        }
    }
}

impl VerticalTabsPanelState {
    /// Returns a lightweight handle bundle for workspace-level visibility reconciliation while the
    /// detail sidecar is active.
    pub(super) fn detail_hover_state(&self, window_id: WindowId) -> VerticalTabsDetailHoverState {
        VerticalTabsDetailHoverState {
            overlay_state: self.detail_overlay_state.clone(),
            sidecar_mouse_state: self.detail_sidecar_mouse_state.clone(),
            window_id,
        }
    }

    pub(super) fn has_active_detail_target(&self) -> bool {
        self.detail_overlay_state
            .lock()
            .map(|overlay_state| overlay_state.active_target.is_some())
            .unwrap_or(false)
    }

    pub(super) fn clear_detail_sidecar(&self) {
        if let Ok(mut overlay_state) = self.detail_overlay_state.lock() {
            overlay_state.active_target = None;
            overlay_state.safe_triangle.set_target_rect(None);
        }
        if let Ok(mut mouse_state) = self.detail_sidecar_mouse_state.lock() {
            mouse_state.reset_interaction_state();
        }
    }

    /// Clears the detail sidecar only if it is currently anchored to a pane row in the given
    /// pane group. Used when a tab (and therefore its pane rows) is about to go away so the
    /// sidecar doesn't try to position itself against a missing anchor on the next render.
    pub(super) fn clear_detail_sidecar_if_for_pane_group(&self, pane_group_id: EntityId) {
        let matches = self
            .detail_overlay_state
            .lock()
            .map(|overlay_state| {
                overlay_state
                    .active_target
                    .is_some_and(|target| target.pane_group_id() == pane_group_id)
            })
            .unwrap_or(false);
        if matches {
            self.clear_detail_sidecar();
        }
    }
}

struct PaneProps<'a> {
    pane_id: PaneId,
    pane_group_id: EntityId,
    is_active_tab: bool,
    mouse_state: MouseStateHandle,
    title_mouse_state: Option<MouseStateHandle>,
    title: String,
    subtitle: String,
    custom_vertical_tabs_title: Option<String>,
    display_title_override: Option<String>,
    is_focused: bool,
    typed: TypedPane<'a>,
    is_being_dragged: bool,
    pane_color: Option<ThemeFill>,
    badge_mouse_states: PaneRowBadgeMouseStates,
    detail_hover_state: VerticalTabsDetailHoverState,
    display_granularity: VerticalTabsDisplayGranularity,
    renamable_tab_index: Option<usize>,
    pane_context_menu_tab_index: Option<usize>,
    is_tab_being_renamed: bool,
    rename_editor: Option<ViewHandle<EditorView>>,
    is_pane_being_renamed: bool,
    pane_rename_editor: Option<ViewHandle<EditorView>>,
}

struct PaneRowState {
    mouse_state: MouseStateHandle,
    title_mouse_state: Option<MouseStateHandle>,
    pane_color: Option<ThemeFill>,
    badge_mouse_states: PaneRowBadgeMouseStates,
}

enum TerminalPrimaryLineData {
    StatusText {
        text: String,
    },
    Text {
        text: String,
        font: TerminalPrimaryLineFont,
    },
}

impl TerminalPrimaryLineData {
    fn text(&self) -> &str {
        match self {
            TerminalPrimaryLineData::StatusText { text, .. }
            | TerminalPrimaryLineData::Text { text, .. } => text,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum VerticalTabsResolvedMode {
    Panes,
    FocusedSession,
    Summary,
}

fn resolve_vertical_tabs_mode(app: &AppContext) -> VerticalTabsResolvedMode {
    let settings = TabSettings::as_ref(app);
    match *settings.vertical_tabs_display_granularity.value() {
        VerticalTabsDisplayGranularity::Panes => VerticalTabsResolvedMode::Panes,
        VerticalTabsDisplayGranularity::Tabs => match *settings.vertical_tabs_tab_item_mode.value()
        {
            VerticalTabsTabItemMode::FocusedSession => VerticalTabsResolvedMode::FocusedSession,
            VerticalTabsTabItemMode::Summary => {
                if FeatureFlag::VerticalTabsSummaryMode.is_enabled() {
                    VerticalTabsResolvedMode::Summary
                } else {
                    VerticalTabsResolvedMode::FocusedSession
                }
            }
        },
    }
}

impl VerticalTabsPanelState {
    pub(super) fn scroll_to_tab(&self, tab_index: usize) {
        self.scroll_state.scroll_to_position(ScrollTarget {
            position_id: tab_position_id(tab_index),
            mode: ScrollToPositionMode::FullyIntoView,
        });
    }

    /// Returns the indices (in original order) of tab groups that have at least
    /// one pane matching the current search query. Returns all indices when the
    /// query is empty.
    pub(super) fn matching_tab_indices(
        &self,
        tabs: &[TabData],
        active_tab_index: usize,
        app: &AppContext,
    ) -> Vec<usize> {
        if self.search_query.is_empty() {
            return (0..tabs.len()).collect();
        }
        let query_lower = self.search_query.to_lowercase();
        let resolved_mode = resolve_vertical_tabs_mode(app);
        let display_granularity = match resolved_mode {
            VerticalTabsResolvedMode::Panes => VerticalTabsDisplayGranularity::Panes,
            VerticalTabsResolvedMode::FocusedSession | VerticalTabsResolvedMode::Summary => {
                VerticalTabsDisplayGranularity::Tabs
            }
        };
        tabs.iter()
            .enumerate()
            .filter(|(tab_index, tab)| {
                let pane_group = tab.pane_group.as_ref(app);
                let visible_pane_ids = pane_group.visible_pane_ids();
                match resolved_mode {
                    VerticalTabsResolvedMode::Summary => {
                        let summary =
                            build_vertical_tabs_summary_data(pane_group, &visible_pane_ids, app);
                        search_fragments_contain_query(
                            &summary_search_text_fragments(
                                &summary,
                                pane_group.custom_title(app).as_deref(),
                            ),
                            &query_lower,
                        )
                    }
                    VerticalTabsResolvedMode::Panes | VerticalTabsResolvedMode::FocusedSession => {
                        pane_ids_for_display_granularity(
                            &visible_pane_ids,
                            pane_group.focused_pane_id(app),
                            display_granularity,
                        )
                        .into_iter()
                        .any(|pane_id| {
                            let title_override = (!uses_outer_group_container(display_granularity))
                                .then(|| pane_group.custom_title(app))
                                .flatten();
                            let ms = MouseStateHandle::default();
                            PaneProps::new(
                                pane_group,
                                pane_id,
                                tab.pane_group.id(),
                                *tab_index == active_tab_index,
                                PaneRowState {
                                    mouse_state: ms,
                                    title_mouse_state: None,
                                    pane_color: None,
                                    badge_mouse_states: PaneRowBadgeMouseStates::default(),
                                },
                                self.detail_hover_state(tab.pane_group.window_id(app)),
                                display_granularity,
                                true,
                                title_override.clone(),
                                None,
                                None,
                                false,
                                None,
                                false,
                                None,
                                app,
                            )
                            .is_some_and(|props| pane_matches_query(&props, &query_lower, app))
                        })
                    }
                }
            })
            .map(|(i, _)| i)
            .collect()
    }
}

const SEARCH_ICON_SIZE: f32 = 12.;
const SEARCH_BAR_HEIGHT: f32 = 24.;
const SPLIT_BUTTON_HEIGHT: f32 = SEARCH_BAR_HEIGHT;
pub(super) const VERTICAL_TABS_ADD_TAB_POSITION_ID: &str = "vertical_tabs_add_tab_button";

pub(super) fn vtab_action_buttons_position_id(tab_index: usize) -> String {
    format!("vtab_action_buttons_{tab_index}")
}
const COMPACT_ICON_SIZE: f32 = 16.;

fn any_workspace_pane_being_dragged(workspace: &Workspace, app: &AppContext) -> bool {
    workspace
        .tabs
        .iter()
        .any(|tab| tab.pane_group.as_ref(app).any_pane_being_dragged(app))
}

fn resolve_icon_with_status_variant(
    typed: &TypedPane<'_>,
    title: &str,
    appearance: &Appearance,
    app: &AppContext,
) -> IconWithStatusVariant {
    let theme = appearance.theme();
    let main_text = theme.main_text_color(theme.background());
    let sub_text = theme.sub_text_color(theme.background());

    match typed {
        TypedPane::Terminal(terminal_pane) => {
            let terminal_view = terminal_pane.terminal_view(app);
            let terminal_view = terminal_view.as_ref(app);
            let cli_agent_session = CLIAgentSessionsModel::as_ref(app).session(terminal_view.id());
            let is_plugin_backed = cli_agent_session.is_some_and(|s| s.listener.is_some());

            if let Some(session) = cli_agent_session
                .filter(|s| s.listener.is_some())
                .filter(|s| !matches!(s.agent, CLIAgent::Unknown))
            {
                IconWithStatusVariant::CLIAgent {
                    agent: session.agent,
                }
            } else if let Some(session) = cli_agent_session
                .filter(|_| !is_plugin_backed)
                .filter(|s| !matches!(s.agent, CLIAgent::Unknown))
            {
                IconWithStatusVariant::CLIAgent {
                    agent: session.agent,
                }
            } else {
                // Plain terminal: use foreground color per design spec
                IconWithStatusVariant::Neutral {
                    icon: WarpIcon::Terminal,
                    icon_color: main_text,
                }
            }
        }
        TypedPane::Code(_) => {
            if let Some(icon_element) = icon_from_file_path(title, appearance) {
                IconWithStatusVariant::NeutralElement { icon_element }
            } else {
                IconWithStatusVariant::Neutral {
                    icon: WarpIcon::Code2,
                    icon_color: sub_text,
                }
            }
        }
        // Settings and environment management use the foreground color per design spec
        // Zap Wave 7-3:`TypedPane::EnvironmentManagement` 随 ambient-agent UI 子系统物理删。
        TypedPane::Settings => IconWithStatusVariant::Neutral {
            icon: typed.icon(),
            icon_color: main_text,
        },
        // Other pane types use sub-text color
        other => IconWithStatusVariant::Neutral {
            icon: other.icon(),
            icon_color: sub_text,
        },
    }
}

fn has_unread_activity(_typed: &TypedPane<'_>, _app: &AppContext) -> bool {
    false
}

const INDICATOR_DOT_SIZE: f32 = 8.;

fn render_title_indicator(theme: &WarpTheme) -> Box<dyn Element> {
    ConstrainedBox::new(
        WarpIcon::CircleFilled
            .to_warpui_icon(theme.accent())
            .finish(),
    )
    .with_width(INDICATOR_DOT_SIZE)
    .with_height(INDICATOR_DOT_SIZE)
    .finish()
}

fn render_pane_row(props: PaneProps<'_>, app: &AppContext) -> Box<dyn Element> {
    let effective_subtitle = props.subtitle.clone();
    let appearance = Appearance::as_ref(app);
    let theme = appearance.theme();
    let font_family = appearance.ui_font_family();

    let icon = render_pane_icon_with_status(
        resolve_icon_with_status_variant(&props.typed, &props.title, appearance, app),
        theme,
    );

    // Top-align the icon when there are multiple lines of content so it sits next to
    // the first line; center it for single-line rows (Settings, Notebook with no subtitle, etc.).
    let icon_alignment =
        if matches!(props.typed, TypedPane::Terminal(_)) || !effective_subtitle.is_empty() {
            CrossAxisAlignment::Start
        } else {
            CrossAxisAlignment::Center
        };

    let text_content = if let TypedPane::Terminal(terminal_pane) = &props.typed {
        render_terminal_row_content(
            &props,
            terminal_pane.terminal_view(app).as_ref(app),
            appearance,
            app,
        )
    } else {
        let has_indicator =
            props.typed.badge(app).is_some() || has_unread_activity(&props.typed, app);
        let mut title_row = Flex::row()
            .with_main_axis_size(MainAxisSize::Max)
            .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .with_cross_axis_alignment(CrossAxisAlignment::Center);
        title_row.add_child(
            Shrinkable::new(
                1.,
                render_pane_title_slot(
                    &props,
                    || {
                        Text::new_inline(props.displayed_title().to_string(), font_family, 12.)
                            .with_clip(ClipConfig::ellipsis())
                            .with_color(theme.main_text_color(theme.background()).into())
                            .finish()
                    },
                    12.,
                    theme.main_text_color(theme.background()),
                    ClipConfig::ellipsis(),
                    appearance,
                    app,
                ),
            )
            .finish(),
        );
        if has_indicator {
            title_row.add_child(
                Container::new(render_title_indicator(theme))
                    .with_margin_left(4.)
                    .finish(),
            );
        }

        let mut content_col = Flex::column()
            .with_main_axis_size(MainAxisSize::Min)
            .with_cross_axis_alignment(CrossAxisAlignment::Start)
            .with_spacing(2.)
            .with_child(title_row.finish());

        if !effective_subtitle.is_empty() {
            let subtitle_clip = if matches!(props.typed, TypedPane::Code(_)) {
                ClipConfig::start()
            } else {
                ClipConfig::ellipsis()
            };
            content_col.add_child(
                Text::new_inline(effective_subtitle, font_family, 12.)
                    .with_clip(subtitle_clip)
                    .with_color(theme.sub_text_color(theme.background()).into())
                    .finish(),
            );
        }

        content_col.finish()
    };

    let content = Flex::row()
        .with_main_axis_size(MainAxisSize::Max)
        .with_cross_axis_alignment(icon_alignment)
        .with_spacing(ICON_WITH_STATUS_GAP)
        .with_child(icon)
        .with_child(Shrinkable::new(1., text_content).finish())
        .finish();

    render_pane_row_element(props, Padding::uniform(8.), true, content, theme)
}

enum TypedPane<'a> {
    Terminal(&'a TerminalPane),
    Code(&'a CodePane),
    CodeDiff,
    File,
    Settings,
    // Zap Wave 7-3:`EnvironmentManagement` variant 随 ambient-agent UI 子系统物理删。
    Other,
}

impl TypedPane<'_> {
    fn summary_pane_kind(&self, title: &str, app: &AppContext) -> SummaryPaneKind {
        match self {
            TypedPane::Terminal(terminal_pane) => {
                let terminal_view = terminal_pane.terminal_view(app);
                let terminal_view = terminal_view.as_ref(app);
                if let Some(session) =
                    CLIAgentSessionsModel::as_ref(app).session(terminal_view.id())
                {
                    return SummaryPaneKind::CLIAgent {
                        agent: session.agent,
                    };
                }
                SummaryPaneKind::Terminal
            }
            TypedPane::Code(_) => SummaryPaneKind::Code {
                title: title.to_string(),
            },
            TypedPane::CodeDiff => SummaryPaneKind::CodeDiff,
            TypedPane::File => SummaryPaneKind::File,
            TypedPane::Settings => SummaryPaneKind::Settings,
            // Zap Wave 7-3:`TypedPane::EnvironmentManagement` arm 随 variant 物理删。
            TypedPane::Other => SummaryPaneKind::Other,
        }
    }

    fn supports_vertical_tabs_detail_sidecar(&self) -> bool {
        matches!(self, TypedPane::Terminal(_) | TypedPane::Code(_))
    }
    fn kind_label(&self) -> String {
        match self {
            TypedPane::Terminal(_) => crate::t!("vertical-tabs-pane-kind-terminal"),
            TypedPane::Code(_) => crate::t!("vertical-tabs-pane-kind-code"),
            TypedPane::CodeDiff => crate::t!("vertical-tabs-pane-kind-code-diff"),
            TypedPane::File => crate::t!("vertical-tabs-pane-kind-file"),
            TypedPane::Settings => crate::t!("settings-title"),
            // Zap Wave 7-3:`TypedPane::EnvironmentManagement` kind_label arm 随 variant
            // 物理删。
            TypedPane::Other => crate::t!("vertical-tabs-pane-kind-other"),
        }
    }

    fn badge(&self, app: &AppContext) -> Option<String> {
        match self {
            TypedPane::Code(code_pane) => code_pane
                .file_view(app)
                .as_ref(app)
                .contains_unsaved_changes(app)
                .then(|| "Unsaved".to_string()),
            TypedPane::Terminal(_)
            | TypedPane::CodeDiff
            | TypedPane::File
            | TypedPane::Settings
            // Zap Wave 7-3:`TypedPane::EnvironmentManagement` arm 随 variant 物理删。
            | TypedPane::Other => None,
        }
    }

    fn icon(&self) -> WarpIcon {
        match self {
            TypedPane::Terminal(_) => WarpIcon::Terminal,
            TypedPane::Code(_) => WarpIcon::Code2,
            TypedPane::CodeDiff => WarpIcon::Diff,
            TypedPane::File => WarpIcon::File,
            TypedPane::Settings => WarpIcon::Gear,
            // Zap Wave 7-3:`TypedPane::EnvironmentManagement` icon arm 随 variant 物理删。
            TypedPane::Other => WarpIcon::File,
        }
    }
}

fn pane_display_title_and_subtitle(
    typed: &TypedPane<'_>,
    title: &str,
    secondary_title: &str,
) -> (String, String) {
    if matches!(typed, TypedPane::Code(_)) && !title.is_empty() {
        let path = Path::new(title);
        let filename = path
            .file_name()
            .map(|file_name| file_name.to_string_lossy().to_string())
            .unwrap_or_else(|| title.to_string());
        let parent_raw = path
            .parent()
            .map(|parent| parent.to_string_lossy().to_string())
            .unwrap_or_default();
        let home_dir = dirs::home_dir();
        let home_str = home_dir.as_ref().and_then(|path| path.to_str());
        let parent = warp_util::path::user_friendly_path(&parent_raw, home_str).to_string();
        (filename, parent)
    } else {
        (
            if title.is_empty() {
                typed.kind_label().to_string()
            } else {
                title.to_string()
            },
            secondary_title.to_string(),
        )
    }
}

impl<'a> PaneProps<'a> {
    #[allow(clippy::too_many_arguments)]
    fn new(
        pane_group: &'a PaneGroup,
        pane_id: PaneId,
        pane_group_id: EntityId,
        is_active_tab: bool,
        pane_row_state: PaneRowState,
        detail_hover_state: VerticalTabsDetailHoverState,
        display_granularity: VerticalTabsDisplayGranularity,
        include_custom_vertical_tabs_title: bool,
        display_title_override: Option<String>,
        renamable_tab_index: Option<usize>,
        pane_context_menu_tab_index: Option<usize>,
        is_tab_being_renamed: bool,
        rename_editor: Option<ViewHandle<EditorView>>,
        is_pane_being_renamed: bool,
        pane_rename_editor: Option<ViewHandle<EditorView>>,
        app: &AppContext,
    ) -> Option<Self> {
        let pane = pane_group.pane_by_id(pane_id)?;

        // When a pane is a temporary replacement (e.g. an expanded code diff),
        // resolve display properties from the original hidden pane so the
        // sidebar row keeps showing the original icon, title, and metadata.
        let display_pane_id = pane_group
            .original_pane_for_replacement(pane_id)
            .unwrap_or(pane_id);
        let display_pane = pane_group.pane_by_id(display_pane_id)?;
        let pane_configuration = display_pane.pane_configuration();
        let pane_configuration = pane_configuration.as_ref(app);
        let typed = pane_group.resolve_pane_type(display_pane_id, app);
        let (display_title, display_subtitle) = pane_display_title_and_subtitle(
            &typed,
            pane_configuration.title().trim(),
            pane_configuration.title_secondary().trim(),
        );

        Some(Self {
            pane_id,
            pane_group_id,
            is_active_tab,
            mouse_state: pane_row_state.mouse_state,
            title_mouse_state: pane_row_state.title_mouse_state,
            title: display_title,
            subtitle: display_subtitle,
            custom_vertical_tabs_title: include_custom_vertical_tabs_title
                .then(|| {
                    pane_configuration
                        .custom_vertical_tabs_title()
                        .map(str::to_owned)
                })
                .flatten(),
            display_title_override,
            is_focused: pane_group.focused_pane_id(app) == pane_id,
            typed,
            is_being_dragged: pane.is_pane_being_dragged(app),
            pane_color: pane_row_state.pane_color,
            badge_mouse_states: pane_row_state.badge_mouse_states,
            detail_hover_state,
            display_granularity,
            renamable_tab_index,
            pane_context_menu_tab_index,
            is_tab_being_renamed,
            rename_editor,
            is_pane_being_renamed,
            pane_rename_editor,
        })
    }

    fn displayed_title(&self) -> &str {
        self.custom_vertical_tabs_title
            .as_deref()
            .or(self.display_title_override.as_deref())
            .unwrap_or(self.title.as_str())
    }

    fn generated_or_tab_title(&self) -> &str {
        self.display_title_override
            .as_deref()
            .unwrap_or(self.title.as_str())
    }

    fn shows_inline_tab_rename_editor(&self) -> bool {
        (self.is_tab_being_renamed && self.rename_editor.is_some())
            || (self.is_pane_being_renamed && self.pane_rename_editor.is_some())
    }

    fn rendered_search_text_fragments(&self, app: &AppContext) -> Vec<String> {
        let generated_fragments = match &self.typed {
            TypedPane::Terminal(terminal_pane) => terminal_pane_search_text_fragments(
                terminal_pane,
                self.display_title_override.as_deref(),
                app,
            ),
            TypedPane::Code(_)
            | TypedPane::CodeDiff
            | TypedPane::File
            | TypedPane::Settings
            // Zap Wave 7-3:`TypedPane::EnvironmentManagement` arm 随 variant 物理删。
            | TypedPane::Other => {
                non_terminal_search_text_fragments(self.generated_or_tab_title(), &self.subtitle)
            }
        };
        pane_search_text_fragments(
            self.custom_vertical_tabs_title.as_deref(),
            generated_fragments,
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AgentTabTextPreference {
    ConversationTitle,
    LatestUserPrompt,
}

fn chip_entrypoint_for_granularity(
    granularity: VerticalTabsDisplayGranularity,
) -> VerticalTabsChipEntrypoint {
    match granularity {
        VerticalTabsDisplayGranularity::Panes => VerticalTabsChipEntrypoint::Pane,
        VerticalTabsDisplayGranularity::Tabs => VerticalTabsChipEntrypoint::Tab,
    }
}

enum MetadataLeftContent {
    GitBranch(Option<String>),
    WorkingDirectory(String),
}

fn render_text_line(
    text: &str,
    text_color: WarpThemeFill,
    clip: ClipConfig,
    appearance: &Appearance,
) -> Box<dyn Element> {
    Text::new_inline(text.to_string(), appearance.ui_font_family(), 12.)
        .with_clip(clip)
        .with_color(text_color.into())
        .finish()
}

fn render_inline_tab_rename_editor(
    rename_editor: &ViewHandle<EditorView>,
    appearance: &Appearance,
    app: &AppContext,
) -> Box<dyn Element> {
    let editor_line_height = rename_editor
        .as_ref(app)
        .line_height(app.font_cache(), appearance);
    TextInput::new(
        rename_editor.clone(),
        UiComponentStyles::default()
            .set_height(editor_line_height)
            .set_background(ElementFill::None)
            .set_border_radius(CornerRadius::with_all(Radius::Pixels(0.)))
            .set_border_width(0.),
    )
    .build()
    .finish()
}

fn render_title_override(
    props: &PaneProps<'_>,
    font_size: f32,
    text_color: WarpThemeFill,
    clip: ClipConfig,
    appearance: &Appearance,
    app: &AppContext,
) -> Option<Box<dyn Element>> {
    if props.is_tab_being_renamed {
        return props
            .rename_editor
            .as_ref()
            .map(|rename_editor| render_inline_tab_rename_editor(rename_editor, appearance, app));
    }
    if props.is_pane_being_renamed {
        return props
            .pane_rename_editor
            .as_ref()
            .map(|rename_editor| render_inline_tab_rename_editor(rename_editor, appearance, app));
    }

    props
        .custom_vertical_tabs_title
        .as_ref()
        .or(props.display_title_override.as_ref())
        .map(|title| {
            Text::new_inline(title.clone(), appearance.ui_font_family(), font_size)
                .with_clip(clip)
                .with_color(text_color.into())
                .finish()
        })
}

fn render_pane_title_slot(
    props: &PaneProps<'_>,
    generated_title: impl FnOnce() -> Box<dyn Element>,
    font_size: f32,
    text_color: WarpThemeFill,
    clip: ClipConfig,
    appearance: &Appearance,
    app: &AppContext,
) -> Box<dyn Element> {
    let title = render_title_override(props, font_size, text_color, clip, appearance, app)
        .unwrap_or_else(generated_title);

    if !matches!(
        props.display_granularity,
        VerticalTabsDisplayGranularity::Panes
    ) || props.shows_inline_tab_rename_editor()
    {
        return title;
    }

    let Some(title_mouse_state) = props.title_mouse_state.clone() else {
        return title;
    };
    let locator = PaneViewLocator {
        pane_group_id: props.pane_group_id,
        pane_id: props.pane_id,
    };
    Hoverable::new(title_mouse_state, move |_| title)
        .on_double_click(move |ctx, _, _| {
            ctx.dispatch_typed_action(WorkspaceAction::RenamePane(locator));
        })
        .with_cursor(Cursor::PointingHand)
        .finish()
}

fn resolve_compact_subtitle(
    primary: VerticalTabsPrimaryInfo,
    subtitle_pref: VerticalTabsCompactSubtitle,
) -> VerticalTabsCompactSubtitle {
    let is_conflict = matches!(
        (primary, subtitle_pref),
        (
            VerticalTabsPrimaryInfo::Command,
            VerticalTabsCompactSubtitle::Command
        ) | (
            VerticalTabsPrimaryInfo::WorkingDirectory,
            VerticalTabsCompactSubtitle::WorkingDirectory
        ) | (
            VerticalTabsPrimaryInfo::Branch,
            VerticalTabsCompactSubtitle::Branch
        )
    );
    if is_conflict {
        default_compact_subtitle(primary)
    } else {
        subtitle_pref
    }
}

fn pane_ids_for_display_granularity(
    visible_pane_ids: &[PaneId],
    focused_pane_id: PaneId,
    granularity: VerticalTabsDisplayGranularity,
) -> Vec<PaneId> {
    match granularity {
        VerticalTabsDisplayGranularity::Panes => visible_pane_ids.to_vec(),
        VerticalTabsDisplayGranularity::Tabs => visible_pane_ids
            .iter()
            .copied()
            .find(|pane_id| *pane_id == focused_pane_id)
            .or_else(|| visible_pane_ids.first().copied())
            .into_iter()
            .collect(),
    }
}

fn render_compact_pane_row(props: PaneProps<'_>, app: &AppContext) -> Box<dyn Element> {
    let effective_subtitle = props.subtitle.clone();
    let appearance = Appearance::as_ref(app);
    let theme = appearance.theme();
    let main_text_color = theme.main_text_color(theme.background());
    let sub_text_color = theme.sub_text_color(theme.background());
    let font_family = appearance.ui_font_family();
    let has_indicator = props.typed.badge(app).is_some() || has_unread_activity(&props.typed, app);

    let icon = render_pane_icon_with_status(
        resolve_icon_with_status_variant(&props.typed, &props.title, appearance, app),
        theme,
    );

    let primary_info = *TabSettings::as_ref(app).vertical_tabs_primary_info.value();
    let compact_subtitle = resolve_compact_subtitle(
        primary_info,
        *TabSettings::as_ref(app)
            .vertical_tabs_compact_subtitle
            .value(),
    );

    // Build title (line 1) based on "Pane title as" and subtitle (line 2) based on
    // "Additional metadata" setting.
    let (title_element, subtitle_element): (Box<dyn Element>, Option<Box<dyn Element>>) =
        if let TypedPane::Terminal(terminal_pane) = &props.typed {
            let terminal_view = terminal_pane.terminal_view(app).as_ref(app);
            let terminal_title = terminal_view.terminal_title_from_shell();
            let git_branch = terminal_view.current_git_branch(app);
            let working_directory = terminal_view
                .display_working_directory(app)
                .filter(|wd| !wd.trim().is_empty());
            let working_directory_text = working_directory
                .clone()
                .unwrap_or_else(|| terminal_title.clone());
            let branch_display =
                branch_label_display(git_branch.as_deref(), working_directory_text.as_str());

            // Title based on "Pane title as"
            let title: Box<dyn Element> = render_pane_title_slot(
                &props,
                || match primary_info {
                    VerticalTabsPrimaryInfo::Command => render_terminal_primary_line_for_view(
                        terminal_view,
                        appearance,
                        main_text_color,
                        app,
                    ),
                    VerticalTabsPrimaryInfo::WorkingDirectory => {
                        Text::new_inline(working_directory_text.clone(), font_family, 12.)
                            .with_clip(ClipConfig::start())
                            .with_color(main_text_color.into())
                            .finish()
                    }
                    VerticalTabsPrimaryInfo::Branch => match branch_display {
                        (branch_text, true) => {
                            render_git_branch_text(&branch_text, main_text_color, 12., appearance)
                        }
                        (fallback_text, false) => Text::new_inline(fallback_text, font_family, 12.)
                            .with_clip(ClipConfig::start())
                            .with_color(main_text_color.into())
                            .finish(),
                    },
                },
                12.,
                main_text_color,
                ClipConfig::ellipsis(),
                appearance,
                app,
            );

            // Subtitle based on "Additional metadata"
            let subtitle: Option<Box<dyn Element>> = match compact_subtitle {
                VerticalTabsCompactSubtitle::Branch => compact_branch_subtitle_display(
                    git_branch.as_deref(),
                    working_directory.as_deref(),
                )
                .map(|(text, show_branch_icon)| {
                    if show_branch_icon {
                        render_git_branch_text(&text, sub_text_color, 10., appearance)
                    } else {
                        Text::new_inline(text, font_family, 10.)
                            .with_clip(ClipConfig::start())
                            .with_color(sub_text_color.into())
                            .finish()
                    }
                }),
                VerticalTabsCompactSubtitle::WorkingDirectory => working_directory.map(|wd| {
                    Text::new_inline(wd, font_family, 10.)
                        .with_clip(ClipConfig::start())
                        .with_color(sub_text_color.into())
                        .finish()
                }),
                VerticalTabsCompactSubtitle::Command => {
                    let agent_text = terminal_agent_text(terminal_view, app);
                    let (conv_title, cli_title) =
                        preferred_agent_tab_titles(&agent_text, agent_tab_text_preference(app));
                    let line_data = terminal_primary_line_data(
                        terminal_view.is_long_running_and_user_controlled(),
                        conv_title,
                        cli_title,
                        terminal_title.as_str(),
                        working_directory_text.as_str(),
                        terminal_title_fallback_font(&agent_text),
                        terminal_view.last_completed_command_text(),
                    );
                    Some(
                        Text::new_inline(line_data.text().to_string(), font_family, 10.)
                            .with_clip(ClipConfig::ellipsis())
                            .with_color(sub_text_color.into())
                            .finish(),
                    )
                }
            };

            (title, subtitle)
        } else {
            let title = render_pane_title_slot(
                &props,
                || {
                    render_compact_non_terminal_title(
                        props.displayed_title(),
                        &props.typed,
                        appearance,
                    )
                },
                12.,
                main_text_color,
                if matches!(props.typed, TypedPane::Code(_)) {
                    ClipConfig::start()
                } else {
                    ClipConfig::ellipsis()
                },
                appearance,
                app,
            );
            let subtitle = if effective_subtitle.is_empty() {
                None
            } else {
                let subtitle_clip = if matches!(props.typed, TypedPane::Code(_)) {
                    ClipConfig::start()
                } else {
                    ClipConfig::ellipsis()
                };
                Some(
                    Text::new_inline(effective_subtitle, font_family, 10.)
                        .with_clip(subtitle_clip)
                        .with_color(sub_text_color.into())
                        .finish(),
                )
            };
            (title, subtitle)
        };

    // Title row with optional indicator
    let title_row = if has_indicator {
        Flex::row()
            .with_main_axis_size(MainAxisSize::Max)
            .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_child(Shrinkable::new(1., title_element).finish())
            .with_child(
                Container::new(render_title_indicator(theme))
                    .with_margin_left(4.)
                    .finish(),
            )
            .finish()
    } else {
        title_element
    };

    // Assemble text column: title + optional subtitle
    // Top-align the icon when there are two lines of content; center for single-line rows.
    let icon_alignment = if subtitle_element.is_some() {
        CrossAxisAlignment::Start
    } else {
        CrossAxisAlignment::Center
    };

    let mut text_col = Flex::column()
        .with_main_axis_size(MainAxisSize::Min)
        .with_cross_axis_alignment(CrossAxisAlignment::Start)
        .with_spacing(1.);
    text_col.add_child(title_row);

    if let Some(subtitle) = subtitle_element {
        text_col.add_child(subtitle);
    }

    let content = Flex::row()
        .with_main_axis_size(MainAxisSize::Max)
        .with_cross_axis_alignment(icon_alignment)
        .with_spacing(ICON_WITH_STATUS_GAP)
        .with_child(icon)
        .with_child(Shrinkable::new(1., text_col.finish()).finish())
        .finish();

    render_pane_row_element(props, Padding::uniform(8.), true, content, theme)
}

impl Workspace {
    /// Current width of the vertical tabs column.
    pub(super) fn vertical_tabs_panel_width(&self) -> f32 {
        self.vertical_tabs_panel
            .resizable_state
            .lock()
            .map_or(PANEL_WIDTH, |state| state.size())
    }

    pub(super) fn render_vertical_tabs_panel(
        &self,
        side: super::PanelPosition,
        app: &AppContext,
    ) -> Box<dyn Element> {
        render_vertical_tabs_panel(&self.vertical_tabs_panel, self, side, app)
    }
}

#[cfg(test)]
#[path = "vertical_tabs_tests.rs"]
mod tests;
