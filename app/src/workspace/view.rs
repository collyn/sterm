mod activity_bar;
mod diagnostics;
mod focus;
mod menus;
mod open_files;
mod palettes;
mod render_banner;
mod render_panels;
mod render_tab_bar;
mod side_panels;
mod snapshot;
mod source_control;
mod status_bar;
mod tab_management;
mod tab_naming;
mod tab_transfer;
mod theme;
mod zoom;
use activity_bar::{render_activity_bar, ActivityBarItem};
use status_bar::{build_items, render_status_bar, StatusContext};
#[cfg(enable_crash_recovery)]
mod crash_recovery;
pub mod global_search;
pub(crate) mod launch_modal;
pub(crate) mod left_panel;
pub(crate) mod right_panel;
mod startup_directory;
#[cfg(test)]
#[path = "view_test.rs"]
mod tests;
mod vertical_tabs;
#[cfg(target_family = "wasm")]
mod wasm_view;
pub(crate) mod zap_launch_modal;

use self::vertical_tabs::telemetry::{VerticalTabsDisplayOption, VerticalTabsTelemetryEvent};
use self::vertical_tabs::{
    render_detail_sidecar, render_settings_popup, VerticalTabsPanelState,
    VERTICAL_TABS_SETTINGS_BUTTON_POSITION_ID,
};
use crate::terminal::model::block::SerializedBlockListItem;
use crate::workspace::cross_window_tab_drag::{
    AttachTarget, CrossWindowTabDrag, DragResult, DropResult, GhostState,
};

use crate::app_state::{
    LeafContents, LeafSnapshot, LeftPanelDisplayedTab, LeftPanelSnapshot, NotebookPaneSnapshot,
    PaneNodeSnapshot, PaneUuid, RightPanelSnapshot, SettingsPaneSnapshot, TabSnapshot,
    TerminalPaneSnapshot, WindowSnapshot,
};
use crate::code_review::diff_state::DiffStateModel;
#[cfg(feature = "local_fs")]
use crate::code_review::CodeReviewTelemetryEvent;
use crate::code_review::GlobalCodeReviewModel;
use crate::coding_panel_enablement_state::CodingPanelEnablementState;
use crate::default_terminal::DefaultTerminal;
use crate::notification::NotificationContext;
use crate::notifications::model::NotificationsModel;
use crate::notifications::{
    AgentNotificationToastStack, NotificationFilter, NotificationMailboxView,
    NotificationMailboxViewEvent,
};
use crate::pane_group::pane::ActionOrigin;
use crate::projects::ProjectManagementModel;
use crate::terminal::session_settings::SessionSettings;
use crate::ui_components::red_notification_dot::RedNotificationDot;
use crate::workspace::toast_stack::ToastStack;
use crate::workspace::view::global_search::view::GlobalSearchEntryFocus;
use crate::workspace::view::left_panel::{
    LeftPanelAction, LeftPanelEvent, LeftPanelView, ToolPanelView,
};
use crate::workspace::view::right_panel::{RightPanelEvent, RightPanelView};

use crate::ui_components::window_focus_dimming::WindowFocusDimming;
#[cfg(feature = "local_fs")]
use crate::util::file::external_editor::Editor;
#[cfg(feature = "local_fs")]
use crate::util::file::external_editor::EditorSettings;
#[cfg(feature = "local_fs")]
use crate::util::openable_file_type::EditorLayout;
use crate::util::openable_file_type::FileTarget;

#[cfg(not(target_family = "wasm"))]
use crate::terminal::cli_agent_sessions::plugin_manager::{plugin_manager_for, PluginModalKind};
use crate::terminal::cli_agent_sessions::{CLIAgentSessionsModel, CLIAgentSessionsModelEvent};
use crate::terminal::CLIAgent;
use crate::workspace::header_toolbar_editor::{HeaderToolbarEditorEvent, HeaderToolbarEditorModal};
use crate::workspace::header_toolbar_item::HeaderToolbarItemKind;
use crate::workspace::tab_settings::TabCloseButtonPosition;
use crate::workspace::view::zap_launch_modal::{ZapLaunchModal, ZapLaunchModalEvent};

use serde_json;
use warpui::notification::NotificationSendError;

use super::lightbox_view::{LightboxParams, LightboxView, LightboxViewEvent};
use super::util;
use super::WorkspaceRegistry;
use crate::auth::AuthState;
use crate::auth::{AuthManager, AuthManagerEvent};
use crate::auth::{
    AuthOverrideWarningModal, AuthOverrideWarningModalEvent, AuthOverrideWarningModalVariant,
};
use crate::auth::{AuthView, AuthViewEvent, AuthViewVariant};
#[cfg(feature = "local_fs")]
use crate::code::editor_management::CodeManager;
use crate::code::editor_management::CodeSource;
use crate::code_review::telemetry_event::CodeReviewPaneEntrypoint;
use crate::pane_group::{CodeReviewPanelArg, PaneGroup, PaneId, TerminalPaneId};
use crate::quit_warning::UnsavedStateSummary;
use crate::search::command_palette::view::NavigationMode;
// Zap Wave 3-1:`AuthClient` trait 随 server_api/auth.rs 一同物理删。
use crate::settings::{
    AISettings, AISettingsChangedEvent, CodeSettings, CodeSettingsChangedEvent, CtrlTabBehavior,
    DefaultSessionMode, InputModeSettings,
};
// Zap Wave 7-3:`environments_page::EnvironmentsPage` import 随 ambient-agent UI
// 子系统物理删。
use crate::settings_view::pane_manager::SettingsPaneManager;
use crate::settings_view::{SettingsSection, SettingsView, SettingsViewEvent};
#[cfg(all(target_os = "windows", feature = "local_tty"))]
use crate::shell_indicator::ShellIndicatorType;
use crate::terminal::available_shells::AvailableShell;
#[cfg(target_os = "windows")]
use crate::terminal::available_shells::AvailableShells;
use crate::terminal::block_list_viewport::InputMode;
use crate::terminal::ligature_settings::should_use_ligature_rendering;
use crate::terminal::warpify::settings::WarpifySettings;
use crate::ui_components::avatar::{Avatar, AvatarContent, StatusElementTypes};

#[cfg(target_family = "wasm")]
use crate::ai::conversation_details_panel::ConversationDetailsPanel;
#[cfg(target_family = "wasm")]
use crate::uri::browser_url_handler::{parse_current_url, update_browser_url};
#[cfg(feature = "local_fs")]
use repo_metadata::RemoteRepositoryIdentifier;
#[cfg(target_family = "wasm")]
use url::Url;

// Zap:删除 SharedObjectsCreationDeniedModal(云端 Drive 配额拒绝弹窗)

#[cfg(target_family = "wasm")]
use crate::wasm_nux_dialog::WasmNUXDialog;

use crate::appearance::{Appearance, AppearanceManager};
use crate::auth::AuthStateProvider;
use crate::autoupdate::{
    is_incoming_version_past_current, AutoupdateState, AutoupdateStateEvent, RelaunchModel,
};
use crate::banner::BannerState;
use crate::context_chips::ChipRuntimeCapabilities;
use crate::menu::{
    Event as MenuEvent, Menu, MenuItem, MenuItemFields, DEFAULT_WIDTH as MENU_DEFAULT_WIDTH,
};
use crate::network::{NetworkStatus, NetworkStatusEvent};
#[cfg(feature = "local_fs")]
use crate::pane_group::FilePane;
use crate::pane_group::{
    self, AnyPaneContent, CodePane, Direction, NewTerminalOptions, PanesLayout, TabBarHoverIndex,
};
use crate::remote_server::manager::RemoteServerManager;
#[cfg(feature = "local_fs")]
use crate::remote_server::manager::RemoteServerManagerEvent;
use crate::terminal::keys_settings::KeysSettings;

use crate::prompt::editor_modal::{
    EditorModal as PromptEditorModal, EditorModalEvent as PromptEditorModalEvent,
    OpenSource as PromptEditorOpenSource,
};
use crate::report_if_error;
use crate::resource_center::{ResourceCenterEvent, ResourceCenterView};
use crate::root_view::NewWorkspaceSource;
use crate::search::command_search::searcher::{AcceptedHistoryItem, CommandSearchItemAction};
use crate::search::command_search::view::{CommandSearchEvent, CommandSearchView};
use crate::server::telemetry::{AddTabWithShellSource, CloseTarget, FileTreeSource};
use crate::server_time::ServerTime;
use crate::session_management::{SessionNavigationData, SessionSource};
use crate::settings::{
    active_theme_kind, respect_system_theme, AccessibilitySettings, AliasExpansionSettings,
    AppEditorSettings, BlockVisibilitySettings, CursorBlink, DebugSettings, FontSettings,
    GPUSettings, InputSettings, MonospaceFontSize, PaneSettings, PrivacySettings,
    SelectionSettings, SshSettings, ThemeSettings,
};
use crate::settings_view::flags;
use crate::settings_view::keybindings::{KeybindingChangedEvent, KeybindingChangedNotifier};
use crate::terminal::alt_screen_reporting::AltScreenReporting;
use crate::terminal::general_settings::GeneralSettings;
use crate::terminal::input::{Input, MenuPositioning};
#[cfg(feature = "local_tty")]
use crate::terminal::local_tty::docker_sandbox::resolve_sbx_path_from_user_shell;
use crate::terminal::model::blockgrid::BlockGrid;
#[cfg(feature = "local_fs")]
use crate::terminal::model::session::Session;
use crate::terminal::model::session::SessionId;
use crate::terminal::resizable_data::{
    ModalSizes, ModalType, ResizableData, DEFAULT_LEFT_PANEL_WIDTH, DEFAULT_RIGHT_PANEL_WIDTH,
};
use crate::terminal::safe_mode_settings::SafeModeSettings;
use crate::terminal::session_settings::{
    NewSessionSource, NotificationsMode, NotificationsSettings, SessionSettingsChangedEvent,
    WorkingDirectoryMode,
};
use crate::terminal::settings::{SpacingMode, TerminalSettings};
use crate::terminal::shell::ShellType;
#[cfg(feature = "local_tty")]
use crate::terminal::view::docker_sandbox::DEFAULT_DOCKER_SANDBOX_BASE_IMAGE;
use crate::terminal::{self, SizeInfo, TerminalView};
#[cfg(target_os = "macos")]
use crate::workspace::cli_install;
use ::settings::{Setting, ToggleableSetting};
use warp_core::features::FeatureFlag;

use crate::search::{self, QueryFilter};
use crate::terminal::view::{SyncEvent, SyncInputType, NOTIFICATIONS_TROUBLESHOOT_URL};
use crate::terminal::{BlockListSettings, TerminalModel};
use crate::themes::theme::{AnsiColorIdentifier, RespectSystemTheme, ThemeKind};
use crate::themes::theme_chooser::{ThemeChooser, ThemeChooserEvent, ThemeChooserMode};
use crate::themes::theme_creator_modal::{ThemeCreatorModal, ThemeCreatorModalEvent};
use crate::themes::theme_deletion_modal::{ThemeDeletionModal, ThemeDeletionModalEvent};
use crate::ui_components::buttons::{combo_inner_button, icon_button_with_color};
use crate::undo_close::UndoCloseStack;
use crate::user_config::{WarpConfig, WarpConfigUpdateEvent};
use crate::util::bindings::{keybinding_name_to_display_string, keybinding_name_to_keystroke};
use crate::util::links;
use crate::util::traffic_lights::{traffic_light_data, TrafficLightMouseStates, TrafficLightSide};
use crate::util::truncation::truncate_from_end;
#[cfg(target_family = "wasm")]
use crate::view_components::action_button::ActionButton;
use crate::view_components::{DismissibleToast, DismissibleToastStack, ToastLink};
use crate::window_settings::{WindowSettings, WindowSettingsChangedEvent, ZoomLevel};
use crate::workspace::action::CommandSearchOptions;
use crate::workspace::one_time_modal_model::OneTimeModalModel;
use crate::workspace::sync_inputs::SyncedInputState;
use crate::workspace::toast_stack::{
    ToastStack as WorkspaceToastStack, ToastStackEvent as WorkspaceToastStackEvent,
};
use crate::{send_telemetry_from_ctx, GlobalResourceHandles};

use itertools::Itertools;
use parking_lot::FairMutex;
use pathfinder_geometry::rect::RectF;
use std::collections::HashMap;
#[cfg(feature = "local_fs")]
use std::convert::TryFrom;
use std::time::Duration;
#[cfg(target_os = "macos")]
use std::time::{SystemTime, UNIX_EPOCH};
use warp_core::context_flag::ContextFlag;
use warp_core::semantic_selection::SemanticSelection;
use warp_util::path::LineAndColumnArg;
use warpui::fonts::Weight;
use warpui::modals::{AlertDialogWithCallbacks, AppModalCallback};

use warpui::clipboard::ClipboardContent;
#[cfg(target_family = "wasm")]
use warpui::elements::Percentage;
use warpui::elements::{
    resizable_state_handle, CacheOption, DispatchEventResult, DragBarSide, DraggableState,
    DropTarget, EventHandler, Image, MouseInBehavior, Rect, Resizable, ResizableStateHandle,
};
use warpui::ui_components::button::Button;
use warpui::windowing::{StateEvent, WindowManager};
use warpui::{elements::MouseStateHandle, fonts::Properties};

use crate::{autoupdate, channel::ChannelState};

use crate::editor::{EditorView, Event as EditorEvent, SingleLineEditorOptions, TextOptions};
use crate::persistence::ModelEvent;

use super::action::{
    InitContent, TabContextMenuAnchor, VerticalTabsPaneContextMenuTarget, WorkspaceAction,
};
use super::close_session_confirmation_dialog::{
    CloseSessionConfirmationDialog, CloseSessionConfirmationEvent, OpenDialogSource,
};
use super::native_modal::{NativeModal, NativeModalEvent};
use super::one_time_modal_model::OneTimeModalEvent;
use super::{ActiveSession, TabBarDropTargetData, TabBarLocation};

use super::tab_settings::{
    HeaderToolbarChipSelection, NewTabPlacement, TabSettings, TabSettingsChangedEvent,
    VerticalTabsDisplayGranularity, WorkspaceDecorationVisibility,
};
use super::util::{PaneViewLocator, TabMovement, WorkspaceMouseStates, WorkspaceState};
use crate::code::editor::{add_color, remove_color};
use crate::palette::PaletteMode;
use crate::search::command_palette::view::{Event as CommandPaletteEvent, View as CommandPalette};
use crate::server::telemetry::{NotificationsTurnedOnSource, PaletteSource, TabRenameEvent};
use crate::tab::{
    tab_position_id, uses_vertical_tabs, PaneNameMenuTarget, SelectedTabColor, TabBarState,
    TabComponent, TabData, TabTelemetryAction, TAB_BAR_BORDER_HEIGHT,
};
use crate::terminal::view::ssh_file_upload::FileUploadId;
use crate::ui_components::icons;
use crate::TelemetryEvent;
use autoupdate::AutoupdateStage;
#[cfg(target_os = "macos")]
use command::blocking::Command;
use lazy_static::lazy_static;
use pathfinder_color::ColorU;
#[cfg(target_os = "macos")]
use std::env;
use std::fmt::Write;
#[cfg(all(target_os = "macos", feature = "crash_reporting"))]
use std::fs;
use std::path::Path;
use std::path::PathBuf;
#[cfg(target_os = "macos")]
use std::process;
use std::sync::{mpsc, Mutex};
use std::{cmp::Ordering, sync::Arc};
use warp_core::ui::theme::{color::internal_colors, Fill};
use warp_core::ui::{color::coloru_with_opacity, Icon};
use warpui::keymap::Context;
use warpui::notification::{RequestPermissionsOutcome, UserNotification};
use warpui::platform::{
    Cursor, FilePickerConfiguration, FullscreenState, SystemTheme, TerminationMode,
};
use warpui::text_layout::ClipConfig;
use warpui::ui_components::components::{Coords, UiComponent, UiComponentStyles};
use warpui::{
    accessibility::{
        AccessibilityContent, AccessibilityVerbosity, ActionAccessibilityContent, WarpA11yRole,
    },
    elements::{
        Align, Border, ChildAnchor, ChildView, Clipped, ConstrainedBox, Container, CornerRadius,
        CrossAxisAlignment, Dismiss, Element, Empty, Expanded, Flex, Highlight, Hoverable,
        MainAxisAlignment, MainAxisSize, OffsetPositioning, ParentAnchor, ParentElement,
        ParentOffsetBounds, PositionedElementAnchor, PositionedElementOffsetBounds, Radius,
        SavePosition, Shrinkable, Stack, Text,
    },
    geometry::vector::{vec2f, Vector2F},
    AppContext, Entity, TypedActionView, UpdateView, View, ViewContext, ViewHandle,
};
use warpui::{
    EntityId, FocusContext, ModelHandle, SingletonEntity, ViewAsRef, WeakViewHandle, WindowId,
};

use crate::terminal::view::LeftPanelTargetView;

/// The padding that should be applied to the workspace as a whole.
pub const WORKSPACE_PADDING: f32 = 1.0;

/// The minimum font size at which terminal text will be rendered.
const MIN_FONT_SIZE: f32 = 5.0;

/// The maximum font size at which terminal text will be rendered.
const MAX_FONT_SIZE: f32 = 25.0;

/// The increment for increasing/decreasing the font size.
const FONT_SIZE_INCREMENT: f32 = 1.0;

pub const TAB_BAR_HEIGHT: f32 = 34.;
/// Height for all panel headers (tab bar, zap drive, resource center, theme chooser, etc.).
/// This ensures consistent header heights across all UI panels.
pub const PANEL_HEADER_HEIGHT: f32 = TAB_BAR_HEIGHT;
/// The hover area height for states where the tab bar is revealed on hover.
const TAB_BAR_HOVER_HEIGHT: f32 = 12.;
const TAB_BAR_PADDING_LEFT: f32 = 4.;
const TAB_BAR_PADDING_RIGHT: f32 = 8.;
const TITLE_BAR_SEARCH_BAR_MAX_WIDTH: f32 = 320.;
const TITLE_BAR_SEARCH_BAR_SLOT_PADDING: f32 = 8.;

// The total height taken up by the tab bar, including its bottom border.
pub const TOTAL_TAB_BAR_HEIGHT: f32 = TAB_BAR_HEIGHT + TAB_BAR_BORDER_HEIGHT;

const TAB_BAR_ICON_PADDING: f32 = 4.;

const TAB_BAR_PILL_WIDTH: f32 = 100.;
const PILL_FONT_SIZE: f32 = 12.;
// We use the word "STerm" in the Update Ready button to make it obvious that the terminal is STerm.
// This can lead to free advertising when users screen-share STerm when an update is available.
const TAB_BAR_OVERFLOW_MENU_WIDTH: f32 = 300.;

#[cfg(not(target_family = "wasm"))]
const RESOURCE_CENTER_WIDTH: f32 = 361.;

// Ratio of terminal : theme chooser when theme chooser is active
const THEME_CHOOSER_RATIO: f32 = 3.5;

/// Save position for the tab bar.
pub(crate) const TAB_BAR_POSITION_ID: &str = "workspace_view:tab_bar";

/// Save position for the vertical tabs panel.
/// HOA onboarding callouts anchor relative to this position, so whichever code
/// path renders the vertical tabs panel must wrap it in a `SavePosition` with
/// this id.
pub(crate) const VERTICAL_TABS_PANEL_POSITION_ID: &str = "workspace_view:vertical_tabs_panel";

/// The main content area in a workspace. This is directly below the tab bar.
const TAB_CONTENT_POSITION_ID: &str = "workspace_view:tab_content";
/// Chiều cao mặc định của panel terminal dưới tab file.
const BOTTOM_TERMINAL_DEFAULT_HEIGHT: f32 = 280.;
const BOTTOM_TERMINAL_MIN_HEIGHT: f32 = 80.;

const ASK_AI_ASSISTANT_KEYBINDING_NAME: &str = "workspace:toggle_ai_assistant";

/// Shared position ID for the new-session sidecar overlay. Used for both the
/// `SavePosition` wrapper and the safe-zone rect lookup.
const SHOW_SETTINGS_KEYBINDING_NAME: &str = "workspace:show_settings";
pub const TOGGLE_COMMAND_PALETTE_KEYBINDING_NAME: &str = "workspace:toggle_command_palette";

const USER_AVATAR_BUTTON_POSITION_ID: &str = "workspace:user_avatar_button";
const NOTIFICATIONS_MAILBOX_POSITION_ID: &str = "workspace:notifications_mailbox";
pub(crate) const JUMP_TO_LATEST_TOAST_BINDING_NAME: &str = "workspace:jump_to_latest_toast";
pub(crate) const TOGGLE_NOTIFICATION_MAILBOX_BINDING_NAME: &str =
    "workspace:toggle_notification_mailbox";

// these won't have to be public after we deprecate the code mode v1 project explorer which is defined in terminal
pub(crate) const TOGGLE_PROJECT_EXPLORER_BINDING_NAME: &str = "workspace:toggle_project_explorer";
pub(crate) const TOGGLE_RIGHT_PANEL_BINDING_NAME: &str = "workspace:toggle_right_panel";
pub(crate) const TOGGLE_VERTICAL_TABS_PANEL_BINDING_NAME: &str =
    "workspace:toggle_vertical_tabs_panel";
pub(crate) const OPEN_GLOBAL_SEARCH_BINDING_NAME: &str = "workspace:open_global_search";
pub(crate) const NEW_TAB_BINDING_NAME: &str = "workspace:new_tab";
pub(crate) const NEW_TERMINAL_TAB_BINDING_NAME: &str = "workspace:new_terminal_tab";

// Editable left panel toolbelt keybindings.
pub(crate) const LEFT_PANEL_PROJECT_EXPLORER_BINDING_NAME: &str =
    "workspace:left_panel_project_explorer";
pub(crate) const LEFT_PANEL_GLOBAL_SEARCH_BINDING_NAME: &str = "workspace:left_panel_global_search";

const KEYBINDINGS_TO_CACHE: [&str; 3] = [
    ASK_AI_ASSISTANT_KEYBINDING_NAME,
    SHOW_SETTINGS_KEYBINDING_NAME,
    TOGGLE_COMMAND_PALETTE_KEYBINDING_NAME,
];

#[cfg(target_family = "wasm")]
const MOBILE_OVERLAY_PANEL_WIDTH_RATIO: f32 = 0.9;
#[cfg(target_family = "wasm")]
const MOBILE_OVERLAY_SCRIM_ALPHA: u8 = 128;

pub const NEW_TAB_BUTTON_POSITION_ID: &str = "new_tab_button";
pub const NEW_SESSION_MENU_BUTTON_POSITION_ID: &str = "new_session_menu_button";

// The max length of the window title (matching conversation title truncation).
const MAX_WINDOW_TITLE_LENGTH: usize = 80;

/// The default display name used for the user if they have no associated display name.
pub const DEFAULT_USER_DISPLAY_NAME: &str = "User";

lazy_static! {
    static ref OPENING_WARP_DRIVE_ON_START_UP: Arc<Mutex<bool>> = Arc::new(Mutex::new(false));
    static ref PANEL_CORNER_RADIUS: CornerRadius = CornerRadius::with_all(Radius::Pixels(8.));
    static ref PANEL_HEADER_CORNER_RADIUS: CornerRadius =
        CornerRadius::with_top(Radius::Pixels(8.));
}

/// This enumerates the different kinds of banners we show to the user.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum WorkspaceBanner {
    /// to display the banner when we are in AutoupdateStage::UpdateReady and the
    /// user's current version has been deprecated
    VersionDeprecated,
    /// to display the AutoupdateStage::UnableToUpdateToNewVersion
    UnableToUpdateToNewVersion,
    /// to display the AutoupdateStage::UnableToLaunchNewVersion
    UnableToLaunchNewVersion,
    // 去中心化分支:`Reauth` banner 已删除。
    // to display an anonymous user has X days left to sign in
    AnonymousUserAuth,
    /// to display when recovering from a crash that may have been due to use
    /// of Wayland
    #[cfg(target_os = "linux")]
    WaylandCrashRecovery,
    /// to display when settings.toml has errors (parse failure or invalid values)
    InvalidSettings,
}

impl WorkspaceBanner {
    /// We want some banners to have a close button and not others, e.g. if they are running a very
    /// outdated version and we want to nag them to update, AutoupdateBanner::VersionDeprecated should
    /// not be dismissible
    fn is_dismissible(&self) -> bool {
        match self {
            Self::UnableToUpdateToNewVersion => true,
            Self::UnableToLaunchNewVersion => true,
            Self::VersionDeprecated => false,
            Self::AnonymousUserAuth => false,
            // 去中心化分支:`Reauth` 已删除。
            #[cfg(target_os = "linux")]
            Self::WaylandCrashRecovery => true,
            Self::InvalidSettings => true,
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
enum SessionCycleDirection {
    Next,
    Previous,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PanePanelDirection {
    Prev,
    Next,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FocusRegion {
    LeftPanel,
    PaneGroup,
    RightPanel,
    Other,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum PanelPosition {
    Left,
    Right,
}

pub struct TabPaneGroupIdentifiers {
    pub tab_idx: usize,
    pub pane_group_id: EntityId,
    pub terminal_ids: Vec<EntityId>,
}

/// Categorization of how the tab bar should be rendered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum ShowTabBar {
    /// Show the tab bar stacked on top of the pane group area.
    #[default]
    Stacked,
    /// Hide the tab bar.
    Hidden,
}

impl ShowTabBar {
    fn has_tab_bar(self) -> bool {
        matches!(self, ShowTabBar::Stacked)
    }
}

/// The type of content being displayed when the simplified WASM tab bar is shown.
/// Used to determine which elements to render (e.g., icon, info button).
#[cfg(target_family = "wasm")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SimplifiedWasmTabBarContent {
    /// Viewing a Zap Drive object (notebook, workflow, env vars, AI facts, MCP servers)
    WarpDriveObject,
    /// Participating in a shared session (viewer or writer). Contains the optional ambient agent task ID.
    /// Viewing a conversation transcript. Contains the optional ambient agent task ID.
    ConversationTranscript { task_id: Option<AmbientAgentTaskId> },
}

type RemoteUploadId = (TerminalPaneId, FileUploadId);
type WorkspaceMenuHandles = (
    ViewHandle<Menu<WorkspaceAction>>,
    ViewHandle<Menu<WorkspaceAction>>,
);

#[derive(Debug, Default)]
struct FileUploadSessions {
    /// Maps a local session pane handling a file upload
    /// to the remote session pane through which the upload was initiated.
    local_to_remote_map: HashMap<TerminalPaneId, TerminalPaneId>,
    /// Maps a local pane to the ID of the file upload it is responsible for.
    local_to_upload_id_map: HashMap<TerminalPaneId, RemoteUploadId>,
    upload_id_to_local_map: HashMap<RemoteUploadId, TerminalPaneId>,
}

/// Controls the color palette used for a workspace banner.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum BannerSeverity {
    /// Warning banners use an ansi-blended yellow background.
    Warning,
    /// Error banners use an ansi-blended red background.
    Error,
}

/// Visual style for an individual banner action button.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum BannerButtonVariant {
    /// No fill, no border, just text (and optional icon). Used for the primary
    /// action in the Figma design (e.g. "Fix with Oz").
    Naked,
    /// Border-only, no fill (e.g. "Open file").
    Outlined,
}

struct WorkspaceBannerButtonDetails {
    text: String,
    action: WorkspaceAction,
    variant: BannerButtonVariant,
    /// Optional leading icon shown before the label.
    icon: Option<Icon>,
    /// If set, renders an adjacent "More info" pill that dispatches this action.
    more_info_button_action: Option<WorkspaceAction>,
}

struct WorkspaceBannerFields {
    banner_type: WorkspaceBanner,
    severity: BannerSeverity,
    /// Optional bold heading rendered inline before the description.
    heading: Option<String>,
    /// Main description text (regular weight).
    description: String,
    secondary_button: Option<WorkspaceBannerButtonDetails>,
    button: Option<WorkspaceBannerButtonDetails>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DefaultSessionModeBehavior {
    /// Respect the user's default-session-mode setting and auto-enter agent view when applicable.
    Apply,
    /// Skip default-session-mode auto-entry because the caller is explicitly specifying the mode for the new session.
    Ignore,
}

#[cfg_attr(not(feature = "local_fs"), allow(dead_code))]
struct CodeReviewPaneContext {
    repo_path: Option<PathBuf>,
    diff_state_model: ModelHandle<DiffStateModel>,
    terminal_view: WeakViewHandle<TerminalView>,
}

/// Parameters for updating the right panel's 'state.
#[cfg_attr(not(feature = "local_fs"), allow(dead_code))]
struct RightPanelUpdateParams<'a> {
    pane_group: &'a ViewHandle<PaneGroup>,
    target_open_state: bool,
    entrypoint: Option<CodeReviewPaneEntrypoint>,
    cli_agent: Option<crate::terminal::CLIAgent>,
    review_pane_context: Option<&'a CodeReviewPaneContext>,
}

/// Snapshot of a tab used to move it between workspaces or into a new window.
/// Built by `Workspace::tab_transfer_info_at_index` and consumed by
/// `insert_transferred_tab_at_index`. Captures the pane group handle, visual
/// metadata, panel-open state, and `DraggableState` so an in-progress drag
/// animation continues seamlessly after a handoff.
pub struct TransferredTab {
    pub pane_group: ViewHandle<PaneGroup>,
    pub color: Option<AnsiColorIdentifier>,
    pub custom_title: Option<String>,
    pub left_panel_open: bool,
    pub vertical_tabs_panel_open: bool,
    pub right_panel_open: bool,
    pub is_right_panel_maximized: bool,
    pub draggable_state: DraggableState,
}

pub struct Workspace {
    window_id: WindowId,
    pub(crate) tabs: Vec<TabData>,
    active_tab_index: usize,
    pub(crate) hovered_tab_index: Option<TabBarHoverIndex>,
    tab_bar_hover_state: MouseStateHandle,
    tab_fixed_width: Option<f32>,
    traffic_light_mouse_states: TrafficLightMouseStates,
    tab_rename_editor: ViewHandle<EditorView>,
    pane_rename_editor: ViewHandle<EditorView>,
    vertical_tabs_search_input: ViewHandle<EditorView>,
    user_default_shell_unsupported_banner_model_handle: ModelHandle<BannerState>,
    auth_state: Arc<AuthState>,
    server_time: Option<Arc<ServerTime>>,
    tab_bar_overflow_menu: ViewHandle<Menu<WorkspaceAction>>,
    show_tab_bar_overflow_menu: bool,
    tab_right_click_menu: ViewHandle<Menu<WorkspaceAction>>,
    show_tab_right_click_menu: Option<(usize, TabContextMenuAnchor)>,
    // TODO(CORE-2300): this used to be add_tab_dropdown_menu.
    // Because we are rolling out the change behind a feature flag,
    // keep this comment here until the feature flag is removed.
    // Otherwise people might be confused as to why there is a right click
    // menu in the "new_session_dropdown_menu"
    // Same applies to "show_new_session_dropdown_menu"
    new_session_dropdown_menu: ViewHandle<Menu<WorkspaceAction>>,
    show_new_session_dropdown_menu: Option<Vector2F>,
    palette: ViewHandle<CommandPalette>,
    ctrl_tab_palette: ViewHandle<CommandPalette>,
    mouse_states: WorkspaceMouseStates,
    settings_pane: ViewHandle<SettingsView>,
    theme_chooser_view: ViewHandle<ThemeChooser>,
    previous_theme: Option<ThemeKind>,
    pub(crate) current_workspace_state: WorkspaceState,
    previous_workspace_state: Option<WorkspaceState>,
    model_event_sender: Option<mpsc::SyncSender<ModelEvent>>,
    close_session_confirmation_dialog: ViewHandle<CloseSessionConfirmationDialog>,
    resource_center_view: ViewHandle<ResourceCenterView>,
    command_search_view: ViewHandle<CommandSearchView>,
    autoupdate_unable_to_update_banner_dismissed: bool,
    autoupdate_unable_to_launch_new_version: bool,
    settings_file_error: Option<crate::settings::SettingsFileError>,
    settings_error_banner_dismissed: bool,
    auth_override_warning_modal: ViewHandle<AuthOverrideWarningModal>,
    prompt_editor_modal: ViewHandle<PromptEditorModal>,
    header_toolbar_editor_modal: ViewHandle<HeaderToolbarEditorModal>,
    header_toolbar_context_menu: ViewHandle<Menu<WorkspaceAction>>,
    show_header_toolbar_context_menu: Option<Vector2F>,
    require_login_modal: ViewHandle<AuthView>,
    theme_creator_modal: ViewHandle<ThemeCreatorModal>,
    theme_deletion_modal: ViewHandle<ThemeDeletionModal>,
    zap_launch_modal: ViewHandle<ZapLaunchModal>,
    toast_stack: ViewHandle<DismissibleToastStack<WorkspaceAction>>,
    update_toast_stack: ViewHandle<DismissibleToastStack<WorkspaceAction>>,
    /// 通知中心信箱(标题栏右上角 Inbox 按钮的下拉浮层)。
    /// 仅在 `HOANotifications` feature flag 开启时实例化。
    notification_mailbox_view: Option<ViewHandle<NotificationMailboxView>>,
    /// 通知 toast 堆(右下角悬浮)。同上 gate 在 `HOANotifications`。
    notification_toast_stack: Option<ViewHandle<AgentNotificationToastStack>>,
    /// We need to render some dynamic keybindings for our tooltips. These cannot be looked up in the
    /// render method, so look them up when the view is constructed and cache them here. Note that they
    /// need to be kept in sync as the keybindings change.
    cached_keybindings: HashMap<String, Option<String>>,
    is_user_menu_open: bool,
    tab_bar_pinned_by_popup: bool,
    user_menu: ViewHandle<Menu<WorkspaceAction>>,
    native_modal: ViewHandle<NativeModal>,

    // When user's open WEB for the first time, we ask them to select a preference of
    // always opening in web or opening in native app.
    #[cfg(target_family = "wasm")]
    show_wasm_nux_dialog: bool,
    #[cfg(target_family = "wasm")]
    wasm_nux_dialog: ViewHandle<WasmNUXDialog>,
    #[cfg(target_family = "wasm")]
    open_in_warp_button: ViewHandle<ActionButton>,
    #[cfg(target_family = "wasm")]
    transcript_info_button: ViewHandle<ActionButton>,
    #[cfg(target_family = "wasm")]
    transcript_details_panel: ViewHandle<ConversationDetailsPanel>,

    file_upload_sessions: FileUploadSessions,
    left_panel_open: bool,
    vertical_tabs_panel_open: bool,
    /// Chiều cao panel terminal dưới cùng khi đang mở một tab file (kéo để đổi cỡ).
    bottom_terminal_height: ResizableStateHandle,
    vertical_tabs_panel: VerticalTabsPanelState,
    left_panel_view: ViewHandle<LeftPanelView>,
    activity_bar_mouse_states: [MouseStateHandle; 5],
    status_bar_mouse_states: [MouseStateHandle; 2],
    left_panel_views: Vec<ToolPanelView>,
    right_panel_view: ViewHandle<RightPanelView>,
    working_directories_model: ModelHandle<pane_group::WorkingDirectoriesModel>,
    lightbox_view: Option<ViewHandle<LightboxView>>,
    /// Pinned position for the vertical tabs callout so it doesn't move when
    /// the user toggles between vertical and horizontal tabs.
    /// When true, this workspace was created to receive a transferred PaneGroup.
    /// The placeholder tab will be replaced when adopt_transferred_pane_group is called.
    pending_pane_group_transfer: bool,
    /// When true, `on_window_closed` skips detaching panes, so pane groups
    /// transferred to another window aren't torn down when this window closes
    /// via `TerminationMode::ContentTransferred`.
    suppress_detach_panes_on_window_close: bool,
    /// True while this workspace is acting as the temporary preview window
    /// for a multi-tab cross-window drag. Reduces chrome (e.g. hides traffic
    /// lights). Cleared when the preview is promoted or hands off its tab.
    is_tab_drag_preview: bool,
}

impl Workspace {
    pub fn is_tab_drag_preview(&self) -> bool {
        self.is_tab_drag_preview
    }

    pub(crate) fn set_is_tab_drag_preview(&mut self, value: bool) {
        self.is_tab_drag_preview = value;
    }

    pub(crate) fn set_suppress_detach_panes_on_window_close(&mut self, value: bool) {
        self.suppress_detach_panes_on_window_close = value;
    }

    fn vertical_tabs_search_input(ctx: &mut ViewContext<Self>) -> ViewHandle<EditorView> {
        let editor = ctx.add_typed_action_view(|ctx| {
            let appearance = Appearance::as_ref(ctx);
            let options = SingleLineEditorOptions {
                text: TextOptions::ui_text(Some(12.), appearance),
                ..Default::default()
            };
            EditorView::single_line(options, ctx)
        });
        editor.update(ctx, |editor, ctx| {
            editor.set_placeholder_text(crate::t!("workspace-search-tabs-placeholder"), ctx);
        });
        ctx.subscribe_to_view(&editor, |me, editor_view, event, ctx| match event {
            EditorEvent::Edited(_) => {
                me.vertical_tabs_panel.search_query = editor_view.as_ref(ctx).buffer_text(ctx);
                ctx.notify();
            }
            EditorEvent::Escape => {
                me.vertical_tabs_panel.search_query.clear();
                me.focus_active_tab(ctx);
            }
            _ => {}
        });
        editor
    }

    fn build_resource_center_view(ctx: &mut ViewContext<Self>) -> ViewHandle<ResourceCenterView> {
        let resource_center_view = ctx.add_typed_action_view(ResourceCenterView::new);

        ctx.subscribe_to_view(&resource_center_view, |me, _, event, ctx| {
            me.handle_resource_center_event(event, ctx);
        });

        resource_center_view
    }

    fn build_settings_views(
        ctx: &mut ViewContext<Self>,
    ) -> (ViewHandle<SettingsView>, ViewHandle<ThemeChooser>) {
        let theme_chooser_view = ctx.add_typed_action_view(ThemeChooser::new);

        ctx.subscribe_to_view(&theme_chooser_view, |me, _, event, ctx| {
            me.handle_theme_chooser_event(event, ctx);
        });

        let settings_pane = ctx.add_typed_action_view(move |ctx| SettingsView::new(None, ctx));
        ctx.subscribe_to_view(&settings_pane, move |me, _, event, ctx| {
            me.handle_settings_pane_event(event, ctx);
        });

        let window_id = ctx.window_id();
        SettingsPaneManager::handle(ctx).update(ctx, |manager, _| {
            manager.register_view(window_id, settings_pane.clone());
        });

        (settings_pane, theme_chooser_view)
    }

    fn build_require_login_modal(ctx: &mut ViewContext<Self>) -> ViewHandle<AuthView> {
        let require_login_modal = ctx.add_typed_action_view(|ctx| {
            AuthView::new(AuthViewVariant::RequireLoginCloseable, ctx)
        });
        ctx.subscribe_to_view(&require_login_modal, move |me, _, event, ctx| {
            me.handle_require_login_modal_event(event, ctx);
        });

        require_login_modal
    }

    fn build_auth_override_warning_modal(
        ctx: &mut ViewContext<Self>,
    ) -> ViewHandle<AuthOverrideWarningModal> {
        let auth_override_warning_modal = ctx.add_typed_action_view(|ctx| {
            AuthOverrideWarningModal::new(ctx, AuthOverrideWarningModalVariant::WorkspaceModal)
        });

        ctx.subscribe_to_view(&auth_override_warning_modal, |me, _, event, ctx| {
            me.handle_auth_override_warning_modal_event(event, ctx);
        });

        auth_override_warning_modal
    }

    fn handle_auth_override_warning_modal_event(
        &mut self,
        event: &AuthOverrideWarningModalEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            AuthOverrideWarningModalEvent::Close => {
                self.current_workspace_state.is_auth_override_modal_open = false;
                ctx.notify();
            }
        }
    }

    fn build_close_session_confirmation_dialog(
        ctx: &mut ViewContext<Self>,
    ) -> ViewHandle<CloseSessionConfirmationDialog> {
        let close_session_confirmation_dialog =
            ctx.add_typed_action_view(|_| CloseSessionConfirmationDialog::new());
        ctx.subscribe_to_view(
            &close_session_confirmation_dialog,
            move |me, _, event, ctx| {
                me.handle_close_session_confirmation_dialog_event(event, ctx);
            },
        );

        close_session_confirmation_dialog
    }

    fn build_native_modal_view(ctx: &mut ViewContext<Self>) -> ViewHandle<NativeModal> {
        let native_modal = ctx.add_typed_action_view(NativeModal::new);
        ctx.subscribe_to_view(&native_modal, move |me, _, event, ctx| {
            me.handle_native_modal_event(event, ctx);
        });
        native_modal
    }

    fn subscribe_to_workspace_toast_stack(
        toast_stack: ViewHandle<DismissibleToastStack<WorkspaceAction>>,
        ctx: &mut ViewContext<Self>,
    ) {
        let workspace_toast_stack = WorkspaceToastStack::handle(ctx);
        ctx.subscribe_to_model(
            &workspace_toast_stack,
            move |_me, _, event, ctx| match event {
                WorkspaceToastStackEvent::AddEphemeralToast { window_id, toast }
                    if *window_id == ctx.window_id() =>
                {
                    toast_stack.update(ctx, |toast_stack, ctx| {
                        toast_stack.add_ephemeral_toast(toast.clone(), ctx)
                    });
                }
                WorkspaceToastStackEvent::AddPersistentToast { window_id, toast }
                    if *window_id == ctx.window_id() =>
                {
                    toast_stack.update(ctx, |toast_stack, ctx| {
                        toast_stack.add_persistent_toast(toast.clone(), ctx)
                    });
                }
                WorkspaceToastStackEvent::RemoveToast {
                    window_id,
                    identifier,
                } if *window_id == ctx.window_id() => {
                    toast_stack.update(ctx, |toast_stack, ctx| {
                        toast_stack.dismiss_older_toasts(identifier, ctx)
                    });
                }
                _ => {}
            },
        );
    }

    /// Subscribes to `WarpConfigUpdateEvent::SettingsErrors` and
    /// `SettingsErrorsCleared` to update the workspace settings-error banner
    /// and mirror the state into the settings pane for its nav-rail footer.
    fn subscribe_to_settings_errors(ctx: &mut ViewContext<Self>) {
        ctx.subscribe_to_model(&WarpConfig::handle(ctx), |me, _, event, ctx| match event {
            WarpConfigUpdateEvent::SettingsErrors(error) => {
                me.settings_file_error = Some(error.clone());
                me.sync_settings_error_state_into_settings_pane(ctx);
                ctx.notify();
            }
            WarpConfigUpdateEvent::SettingsErrorsCleared => {
                me.settings_file_error = None;
                me.sync_settings_error_state_into_settings_pane(ctx);
                ctx.notify();
            }
            _ => {}
        });
    }

    /// Pushes the current settings-file error + banner-dismissal state into
    /// the settings pane so its nav-rail footer ("Open settings file" button
    /// or inline error alert) stays in sync with the workspace banner.
    fn sync_settings_error_state_into_settings_pane(&mut self, ctx: &mut ViewContext<Self>) {
        let error = self.settings_file_error.clone();
        let dismissed = self.settings_error_banner_dismissed;
        self.settings_pane.update(ctx, |view, ctx| {
            view.set_settings_error_state(error, dismissed, ctx);
        });
    }

    pub fn dismiss_older_toasts(&mut self, object_id: &str, ctx: &mut ViewContext<Self>) {
        self.toast_stack.update(ctx, |toast_stack, ctx| {
            toast_stack.dismiss_older_toasts(object_id, ctx);
        });
    }

    pub fn new(
        global_resource_handles: GlobalResourceHandles,
        server_time: Option<Arc<ServerTime>>,
        workspace_setting: NewWorkspaceSource,
        ctx: &mut ViewContext<Self>,
    ) -> Self {
        let GlobalResourceHandles {
            model_event_sender,
            user_default_shell_unsupported_banner_model_handle,
            settings_file_error,
        } = global_resource_handles.clone();

        // Inserting a (window, ModalSizes) pair to the ResizableData singleton. A restored window
        // reads the sizes from the window snapshot. A new window initializes with all default sizes.
        let resizable_data = ResizableData::handle(ctx);
        let window_id = ctx.window_id();
        let has_horizontal_split = workspace_setting.has_horizontal_split();

        let (left_panel_size, right_panel_size) =
            compute_default_panel_widths(ctx, window_id, has_horizontal_split);
        let new_resizable_modal_sizes = match workspace_setting.clone() {
            NewWorkspaceSource::Restored {
                window_snapshot, ..
            } => ModalSizes::from_restored(&window_snapshot, left_panel_size, right_panel_size),
            _ => ModalSizes::default_with_panel_defaults(left_panel_size, right_panel_size),
        };
        resizable_data.update(ctx, |model, _| {
            model.insert(window_id, new_resizable_modal_sizes)
        });

        terminal::platform::init().expect("Terminal platform initialized");

        let tab_bar_overflow_menu = Self::build_tab_bar_overflow_menu(ctx);
        let (tab_right_click_menu, new_session_dropdown_menu) = Self::build_menus(ctx);

        // Subscribe to network changes
        ctx.subscribe_to_model(
            &NetworkStatus::handle(ctx),
            Self::handle_network_status_event,
        );

        let palette =
            ctx.add_typed_action_view(|ctx| CommandPalette::new(NavigationMode::Normal, ctx));
        ctx.subscribe_to_view(&palette, |me, _, event, ctx| {
            me.handle_palette_event(event, ctx);
        });

        let ctrl_tab_palette =
            ctx.add_typed_action_view(|ctx| CommandPalette::new(NavigationMode::CtrlTab, ctx));
        ctx.subscribe_to_view(&ctrl_tab_palette, |me, _, event, ctx| {
            me.handle_palette_event(event, ctx);
        });

        let auth_manager = AuthManager::handle(ctx);
        ctx.subscribe_to_model(&auth_manager, Self::handle_auth_manager_event);

        // Handle theme updates when there is a cloud update to themes while the picker is open.
        ctx.subscribe_to_model(&ThemeSettings::handle(ctx), |me, _, _, ctx| {
            if me.is_theme_chooser_open() {
                me.theme_chooser_view.update(ctx, |view, ctx| {
                    view.handle_theme_change(ctx);
                });
            }
        });

        let bindings_notifier = KeybindingChangedNotifier::handle(ctx);
        ctx.subscribe_to_model(&bindings_notifier, |me, _, event, ctx| {
            me.handle_keybinding_changed(event, ctx);
        });

        let state_handle = WindowManager::handle(ctx);
        ctx.subscribe_to_model(&state_handle, |me, _, event, ctx| {
            me.handle_window_state_change(event, ctx);
        });

        ctx.observe(&RelaunchModel::handle(ctx), |_, _, ctx| {
            ctx.notify();
        });

        let (settings_pane, theme_chooser_view) = Self::build_settings_views(ctx);

        let resource_center_view = Self::build_resource_center_view(ctx);

        let require_login_modal = Self::build_require_login_modal(ctx);

        let auth_override_warning_modal = Self::build_auth_override_warning_modal(ctx);

        let theme_creator_modal = Self::build_theme_creator_modal(ctx);

        let theme_deletion_modal = Self::build_theme_deletion_modal(ctx);

        let zap_launch_view = ctx.add_typed_action_view(ZapLaunchModal::new);
        ctx.subscribe_to_view(&zap_launch_view, |me, _, event, ctx| {
            me.handle_zap_launch_modal_event(event, ctx);
        });

        let close_session_confirmation_dialog = Self::build_close_session_confirmation_dialog(ctx);
        let command_search_view = ctx.add_typed_action_view(CommandSearchView::new);
        ctx.subscribe_to_view(&command_search_view, |me, _, event, ctx| {
            me.handle_command_search_event(event, ctx);
        });

        let working_directories_model =
            ctx.add_model(|_| pane_group::WorkingDirectoriesModel::new());

        let left_panel_views = Self::compute_left_panel_views(ctx);

        let left_panel_view = ctx.add_typed_action_view(|ctx| {
            LeftPanelView::new(
                working_directories_model.clone(),
                left_panel_views.clone(),
                ctx,
            )
        });

        ctx.subscribe_to_view(&left_panel_view, |me, _, event, ctx| {
            me.handle_left_panel_event(event, ctx);
        });

        let right_panel_view = ctx.add_typed_action_view(|ctx| {
            RightPanelView::new(working_directories_model.clone(), ctx)
        });
        ctx.subscribe_to_view(&right_panel_view, |me, _, event, ctx| {
            me.handle_right_panel_event(event.clone(), ctx);
        });

        let autoupdate_handle = AutoupdateState::handle(ctx);
        ctx.subscribe_to_model(&autoupdate_handle, |_view, _handle, evt, ctx| {
            if let AutoupdateStateEvent::UpdateAvailable = evt {
                ctx.notify();
            }
        });

        ctx.subscribe_to_model(&CLIAgentSessionsModel::handle(ctx), |me, _, event, ctx| {
            me.handle_cli_agent_sessions_event(event, ctx);
        });

        ctx.subscribe_to_model(
            &SessionSettings::handle(ctx),
            Self::handle_session_settings_event,
        );

        // When a remote server session finishes its initialize handshake, re-run
        // update_active_session so navigate_to_directory fires now that the
        // client is connected (it may have been skipped on the initial pwd change
        // because the handshake was still in progress).
        #[cfg(feature = "local_fs")]
        if FeatureFlag::SshRemoteServer.is_enabled() {
            ctx.subscribe_to_model(
                &RemoteServerManager::handle(ctx),
                |me, _handle, event, ctx| match event {
                    RemoteServerManagerEvent::SessionConnected { .. } => {
                        me.update_active_session(ctx);
                    }
                    RemoteServerManagerEvent::SetupStateChanged { state, .. }
                        if state.is_failed() =>
                    {
                        me.update_active_session(ctx);
                    }
                    _ => {}
                },
            );
        }

        ctx.subscribe_to_model(&WindowSettings::handle(ctx), |me, _handle, event, ctx| {
            me.handle_window_settings_changed_event(event, ctx);
        });

        let tab_settings_handle = TabSettings::handle(ctx);
        ctx.subscribe_to_model(&tab_settings_handle, |me, _, event, ctx| {
            me.handle_tab_settings_change(event, ctx)
        });

        ctx.subscribe_to_model(&CodeSettings::handle(ctx), |me, _, event, ctx| {
            if matches!(
                event,
                CodeSettingsChangedEvent::ShowProjectExplorer { .. }
                    | CodeSettingsChangedEvent::ShowGlobalSearch { .. }
            ) {
                me.update_left_panel_available_views(ctx);
                ctx.notify();
            }
        });

        let toast_stack =
            ctx.add_typed_action_view(|_| DismissibleToastStack::new(Duration::from_secs(4)));

        // 通知中心 mailbox + toast(只在 HOANotifications feature flag 开启时实例化)。
        let notification_mailbox_view = if FeatureFlag::HOANotifications.is_enabled() {
            let view = ctx.add_typed_action_view(NotificationMailboxView::new);
            ctx.subscribe_to_view(&view, move |me, _, event, ctx| match event {
                NotificationMailboxViewEvent::NavigateToTerminal { terminal_view_id } => {
                    me.current_workspace_state.is_notification_mailbox_open = false;
                    me.tab_bar_pinned_by_popup = false;
                    me.sync_window_button_visibility(ctx);
                    if let Some(stack) = &me.notification_toast_stack {
                        stack.update(ctx, |stack, ctx| stack.set_mailbox_open(false, ctx));
                    }
                    me.handle_action(
                        &WorkspaceAction::FocusTerminalViewInWorkspace {
                            terminal_view_id: *terminal_view_id,
                        },
                        ctx,
                    );
                    ctx.notify();
                }
                NotificationMailboxViewEvent::Dismissed => {
                    me.current_workspace_state.is_notification_mailbox_open = false;
                    me.tab_bar_pinned_by_popup = false;
                    me.sync_window_button_visibility(ctx);
                    if let Some(stack) = &me.notification_toast_stack {
                        stack.update(ctx, |stack, ctx| stack.set_mailbox_open(false, ctx));
                    }
                    me.focus_active_tab(ctx);
                    ctx.notify();
                }
            });
            Some(view)
        } else {
            None
        };

        let notification_toast_stack = if FeatureFlag::HOANotifications.is_enabled() {
            Some(ctx.add_typed_action_view(AgentNotificationToastStack::new))
        } else {
            None
        };

        // 订阅通知 model 事件,以便标题栏 Inbox 按钮上的未读小红点及时刷新。
        if FeatureFlag::HOANotifications.is_enabled() {
            ctx.subscribe_to_model(&NotificationsModel::handle(ctx), |_, _, _event, ctx| {
                ctx.notify()
            });
        }

        let update_toast_stack =
            ctx.add_typed_action_view(|_| DismissibleToastStack::new(Duration::from_secs(4)));

        #[cfg(target_family = "wasm")]
        let wasm_nux_dialog = Self::build_wasm_nux_dialog(ctx);

        #[cfg(target_family = "wasm")]
        let open_in_warp_button = Self::build_open_in_warp_button(ctx);

        #[cfg(target_family = "wasm")]
        let transcript_info_button = Self::build_transcript_info_button(ctx);

        #[cfg(target_family = "wasm")]
        let transcript_details_panel = Self::build_transcript_details_panel(ctx);

        // Subscribe to task updates so the transcript details panel can refresh when task data arrives
        #[cfg(target_family = "wasm")]
        ctx.subscribe_to_model(
            &AgentConversationsModel::handle(ctx),
            |me, _, event, ctx| match event {
                // Update transcript details if task or conversation data is updated
                AgentConversationsModelEvent::TasksUpdated
                | AgentConversationsModelEvent::ConversationUpdated
                | AgentConversationsModelEvent::ConversationArtifactsUpdated { .. } => {
                    me.update_transcript_details_panel_data(ctx);
                }
                _ => {}
            },
        );

        let cached_keybindings = KEYBINDINGS_TO_CACHE
            .iter()
            .map(|name| {
                (
                    String::from(*name),
                    keybinding_name_to_display_string(name, ctx),
                )
            })
            .collect();

        let prompt_editor_modal = Self::build_prompt_editor_modal(ctx);

        Self::subscribe_to_workspace_toast_stack(toast_stack.clone(), ctx);
        Self::subscribe_to_settings_errors(ctx);
        let user_menu = ctx.add_typed_action_view(|_| {
            Menu::new()
                .with_drop_shadow()
                .prevent_interaction_with_other_elements()
        });
        ctx.subscribe_to_view(&user_menu, |me, _, event, ctx| {
            if let MenuEvent::Close { .. } = event {
                me.is_user_menu_open = false;
                ctx.notify();
            }
        });

        let native_modal = Self::build_native_modal_view(ctx);
        // Zap:删除 SharedObjectsCreationDeniedModal 注册(云端 Drive 配额拒绝弹窗)

        ctx.subscribe_to_model(&AISettings::handle(ctx), |me, _, event, ctx| match event {
            AISettingsChangedEvent::IsAnyAIEnabled { .. } => {
                me.update_left_panel_available_views(ctx);
                ctx.notify();
            }
            AISettingsChangedEvent::IsActiveAIEnabled { .. }
            | AISettingsChangedEvent::ThinkingDisplayMode { .. } => {
                ctx.notify();
            }
            AISettingsChangedEvent::ShowAgentNotifications { .. } => {
                // When agent notifications are turned off, close the mailbox if it's open.
                if !*AISettings::as_ref(ctx).show_agent_notifications {
                    me.current_workspace_state.is_notification_mailbox_open = false;
                }
                ctx.notify();
            }
            _ => (),
        });

        ctx.subscribe_to_model(&OneTimeModalModel::handle(ctx), |me, model, event, ctx| {
            let OneTimeModalEvent::VisibilityChanged { is_open } = event;
            if *is_open {
                // Only trigger modal actions if this is the target window.
                // The model has already determined which window should show the modal.
                let model_ref = model.as_ref(ctx);
                if model_ref.target_window_id() == Some(ctx.window_id()) {
                    if model_ref.is_zap_launch_modal_open() {
                        me.focus_zap_launch_modal(ctx);
                    }
                }
            }
            ctx.notify();
        });

        let mut ws = Self {
            tabs: Vec::new(),
            active_tab_index: 0,
            hovered_tab_index: None,
            tab_bar_hover_state: Default::default(),
            traffic_light_mouse_states: Default::default(),
            tab_rename_editor: Self::tab_rename_editor(ctx),
            pane_rename_editor: Self::pane_rename_editor(ctx),
            vertical_tabs_search_input: Self::vertical_tabs_search_input(ctx),
            user_default_shell_unsupported_banner_model_handle,
            auth_state: AuthStateProvider::as_ref(ctx).get().clone(),
            server_time,
            tab_bar_overflow_menu,
            show_tab_bar_overflow_menu: false,
            tab_right_click_menu,
            show_tab_right_click_menu: None,
            new_session_dropdown_menu,
            show_new_session_dropdown_menu: None,
            palette,
            ctrl_tab_palette,
            mouse_states: Default::default(),
            previous_theme: None,
            settings_pane,
            theme_chooser_view,
            current_workspace_state: Default::default(),
            previous_workspace_state: None,
            model_event_sender,
            close_session_confirmation_dialog,
            resource_center_view,
            command_search_view,
            autoupdate_unable_to_update_banner_dismissed: false,
            autoupdate_unable_to_launch_new_version: false,
            settings_file_error,
            settings_error_banner_dismissed: false,
            auth_override_warning_modal,
            require_login_modal,
            theme_creator_modal,
            theme_deletion_modal,
            window_id: ctx.window_id(),
            toast_stack,
            update_toast_stack,
            notification_mailbox_view,
            notification_toast_stack,
            cached_keybindings,
            prompt_editor_modal,
            header_toolbar_editor_modal: Self::build_header_toolbar_editor_modal(ctx),
            header_toolbar_context_menu: Self::build_header_toolbar_context_menu(ctx),
            show_header_toolbar_context_menu: None,
            is_user_menu_open: false,
            tab_bar_pinned_by_popup: false,
            user_menu,
            native_modal,
            file_upload_sessions: Default::default(),
            left_panel_open: false,
            vertical_tabs_panel_open: false,
            bottom_terminal_height: resizable_state_handle(BOTTOM_TERMINAL_DEFAULT_HEIGHT),
            vertical_tabs_panel: Default::default(),
            left_panel_view,
            activity_bar_mouse_states: Default::default(),
            status_bar_mouse_states: Default::default(),
            left_panel_views,
            right_panel_view,
            working_directories_model,

            #[cfg(target_family = "wasm")]
            show_wasm_nux_dialog: WasmNUXDialog::should_display(ctx),
            #[cfg(target_family = "wasm")]
            wasm_nux_dialog,
            #[cfg(target_family = "wasm")]
            open_in_warp_button,
            #[cfg(target_family = "wasm")]
            transcript_info_button,
            #[cfg(target_family = "wasm")]
            #[cfg(target_family = "wasm")]
            transcript_details_panel,
            tab_fixed_width: None,
            zap_launch_modal: zap_launch_view,
            lightbox_view: None,
            pending_pane_group_transfer: false,
            suppress_detach_panes_on_window_close: false,
            is_tab_drag_preview: false,
        };

        ws.configure_new_workspace(workspace_setting, ctx);
        ws.sync_panel_positions_from_config(ctx);
        ws.sync_window_button_visibility(ctx);
        ws.update_titlebar_height(ctx);
        // Seed the settings pane with the initial settings-file error (if
        // any) read from `GlobalResourceHandles`. Subsequent updates are
        // pushed by `subscribe_to_settings_errors` and `dismiss_workspace_banner`.
        ws.sync_settings_error_state_into_settings_pane(ctx);

        let weak_handle = ctx.handle();
        WorkspaceRegistry::handle(ctx).update(ctx, |registry, _| {
            registry.register(window_id, weak_handle);
        });

        ws
    }

    #[cfg(any(test, feature = "integration_tests"))]
    fn handle_task_status_reset(&mut self, pane_group_id: EntityId, ctx: &mut ViewContext<Self>) {
        // Re-render the workspace so the tab indicator picks up the new state.
        let has_tab = self
            .tabs
            .iter()
            .any(|tab| tab.pane_group.id() == pane_group_id);
        if has_tab {
            ctx.notify();
        }
    }

    fn workspace_contains_terminal_view(
        &self,
        terminal_view_id: EntityId,
        ctx: &AppContext,
    ) -> bool {
        self.tabs.iter().any(|tab| {
            tab.pane_group
                .as_ref(ctx)
                .contains_terminal_view(terminal_view_id, ctx)
        })
    }

    fn handle_cli_agent_sessions_event(
        &mut self,
        event: &CLIAgentSessionsModelEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        if matches!(
            event,
            CLIAgentSessionsModelEvent::Started { .. }
                | CLIAgentSessionsModelEvent::StatusChanged { .. }
                | CLIAgentSessionsModelEvent::Ended { .. }
                | CLIAgentSessionsModelEvent::SessionUpdated { .. }
        ) && self.workspace_contains_terminal_view(event.terminal_view_id(), ctx)
        {
            ctx.notify();
        }
    }

    /// Handle session settings changes.
    fn handle_session_settings_event(
        &mut self,
        session_settings: ModelHandle<SessionSettings>,
        event: &SessionSettingsChangedEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        if let SessionSettingsChangedEvent::HonorPS1 { .. } = event {
            let honor_ps1 = *session_settings.as_ref(ctx).honor_ps1;
            for tab in &self.tabs {
                // Each tab has a pane group.
                tab.pane_group.update(ctx, |pane_group, ctx| {
                    pane_group.send_prompt_change_bindkey_to_all_sessions(honor_ps1, ctx);
                });
            }
        }

        // When Notifications settings change, request system notification permissions if needed.
        if let SessionSettingsChangedEvent::Notifications { .. } = event {
            self.request_notification_permissions_if_needed(ctx);
        }
    }

    /// Handle a change to the tab settings.
    fn handle_tab_settings_change(
        &mut self,
        event: &TabSettingsChangedEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            TabSettingsChangedEvent::WorkspaceDecorationVisibility { .. } => {
                self.sync_window_button_visibility(ctx);
                ctx.notify();
            }
            TabSettingsChangedEvent::ShowIndicatorsButton { .. }
            | TabSettingsChangedEvent::NewTabPlacement { .. }
            | TabSettingsChangedEvent::TabCloseButtonPosition { .. }
            | TabSettingsChangedEvent::PreserveActiveTabColor { .. }
            | TabSettingsChangedEvent::ShowActivityBar { .. } => {
                self.sync_window_button_visibility(ctx);
                ctx.notify();
            }
            TabSettingsChangedEvent::UseVerticalTabs { .. } => {
                let vertical_tabs_enabled = *TabSettings::as_ref(ctx).use_vertical_tabs;
                self.vertical_tabs_panel_open = vertical_tabs_enabled;

                if vertical_tabs_enabled {
                    Self::ensure_tabs_panel_in_config(ctx);
                }

                let appearance = Appearance::as_ref(ctx);
                let font_family = appearance.ui_font_family();
                let font_size = Self::tab_rename_editor_font_size(ctx, appearance);
                self.tab_rename_editor.update(ctx, |editor, ctx| {
                    editor.set_font_family(font_family, ctx);
                    editor.set_font_size(font_size, ctx);
                });
                if !vertical_tabs_enabled {
                    self.close_vertical_tabs_settings_popup();
                }
                self.sync_panel_positions_from_config(ctx);
                self.sync_window_button_visibility(ctx);
                ctx.notify();
            }
            TabSettingsChangedEvent::ShowVerticalTabPanelInRestoredWindows { .. } => {
                if FeatureFlag::VerticalTabs.is_enabled()
                    && *TabSettings::as_ref(ctx).use_vertical_tabs
                    && *TabSettings::as_ref(ctx).show_vertical_tab_panel_in_restored_windows
                {
                    self.vertical_tabs_panel_open = true;
                }
                ctx.notify();
            }
            TabSettingsChangedEvent::ShowCodeReviewButton { .. } => {
                // Close the right panel if it's open and the setting was just disabled.
                if !*TabSettings::as_ref(ctx).show_code_review_button {
                    let pane_group = self.active_tab_pane_group().clone();
                    if pane_group.as_ref(ctx).right_panel_open {
                        self.close_right_panel(&pane_group, ctx);
                    }
                }
                ctx.notify();
            }
            TabSettingsChangedEvent::ShowCodeReviewDiffStats { .. } => {
                ctx.notify();
            }
            TabSettingsChangedEvent::DirectoryTabColors { .. } => {
                if FeatureFlag::DirectoryTabColors.is_enabled() {
                    for tab in &mut self.tabs {
                        Self::sync_codebase_tab_color(tab, ctx);
                    }
                }
                ctx.notify();
            }
            TabSettingsChangedEvent::VerticalTabsViewMode { .. }
            | TabSettingsChangedEvent::VerticalTabsTabItemMode { .. }
            | TabSettingsChangedEvent::VerticalTabsPrimaryInfo { .. }
            | TabSettingsChangedEvent::VerticalTabsCompactSubtitle { .. }
            | TabSettingsChangedEvent::UseLatestUserPromptAsConversationTitleInTabNames {
                ..
            }
            | TabSettingsChangedEvent::VerticalTabsShowPrLink { .. }
            | TabSettingsChangedEvent::VerticalTabsShowDiffStats { .. }
            | TabSettingsChangedEvent::ShowTitleBarSearchBar { .. } => {
                ctx.notify();
            }
            TabSettingsChangedEvent::VerticalTabsShowDetailsOnHover { .. } => {
                if !*TabSettings::as_ref(ctx).vertical_tabs_show_details_on_hover {
                    self.vertical_tabs_panel.clear_detail_sidecar();
                }
                ctx.notify();
            }
            TabSettingsChangedEvent::VerticalTabsDisplayGranularity { .. } => {
                let appearance = Appearance::as_ref(ctx);
                let font_size = Self::tab_rename_editor_font_size(ctx, appearance);
                self.tab_rename_editor.update(ctx, |editor, ctx| {
                    editor.set_font_size(font_size, ctx);
                });
                ctx.notify();
            }
            TabSettingsChangedEvent::HeaderToolbarChipSelection { .. } => {
                self.sync_panel_positions_from_config(ctx);
                ctx.notify();
            }
        }
    }

    pub fn is_conversation_transcript_viewer_focused(&self, app: &AppContext) -> bool {
        self.active_tab_pane_group()
            .as_ref(app)
            .active_session_view(app)
            .is_some_and(|view| {
                view.as_ref(app)
                    .model
                    .lock()
                    .is_conversation_transcript_viewer()
            })
    }

    pub fn active_tab_index(&self) -> usize {
        self.active_tab_index
    }

    pub fn is_resource_center_showing(&self) -> bool {
        self.current_workspace_state.is_resource_center_open
    }

    /// Retrieves the Pane Group view for the passed tab index.
    pub fn get_pane_group_view(&self, index: usize) -> Option<&ViewHandle<PaneGroup>> {
        self.tabs.get(index).map(|s| &s.pane_group)
    }

    /// Retrieves the Pane Group view for the passed tab index. Unlike the other
    /// method, this does not check for out of bounds.
    pub fn get_pane_group_view_unchecked(&self, index: usize) -> &ViewHandle<PaneGroup> {
        &self.tabs[index].pane_group
    }

    /// Index of the tab holding the single preview file, if any. At most one exists per window.
    pub fn preview_tab_index(&self, ctx: &AppContext) -> Option<usize> {
        self.tabs.iter().position(|tab| {
            tab.pane_group
                .as_ref(ctx)
                .code_panes(ctx)
                .any(|(_, code_view)| code_view.as_ref(ctx).has_preview_tab())
        })
    }

    /// Index of the tab in this window whose pane group shows `location` in a code pane.
    fn tab_index_showing_file(
        &self,
        location: &crate::code::buffer_location::BufferLocation,
        ctx: &AppContext,
    ) -> Option<usize> {
        let locator = CodeManager::handle(ctx)
            .as_ref(ctx)
            .get_locator_for_location(location)?;
        self.tabs
            .iter()
            .position(|tab| tab.pane_group.id() == locator.pane_group_id)
    }

    pub fn tab_count(&self) -> usize {
        self.tabs.len()
    }

    pub fn tab_views(&self) -> impl Iterator<Item = &ViewHandle<PaneGroup>> {
        self.tabs.iter().map(|s| &s.pane_group)
    }

    /// Gets all sessions in the current workspace.
    pub fn workspace_sessions<'a>(
        &'a self,
        window_id: WindowId,
        app: &'a AppContext,
    ) -> impl Iterator<Item = SessionNavigationData> + 'a {
        self.tabs.iter().flat_map(move |tab| {
            // Each tab has a pane group
            let pane_group_id = tab.pane_group.id();
            let view = tab.pane_group.as_ref(app);

            view.pane_sessions(pane_group_id, window_id, app)
        })
    }

    pub fn set_server_time(&mut self, server_time: Arc<ServerTime>) {
        self.server_time = Some(server_time);
    }

    /// Returns the PaneGroup view handle for the currently active tab.
    pub fn active_tab_pane_group(&self) -> &ViewHandle<PaneGroup> {
        self.get_pane_group_view(self.active_tab_index)
            .expect("Active tab index entry should exist")
    }

    /// Attempts to get selected text from the focused pane.
    /// Returns None if there is no selection, multiple selections, or an empty selection.
    /// Supports code, notebook, AI document, and terminal panes.
    fn get_selected_text_from_focused_view(&self, ctx: &AppContext) -> Option<String> {
        self.active_tab_pane_group()
            .as_ref(ctx)
            .selected_text_from_focused_pane(ctx)
    }

    fn update_window_title(&self, ctx: &mut ViewContext<Self>) {
        let Some(tab) = self.tabs.get(self.active_tab_index) else {
            log::warn!(
                "Tried to update window title but active tab index ({}) was out of range 0..{}",
                self.active_tab_index,
                self.tabs.len()
            );
            return;
        };
        let tab_title = tab.pane_group.as_ref(ctx).display_title(ctx);

        let window_title = truncate_from_end(&tab_title, MAX_WINDOW_TITLE_LENGTH);

        let window_id = ctx.window_id();
        ctx.windows().set_window_title(window_id, &window_title);
    }

    pub fn list_tab_pane_groups(&self, app: &AppContext) -> Vec<TabPaneGroupIdentifiers> {
        self.tabs
            .iter()
            .enumerate()
            .map(|(tab_idx, tab)| {
                let pane_group_id = tab.pane_group.id();
                let pane_group = tab.pane_group.as_ref(app);

                let pane_ids = pane_group.terminal_pane_ids();
                let terminal_ids = pane_ids
                    .into_iter()
                    .filter_map(|pane_id| {
                        let terminal_view = pane_group.terminal_view_from_pane_id(pane_id, app)?;
                        Some(terminal_view.id())
                    })
                    .collect::<Vec<_>>();

                TabPaneGroupIdentifiers {
                    tab_idx,
                    pane_group_id,
                    terminal_ids,
                }
            })
            .collect::<Vec<_>>()
    }

    /// Shows the notification error in the specific pane.
    pub fn show_notification_error(
        &mut self,
        notification_error: NotificationSendError,
        pane_group_id: EntityId,
        pane_id: PaneId,
        ctx: &mut ViewContext<Self>,
    ) {
        if let Some(tab) = self
            .tabs
            .iter()
            .find(|tab_data| tab_data.pane_group.id() == pane_group_id)
        {
            tab.pane_group.update(ctx, |view, ctx| {
                view.show_notification_error(notification_error, pane_id, ctx);
            });

            ctx.notify();
        }
    }

    #[cfg(feature = "local_fs")]
    fn get_active_session(&self, ctx: &mut ViewContext<Self>) -> Option<Arc<Session>> {
        let pane_group = self.active_tab_pane_group();
        pane_group
            .as_ref(ctx)
            .active_session_id(ctx)
            .and_then(|session_id| {
                pane_group
                    .as_ref(ctx)
                    .terminal_view_from_pane_id(session_id, ctx)
            })
            .and_then(|tv| {
                let tv_ref = tv.as_ref(ctx);
                let session_id = tv_ref.active_block_session_id()?;
                tv_ref.sessions_model().as_ref(ctx).get(session_id)
            })
    }

    fn join_slack(&mut self, ctx: &mut ViewContext<Self>) {
        ctx.open_url(links::SLACK_URL);
    }

    fn view_user_docs(&mut self, ctx: &mut ViewContext<Self>) {
        ctx.open_url(links::USER_DOCS_URL);
    }

    fn view_privacy_policy(&mut self, ctx: &mut ViewContext<Self>) {
        ctx.open_url(links::PRIVACY_POLICY_URL);
    }

    fn send_feedback(&mut self, ctx: &mut ViewContext<Self>) {
        ctx.open_url(&links::feedback_form_url());
    }

    fn read_from_active_terminal_view<T>(
        &self,
        ctx: &AppContext,
        accessor: impl FnOnce(&TerminalView) -> T,
    ) -> Option<T> {
        self.get_pane_group_view(self.active_tab_index)
            .and_then(|view| {
                view.read(ctx, |pane_group, ctx| {
                    pane_group
                        .active_session_view(ctx)
                        .map(|terminal_view_handle| {
                            terminal_view_handle.read(ctx, |terminal, _| accessor(terminal))
                        })
                })
            })
    }

    pub fn active_terminal_id(&self, app: &AppContext) -> Option<EntityId> {
        self.read_from_active_terminal_view(app, |terminal| terminal.id())
    }

    /// Gets the ID of the active terminal session, if any.
    pub fn active_session_id(&self, ctx: &ViewContext<Self>) -> Option<SessionId> {
        self.get_pane_group_view(self.active_tab_index)
            .and_then(|view| {
                view.read(ctx, |pane_group, ctx| {
                    pane_group
                        .active_session_view(ctx)
                        .and_then(|terminal_view_handle| {
                            terminal_view_handle
                                .read(ctx, |terminal, _| terminal.active_block_session_id())
                        })
                })
            })
    }

    fn check_and_trigger_onboarding(&mut self, ctx: &mut ViewContext<Self>) -> bool {
        // Zap: 去掉首次打开的 agentic suggestions 欢迎块教程。仍把用户标记为
        // onboarded,避免下游(如 telemetry banner)把已用户当新用户处理。
        if !self.auth_state.is_onboarded().unwrap_or_default() {
            AuthManager::handle(ctx).update(ctx, |auth_manager, ctx| {
                auth_manager.set_user_onboarded(ctx);
            });
        }
        false
    }

    fn open_settings_pane(
        &mut self,
        page: Option<SettingsSection>,
        search_query: Option<&str>,
        ctx: &mut ViewContext<Self>,
    ) {
        // Ensure there is only one settings pane per window
        let settings_pane_manager = SettingsPaneManager::handle(ctx);
        if let Some(locator) = settings_pane_manager.as_ref(ctx).find_pane(ctx.window_id()) {
            // Update to new page if specified
            if let Some(page) = page {
                self.settings_pane.update(ctx, |settings_pane, ctx| {
                    settings_pane.set_and_refresh_current_page(page, ctx);
                    if let Some(search_query) = search_query {
                        settings_pane.set_search_query(search_query, ctx);
                    }
                });
            }
            // Navigate to and focus existing pane
            self.focus_pane(locator, ctx);
            return;
        }

        let ps1_grid_info = self.active_session_ps1_grid_info(ctx);
        // Open new tab and update current page
        self.settings_pane.update(ctx, move |settings_pane, ctx| {
            // TODO: This check shouldn't be necessary, but `active_session_ps1_grid_info` returns
            // None when the active tab has no running terminal sessions, e.g. if it contains only
            // notebooks/workflow panes.
            if ps1_grid_info.is_some() {
                settings_pane.set_ps1_info(ps1_grid_info, ctx);
            }
        });

        let panes_layout = PanesLayout::Snapshot(Box::new(PaneNodeSnapshot::Leaf(LeafSnapshot {
            is_focused: true,
            custom_vertical_tabs_title: None,
            contents: LeafContents::Settings(SettingsPaneSnapshot::Local {
                current_page: page.unwrap_or_default(),
                search_query: search_query.map(|s| s.to_owned()),
            }),
        })));
        self.add_tab_with_pane_layout(
            panes_layout,
            Arc::new(HashMap::new()),
            Some(crate::t!("settings-title")),
            ctx,
        );
    }

    // Zap Wave 7-3:`open_environment_management_pane` 随 ambient-agent UI 子系统
    // 物理删。

    pub(super) fn active_session_view(
        &self,
        ctx: &mut ViewContext<Self>,
    ) -> Option<ViewHandle<TerminalView>> {
        self.active_tab_pane_group()
            .read(ctx, |pane_group, ctx| pane_group.active_session_view(ctx))
    }

    fn close_vertical_tabs_settings_popup(&mut self) {
        self.vertical_tabs_panel.show_settings_popup = false;
    }

    pub fn toggle_keybindings_page(&mut self, ctx: &mut ViewContext<Self>) {
        if !self.current_workspace_state.is_resource_center_open {
            self.resource_center_view
                .update(ctx, |resource_center_view, ctx| {
                    resource_center_view.show(ctx)
                });

            // Open side panel
            self.current_workspace_state.is_resource_center_open = true;
            send_telemetry_from_ctx!(TelemetryEvent::KeybindingsPageOpened, ctx);
        } else {
            // Close side panel
            self.current_workspace_state.is_resource_center_open = false;
            self.focus_active_tab(ctx);
        }

        ctx.notify();
    }

    fn is_input_box_visible(&self, app: &AppContext) -> bool {
        if let (Some(terminal_model), Some(terminal_view)) = (
            self.get_active_session_terminal_model(app),
            self.active_tab_pane_group()
                .as_ref(app)
                .active_session_view(app),
        ) {
            terminal_view.read(app, |view, ctx| {
                view.is_input_box_visible(&terminal_model.lock(), ctx)
            })
        } else {
            false
        }
    }

    fn handle_require_login_modal_event(
        &mut self,
        event: &AuthViewEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            AuthViewEvent::Close => {
                self.current_workspace_state.is_require_login_modal_open = false;
                ctx.notify();
            }
        }
    }

    /// Returns the pane group with the matching EntityId, or None if it doesn't exist.
    fn get_pane_group_view_with_id(&self, id: EntityId) -> Option<&ViewHandle<PaneGroup>> {
        self.tab_views().find(|view| view.id() == id)
    }

    fn handle_close_session_confirmation_dialog_event(
        &mut self,
        event: &CloseSessionConfirmationEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            CloseSessionConfirmationEvent::Cancel => {
                self.current_workspace_state
                    .is_close_session_confirmation_dialog_open = false;
                ctx.notify();
            }
            CloseSessionConfirmationEvent::CloseSession {
                dont_show_again,
                open_confirmation_source,
            } => {
                if *dont_show_again {
                    if let Err(e) = SessionSettings::handle(ctx).update(ctx, |settings, ctx| {
                        settings.should_confirm_close_session.set_value(false, ctx)
                    }) {
                        log::error!(
                            "Failed to set should_confirm_close_session setting to false: {e}"
                        );
                    };
                }
                match *open_confirmation_source {
                    OpenDialogSource::CloseTab { tab_index } => {
                        self.remove_tab(tab_index, true, true, ctx);
                    }
                    OpenDialogSource::ClosePane {
                        pane_group_id,
                        pane_id,
                    } => {
                        self.close_pane(pane_group_id, pane_id, ctx);
                    }
                    OpenDialogSource::CloseTabsDirection {
                        tab_index,
                        direction,
                    } => {
                        self.close_tabs_direction(tab_index, direction, true, ctx);
                    }
                    OpenDialogSource::CloseOtherTabs { tab_index } => {
                        self.close_other_tabs(tab_index, true, ctx);
                    }
                }
                self.current_workspace_state
                    .is_close_session_confirmation_dialog_open = false;
                ctx.notify();
            }
        }
    }

    fn handle_auth_manager_event(
        &mut self,
        _handle: ModelHandle<AuthManager>,
        event: &AuthManagerEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            AuthManagerEvent::AttemptedLoginGatedFeature { auth_view_variant } => {
                self.open_require_login_modal(*auth_view_variant, ctx)
            }
            AuthManagerEvent::AuthComplete => {}
            _ => {
                ctx.notify();
            }
        }
    }

    pub fn toggle_block_snackbar(&mut self, ctx: &mut ViewContext<Self>) {
        BlockListSettings::handle(ctx).update(ctx, |blocklist_settings, ctx| {
            report_if_error!(blocklist_settings
                .snackbar_enabled
                .toggle_and_save_value(ctx));
        });
    }

    pub fn toggle_error_underlining(&mut self, ctx: &mut ViewContext<Self>) {
        InputSettings::handle(ctx).update(ctx, |input_settings, ctx| {
            report_if_error!(input_settings.error_underlining.toggle_and_save_value(ctx));
        });
    }

    pub fn toggle_syntax_highlighting(&mut self, ctx: &mut ViewContext<Self>) {
        InputSettings::handle(ctx).update(ctx, |input_settings, ctx| {
            report_if_error!(input_settings
                .syntax_highlighting
                .toggle_and_save_value(ctx));
        });
    }

    pub fn change_cursor(&mut self, cursor_shape: Cursor, ctx: &mut ViewContext<Self>) {
        ctx.set_cursor_shape(cursor_shape);
        ctx.notify();
    }

    pub fn set_a11y_verbosity(
        &mut self,
        verbosity: AccessibilityVerbosity,
        ctx: &mut ViewContext<Self>,
    ) {
        AccessibilitySettings::handle(ctx).update(ctx, |accessibility_settings, ctx| {
            report_if_error!(accessibility_settings
                .a11y_verbosity
                .set_value(verbosity, ctx));
        });
    }

    pub fn open_autoupdate_failure_link(&mut self, ctx: &mut ViewContext<Self>) {
        ctx.open_url("");
    }

    /// How to render the tab bar.
    fn tab_bar_mode(&self, app: &AppContext) -> ShowTabBar {
        // Drag-preview windows always show the tab bar inline; the user
        // is literally holding the tab they detached, so it must remain
        // visible regardless of the user's hover/fullscreen settings.
        if self.is_tab_drag_preview {
            return ShowTabBar::Stacked;
        }

        if !FeatureFlag::FullScreenZenMode.is_enabled() {
            return ShowTabBar::default();
        }

        let is_fullscreen = app
            .windows()
            .platform_window(self.window_id)
            .is_some_and(|window| window.fullscreen_state() == FullscreenState::Fullscreen);

        let is_hovered = self
            .tab_bar_hover_state
            .lock()
            .is_ok_and(|state| state.is_hovered())
            || self.traffic_light_mouse_states.are_traffic_lights_hovered();

        // Check if any of the menus/popups rendered relative to the tab bar are open.
        let is_vertical_tabs_active = FeatureFlag::VerticalTabs.is_enabled()
            && *TabSettings::as_ref(app).use_vertical_tabs
            && self.vertical_tabs_panel_open;
        let is_tab_menu_open = self.show_tab_bar_overflow_menu
            || (self.show_tab_right_click_menu.is_some() && !is_vertical_tabs_active)
            || (self.show_new_session_dropdown_menu.is_some() && !is_vertical_tabs_active)
            || self.is_user_menu_open
            || self.tab_bar_pinned_by_popup;

        // Check if any panes are being dragged (potentially into a new tab).
        let is_pane_being_dragged = self
            .active_tab_pane_group()
            .as_ref(app)
            .any_pane_being_dragged(app);

        let workspace_decoration_visibility = TabSettings::as_ref(app)
            .workspace_decoration_visibility
            .value();

        let hovered_visibility = if is_pane_being_dragged || is_hovered || is_tab_menu_open {
            ShowTabBar::Stacked
        } else {
            ShowTabBar::Hidden
        };

        match workspace_decoration_visibility {
            WorkspaceDecorationVisibility::OnHover => hovered_visibility,
            // If the tab bar is hidden when fullscreen, show/hide on hover.
            WorkspaceDecorationVisibility::HideFullscreen if is_fullscreen => hovered_visibility,
            // If the user always wants a tab bar OR the window isn't fullscreen, make it
            // persistently stacked above the content area.
            _ => ShowTabBar::Stacked,
        }
    }

    #[cfg(target_os = "macos")]
    pub fn sync_window_button_visibility(&self, ctx: &mut ViewContext<Self>) {
        use warpui::platform::mac::WindowExt;
        let show = if FeatureFlag::FullScreenZenMode.is_enabled()
            && TabSettings::as_ref(ctx)
                .workspace_decoration_visibility
                .value()
                == &WorkspaceDecorationVisibility::OnHover
        {
            self.tab_bar_mode(ctx).has_tab_bar()
        } else {
            TabSettings::as_ref(ctx)
                .workspace_decoration_visibility
                .show_window_decorations()
        };
        if let Some(platform_window) = ctx.windows().platform_window(ctx.window_id()) {
            platform_window.as_ref().set_window_buttons(show);
        }
    }

    #[cfg(not(target_os = "macos"))]
    pub fn sync_window_button_visibility(&self, _: &mut ViewContext<Self>) {
        // Only macOS uses native window buttons.
    }

    /// Updates the titlebar height to match the scaled tab bar height.
    pub fn update_titlebar_height(&self, ctx: &mut ViewContext<Self>) {
        let zoom_factor = WindowSettings::as_ref(ctx).zoom_level.as_zoom_factor();
        let scaled_tab_bar_height = (TOTAL_TAB_BAR_HEIGHT * zoom_factor) as f64;

        if let Some(platform_window) = ctx.windows().platform_window(ctx.window_id()) {
            platform_window
                .as_ref()
                .set_titlebar_height(scaled_tab_bar_height);
        }
    }

    fn request_notification_permissions_if_needed(&mut self, ctx: &mut ViewContext<Self>) {
        // Request permissions any time notifications are currently enabled.
        let current_mode = SessionSettings::as_ref(ctx).notifications.value().mode;

        if current_mode == NotificationsMode::Enabled {
            ctx.request_desktop_notification_permissions(move |view, outcome, ctx| {
                match &outcome {
                    RequestPermissionsOutcome::Accepted => (),
                    RequestPermissionsOutcome::PermissionsDenied => {
                        // Show a helpful toast if the user denied permissions.
                        let url = NOTIFICATIONS_TROUBLESHOOT_URL.to_string();
                        view.toast_stack.update(ctx, |toast_stack, ctx| {
                            let toast = DismissibleToast::error(
                                crate::t!("workspace-notification-permission-denied-toast"),
                            )
                            .with_link(
                                ToastLink::new(crate::t!(
                                    "workspace-troubleshoot-notifications-link"
                                ))
                                .with_href(url),
                            );
                            toast_stack.add_persistent_toast(toast, ctx);
                        });
                    }
                    RequestPermissionsOutcome::OtherError { error_message } => {
                        log::error!(
                            "Unknown error when requesting notification permissions. error_msg: {error_message}"
                        );
                    }
                }
                send_telemetry_from_ctx!(
                    TelemetryEvent::NotificationsRequestPermissionsOutcome { outcome },
                    ctx
                );
            });

            send_telemetry_from_ctx!(
                TelemetryEvent::NotificationPermissionsRequested {
                    source: NotificationsTurnedOnSource::Settings,
                    trigger: None
                },
                ctx
            );
        }
    }

    fn toggle_notifications(&mut self, ctx: &mut ViewContext<Self>) {
        let current_settings = SessionSettings::as_ref(ctx).notifications.value().clone();
        let previous_mode = current_settings.mode;
        let new_mode = match previous_mode {
            NotificationsMode::Unset | NotificationsMode::Dismissed => NotificationsMode::Enabled,
            NotificationsMode::Enabled => NotificationsMode::Disabled,
            NotificationsMode::Disabled => NotificationsMode::Enabled,
        };

        SessionSettings::handle(ctx).update(ctx, |settings, ctx| {
            let new_notifications = NotificationsSettings {
                mode: new_mode,
                ..current_settings
            };
            if let Err(e) = settings.notifications.set_value(new_notifications, ctx) {
                log::error!("Error persisting notifications setting: {e}");
            }
        });
    }

    fn open_require_login_modal(&mut self, variant: AuthViewVariant, ctx: &mut ViewContext<Self>) {
        self.require_login_modal.update(ctx, |modal, ctx| {
            modal.set_variant(ctx, variant);
        });

        self.close_all_overlays(ctx);
        self.current_workspace_state.is_require_login_modal_open = true;
        ctx.focus(&self.require_login_modal);
        ctx.notify();
    }

    fn manual_check_for_update(&self, ctx: &mut ViewContext<Self>) {
        AutoupdateState::handle(ctx).update(ctx, |autoupdate_state, ctx| {
            autoupdate_state.manually_check_for_update(ctx);
        });
    }

    fn handle_settings_pane_event(
        &mut self,
        event: &SettingsViewEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            // Zap 去中心化分支:`CheckForUpdate` / `ZapDrive` 事件 arm 随
            // `SettingsViewEvent` 中同名 variant 一同物理删。手动检查更新仍可
            // 由 `WorkspaceAction::CheckForUpdate`(`workspace:check_for_updates` binding)
            // 触发;Zap Drive 仍可由 `WorkspaceAction::ZapDrive` 触发。
            SettingsViewEvent::Pane(_) | SettingsViewEvent::StartResize => {}
            SettingsViewEvent::ShowToast { message, flavor } => {
                self.toast_stack.update(ctx, |toast_stack, ctx| {
                    toast_stack
                        .add_ephemeral_toast(DismissibleToast::new(message.clone(), *flavor), ctx);
                });
            }
        }
    }

    fn refresh_working_directories_for_pane_group(
        &mut self,
        pane_group: &ViewHandle<PaneGroup>,
        ctx: &mut ViewContext<Self>,
    ) {
        let pane_group_id = pane_group.id();
        let terminal_cwds: Vec<(EntityId, String)> = pane_group
            .as_ref(ctx)
            .terminal_view_working_directories(ctx)
            .filter_map(|(id, cwd)| cwd.map(|c| (id, c)))
            .collect();
        let code_local_paths: Vec<(EntityId, String)> = pane_group
            .as_ref(ctx)
            .code_view_local_paths(ctx)
            .filter_map(|(id, cwd)| cwd.map(|c| (id, c)))
            .collect();
        let notebook_local_paths: Vec<(EntityId, String)> = pane_group
            .as_ref(ctx)
            .file_notebook_local_paths(ctx)
            .filter_map(|(id, cwd)| cwd.map(|c| (id, c)))
            .collect();
        let local_paths: Vec<(EntityId, String)> = code_local_paths
            .into_iter()
            .chain(notebook_local_paths)
            .collect();

        // Get the focused terminal ID to prioritize it in the repo_to_terminal map
        let focused_terminal_id = pane_group
            .as_ref(ctx)
            .active_session_view(ctx)
            .map(|terminal_view| terminal_view.id());

        self.working_directories_model.update(ctx, |model, ctx| {
            model.refresh_working_directories_for_pane_group(
                pane_group_id,
                terminal_cwds,
                local_paths,
                focused_terminal_id,
                ctx,
            );
        });
    }

    fn handle_resource_center_event(
        &mut self,
        event: &ResourceCenterEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            ResourceCenterEvent::Close => {
                self.current_workspace_state.is_resource_center_open = false;
                ctx.notify();
            }
            ResourceCenterEvent::Escape => {
                // Calls terminal view focus to determine where focus should be
                if let Some(pane_group_handle) = self.get_pane_group_view(self.active_tab_index) {
                    pane_group_handle.update(ctx, |pane_group, ctx| {
                        if let Some(terminal_view_handle) = pane_group.active_session_view(ctx) {
                            terminal_view_handle.update(ctx, |terminal, ctx| {
                                terminal.redetermine_global_focus(ctx);
                            });
                        }
                    });
                }
            }
        };
    }

    fn get_active_input_view_handle(&self, app: &AppContext) -> Option<ViewHandle<Input>> {
        app.view(self.active_tab_pane_group())
            .active_session_view(app)
            .map(|terminal_view_handle| app.view(&terminal_view_handle).input().clone())
    }

    fn get_active_session_terminal_model(
        &self,
        app: &AppContext,
    ) -> Option<Arc<FairMutex<TerminalModel>>> {
        self.active_tab_pane_group()
            .as_ref(app)
            .active_session_terminal_model(app)
    }

    /// Replace the active terminal input's buffer with `contents`. Adds to the
    /// undo stack.
    pub fn set_active_terminal_input_contents_and_focus_app(
        &mut self,
        contents: &str,
        ctx: &mut ViewContext<Self>,
    ) {
        let window_id = ctx.window_id();

        if let Some(active_input_view_handle) = self.get_active_input_view_handle(ctx) {
            active_input_view_handle.update(ctx, |input_view, input_ctx| {
                input_view.replace_buffer_content(contents, input_ctx);
            });

            ctx.windows().show_window_and_focus_app(window_id);

            ctx.notify();
        } else {
            log::error!("workspace::view::fill_input(): no active input view handle to fill");
        }
    }

    /// Insert the given command that should open a subshell. And set a flag that we should
    /// automatically bootstrap AKA "warpify" that subshell if we support it. No-op if there is
    /// no active terminal session.
    pub fn insert_subshell_command_and_bootstrap_if_supported(
        &mut self,
        command: &str,
        shell: Option<ShellType>,
        ctx: &mut ViewContext<Self>,
    ) {
        self.active_tab_pane_group()
            .update(ctx, |pane_group_view, pane_group_ctx| {
                pane_group_view
                    .active_session_view(pane_group_ctx)
                    .map(|terminal_view_handle| {
                        terminal_view_handle.update(
                            pane_group_ctx,
                            |terminal_view, terminal_view_ctx| {
                                terminal_view.insert_subshell_command_and_bootstrap_if_supported(
                                    command,
                                    shell,
                                    terminal_view_ctx,
                                );
                            },
                        )
                    })
            });
    }

    /// Update the active session model state.
    fn update_active_session(&mut self, ctx: &mut ViewContext<Self>) {
        let pane_group_handle = self.active_tab_pane_group();
        let file_tree_and_global_search_are_enabled = {
            #[cfg(feature = "local_fs")]
            {
                Self::should_enable_file_tree_and_global_search_for_pane_group(
                    self.active_tab_pane_group().as_ref(ctx),
                )
            }

            #[cfg(not(feature = "local_fs"))]
            {
                false
            }
        };

        // Update working directories for the current pane group
        let pane_group_handle = pane_group_handle.clone();
        self.refresh_working_directories_for_pane_group(&pane_group_handle, ctx);

        if let Some(terminal_handle) = pane_group_handle.as_ref(ctx).active_session_view(ctx) {
            #[cfg_attr(not(feature = "local_fs"), allow(unused_variables))]
            let (
                session,
                path_if_local,
                is_local,
                is_wsl_session,
                session_id,
                pwd,
                has_pending_ssh,
            ) = terminal_handle.read(ctx, |terminal, ctx| {
                let active_session_id = terminal.active_block_session_id();
                let session =
                    active_session_id.and_then(|id| terminal.sessions_model().as_ref(ctx).get(id));
                let path_if_local = terminal.active_session_path_if_local(ctx);
                let is_local = terminal.active_session_is_local(ctx);
                let is_wsl_session = session.as_ref().map(|s| s.is_wsl()).unwrap_or(false);
                let pwd = terminal.pwd();
                let has_pending_ssh = terminal.has_pending_ssh_command();
                (
                    session,
                    path_if_local,
                    is_local,
                    is_wsl_session,
                    active_session_id,
                    pwd,
                    has_pending_ssh,
                )
            });

            let window_id = ctx.window_id();
            let path_if_local_clone = path_if_local.clone();
            ActiveSession::handle(ctx).update(ctx, |active_session, ctx| {
                active_session.set_session_state(
                    window_id,
                    session,
                    path_if_local_clone.clone(),
                    Some(terminal_handle.id()),
                    ctx,
                );
            });

            let is_remote = matches!(is_local, Some(false));
            let is_unsupported_session = is_wsl_session;

            // Check whether this remote session has an active remote server
            // connection (or is in the process of connecting). This is only
            // true for Auto SSH Warpification (mode 1) sessions where
            // `connect_session` was called at `InitShell` time.
            let has_remote_server = is_remote
                && FeatureFlag::SshRemoteServer.is_enabled()
                && session_id.is_some_and(|sid| {
                    RemoteServerManager::as_ref(ctx).is_session_potentially_active(sid)
                });

            // When the session has a remote server, tell it about the current
            // directory so it can start indexing and push repo metadata back.
            #[cfg(feature = "local_fs")]
            if has_remote_server {
                if let (Some(sid), Some(cwd)) = (session_id, pwd.clone()) {
                    RemoteServerManager::handle(ctx).update(ctx, |mgr, ctx| {
                        mgr.navigate_to_directory(sid, cwd.clone(), ctx);
                    });
                }
            }

            let enablement = CodingPanelEnablementState::from_session_env(
                file_tree_and_global_search_are_enabled,
                is_remote,
                is_unsupported_session,
                has_remote_server,
            );

            // When an SSH command is running (pending host set + block
            // still long-running), the old local session is still active
            // so the enablement computes as `Enabled`. Override to
            // `PendingRemoteSession` so the file tree shows loading
            // instead of the stale local tree.
            let enablement =
                if has_pending_ssh && matches!(enablement, CodingPanelEnablementState::Enabled) {
                    CodingPanelEnablementState::PendingRemoteSession
                } else {
                    enablement
                };

            self.left_panel_view.update(ctx, |left_panel, ctx| {
                left_panel.update_coding_panel_enablement(enablement, ctx);
            });

            #[cfg(feature = "local_fs")]
            {
                self.right_panel_view.update(ctx, |right_panel, ctx| {
                    right_panel.update_session_env(is_remote, is_wsl_session, ctx);
                });

                if self.active_tab_pane_group().as_ref(ctx).right_panel_open {
                    self.setup_code_review_panel(None, ctx);
                }
            }
        } else {
            let enablement = CodingPanelEnablementState::from_session_env(
                file_tree_and_global_search_are_enabled,
                false,
                false,
                false,
            );

            self.left_panel_view.update(ctx, |left_panel, ctx| {
                left_panel.update_coding_panel_enablement(enablement, ctx);
            });

            #[cfg(feature = "local_fs")]
            {
                self.right_panel_view.update(ctx, |right_panel, ctx| {
                    right_panel.update_session_env(false, false, ctx);
                });
            }
        }
    }

    /// Inserts given command into active Input Editor, optionally replacing the current buffer. No-ops if
    /// there is no active terminal pane open, with an input box active.
    fn insert_in_input(
        &mut self,
        content: &str,
        replace_buffer: bool,
        should_submit: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        let active_input_handle = self.get_active_input_view_handle(ctx);

        if let Some(active_input_handle) = active_input_handle {
            active_input_handle.update(ctx, |input, ctx| {
                if replace_buffer {
                    input.replace_buffer_content(content, ctx);
                } else {
                    input.append_to_buffer(content, ctx);
                }

                if should_submit {
                    input.input_enter(ctx);
                }
                ctx.notify();
            });
        }
    }

    fn handle_window_settings_changed_event(
        &mut self,
        event: &WindowSettingsChangedEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            WindowSettingsChangedEvent::BackgroundOpacity { .. } => {
                ctx.notify();
            }
            WindowSettingsChangedEvent::LeftPanelVisibilityAcrossTabs { .. } => {
                if self.left_panel_visibility_across_tabs_enabled(ctx) {
                    self.left_panel_open = self
                        .active_tab_pane_group()
                        .read(ctx, |pane_group, _| pane_group.left_panel_open);
                }
            }
            WindowSettingsChangedEvent::ZoomLevel { .. } => {
                self.update_titlebar_height(ctx);
            }
            _ => {}
        }
    }

    fn apply_update(&mut self, ctx: &mut ViewContext<Self>) {
        if let Ok(autoupdate::ReadyForRelaunch::Yes) = autoupdate::apply_update(self, ctx) {
            autoupdate::initiate_relaunch_for_update(ctx);
        }
        self.close_tab_bar_overflow_menu(ctx);
    }

    fn download_new_version(&mut self, ctx: &mut ViewContext<Self>) {
        autoupdate::manually_download_new_version(ctx);
        self.close_tab_bar_overflow_menu(ctx);
    }

    fn active_session_ps1_grid_info(&self, app: &AppContext) -> Option<(BlockGrid, SizeInfo)> {
        self.get_active_session_terminal_model(app)
            .and_then(|model| {
                let lock = model.lock();
                lock.prompt_grid()
                    .cloned()
                    .zip(Some(*lock.block_list().size()))
            })
            .or_else(|| {
                (0..self.tabs.len()).find_map(|i| {
                    self.get_pane_group_view(i)?
                        .as_ref(app)
                        .active_session_terminal_model(app)
                        .and_then(|model| {
                            let lock = model.lock();
                            lock.prompt_grid()
                                .cloned()
                                .zip(Some(*lock.block_list().size()))
                        })
                })
            })
    }

    pub fn show_native_modal(
        &mut self,
        dialog: AlertDialogWithCallbacks<AppModalCallback>,
        ctx: &mut ViewContext<Self>,
    ) {
        self.native_modal.update(ctx, |view, ctx| {
            view.set_alert_dialog(dialog);
            ctx.notify();
        });
        self.current_workspace_state.is_native_quit_modal_open = true;
        ctx.focus(&self.native_modal);
        ctx.notify();
    }

    fn handle_native_modal_event(&mut self, event: &NativeModalEvent, ctx: &mut ViewContext<Self>) {
        match event {
            NativeModalEvent::Close => {
                self.current_workspace_state.is_native_quit_modal_open = false;
                ctx.notify();
            }
        }
    }

    /// Mock pressing a button on the native quit modal. This function has an unusual signature so
    /// that the workspace view is not borrowed while the button press is handled.
    #[cfg(any(test, feature = "integration_tests"))]
    pub fn press_native_modal_button(
        handle: &ViewHandle<Self>,
        button_index: usize,
        app: &mut AppContext,
    ) {
        use super::native_modal::NativeModalAction;
        let modal_handle = handle.as_ref(app).native_modal.clone();
        modal_handle.update(app, |modal, ctx| {
            modal.handle_action(&NativeModalAction::TriggerButtonCallback(button_index), ctx);
        });
    }

    #[cfg(any(test, feature = "integration_tests"))]
    pub fn is_native_quit_modal_open(&self, ctx: &AppContext) -> bool {
        self.current_workspace_state.is_native_quit_modal_open
            && self.native_modal.as_ref(ctx).has_alert_dialog()
    }

    fn show_settings(&mut self, ctx: &mut ViewContext<Self>) {
        self.show_settings_with_section(None, ctx);
    }

    fn show_settings_with_section(
        &mut self,
        section: Option<SettingsSection>,
        ctx: &mut ViewContext<Self>,
    ) {
        self.close_all_overlays(ctx);
        self.open_settings_pane(section, None, ctx);
    }

    fn show_settings_with_search(
        &mut self,
        search_query: &str,
        section: Option<SettingsSection>,
        ctx: &mut ViewContext<Self>,
    ) {
        self.close_all_overlays(ctx);
        self.open_settings_pane(section, Some(search_query), ctx);
    }

    pub fn show_keyboard_settings(
        &mut self,
        keybinding_name: Option<&str>,
        ctx: &mut ViewContext<Self>,
    ) {
        self.show_settings_with_section(Some(SettingsSection::Keybindings), ctx);
        if let Some(keybinding_name) = keybinding_name {
            self.settings_pane.update(ctx, |settings_pane, ctx| {
                settings_pane.search_for_keybinding(keybinding_name, ctx);
            });
        }
    }

    fn toggle_mouse_reporting(&mut self, ctx: &mut ViewContext<Self>) {
        let prev_mouse_reporting_enabled =
            AltScreenReporting::handle(ctx).update(ctx, |reporting, ctx| {
                let prev_mouse_reporting_enabled = *reporting.mouse_reporting_enabled.value();
                reporting
                    .mouse_reporting_enabled
                    .set_value(!prev_mouse_reporting_enabled, ctx)
                    .expect("MouseReportingEnabled failed to serialize");
                prev_mouse_reporting_enabled
            });

        let verb = if prev_mouse_reporting_enabled {
            "disabled"
        } else {
            "enabled"
        };
        let mut message = format!("You {verb} mouse reporting.");
        if let Some(keystroke) =
            keybinding_name_to_keystroke("workspace:toggle_mouse_reporting", ctx)
        {
            let _ = write!(message, " Press {} to undo.", keystroke.displayed());
        }

        self.toast_stack.update(ctx, |view, ctx| {
            let new_toast = DismissibleToast::default(message);
            view.add_ephemeral_toast(new_toast, ctx);
        });
    }

    fn toggle_scroll_reporting(&mut self, ctx: &mut ViewContext<Self>) {
        AltScreenReporting::handle(ctx).update(ctx, |reporting, ctx| {
            reporting
                .scroll_reporting_enabled
                .toggle_and_save_value(ctx)
                .expect("ScrollReportingEnabled failed to serialize");
        });
    }

    fn toggle_focus_reporting(&mut self, ctx: &mut ViewContext<Self>) {
        AltScreenReporting::handle(ctx).update(ctx, |reporting, ctx| {
            reporting
                .focus_reporting_enabled
                .toggle_and_save_value(ctx)
                .expect("FocusReportingEnabled failed to serialize");
        });
    }

    /// This listens for changes to keybindings and keeps the cached versions up-to-date in our
    /// tooltips.
    fn handle_keybinding_changed(
        &mut self,
        event: &KeybindingChangedEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match &event {
            KeybindingChangedEvent::BindingChanged {
                binding_name,
                new_trigger: new_trigger_option,
            } => self
                .cached_keybindings
                .entry(binding_name.to_owned())
                .and_modify(|keystroke| {
                    *keystroke = new_trigger_option.as_ref().map(|key| key.displayed())
                }),
        };
        ctx.notify()
    }

    fn handle_window_state_change(&mut self, event: &StateEvent, ctx: &mut ViewContext<Self>) {
        match &event {
            StateEvent::ValueChanged { current, previous } => {
                // Re-render if fullscreen state for active window has changed.
                if current.is_active_window_fullscreen != previous.is_active_window_fullscreen {
                    ctx.notify();
                } else if WindowManager::did_window_change_focus(self.window_id, current, previous)
                {
                    // Re-render if this window's focus state has changed.
                    ctx.notify();
                } else if current.stage != previous.stage {
                    // Re-render if the app's focus state has changed (Active/Inactive)
                    // This ensures dimming updates properly when the app gains/loses focus
                    ctx.notify();
                }
            }
        };
    }

    fn handle_zap_launch_modal_event(
        &mut self,
        event: &ZapLaunchModalEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            ZapLaunchModalEvent::Close => {
                OneTimeModalModel::handle(ctx).update(ctx, |model, ctx| {
                    model.mark_zap_launch_modal_dismissed(ctx);
                });
                self.focus_active_tab(ctx);
                ctx.notify();
            }
        }
    }

    #[cfg(not(target_family = "wasm"))]
    fn open_plugin_instructions_pane(
        &mut self,
        agent: crate::terminal::CLIAgent,
        kind: PluginModalKind,
        ctx: &mut ViewContext<Self>,
    ) {
        use crate::terminal::model::rich_content::RichContentType;
        use crate::terminal::view::plugin_instructions_block::{
            PluginInstructionsBlock, PluginInstructionsBlockEvent,
        };
        use crate::terminal::view::rich_content::{
            RichContentInsertionPosition, RichContentMetadata,
        };

        let Some(manager) = plugin_manager_for(agent) else {
            return;
        };

        let instructions = match kind {
            PluginModalKind::Install => manager.install_instructions(),
            PluginModalKind::Update => manager.update_instructions(),
        };

        // Read session metadata from the originating terminal before creating the instructions pane.
        let active_view = self
            .active_tab_pane_group()
            .as_ref(ctx)
            .active_session_view(ctx);

        let is_remote_session = active_view
            .as_ref()
            .and_then(|view| view.as_ref(ctx).active_session_is_local(ctx))
            .is_some_and(|is_local| !is_local);

        let custom_command_prefix = active_view.and_then(|view| {
            CLIAgentSessionsModel::as_ref(ctx)
                .session(view.id())
                .and_then(|s| s.custom_command_prefix.clone())
        });

        self.active_tab_pane_group().update(ctx, |pane_group, ctx| {
            let pane_id = pane_group.add_terminal_pane(pane_group::Direction::Right, None, ctx);

            if let Some(terminal_view) = pane_group.terminal_view_from_pane_id(pane_id, ctx) {
                terminal_view.update(ctx, |view, ctx| {
                    let custom_command_prefix = custom_command_prefix.clone();
                    let block = ctx.add_typed_action_view(|ctx| {
                        PluginInstructionsBlock::new(
                            instructions,
                            agent,
                            custom_command_prefix,
                            is_remote_session,
                            ctx,
                        )
                    });
                    ctx.subscribe_to_view(&block, |view, block, event, ctx| match event {
                        PluginInstructionsBlockEvent::Close => {
                            view.remove_plugin_instructions_block(block.clone(), ctx);
                        }
                    });
                    view.insert_rich_content(
                        Some(RichContentType::PluginInstructionsBlock),
                        block,
                        Some(RichContentMetadata::PluginInstructionsBlock),
                        RichContentInsertionPosition::Append {
                            insert_below_long_running_block: false,
                        },
                        ctx,
                    );
                });
            }
        });
    }

    fn should_enable_file_tree_and_global_search_for_pane_group(pane_group: &PaneGroup) -> bool {
        pane_group
            .pane_ids()
            .filter(|id| !pane_group.is_pane_hidden_for_close(*id))
            .any(|id| id.is_terminal_pane() || id.is_file_pane() || id.is_code_pane())
    }

    fn add_toggle_setting_context_flags(&self, app: &AppContext, context: &mut Context) {
        let privacy_settings = PrivacySettings::as_ref(app);
        let editor_settings = AppEditorSettings::as_ref(app);
        let semantic_selection_settings = SemanticSelection::as_ref(app);
        let selection_settings = SelectionSettings::as_ref(app);
        let session_settings = SessionSettings::as_ref(app);
        let safe_mode_settings: &SafeModeSettings = SafeModeSettings::as_ref(app);
        let block_list_settings = BlockListSettings::as_ref(app);
        let tab_settings = TabSettings::as_ref(app);
        let alias_expansion_settings = AliasExpansionSettings::as_ref(app);
        let code_settings = CodeSettings::as_ref(app);
        let input_settings = InputSettings::as_ref(app);
        let reporting_setings = AltScreenReporting::as_ref(app);
        let general_settings = GeneralSettings::as_ref(app);
        let theme_settings = ThemeSettings::as_ref(app);
        let ssh_settings = SshSettings::as_ref(app);
        let warpify_settings = WarpifySettings::as_ref(app);
        let terminal_settings = TerminalSettings::as_ref(app);
        let pane_settings = PaneSettings::as_ref(app);
        let keys_settings = KeysSettings::as_ref(app);

        let is_compact_mode =
            matches!(terminal_settings.spacing_mode.value(), SpacingMode::Compact);
        if is_compact_mode {
            context.set.insert(flags::COMPACT_MODE_CONTEXT_FLAG);
        }

        let respect_system_theme = respect_system_theme(theme_settings);
        if matches!(respect_system_theme, RespectSystemTheme::On(_)) {
            context.set.insert(flags::RESPECT_SYSTEM_THEME_CONTEXT_FLAG);
        }

        if SelectionSettings::as_ref(app).copy_on_select_enabled() {
            context.set.insert(flags::COPY_ON_SELECT_CONTEXT_FLAG);
        }

        if SelectionSettings::as_ref(app).linux_selection_clipboard_enabled() {
            context.set.insert(flags::LINUX_SELECTION_CLIPBOARD_FLAG);
        }

        if *editor_settings.autocomplete_symbols {
            context.set.insert(flags::AUTOCOMPLETE_SYMBOLS_CONTEXT_FLAG);
        }

        if *general_settings.restore_session {
            context.set.insert(flags::RESTORE_SESSION_CONTEXT_FLAG);
        }

        if *session_settings.honor_ps1 {
            context.set.insert(flags::HONOR_PS1_CONTEXT_FLAG);
        }

        if session_settings
            .saved_prompt
            .value()
            .same_line_prompt_enabled()
        {
            context.set.insert(flags::WARP_SAME_LINE_PROMPT_FLAG);
        }

        if *ssh_settings.enable_legacy_ssh_wrapper.value() {
            #[allow(deprecated)]
            context.set.insert(flags::LEGACY_SSH_WRAPPER_CONTEXT_FLAG);
        }

        if *ssh_settings.enable_ssh_auto_discovery.value() {
            context.set.insert(flags::SSH_AUTO_DISCOVERY_CONTEXT_FLAG);
        }

        if *warpify_settings.use_ssh_tmux_wrapper.value() {
            context.set.insert(flags::SSH_TMUX_WRAPPER_CONTEXT_FLAG);
        }

        if keys_settings.extra_meta_keys.left_alt {
            context.set.insert(flags::EXTRA_META_KEYS_LEFT_CONTEXT_FLAG);
        }

        if keys_settings.extra_meta_keys.right_alt {
            context
                .set
                .insert(flags::EXTRA_META_KEYS_RIGHT_CONTEXT_FLAG);
        }

        if *reporting_setings.scroll_reporting_enabled.value() {
            context.set.insert(flags::SCROLL_REPORTING_CONTEXT_FLAG);
        }

        if *reporting_setings.focus_reporting_enabled.value() {
            context.set.insert(flags::FOCUS_REPORTING_CONTEXT_FLAG);
        }

        if *KeysSettings::as_ref(app).quake_mode_enabled {
            context.set.insert(flags::QUAKE_MODE_ENABLED_CONTEXT_FLAG);
        }

        if matches!(
            SessionSettings::as_ref(app).notifications.mode,
            NotificationsMode::Enabled
        ) {
            context.set.insert(flags::NOTIFICATIONS_CONTEXT_FLAG);
        }

        if *general_settings.link_tooltip {
            context.set.insert(flags::LINK_TOOLTIP_CONTEXT_FLAG);
        }

        if *input_settings.completions_open_while_typing.value() {
            context
                .set
                .insert(flags::COMPLETIONS_OPEN_WHILE_TYPING_CONTEXT_FLAG);
        }

        if *input_settings.command_corrections.value() {
            context.set.insert(flags::COMMAND_CORRECTIONS_CONTEXT_FLAG);
        }

        if *input_settings.error_underlining.value() {
            context.set.insert(flags::ERROR_UNDERLINING_FLAG);
        }

        if *input_settings.syntax_highlighting.value() {
            context.set.insert(flags::SYNTAX_HIGHLIGHTING_FLAG);
        }

        if privacy_settings.is_telemetry_enabled {
            context.set.insert(flags::TELEMETRY_FLAG);
        }

        if *block_list_settings
            .show_jump_to_bottom_of_block_button
            .value()
        {
            context
                .set
                .insert(flags::JUMP_TO_BOTTOM_OF_BLOCK_BUTTON_CONTEXT_FLAG);
        }

        if *block_list_settings.show_block_dividers.value() {
            context.set.insert(flags::BLOCK_DIVIDERS_CONTEXT_FLAG);
        }

        if *safe_mode_settings.safe_mode_enabled.value() {
            context.set.insert(flags::SAFE_MODE_FLAG);
        }

        if privacy_settings.is_crash_reporting_enabled {
            context.set.insert(flags::CRASH_REPORTING_FLAG);
        }

        if editor_settings.cursor_blink.value() == &CursorBlink::Enabled {
            context.set.insert(flags::CURSOR_BLINK_CONTEXT_FLAG);
        }

        if *pane_settings.should_dim_inactive_panes {
            context.set.insert(flags::DIM_INACTIVE_PANES_FLAG);
        }

        if *pane_settings.focus_panes_on_hover {
            context.set.insert(flags::FOCUS_PANES_ON_HOVER_CONTEXT_FLAG);
        }

        if *general_settings.show_warning_before_quitting.value() {
            context.set.insert(flags::QUIT_WARNING_MODAL);
        }

        if semantic_selection_settings.smart_select_enabled() {
            context.set.insert(flags::SMART_SELECT_FLAG);
        }

        if *KeysSettings::as_ref(app).activation_hotkey_enabled.value() {
            context.set.insert(flags::ACTIVATION_HOTKEY_FLAG);
        }

        if *tab_settings.show_indicators.value() {
            context.set.insert(flags::TAB_INDICATORS_FLAG);
        }
        if *tab_settings.show_code_review_button.value() {
            context.set.insert(flags::SHOW_CODE_REVIEW_BUTTON_FLAG);
        }
        if *tab_settings.use_vertical_tabs.value() {
            context.set.insert(flags::USE_VERTICAL_TABS_FLAG);
        }

        if tab_settings
            .workspace_decoration_visibility
            .value()
            .hides_decorations_by_default()
        {
            context
                .set
                .insert(flags::HIDE_WORKSPACE_DECORATIONS_CONTEXT_FLAG);
        }

        if *alias_expansion_settings.alias_expansion_enabled.value() {
            context.set.insert(flags::ALIAS_EXPANSION_FLAG);
        }

        if *selection_settings.middle_click_paste_enabled.value() {
            context.set.insert(flags::MIDDLE_CLICK_PASTE_FLAG);
        }

        if *code_settings.code_as_default_editor.value() {
            context.set.insert(flags::CODE_AS_DEFAULT_EDITOR);
        }

        if *input_settings.show_hint_text.value() {
            context.set.insert(flags::SHOW_INPUT_HINT_TEXT_CONTEXT_FLAG);
        }

        if *input_settings.show_agent_tips.value() {
            context.set.insert(flags::SHOW_AGENT_TIPS_FLAG);
        }
        if *editor_settings.enable_autosuggestions {
            context.set.insert(flags::AUTOSUGGESTIONS_ENABLED_FLAG);
        }

        if *editor_settings.autosuggestion_keybinding_hint.value() {
            context
                .set
                .insert(flags::AUTOSUGGESTION_KEYBINDING_HINT_FLAG);
        }

        #[cfg(target_os = "linux")]
        {
            let force_x11 = *crate::settings::LinuxAppConfiguration::as_ref(app)
                .force_x11
                .value();

            if !force_x11 {
                context.set.insert(flags::ALLOW_NATIVE_WAYLAND);
            }
        }

        let terminal_settings = TerminalSettings::as_ref(app);
        if *terminal_settings.use_audible_bell {
            context.set.insert(flags::USE_AUDIBLE_BELL_CONTEXT_FLAG);
        }

        let gpu_settings = GPUSettings::as_ref(app);
        if *gpu_settings.prefer_low_power_gpu {
            context.set.insert(flags::PREFER_LOW_POWER_GPU_FLAG);
        }

        let ai_settings = AISettings::as_ref(app);
        if ai_settings.is_ai_autodetection_enabled(app) {
            context.set.insert(flags::AI_INPUT_AUTODETECTION_FLAG);
        }
        if ai_settings.is_nld_in_terminal_enabled(app) {
            context.set.insert(flags::NLD_IN_TERMINAL_FLAG);
        }

        if *ai_settings
            .should_render_use_agent_footer_for_user_commands
            .value()
        {
            context.set.insert(flags::USE_AGENT_FOOTER_FLAG);
        }

        match ai_settings.thinking_display_mode {
            crate::settings::ThinkingDisplayMode::ShowAndCollapse => {
                context
                    .set
                    .insert(flags::THINKING_DISPLAY_SHOW_AND_COLLAPSE);
            }
            crate::settings::ThinkingDisplayMode::AlwaysShow => {
                context.set.insert(flags::THINKING_DISPLAY_ALWAYS_SHOW);
            }
            crate::settings::ThinkingDisplayMode::NeverShow => {
                context.set.insert(flags::THINKING_DISPLAY_NEVER_SHOW);
            }
        }

        if input_settings.is_terminal_input_message_bar_enabled() {
            context
                .set
                .insert(flags::SHOW_TERMINAL_INPUT_MESSAGE_LINE_FLAG);
        }

        if *input_settings.enable_slash_commands_in_terminal.value() {
            context.set.insert(flags::SLASH_COMMANDS_IN_TERMINAL_FLAG);
        }

        if ChannelState::enable_debug_features() {
            let block_visibility_settings = BlockVisibilitySettings::as_ref(app);
            if *block_visibility_settings
                .should_show_bootstrap_block
                .value()
            {
                context.set.insert(flags::INITIALIZATION_BLOCK_FLAG);
            }
            if *block_visibility_settings
                .should_show_in_band_command_blocks
                .value()
            {
                context.set.insert(flags::IN_BAND_COMMAND_BLOCKS_FLAG);
            }
        }

        if should_use_ligature_rendering(app) {
            context.set.insert(flags::LIGATURE_RENDERING_CONTEXT_FLAG);
        }
    }

    fn all_pane_group_ids(&self) -> impl Iterator<Item = EntityId> + '_ {
        self.tab_views().map(|tab| tab.id())
    }
}

impl Entity for Workspace {
    type Event = ();
}

impl TypedActionView for Workspace {
    type Action = WorkspaceAction;

    fn action_accessibility_contents(
        &mut self,
        action: &WorkspaceAction,
        _: &mut ViewContext<Self>,
    ) -> ActionAccessibilityContent {
        match action {
            WorkspaceAction::SetA11yVerbosityLevel(verbosity) => {
                ActionAccessibilityContent::Custom(AccessibilityContent::new_without_help(
                    format!("{verbosity:?} accessibility announcements set"),
                    WarpA11yRole::UserAction,
                ))
            }
            _ => ActionAccessibilityContent::from_debug(),
        }
    }

    fn handle_action(&mut self, action: &Self::Action, ctx: &mut ViewContext<Self>) {
        use WorkspaceAction::*;
        let window_id = ctx.window_id();

        if self.auth_state.is_anonymous_or_logged_out() && action.blocked_for_anonymous_user() {
            AuthManager::handle(ctx).update(ctx, |auth_manager, ctx| {
                auth_manager.attempt_login_gated_feature(
                    action.into(),
                    AuthViewVariant::RequireLoginCloseable,
                    ctx,
                )
            });
            return;
        }

        match action {
            ActivateTab(index) => self.activate_tab(*index, ctx),
            ActivateTabByNumber(num) => self.activate_tab(num.saturating_sub(1), ctx),
            ActivatePrevTab => self.activate_prev_tab(ctx),
            ActivateNextTab => self.activate_next_tab(ctx),
            ActivateLastTab => self.activate_last_tab(ctx),
            CyclePrevSession => self.cycle_prev_session(ctx),
            CycleNextSession => self.cycle_next_session(ctx),
            MoveActiveTabLeft => self.move_tab(self.active_tab_index, TabMovement::Left, ctx),
            MoveActiveTabRight => self.move_tab(self.active_tab_index, TabMovement::Right, ctx),
            MoveTabLeft(index) => self.move_tab(*index, TabMovement::Left, ctx),
            MoveTabRight(index) => self.move_tab(*index, TabMovement::Right, ctx),
            RenameTab(index) => self.rename_tab(*index, ctx),
            ResetTabName(index) => self.clear_tab_name(*index, ctx),
            RenamePane(locator) => self.rename_pane(*locator, ctx),
            ResetPaneName(locator) => self.clear_pane_name(*locator, ctx),
            RenameActiveTab => self.rename_tab(self.active_tab_index, ctx),
            SetActiveTabName(name) => self.set_active_tab_name(name, ctx),
            SetActiveTabColor(color) => self.set_tab_color(self.active_tab_index, *color, ctx),
            ToggleTabRightClickMenu { tab_index, anchor } => {
                self.toggle_tab_right_click_menu(*tab_index, *anchor, ctx)
            }
            ToggleVerticalTabsPaneContextMenu {
                tab_index,
                target,
                position,
            } => self.toggle_vertical_tabs_pane_context_menu(*tab_index, *target, *position, ctx),
            ToggleTabBarOverflowMenu => self.toggle_tab_bar_overflow_menu(ctx),
            ToggleBlockSnackbar => self.toggle_block_snackbar(ctx),
            CloseTab(index) => self.close_tab(*index, false, true, ctx),
            CloseActiveTab => self.close_tab(self.active_tab_index, false, true, ctx),
            CloseOtherTabs(index) => self.close_other_tabs(*index, false, ctx),
            CloseNonActiveTabs => self.close_other_tabs(self.active_tab_index, false, ctx),
            CloseTabsRight(index) => {
                self.close_tabs_direction(*index, TabMovement::Right, false, ctx)
            }
            CloseTabsRightActiveTab => {
                self.close_tabs_direction(self.active_tab_index, TabMovement::Right, false, ctx)
            }
            AddSpecificAgentTab(agent) => self.add_tab_with_specific_agent(*agent, ctx),
            AddDefaultTab => {
                let effective_mode = AISettings::as_ref(ctx).default_session_mode(ctx);
                match effective_mode {
                    DefaultSessionMode::DockerSandbox => {
                        self.add_docker_sandbox_tab(ctx);
                    }
                    // Terminal and Agent are handled by the existing path
                    // (add_terminal_tab applies DefaultSessionMode::Agent internally).
                    DefaultSessionMode::Terminal
                    | DefaultSessionMode::Agent
                    | DefaultSessionMode::AmbientAgent => {
                        if FeatureFlag::WelcomeTab.is_enabled() {
                            self.add_welcome_tab(ctx);
                        } else {
                            self.add_terminal_tab(false, ctx);
                        }
                    }
                }
            }
            AddTerminalTab { hide_homepage } => {
                self.add_new_session_tab_internal_with_default_session_mode_behavior(
                    NewSessionSource::Tab,
                    Some(window_id),
                    None,
                    *hide_homepage,
                    DefaultSessionModeBehavior::Ignore,
                    ctx,
                );
                ctx.notify();
            }
            AddTabWithShell { shell, source } => {
                self.add_tab_with_shell(shell.clone(), *source, ctx)
            }
            OpenNewSessionMenu { position } => self.open_new_session_dropdown_menu(*position, ctx),
            ToggleNewSessionMenu {
                position,
                is_vertical_tabs,
            } => self.toggle_new_session_dropdown_menu(*position, *is_vertical_tabs, ctx),
            OpenSettingsFile => {
                let path = crate::settings::user_preferences_toml_file_path();
                self.add_tab_for_code_file(path, None, ctx);
            }
            AutoupdateFailureLink => self.open_autoupdate_failure_link(ctx),
            ApplyUpdate => self.apply_update(ctx),
            // 去中心化分支:`LogOut` 已删除。
            CopyVersion(version) => self.copy_version(version, ctx),
            DownloadNewVersion => self.download_new_version(ctx),
            ConfigureKeybindingSettings { keybinding_name } => {
                self.show_keyboard_settings(keybinding_name.as_deref(), ctx)
            }
            ShowSettings => self.show_settings(ctx),
            ShowSettingsPage(section) => self.show_settings_with_section(Some(*section), ctx),
            ShowSettingsPageWithSearch {
                search_query,
                section,
            } => self.show_settings_with_search(search_query, *section, ctx),
            ShowThemeChooser(mode) => self.show_theme_chooser(Some(*mode), ctx),
            ShowThemeChooserForActiveTheme => self.show_theme_chooser_for_active_theme(ctx),
            IncreaseFontSize => self.increase_font_size(ctx),
            DecreaseFontSize => self.decrease_font_size(ctx),
            ResetFontSize => self.reset_font_size(ctx),
            IncreaseZoom => self.increase_zoom(ctx),
            DecreaseZoom => self.decrease_zoom(ctx),
            ResetZoom => self.reset_zoom(ctx),
            OpenPalette {
                mode,
                source,
                query,
            } => self.open_palette_action(*mode, *source, query.as_deref(), ctx),
            TogglePalette {
                mode: palette_mode,
                source,
            } => self.toggle_palette(*palette_mode, *source, ctx),
            // 去中心化分支:`ShowUpgrade` / `ShowReferralSettingsPage` 已删除。
            JoinSlack => self.join_slack(ctx),
            ViewUserDocs => self.view_user_docs(ctx),
            ViewPrivacyPolicy => self.view_privacy_policy(ctx),
            SendFeedback => self.send_feedback(ctx),
            #[cfg(not(target_family = "wasm"))]
            ViewLogs => self.view_logs(ctx),
            #[cfg(not(target_family = "wasm"))]
            ExportLogsToPath => self.export_logs_to_path(ctx),
            ChangeCursor(cursor) => self.change_cursor(*cursor, ctx),
            ToggleErrorUnderlining => self.toggle_error_underlining(ctx),
            ToggleSyntaxHighlighting => self.toggle_syntax_highlighting(ctx),
            CheckForUpdate => self.manual_check_for_update(ctx),
            SetA11yVerbosityLevel(verbosity) => self.set_a11y_verbosity(*verbosity, ctx),
            ToggleNotifications => self.toggle_notifications(ctx),
            ToggleTabColor { color, tab_index } => self.toggle_tab_color(*tab_index, *color, ctx),
            DispatchToSettingsTab(action) => {
                let window_id = ctx.window_id();
                ctx.dispatch_typed_action_for_view(window_id, self.settings_pane.id(), action)
            }
            OpenLink(link) => ctx.open_url(link),
            #[cfg(target_family = "wasm")]
            OpenLinkOnDesktop(url) => self.open_link_on_desktop(url, ctx),
            DumpDebugInfo => self.dump_debug_info(ctx),
            #[cfg(target_os = "macos")]
            InstallCLI => self.install_cli(ctx),
            #[cfg(target_os = "macos")]
            UninstallCLI => self.uninstall_cli(ctx),
            UndoRevertInCodeReviewPane { window_id, view_id } => {
                self.undo_revert_in_code_review_pane(*window_id, *view_id, ctx)
            }
            ToggleRecordingMode => self.toggle_recording_mode(ctx),
            ToggleInBandGenerators => self.toggle_in_band_generators(ctx),
            ToggleDebugNetworkStatus => self.toggle_debug_network_status(ctx),
            ToggleShowMemoryStats => self.toggle_show_memory_stats(ctx),
            ToggleUserMenu => self.toggle_user_menu(ctx),
            ToggleKeybindingsPage => self.toggle_keybindings_page(ctx),
            ShowCommandSearch(CommandSearchOptions {
                filter,
                init_content,
            }) => self.show_command_search(*filter, init_content, ctx),
            ToggleMouseReporting => self.toggle_mouse_reporting(ctx),
            ToggleScrollReporting => self.toggle_scroll_reporting(ctx),
            ToggleFocusReporting => self.toggle_focus_reporting(ctx),
            StartTabDrag => {
                // If we are renaming a tab, finish the rename before dragging.
                self.finish_tab_rename(ctx);
                self.current_workspace_state.is_tab_being_dragged = true;
            }
            ToggleLeftPanel => {
                let active_pane_group = self.active_tab_pane_group().clone();
                let was_open = active_pane_group.read(ctx, |pg, _| pg.left_panel_open);

                // Don't open the panel if no views are available.
                if !was_open && self.left_panel_views.is_empty() {
                    return;
                }

                let file_tree_active = self
                    .left_panel_view
                    .read(ctx, |lp, _| lp.is_file_tree_active());

                self.toggle_left_panel(ctx);

                let is_open = active_pane_group.read(ctx, |pg, _| pg.left_panel_open);

                if !was_open && is_open {
                    self.left_panel_view.update(ctx, |left_panel, ctx| {
                        left_panel.focus_active_view_on_entry(ctx);
                    });

                    if file_tree_active {
                        send_telemetry_from_ctx!(
                            TelemetryEvent::FileTreeToggled {
                                source: FileTreeSource::LeftPanelToolbelt,
                                is_code_mode_v2: true,
                                cli_agent: None,
                            },
                            ctx
                        );
                    }
                }
            }
            ToggleRightPanel => {
                let pane_group_handle = self.active_tab_pane_group().clone();
                self.toggle_right_panel(&pane_group_handle, ctx);
            }
            #[cfg(feature = "local_fs")]
            OpenCodeReviewPanel(locator) => {
                let pane_group_handle = self
                    .tabs
                    .iter()
                    .find(|tab| tab.pane_group.id() == locator.pane_group_id)
                    .map(|tab| tab.pane_group.clone());
                if let Some(pane_group_handle) = pane_group_handle {
                    let read_result = pane_group_handle.read(ctx, |pane_group, ctx| {
                        pane_group
                            .terminal_view_from_pane_id(locator.pane_id, ctx)
                            .map(|terminal_view| {
                                let repo_path =
                                    terminal_view.as_ref(ctx).current_repo_path().cloned();
                                (repo_path, terminal_view.downgrade())
                            })
                    });
                    if let Some((repo_path, terminal_view)) = read_result {
                        let diff_state_model = repo_path.as_ref().and_then(|rp| {
                            self.working_directories_model.update(ctx, |model, ctx| {
                                model.get_or_create_diff_state_model(rp.clone(), ctx)
                            })
                        });
                        if let Some(diff_state_model) = diff_state_model {
                            let context = CodeReviewPaneContext {
                                repo_path,
                                diff_state_model,
                                terminal_view,
                            };
                            self.open_right_panel(
                                &context,
                                &pane_group_handle,
                                CodeReviewPaneEntrypoint::GitDiffChip,
                                None,
                                ctx,
                            );
                        }
                    }
                }
            }
            #[cfg(not(feature = "local_fs"))]
            OpenCodeReviewPanel(_) => {}
            ToggleVerticalTabsPanel => {
                self.toggle_vertical_tabs_panel(ctx);
            }
            ToggleNotificationMailbox { select_first } => {
                if FeatureFlag::HOANotifications.is_enabled()
                    && *AISettings::as_ref(ctx).show_agent_notifications
                {
                    let opening = !self.current_workspace_state.is_notification_mailbox_open;
                    self.current_workspace_state.is_notification_mailbox_open = opening;
                    if let Some(stack) = &self.notification_toast_stack {
                        stack.update(ctx, |stack, ctx| stack.set_mailbox_open(opening, ctx));
                    }
                    if opening {
                        if self.tab_bar_mode(ctx).has_tab_bar() {
                            self.tab_bar_pinned_by_popup = true;
                        }
                        if let Some(view) = &self.notification_mailbox_view {
                            view.update(ctx, |mailbox, ctx| {
                                mailbox.reset_for_open(*select_first, ctx);
                            });
                            ctx.focus(view);
                        }
                    } else {
                        self.tab_bar_pinned_by_popup = false;
                        self.sync_window_button_visibility(ctx);
                        self.focus_active_tab(ctx);
                    }
                    ctx.notify();
                }
            }
            ToggleVerticalTabsSettingsPopup => {
                if FeatureFlag::VerticalTabs.is_enabled()
                    && *TabSettings::as_ref(ctx).use_vertical_tabs
                    && self.vertical_tabs_panel_open
                {
                    self.vertical_tabs_panel.show_settings_popup =
                        !self.vertical_tabs_panel.show_settings_popup;
                    ctx.notify();
                }
            }
            SetVerticalTabsDisplayGranularity(granularity) => {
                let granularity = *granularity;
                TabSettings::handle(ctx).update(ctx, |settings, ctx| {
                    let _ = settings
                        .vertical_tabs_display_granularity
                        .set_value(granularity, ctx);
                });
                send_telemetry_from_ctx!(
                    VerticalTabsTelemetryEvent::DisplayOptionChanged(
                        VerticalTabsDisplayOption::DisplayGranularity(granularity),
                    ),
                    ctx
                );
                ctx.notify();
            }
            SetVerticalTabsTabItemMode(mode) => {
                let mode = *mode;
                TabSettings::handle(ctx).update(ctx, |settings, ctx| {
                    let _ = settings.vertical_tabs_tab_item_mode.set_value(mode, ctx);
                });
                send_telemetry_from_ctx!(
                    VerticalTabsTelemetryEvent::DisplayOptionChanged(
                        VerticalTabsDisplayOption::TabItemMode(mode),
                    ),
                    ctx
                );
                ctx.notify();
            }
            SetVerticalTabsViewMode(mode) => {
                let mode = *mode;
                TabSettings::handle(ctx).update(ctx, |settings, ctx| {
                    let _ = settings.vertical_tabs_view_mode.set_value(mode, ctx);
                });
                send_telemetry_from_ctx!(
                    VerticalTabsTelemetryEvent::DisplayOptionChanged(
                        VerticalTabsDisplayOption::ViewMode(mode),
                    ),
                    ctx
                );
                ctx.notify();
            }
            SetVerticalTabsPrimaryInfo(primary_info) => {
                let primary_info = *primary_info;
                TabSettings::handle(ctx).update(ctx, |settings, ctx| {
                    let _ = settings
                        .vertical_tabs_primary_info
                        .set_value(primary_info, ctx);
                });
                send_telemetry_from_ctx!(
                    VerticalTabsTelemetryEvent::DisplayOptionChanged(
                        VerticalTabsDisplayOption::PrimaryInfo(primary_info),
                    ),
                    ctx
                );
                ctx.notify();
            }
            SetVerticalTabsCompactSubtitle(subtitle) => {
                let subtitle = *subtitle;
                TabSettings::handle(ctx).update(ctx, |settings, ctx| {
                    let _ = settings
                        .vertical_tabs_compact_subtitle
                        .set_value(subtitle, ctx);
                });
                send_telemetry_from_ctx!(
                    VerticalTabsTelemetryEvent::DisplayOptionChanged(
                        VerticalTabsDisplayOption::CompactSubtitle(subtitle),
                    ),
                    ctx
                );
                ctx.notify();
            }
            ToggleVerticalTabsShowPrLink => {
                let new_value = TabSettings::handle(ctx).update(ctx, |settings, ctx| {
                    let new_value = !*settings.vertical_tabs_show_pr_link.value();
                    let _ = settings
                        .vertical_tabs_show_pr_link
                        .set_value(new_value, ctx);
                    new_value
                });
                send_telemetry_from_ctx!(
                    VerticalTabsTelemetryEvent::DisplayOptionChanged(
                        VerticalTabsDisplayOption::ShowPrLink(new_value),
                    ),
                    ctx
                );
                ctx.notify();
            }
            ToggleVerticalTabsShowDiffStats => {
                let new_value = TabSettings::handle(ctx).update(ctx, |settings, ctx| {
                    let new_value = !*settings.vertical_tabs_show_diff_stats.value();
                    let _ = settings
                        .vertical_tabs_show_diff_stats
                        .set_value(new_value, ctx);
                    new_value
                });
                send_telemetry_from_ctx!(
                    VerticalTabsTelemetryEvent::DisplayOptionChanged(
                        VerticalTabsDisplayOption::ShowDiffStats(new_value),
                    ),
                    ctx
                );
                ctx.notify();
            }
            ToggleVerticalTabsShowDetailsOnHover => {
                let new_value = TabSettings::handle(ctx).update(ctx, |settings, ctx| {
                    let new_value = !*settings.vertical_tabs_show_details_on_hover.value();
                    let _ = settings
                        .vertical_tabs_show_details_on_hover
                        .set_value(new_value, ctx);
                    new_value
                });
                send_telemetry_from_ctx!(
                    VerticalTabsTelemetryEvent::DisplayOptionChanged(
                        VerticalTabsDisplayOption::ShowDetailsOnHover(new_value),
                    ),
                    ctx
                );
                ctx.notify();
            }
            ClosePanel => {
                if self.left_panel_view.is_self_or_child_focused(ctx) {
                    self.close_left_panel(ctx);
                } else if self.right_panel_view.is_self_or_child_focused(ctx) {
                    let pane_group_handle = self.active_tab_pane_group().clone();
                    self.close_right_panel(&pane_group_handle, ctx);
                }
            }
            OpenInExplorer { path } => {
                ctx.open_file_path_in_explorer(path);
            }
            OpenFilePath { path } => {
                ctx.open_file_path(path);
            }
            DragTab {
                tab_index,
                tab_position,
            } => self.on_tab_drag(*tab_index, *tab_position, ctx),
            DropTab => {
                let is_cross_window = CrossWindowTabDrag::as_ref(ctx).is_active();
                let handed_off_tab_index =
                    CrossWindowTabDrag::as_ref(ctx)
                        .handed_off_target()
                        .map(|_| {
                            CrossWindowTabDrag::as_ref(ctx)
                                .transferred_tab_index()
                                .unwrap_or(0)
                        });
                self.current_workspace_state.is_tab_being_dragged = false;
                // Clear the per-tab `detached` flag set by `on_tab_drag` when
                // the drag first left the tab bar. Skip the tab that has
                // already been handed off to another window — its source-side
                // cleanup runs below via `handle_drop_result`.
                for (i, tab) in self.tabs.iter_mut().enumerate() {
                    if handed_off_tab_index == Some(i) {
                        continue;
                    }
                    tab.detached = false;
                }
                send_telemetry_from_ctx!(TelemetryEvent::DragAndDropTab, ctx);
                if is_cross_window {
                    let drop_result =
                        CrossWindowTabDrag::handle(ctx).update(ctx, |drag, ctx| drag.on_drop(ctx));
                    self.handle_drop_result(drop_result, ctx);
                    // Don't clear any pending source-close here; that happens
                    // from `Workspace::on_window_closed` once the source /
                    // preview window actually closes. See the field doc on
                    // `CrossWindowTabDrag::pending_source_window_closes`.
                }
            }
            CopyAccessTokenToClipboard => {
                if let Some(bearer) = self
                    .auth_state
                    .credentials()
                    .and_then(|credentials| credentials.bearer_token().bearer_token())
                {
                    ctx.clipboard().write(ClipboardContent::plain_text(bearer));
                }
            }
            CopyTextToClipboard(text) => {
                ctx.clipboard()
                    .write(ClipboardContent::plain_text(text.to_string()));
            }
            DismissWorkspaceBanner(banner_type) => self.dismiss_workspace_banner(ctx, banner_type),
            Crash => {
                #[cfg(feature = "crash_reporting")]
                crate::crash_reporting::crash();
            }
            Panic => {
                panic!("WorkspaceAction::Panic triggered from command palette");
            }
            DumpHeapProfile => {
                #[cfg(feature = "dhat_heap_profiling")]
                crate::profiling::dump_dhat_heap_profile();
            }
            OpenViewTreeDebugWindow => {
                let window_id = ctx.window_id();
                ctx.open_view_tree_debug_window(window_id);
            }
            ToggleSyncAllTerminalInputsInAllTabs => {
                let enabled = SyncedInputState::handle(ctx).update(ctx, |status, _| {
                    status.toggle_sync_all_terminal_inputs_in_all_tabs(window_id);

                    status.is_syncing_all_inputs(window_id)
                });
                let verb = if enabled { "enabled" } else { "disabled" };
                let mut message = format!("You {verb} synchronized inputs in all tabs.");
                if let Some(keystroke) = keybinding_name_to_keystroke(
                    "workspace:toggle_sync_all_terminal_inputs_in_all_tabs",
                    ctx,
                ) {
                    let _ = write!(message, " Press {} to undo.", keystroke.displayed());
                }
                self.toast_stack.update(ctx, |view, ctx| {
                    let new_toast = DismissibleToast::default(message);
                    view.add_ephemeral_toast(new_toast, ctx);
                });

                send_telemetry_from_ctx!(
                    TelemetryEvent::ToggleSyncAllPanesInAllTabs { enabled },
                    ctx
                );

                self.process_updated_sync_state(ctx);
            }
            ToggleSyncTerminalInputsInTab => {
                let enabled = SyncedInputState::handle(ctx).update(ctx, |status, _| {
                    let current_pane_group_id = self.active_tab_pane_group().id();

                    status.toggle_sync_terminal_inputs_in_tab(
                        current_pane_group_id,
                        self.all_pane_group_ids(),
                        self.tab_count(),
                        window_id,
                    );

                    status.should_sync_this_pane_group(current_pane_group_id, window_id)
                });
                let verb = if enabled { "enabled" } else { "disabled" };
                let mut message = format!("You {verb} synchronized inputs in this tab.");
                if let Some(keystroke) = keybinding_name_to_keystroke(
                    "workspace:toggle_sync_terminal_inputs_in_tab",
                    ctx,
                ) {
                    let _ = write!(message, " Press {} to undo.", keystroke.displayed());
                }
                self.toast_stack.update(ctx, |view, ctx| {
                    let new_toast = DismissibleToast::default(message);
                    view.add_ephemeral_toast(new_toast, ctx);
                });

                send_telemetry_from_ctx!(TelemetryEvent::ToggleSyncAllPanesInTab { enabled }, ctx);

                self.process_updated_sync_state(ctx);
            }
            DisableTerminalInputSync => {
                SyncedInputState::handle(ctx).update(ctx, |status, _| {
                    status.disable_sync_terminal_inputs(window_id);
                });

                self.process_updated_sync_state(ctx);

                self.toast_stack.update(ctx, |view, ctx| {
                    let new_toast = DismissibleToast::success(crate::t!(
                        "workspace-toast-disabled-synchronized-inputs"
                    ));
                    view.add_ephemeral_toast(new_toast, ctx);
                });
                send_telemetry_from_ctx!(TelemetryEvent::DisableInputSync, ctx);
            }
            // 去中心化分支:`Reauth` 已删除。
            // 去中心化分支:云端账号注册 / 登录动作已删除。
            OpenPromptEditor { open_source } => {
                self.open_prompt_editor(*open_source, ctx);
            }
            OpenHeaderToolbarEditor => {
                self.open_header_toolbar_editor(ctx);
            }
            ShowHeaderToolbarContextMenu { position } => {
                self.show_header_toolbar_context_menu(*position, ctx);
            }
            ReopenClosedSession => {
                // While we could grab the UndoCloseStack singleton entity and
                // directly call undo_close(), it would fail when attempting to
                // restore a closed tab as we would attempt to update the
                // workspace while we are currently updating the workspace.
                // Instead, we use a global action to ensure we don't try to
                // perform nested updates on the workspace.
                ctx.dispatch_global_action("app:undo_close", ());
            }
            AddWindow => {
                ctx.dispatch_global_action("root_view:open_new", ());
            }
            AddWindowWithShell { shell } => {
                ctx.dispatch_global_action("root_view:open_new_with_shell", Some(shell.clone()));
            }
            NavigatePrevPaneOrPanel => {
                self.navigate_pane_or_panel(PanePanelDirection::Prev, ctx);
            }
            NavigateNextPaneOrPanel => {
                self.navigate_pane_or_panel(PanePanelDirection::Next, ctx);
            }
            FocusLeftPanel => self.focus_left_panel(ctx),
            FocusRightPanel => self.focus_right_panel(ctx),
            TerminateApp => {
                ctx.terminate_app(TerminationMode::Cancellable, None);
            }
            CloseWindow => {
                if ContextFlag::CloseWindow.is_enabled() {
                    ctx.close_window();
                }
            }
            RunCommand(code) => {
                let command = code.trim().to_string();
                self.insert_in_input(&command, true, true, ctx);
                ctx.notify();
            }
            InsertInInput {
                content,
                replace_buffer,
            } => {
                self.insert_in_input(content, *replace_buffer, false, ctx);
                ctx.notify();
            }
            // 去中心化分支:`AttemptLoginGatedAIUpgrade` 已删除。
            #[cfg(all(enable_crash_recovery, target_os = "linux"))]
            DismissWaylandCrashRecoveryBannerAndOpenLink => {
                self.dismiss_workspace_banner(ctx, &WorkspaceBanner::WaylandCrashRecovery);
                ctx.open_url("");
            }
            TabHoverWidthStart { width } => {
                // Store the fixed width value for the tab to maintain consistent size during hover
                self.tab_fixed_width = Some(*width);
                ctx.notify();
            }
            TabHoverWidthEnd => {
                // Clear the stored width when hover ends
                self.tab_fixed_width = None;
                ctx.notify();
            }
            FocusTerminalViewInWorkspace { terminal_view_id } => {
                if !self.focus_terminal_view_locally(*terminal_view_id, ctx) {
                    self.focus_terminal_view_in_other_window(*terminal_view_id, ctx);
                }
            }
            FocusPane(locator) => {
                self.focus_pane(*locator, ctx);
            }
            ScrollToSettingsWidget { page, widget_id } => {
                self.open_settings_pane(Some(*page), None, ctx);
                self.settings_pane.update(ctx, |settings, ctx| {
                    settings.scroll_to_settings_widget(*page, widget_id, ctx);
                });
                ctx.notify();
            }
            OpenFileInNewTab {
                full_path,
                line_and_column,
            } => {
                self.add_tab_for_code_file(full_path.clone(), *line_and_column, ctx);
            }
            OpenRepository { path } => {
                self.open_repository(path.as_deref(), ctx);
            }
            NewCodeFile => {
                self.add_tab_for_new_code_file(ctx);
            }
            #[cfg(not(target_family = "wasm"))]
            #[cfg(feature = "local_fs")]
            FileRenamed { old_path, new_path } => {
                self.rename_tabs_with_file_path(old_path, new_path, ctx);
            }
            #[cfg(feature = "local_fs")]
            FileDeleted { path } => {
                self.close_tabs_with_file_path(path, ctx);
            }
            #[cfg(debug_assertions)]
            #[cfg(debug_assertions)]
            OpenZapLaunchModal => {
                // Force open the Zap launch modal for debugging
                OneTimeModalModel::handle(ctx).update(ctx, |model, ctx| {
                    model.force_open_zap_launch_modal(ctx);
                });
                ctx.notify();
            }
            #[cfg(debug_assertions)]
            ResetZapLaunchModalState => {
                // Reset the Zap launch modal dismissed state for debugging
                let old_value = *GeneralSettings::as_ref(ctx)
                    .did_check_to_trigger_zap_launch_modal
                    .value();
                GeneralSettings::handle(ctx).update(ctx, |settings, ctx| {
                    if let Err(e) = settings
                        .did_check_to_trigger_zap_launch_modal
                        .set_value(false, ctx)
                    {
                        log::warn!("Failed to reset Zap launch modal dismissed setting: {e}");
                    }
                });
                let new_value = *GeneralSettings::as_ref(ctx)
                    .did_check_to_trigger_zap_launch_modal
                    .value();
                log::info!(
                    "Zap launch modal state: old={}, new={}, feature_flag_enabled={}",
                    old_value,
                    new_value,
                    FeatureFlag::ZapLaunchModal.is_enabled()
                );
            }
            #[cfg(debug_assertions)]
            InstallOpenCodeWarpPlugin => {
                let message = set_opencode_warp_plugin("github:warpdotdev/opencode-warp-internal");
                self.toast_stack.update(ctx, |view, ctx| {
                    view.add_ephemeral_toast(DismissibleToast::default(message), ctx);
                });
            }
            #[cfg(debug_assertions)]
            UseLocalOpenCodeWarpPlugin => {
                let message = match dirs::home_dir() {
                    Some(home) => {
                        let plugin_path = home.join("opencode-warp/src/index.ts");
                        let entry = format!("file://{}", plugin_path.display());
                        set_opencode_warp_plugin(&entry)
                    }
                    None => "Failed to determine home directory".to_string(),
                };
                self.toast_stack.update(ctx, |view, ctx| {
                    view.add_ephemeral_toast(DismissibleToast::default(message), ctx);
                });
            }
            #[cfg(target_os = "macos")]
            SampleProcess => {
                let pid = process::id();
                let timestamp = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs();
                let output_path = env::temp_dir()
                    .join(format!("warp_sample_{timestamp}.txt"))
                    .display()
                    .to_string();

                self.toast_stack.update(ctx, |view, ctx| {
                    view.add_ephemeral_toast(
                        DismissibleToast::default(crate::t!("workspace-sampling-process-toast")),
                        ctx,
                    );
                });

                let output_path_clone = output_path.clone();
                ctx.spawn(
                    async move {
                        tokio::task::spawn_blocking(move || {
                            // `sample` is the macOS CLI that Activity Monitor uses for "Sample Process".
                            Command::new("sample")
                                .args([
                                    // process ID
                                    &pid.to_string(),
                                    // duration in seconds
                                    "3",
                                    // sampling interval in milliseconds
                                    "1",
                                    // write output to file
                                    "-file",
                                    &output_path_clone,
                                ])
                                .output()
                        })
                        .await
                    },
                    move |me, result, ctx| {
                        let message = match result {
                            Ok(Ok(output)) if output.status.success() => {
                                ctx.open_file_path_in_explorer(Path::new(&output_path));

                                if ChannelState::channel().is_dogfood() {
                                    log::info!(
                                        "openWarp: dev performance sample saved locally at {output_path}"
                                    );
                                }

                                format!("Process sample saved to {output_path}")
                            }
                            Ok(Ok(output)) => {
                                let stderr = String::from_utf8_lossy(&output.stderr);
                                log::error!("sample command failed ({}): {stderr}", output.status);
                                "Failed to sample process (check logs)".to_string()
                            }
                            Ok(Err(io_err)) => {
                                log::error!("Failed to run sample command: {io_err}");
                                "Failed to sample process (check logs)".to_string()
                            }
                            Err(join_err) => {
                                log::error!("Sample task panicked: {join_err}");
                                "Failed to sample process (check logs)".to_string()
                            }
                        };
                        me.toast_stack.update(ctx, |view, ctx| {
                            view.add_ephemeral_toast(DismissibleToast::default(message), ctx);
                        });
                    },
                );
            }
            ToggleProjectExplorer => {
                if *CodeSettings::as_ref(ctx).show_project_explorer {
                    let is_showing = self.left_panel_view.as_ref(ctx).active_view()
                        == ToolPanelView::ProjectExplorer;
                    self.toggle_left_panel_view(&LeftPanelAction::ProjectExplorer, is_showing, ctx);
                }
            }
            RevealProjectExplorer => {
                if *CodeSettings::as_ref(ctx).show_project_explorer {
                    self.open_left_panel_view(&LeftPanelAction::ProjectExplorer, ctx);
                }
            }
            ToggleSourceControl => {
                let is_showing =
                    self.left_panel_view.as_ref(ctx).active_view() == ToolPanelView::SourceControl;
                self.toggle_left_panel_view(&LeftPanelAction::SourceControl, is_showing, ctx);
            }
            ToggleGlobalSearch => {
                if FeatureFlag::GlobalSearch.is_enabled()
                    && *CodeSettings::as_ref(ctx).show_global_search
                {
                    let is_showing = matches!(
                        self.left_panel_view.as_ref(ctx).active_view(),
                        ToolPanelView::GlobalSearch { .. }
                    );
                    self.toggle_left_panel_view(
                        &LeftPanelAction::GlobalSearch {
                            entry_focus: GlobalSearchEntryFocus::QueryEditor,
                        },
                        is_showing,
                        ctx,
                    );
                }
            }
            OpenGlobalSearch => {
                if FeatureFlag::GlobalSearch.is_enabled()
                    && *CodeSettings::as_ref(ctx).show_global_search
                {
                    if let Some(selected_text) = self.get_selected_text_from_focused_view(ctx) {
                        if let Some(global_search_view) = self
                            .left_panel_view
                            .as_ref(ctx)
                            .active_global_search_view(ctx)
                        {
                            // If we detect selected text in the active pane, pre-populate the global search input
                            global_search_view.update(ctx, |view, ctx| {
                                view.set_initial_query(selected_text, ctx);
                            });
                        }
                    }

                    self.open_left_panel_view(
                        &LeftPanelAction::GlobalSearch {
                            entry_focus: GlobalSearchEntryFocus::QueryEditor,
                        },
                        ctx,
                    );
                }
            }
            OpenLightbox {
                images,
                initial_index,
            } => {
                let params = LightboxParams {
                    images: images.clone(),
                    initial_index: *initial_index,
                };
                if let Some(handle) = &self.lightbox_view {
                    handle.update(ctx, |view, ctx| view.update_params(params, ctx));
                } else {
                    let handle = ctx.add_typed_action_view(|ctx| LightboxView::new(params, ctx));
                    ctx.subscribe_to_view(&handle, |me, _, event, ctx| match event {
                        LightboxViewEvent::Close => {
                            me.lightbox_view = None;
                            me.focus_active_tab(ctx);
                            ctx.notify();
                        }
                        LightboxViewEvent::FocusLost => {
                            // Focus already moved elsewhere; just tear down the view.
                            me.lightbox_view = None;
                            ctx.notify();
                        }
                    });
                    ctx.focus(&handle);
                    self.lightbox_view = Some(handle);
                }
                ctx.notify();
            }
            UpdateLightboxImage { index, image } => {
                if let Some(handle) = &self.lightbox_view {
                    handle.update(ctx, |view, ctx| {
                        view.update_image_at(*index, image.clone(), ctx);
                    });
                    ctx.notify();
                }
            }
            SyncTrafficLights => {
                self.sync_window_button_visibility(ctx);
            }
        };
        if action.should_save_app_state_on_action() {
            ctx.dispatch_global_action("workspace:save_app", ());
        }
    }
}

impl View for Workspace {
    fn ui_name() -> &'static str {
        "Workspace"
    }

    fn self_or_child_interacted_with(&self, ctx: &mut ViewContext<Self>) {
        self.sync_window_button_visibility(ctx);
    }

    fn keymap_context(&self, app: &AppContext) -> warpui::keymap::Context {
        let mut context = Self::default_keymap_context();

        if NetworkStatus::as_ref(app).is_online() {
            context.set.insert("IsOnline");
        }

        if AISettings::as_ref(app).is_any_ai_enabled(app) {
            context.set.insert(flags::IS_ANY_AI_ENABLED);
        }

        if AISettings::as_ref(app).is_active_ai_enabled(app) {
            context.set.insert(flags::IS_ACTIVE_AI_ENABLED);
        }

        if self
            .active_tab_pane_group()
            .as_ref(app)
            .any_pane_being_dragged(app)
        {
            context.set.insert("Workspace_PaneDragging");
        }

        // TODO: This is temporary. We currently check if any code pane is open where it should
        // really be whether the code pane is opened and focused.
        if self
            .active_tab_pane_group()
            .as_ref(app)
            .pane_ids()
            .any(|id| id.is_code_pane())
        {
            context.set.insert("Workspace_TextOpen");
        }

        if matches!(
            autoupdate::get_update_state(app),
            AutoupdateStage::UpdateReady { .. } | AutoupdateStage::UpdatedPendingRestart { .. }
        ) {
            context.set.insert("AutoupdateState_UpdateReady");
        }

        if matches!(
            *AccessibilitySettings::as_ref(app).a11y_verbosity,
            AccessibilityVerbosity::Verbose
        ) {
            context.set.insert("AccessibilityVerbosity_Verbose");
        }

        if ContextFlag::CloseWindow.is_enabled() {
            context.set.insert("Workspace_CloseWindow");
        }

        match self.tab_count() {
            0 => {
                debug_assert!(false, "Should always be at least one tab");
            }
            1 => {
                context.set.insert("Workspace_SingleTab");
            }
            n => {
                context.set.insert("Workspace_MultipleTabs");
                if self.active_tab_index == 0 {
                    context.set.insert("Workspace_LeftmostTabActive");
                } else if self.active_tab_index == n - 1 {
                    context.set.insert("Workspace_RightmostTabActive");
                }
            }
        };

        if *CodeSettings::as_ref(app).show_project_explorer {
            context.set.insert(flags::SHOW_PROJECT_EXPLORER);
        }
        if *CodeSettings::as_ref(app).show_global_search {
            context.set.insert(flags::SHOW_GLOBAL_SEARCH);
        }

        if self.auth_state.is_anonymous_or_logged_out() {
            context.set.insert("IsAnonymousUser");
        }

        self.add_toggle_setting_context_flags(app, &mut context);

        let sync_state = SyncedInputState::as_ref(app);

        if sync_state.is_syncing_all_inputs(self.window_id) {
            context.set.insert(flags::SYNC_ALL_TABS_FLAG);
        } else if sync_state
            .is_syncing_all_panes_in_pane_group(self.window_id, self.active_tab_pane_group().id())
        {
            context.set.insert(flags::SYNC_ALL_PANES_IN_CURRENT_TAB);
        }

        let is_universal_developer_input_enabled =
            InputSettings::as_ref(app).is_universal_developer_input_enabled(app);

        if is_universal_developer_input_enabled {
            context.set.insert(flags::UNIVERSAL_DEVELOPER_INPUT_ENABLED);
        }

        let default_terminal = DefaultTerminal::as_ref(app);
        if default_terminal.is_warp_default() {
            context.set.insert(flags::WARP_IS_DEFAULT_TERMINAL);
        }

        if FeatureFlag::DebugMode.is_enabled() {
            let debug_settings = DebugSettings::as_ref(app);
            if *debug_settings.recording_mode.value() {
                context.set.insert(flags::RECORDING_MODE_FLAG);
            }
            if *debug_settings
                .are_in_band_generators_for_all_sessions_enabled
                .value()
            {
                context.set.insert(flags::IN_BAND_GENERATORS_FLAG);
            }

            let network_status = NetworkStatus::as_ref(app);
            if network_status.is_online() {
                context.set.insert(flags::DEBUG_NETWORK_ONLINE_FLAG);
            }

            if debug_settings.should_show_memory_stats() {
                context.set.insert(flags::DEBUG_SHOW_MEMORY_STATS_FLAG);
            }
        }

        if self.update_toast_stack.as_ref(app).has_toasts() {
            context.set.insert("UpdateToastVisible");
        }

        if let Some(terminal_view) = self
            .active_tab_pane_group()
            .as_ref(app)
            .focused_session_view(app)
        {
            let terminal_view = terminal_view.as_ref(app);
            if terminal_view.is_long_running() {
                context.set.insert("LongRunningCommand");
            }
        }

        #[cfg(target_family = "wasm")]
        if self.is_conversation_transcript_viewer_focused(app) {
            context.set.insert("Workspace_CloudConversationWebViewer");
        }

        context
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        let appearance = Appearance::as_ref(app);

        let tab_bar_mode = self.tab_bar_mode(app);

        // For WASM simplified tab bar views (Zap Drive objects, shared sessions, conversation transcripts),
        // we render the tab bar outside of panels so that the details panel only affects content below the tab bar.
        cfg_if::cfg_if! {
            if #[cfg(target_family = "wasm")] {
                let use_simplified_wasm_tab_bar = self.get_simplified_wasm_tab_bar_content(app).is_some();
            } else {
                let use_simplified_wasm_tab_bar = false;
            }
        }

        let panels = if use_simplified_wasm_tab_bar {
            // For the simplified WASM tab bar, we want to render the tab bar on top of all other content
            // so that content being added/moved around in the workspace (for example the details panel being toggled)
            // does not affect the tab.
            let mut outer_column = Flex::column();
            if tab_bar_mode == ShowTabBar::Stacked {
                outer_column.add_child(self.render_tab_bar(self.tab_fixed_width, appearance, app));
            }
            let content = self.render_banner_and_active_tab(app, appearance);
            // Hide the vertical tab rail for simplified WASM views (notebooks, shared sessions, etc.)
            let panels_row = self.render_panels(app, Shrinkable::new(1.0, content).finish(), true);
            outer_column.add_child(Shrinkable::new(1.0, panels_row).finish());
            Container::new(outer_column.finish())
                .with_background(util::get_terminal_background_fill(self.window_id, app))
                .finish()
        } else {
            let mut outer_column = Flex::column();
            if tab_bar_mode == ShowTabBar::Stacked {
                outer_column.add_child(self.render_tab_bar(self.tab_fixed_width, appearance, app));
            }
            let content = self.render_banner_and_active_tab(app, appearance);
            let panels_row = self.render_panels(app, Shrinkable::new(1.0, content).finish(), false);
            outer_column.add_child(Shrinkable::new(1.0, panels_row).finish());
            outer_column.add_child(self.render_status_bar(app));
            Container::new(outer_column.finish())
                .with_background(util::get_terminal_background_fill(self.window_id, app))
                .finish()
        };
        let mut stack = Stack::new();

        #[cfg(target_family = "wasm")]
        {
            let pane_group = self.active_tab_pane_group().as_ref(app);
            if warpui::platform::wasm::is_mobile_device() && pane_group.left_panel_open {
                let scrim = Rect::new()
                    .with_background(Fill::Solid(ColorU::new(
                        0,
                        0,
                        0,
                        MOBILE_OVERLAY_SCRIM_ALPHA,
                    )))
                    .finish();
                let clickable_scrim = EventHandler::new(scrim)
                    .on_left_mouse_down(|ctx, _, _| {
                        ctx.dispatch_typed_action(WorkspaceAction::ToggleLeftPanel);
                        DispatchEventResult::StopPropagation
                    })
                    .finish();
                stack.add_positioned_overlay_child(
                    Percentage::width(1.0 - MOBILE_OVERLAY_PANEL_WIDTH_RATIO, clickable_scrim)
                        .finish(),
                    OffsetPositioning::offset_from_save_position_element(
                        TAB_BAR_POSITION_ID,
                        vec2f(0., 0.),
                        PositionedElementOffsetBounds::WindowBySize,
                        PositionedElementAnchor::BottomRight,
                        ChildAnchor::TopRight,
                    ),
                );

                let panel_content = Container::new(ChildView::new(&self.left_panel_view).finish())
                    .with_background(appearance.theme().surface_1())
                    .finish();
                stack.add_positioned_overlay_child(
                    Percentage::width(MOBILE_OVERLAY_PANEL_WIDTH_RATIO, panel_content).finish(),
                    OffsetPositioning::offset_from_save_position_element(
                        TAB_BAR_POSITION_ID,
                        vec2f(0., 0.),
                        PositionedElementOffsetBounds::WindowBySize,
                        PositionedElementAnchor::BottomLeft,
                        ChildAnchor::TopLeft,
                    ),
                );
            }
        }

        stack.add_child(
            Container::new(panels)
                .with_uniform_padding(WORKSPACE_PADDING)
                .finish(),
        );

        if !use_simplified_wasm_tab_bar
            && FeatureFlag::VerticalTabs.is_enabled()
            && *TabSettings::as_ref(app).use_vertical_tabs
            && self.vertical_tabs_panel_open
            && self.vertical_tabs_panel.show_settings_popup
        {
            stack.add_positioned_overlay_child(
                Dismiss::new(render_settings_popup(&self.vertical_tabs_panel, app))
                    .prevent_interaction_with_other_elements()
                    .on_dismiss(|ctx, _| {
                        ctx.dispatch_typed_action(WorkspaceAction::ToggleVerticalTabsSettingsPopup);
                    })
                    .finish(),
                OffsetPositioning::offset_from_save_position_element(
                    VERTICAL_TABS_SETTINGS_BUTTON_POSITION_ID,
                    vec2f(0., 4.),
                    PositionedElementOffsetBounds::WindowByPosition,
                    PositionedElementAnchor::BottomLeft,
                    ChildAnchor::TopLeft,
                ),
            );
        }

        if FeatureFlag::VerticalTabs.is_enabled()
            && *TabSettings::as_ref(app).use_vertical_tabs
            && self.vertical_tabs_panel_open
        {
            if let Some(vertical_tabs::DetailSidecarOverlay {
                anchor_position_id,
                offset,
                bounds,
                parent_anchor,
                child_anchor,
                sidecar,
            }) = render_detail_sidecar(
                &self.vertical_tabs_panel,
                self,
                Self::tabs_panel_side(&TabSettings::as_ref(app).header_toolbar_chip_selection),
                app,
            ) {
                stack.add_positioned_overlay_child(
                    sidecar,
                    OffsetPositioning::offset_from_save_position_element(
                        &anchor_position_id,
                        offset,
                        bounds,
                        parent_anchor,
                        child_anchor,
                    ),
                );
            }
        }

        // Transcript details panel overlay (right side, mobile only)
        #[cfg(target_family = "wasm")]
        if warpui::platform::wasm::is_mobile_device()
            && self
                .current_workspace_state
                .is_transcript_details_panel_open
        {
            // Dimming scrim on the left (10% width); tapping closes the panel
            let scrim = Rect::new()
                .with_background(Fill::Solid(ColorU::new(
                    0,
                    0,
                    0,
                    MOBILE_OVERLAY_SCRIM_ALPHA,
                )))
                .finish();
            let clickable_scrim = EventHandler::new(scrim)
                .on_left_mouse_down(|ctx, _, _| {
                    ctx.dispatch_typed_action(
                        WorkspaceAction::ToggleConversationTranscriptDetailsPanel,
                    );
                    DispatchEventResult::StopPropagation
                })
                .finish();
            stack.add_positioned_overlay_child(
                Percentage::width(1.0 - MOBILE_OVERLAY_PANEL_WIDTH_RATIO, clickable_scrim).finish(),
                OffsetPositioning::offset_from_save_position_element(
                    TAB_BAR_POSITION_ID,
                    vec2f(0., 0.),
                    PositionedElementOffsetBounds::WindowBySize,
                    PositionedElementAnchor::BottomLeft,
                    ChildAnchor::TopLeft,
                ),
            );

            // Details panel overlay (90% width, positioned on the right)
            let panel_content = ChildView::new(&self.transcript_details_panel).finish();
            stack.add_positioned_overlay_child(
                Percentage::width(MOBILE_OVERLAY_PANEL_WIDTH_RATIO, panel_content).finish(),
                OffsetPositioning::offset_from_save_position_element(
                    TAB_BAR_POSITION_ID,
                    vec2f(0., 0.),
                    PositionedElementOffsetBounds::WindowBySize,
                    PositionedElementAnchor::BottomRight,
                    ChildAnchor::TopRight,
                ),
            );
        }

        if let Some(position) = self.show_header_toolbar_context_menu {
            stack.add_positioned_overlay_child(
                ChildView::new(&self.header_toolbar_context_menu).finish(),
                OffsetPositioning::offset_from_parent(
                    position,
                    ParentOffsetBounds::WindowByPosition,
                    ParentAnchor::TopLeft,
                    ChildAnchor::TopLeft,
                ),
            );
        }

        match tab_bar_mode {
            ShowTabBar::Stacked => (), // The tab bar was rendered in the content column.
            ShowTabBar::Hidden => {
                // Hide the tab bar, but include a hover area.
                stack.add_positioned_child(
                    self.render_tab_bar_hover_area(),
                    OffsetPositioning::offset_from_parent(
                        Vector2F::zero(),
                        ParentOffsetBounds::WindowByPosition,
                        ParentAnchor::TopLeft,
                        ChildAnchor::TopLeft,
                    ),
                );
            }
        }

        // If the tab bar is being shown in "stacked" mode, we want to render
        // the traffic lights relative to the full workspace, so they appear
        // in the top-right corner even if a right-side panel is open.
        if tab_bar_mode == ShowTabBar::Stacked {
            self.maybe_render_traffic_lights(&mut stack, app);
        }

        // Conditionally render tab bar menus. These must be added after the tab bar itself
        // (whether stacked inside panels or as an overlay) so that tab bar button save
        // positions are committed to the position cache before these menus read them.
        if tab_bar_mode.has_tab_bar() && self.show_tab_bar_overflow_menu {
            stack.add_positioned_overlay_child(
                ChildView::new(&self.tab_bar_overflow_menu).finish(),
                OffsetPositioning::offset_from_save_position_element(
                    "tab_bar_overflow_button",
                    vec2f(0., 10.),
                    PositionedElementOffsetBounds::Unbounded,
                    PositionedElementAnchor::BottomRight,
                    ChildAnchor::TopRight,
                ),
            );
        }

        if let Some((tab_idx, right_click_menu_anchor)) = self.show_tab_right_click_menu {
            let is_vertical = FeatureFlag::VerticalTabs.is_enabled()
                && *TabSettings::as_ref(app).use_vertical_tabs
                && self.vertical_tabs_panel_open;
            if tab_bar_mode.has_tab_bar() || is_vertical {
                let positioning = match (is_vertical, right_click_menu_anchor) {
                    (true, TabContextMenuAnchor::VerticalTabsKebab) => {
                        // Anchor depends on which side the tabs panel is configured on.
                        let tabs_side = Self::tabs_panel_side(
                            &TabSettings::as_ref(app).header_toolbar_chip_selection,
                        );
                        let (anchor, child_anchor) = if tabs_side == PanelPosition::Left {
                            (PositionedElementAnchor::BottomLeft, ChildAnchor::TopLeft)
                        } else {
                            (PositionedElementAnchor::BottomRight, ChildAnchor::TopRight)
                        };
                        Some(OffsetPositioning::offset_from_save_position_element(
                            vertical_tabs::vtab_action_buttons_position_id(tab_idx),
                            vec2f(0., 4.),
                            PositionedElementOffsetBounds::WindowByPosition,
                            anchor,
                            child_anchor,
                        ))
                    }
                    (true, TabContextMenuAnchor::Pointer(position)) => {
                        Some(OffsetPositioning::offset_from_parent(
                            position,
                            ParentOffsetBounds::WindowByPosition,
                            ParentAnchor::TopLeft,
                            ChildAnchor::TopLeft,
                        ))
                    }
                    (false, TabContextMenuAnchor::Pointer(position)) => {
                        Some(OffsetPositioning::offset_from_parent(
                            position,
                            ParentOffsetBounds::Unbounded,
                            ParentAnchor::TopLeft,
                            ChildAnchor::TopLeft,
                        ))
                    }
                    (false, TabContextMenuAnchor::VerticalTabsKebab) => None,
                };
                if let Some(positioning) = positioning {
                    stack.add_positioned_overlay_child(
                        ChildView::new(&self.tab_right_click_menu).finish(),
                        positioning,
                    );
                }
            }
        }

        // Render the new session dropdown menu. This is outside the tab bar visibility
        // gate because it can also be opened from the vertical tabs panel.
        if self.show_new_session_dropdown_menu.is_some() {
            let is_vertical = FeatureFlag::VerticalTabs.is_enabled()
                && *TabSettings::as_ref(app).use_vertical_tabs
                && self.vertical_tabs_panel_open;

            if is_vertical {
                // Anchor the menu below the vertical-tabs + button.
                stack.add_positioned_overlay_child(
                    ChildView::new(&self.new_session_dropdown_menu).finish(),
                    OffsetPositioning::offset_from_save_position_element(
                        vertical_tabs::VERTICAL_TABS_ADD_TAB_POSITION_ID,
                        vec2f(0., 4.),
                        PositionedElementOffsetBounds::WindowBySize,
                        PositionedElementAnchor::BottomLeft,
                        ChildAnchor::TopLeft,
                    ),
                );
            } else {
                // TODO(CORE-2300): In the new version of the shell selector, this is not a
                // context menu but a dropdown. Since it is quite wide, we need to reposition
                // it so it does not render outside the bounds of the window.
                let new_session_menu_position = self.show_new_session_dropdown_menu.unwrap();
                let bounds = if FeatureFlag::ShellSelector.is_enabled() {
                    ParentOffsetBounds::WindowByPosition
                } else {
                    ParentOffsetBounds::Unbounded
                };
                stack.add_positioned_overlay_child(
                    ChildView::new(&self.new_session_dropdown_menu).finish(),
                    OffsetPositioning::offset_from_parent(
                        new_session_menu_position,
                        bounds,
                        ParentAnchor::TopLeft,
                        ChildAnchor::TopLeft,
                    ),
                );
            }
        }

        if self.current_workspace_state.is_command_search_open {
            if let Some(active_input_handle) = self.get_active_input_view_handle(app) {
                let input_position = app.view(&active_input_handle).save_position_id();
                let menu_positioning = app.view(&self.command_search_view).menu_positioning();
                // Position the CommandSearchView over the active pane's input.
                let search_panel_margin = 4.;
                let positioning = match menu_positioning {
                    MenuPositioning::AboveInputBox => {
                        OffsetPositioning::offset_from_save_position_element(
                            input_position,
                            vec2f(search_panel_margin, -search_panel_margin),
                            PositionedElementOffsetBounds::WindowBySize,
                            PositionedElementAnchor::BottomLeft,
                            ChildAnchor::BottomLeft,
                        )
                    }
                    MenuPositioning::BelowInputBox => {
                        OffsetPositioning::offset_from_save_position_element(
                            input_position,
                            vec2f(search_panel_margin, 0.),
                            PositionedElementOffsetBounds::WindowBySize,
                            PositionedElementAnchor::TopLeft,
                            ChildAnchor::TopLeft,
                        )
                    }
                };

                stack.add_positioned_child(
                    Container::new(ChildView::new(&self.command_search_view).finish())
                        .with_margin_right(search_panel_margin)
                        .finish(),
                    positioning,
                );
            }
        }

        if self.current_workspace_state.is_palette_open {
            stack.add_overlay_child(ChildView::new(&self.palette).finish());
        }

        if self.current_workspace_state.is_ctrl_tab_palette_open {
            stack.add_child(ChildView::new(&self.ctrl_tab_palette).finish());
        }

        if self.current_workspace_state.is_require_login_modal_open {
            stack.add_child(ChildView::new(&self.require_login_modal).finish());
        }

        if self.current_workspace_state.is_auth_override_modal_open {
            stack.add_child(ChildView::new(&self.auth_override_warning_modal).finish());
        }

        if self.current_workspace_state.is_theme_creator_modal_open {
            stack.add_child(ChildView::new(&self.theme_creator_modal).finish());
        }

        if self.current_workspace_state.is_theme_deletion_modal_open {
            stack.add_child(ChildView::new(&self.theme_deletion_modal).finish());
        }

        if self.current_workspace_state.is_prompt_editor_open {
            stack.add_child(ChildView::new(&self.prompt_editor_modal).finish());
        }

        if self.current_workspace_state.is_header_toolbar_editor_open {
            stack.add_child(ChildView::new(&self.header_toolbar_editor_modal).finish());
        }

        let one_time_modal_model = OneTimeModalModel::as_ref(app);
        let should_show_modal = one_time_modal_model.target_window_id() == Some(self.window_id);

        if should_show_modal && one_time_modal_model.is_zap_launch_modal_open() {
            stack.add_child(ChildView::new(&self.zap_launch_modal).finish());
        }

        if let Some(lightbox_view) = &self.lightbox_view {
            stack.add_child(ChildView::new(lightbox_view).finish());
        }

        if self
            .current_workspace_state
            .is_close_session_confirmation_dialog_open
        {
            stack.add_positioned_overlay_child(
                ChildView::new(&self.close_session_confirmation_dialog).finish(),
                OffsetPositioning::offset_from_parent(
                    Vector2F::zero(),
                    ParentOffsetBounds::WindowByPosition,
                    ParentAnchor::Center,
                    ChildAnchor::Center,
                ),
            );
        }

        if self.current_workspace_state.is_native_quit_modal_open {
            stack.add_positioned_overlay_child(
                ChildView::new(&self.native_modal).finish(),
                OffsetPositioning::offset_from_parent(
                    Vector2F::zero(),
                    ParentOffsetBounds::WindowByPosition,
                    ParentAnchor::Center,
                    ChildAnchor::Center,
                ),
            );
        }

        if FeatureFlag::AvatarInTabBar.is_enabled() && self.is_user_menu_open {
            stack.add_positioned_overlay_child(
                ChildView::new(&self.user_menu).finish(),
                OffsetPositioning::offset_from_save_position_element(
                    USER_AVATAR_BUTTON_POSITION_ID,
                    Vector2F::zero(),
                    PositionedElementOffsetBounds::WindowByPosition,
                    PositionedElementAnchor::BottomRight,
                    ChildAnchor::TopRight,
                ),
            );
        }

        // Cross-window ghost drag: floating chip that follows the cursor in the target window.
        // Added last so it renders on top of all other content.
        if FeatureFlag::DragTabsToWindows.is_enabled() {
            if let Some(ghost) =
                CrossWindowTabDrag::as_ref(app).ghost_state_for_window(self.window_id)
            {
                // Place the chip so its top-left is at cursor - cursor_offset_in_element.
                // This makes the cursor appear at the same position inside the chip as
                // it did in the original tab when the drag was initiated.
                let chip_origin = ghost.cursor_in_window - ghost.cursor_offset_in_element;
                stack.add_positioned_overlay_child(
                    render_cross_window_ghost_chip(&ghost, appearance, app),
                    OffsetPositioning::offset_from_parent(
                        chip_origin,
                        ParentOffsetBounds::Unbounded,
                        ParentAnchor::TopLeft,
                        ChildAnchor::TopLeft,
                    ),
                );
            }
        }

        let window_corner_radius = app.windows().window_corner_radius();
        let workspace = Container::new(stack.finish()).with_corner_radius(window_corner_radius);

        let mut stack = Stack::new();
        let theme = appearance.theme();
        let window_settings = WindowSettings::as_ref(app);
        let background_opacity = window_settings
            .background_opacity
            .effective_opacity(self.window_id, app);

        if let Some(img) = theme.background_image() {
            let opacity_ratio = background_opacity as f32 / 100.;
            stack.add_child(
                Shrinkable::new(
                    1.,
                    Image::new(img.source(), CacheOption::Original)
                        .cover()
                        .with_opacity(opacity_ratio)
                        .with_corner_radius(window_corner_radius)
                        .finish(),
                )
                .finish(),
            );
            stack.add_child(workspace.finish());
        } else {
            stack.add_child(
                workspace
                    .with_background(theme.surface_2().with_opacity(background_opacity))
                    .finish(),
            );
        }

        let input_position_id = self
            .get_active_input_view_handle(app)
            .map(|input| app.view(&input).save_position_id());

        stack.add_positioned_overlay_child(
            ChildView::new(&self.toast_stack).finish(),
            self.global_toast_positioning(),
        );

        // 通知中心浮层:mailbox 下拉面板 + (mailbox 未开时) toast 堆。
        if FeatureFlag::HOANotifications.is_enabled()
            && *AISettings::as_ref(app).show_agent_notifications
        {
            let mailbox_on_left =
                Self::is_mailbox_on_left(&TabSettings::as_ref(app).header_toolbar_chip_selection);
            let (mailbox_anchor, mailbox_child_anchor) = if mailbox_on_left {
                (PositionedElementAnchor::BottomLeft, ChildAnchor::TopLeft)
            } else {
                (PositionedElementAnchor::BottomRight, ChildAnchor::TopRight)
            };

            if self.current_workspace_state.is_notification_mailbox_open {
                if let Some(view) = &self.notification_mailbox_view {
                    stack.add_positioned_overlay_child(
                        ChildView::new(view).finish(),
                        OffsetPositioning::offset_from_save_position_element(
                            NOTIFICATIONS_MAILBOX_POSITION_ID,
                            Vector2F::zero(),
                            PositionedElementOffsetBounds::WindowByPosition,
                            mailbox_anchor,
                            mailbox_child_anchor,
                        ),
                    );
                }
            } else if let Some(stack_view) = &self.notification_toast_stack {
                let (toast_anchor, toast_child_anchor, offset_x) = if mailbox_on_left {
                    (
                        PositionedElementAnchor::BottomLeft,
                        ChildAnchor::TopLeft,
                        WORKSPACE_PADDING,
                    )
                } else {
                    (
                        PositionedElementAnchor::BottomRight,
                        ChildAnchor::TopRight,
                        -WORKSPACE_PADDING,
                    )
                };
                stack.add_positioned_overlay_child(
                    ChildView::new(stack_view).finish(),
                    OffsetPositioning::offset_from_save_position_element(
                        TAB_BAR_POSITION_ID,
                        vec2f(offset_x, 4.),
                        PositionedElementOffsetBounds::WindowByPosition,
                        toast_anchor,
                        toast_child_anchor,
                    ),
                );
            }
        }

        if let Some(input_position_id) = input_position_id {
            if FeatureFlag::AvatarInTabBar.is_enabled() && self.is_input_box_visible(app) {
                stack.add_positioned_overlay_child(
                    ChildView::new(&self.update_toast_stack).finish(),
                    self.update_toast_positioning(input_position_id, app),
                );
            }
        }

        #[cfg(target_family = "wasm")]
        if self.show_wasm_nux_dialog {
            stack.add_positioned_overlay_child(
                ChildView::new(&self.wasm_nux_dialog).finish(),
                OffsetPositioning::offset_from_parent(
                    vec2f(-10., 67.),
                    ParentOffsetBounds::WindowByPosition,
                    ParentAnchor::TopRight,
                    ChildAnchor::TopRight,
                ),
            );
        }

        // Add workspace-wide UI event handling.
        let stack = if FeatureFlag::VerticalTabs.is_enabled()
            && *TabSettings::as_ref(app).use_vertical_tabs
            && self.vertical_tabs_panel_open
            // The vertical-tabs detail sidecar can become stale if the pointer moves through a
            // covered region (for example, its scrollbar gutter) and the row/sidecar hoverables
            // do not observe the expected hover-out transition. Install a workspace-root
            // mouse-move observer only while a detail sidecar is active so we can clear that
            // stale visibility without paying this cost during ordinary vertical-tabs usage.
            && self.vertical_tabs_panel.has_active_detail_target()
        {
            // The workspace root uses this handle bundle to compare the live mouse position
            // against the source row rect, sidecar rect, and safe triangle, then hide the
            // sidecar when the pointer has genuinely left all valid keep-open regions.
            let detail_hover_state = self.vertical_tabs_panel.detail_hover_state(self.window_id);
            EventHandler::new(stack.finish())
                .with_always_handle()
                .on_mouse_in(
                    move |ctx, app, position| {
                        if detail_hover_state.reconcile_visibility_for_mouse_position(position, app)
                        {
                            ctx.notify();
                        }
                        DispatchEventResult::PropagateToParent
                    },
                    Some(MouseInBehavior {
                        fire_on_synthetic_events: false,
                        fire_when_covered: true,
                    }),
                )
                .finish()
        } else {
            stack.finish()
        };

        #[cfg_attr(not(any(windows, target_os = "linux")), allow(unused_mut))]
        let mut event_handler = EventHandler::new(stack);

        #[cfg(any(windows, target_os = "linux"))]
        {
            event_handler =
                event_handler.on_scroll_wheel(move |ctx, _app, delta, modifiers_state| {
                    if !modifiers_state.ctrl {
                        return DispatchEventResult::PropagateToParent;
                    }

                    // If the control key is being held, scrolling should scale the zoom level or font size
                    if FeatureFlag::UIZoom.is_enabled() {
                        if delta.y() > 0.0 {
                            ctx.dispatch_typed_action(WorkspaceAction::IncreaseZoom);
                        } else if delta.y() < 0.0 {
                            ctx.dispatch_typed_action(WorkspaceAction::DecreaseZoom);
                        }
                    } else if delta.y() > 0.0 {
                        ctx.dispatch_typed_action(WorkspaceAction::IncreaseFontSize);
                    } else if delta.y() < 0.0 {
                        ctx.dispatch_typed_action(WorkspaceAction::DecreaseFontSize);
                    }
                    DispatchEventResult::StopPropagation
                });
        }

        event_handler.finish()
    }

    fn on_focus(&mut self, focus_ctx: &FocusContext, ctx: &mut ViewContext<Self>) {
        if focus_ctx.is_self_focused() {
            self.focus_active_tab(ctx);
        }
    }

    /// Update this workspace when it has been closed, but may still be restored.
    fn on_window_closed(&mut self, ctx: &mut ViewContext<Self>) {
        if !self.suppress_detach_panes_on_window_close {
            for pane_group in self.tab_views() {
                pane_group.update(ctx, |pane_group, ctx| {
                    pane_group.detach_panes(ctx);
                });
            }
        }

        let window_id = ctx.window_id();

        WorkspaceRegistry::handle(ctx).update(ctx, |registry, _| {
            registry.unregister(window_id);
        });

        // If this workspace's close was registered as part of a tab-drag
        // handoff, clear the entry now that the workspace is gone from the
        // registry. Safe no-op if this window wasn't registered. See
        // `CrossWindowTabDrag::pending_source_window_closes` for the
        // `terminal_panes.uuid` race this guards.
        CrossWindowTabDrag::handle(ctx).update(ctx, |drag, _| {
            drag.finish_pending_source_close(window_id);
        });

        ActiveSession::handle(ctx).update(ctx, |active_session, _| {
            active_session.close_workspace(window_id);
        })
    }
}

// ---- Tab drag: local reordering, cross-window initiation, drop handling ----

/// Returns every tab-bar-equivalent rect laid out in `window_id` (horizontal
/// tab bar and/or vertical tabs panel). Both must be considered because a
/// window with vertical tabs still renders the horizontal bar at the top.
pub(crate) fn tab_bar_rects_for_window(window_id: WindowId, app: &AppContext) -> Vec<RectF> {
    let mut rects = Vec::with_capacity(2);
    if let Some(rect) = app.element_position_by_id_at_last_frame(window_id, TAB_BAR_POSITION_ID) {
        rects.push(rect);
    }
    if let Some(rect) =
        app.element_position_by_id_at_last_frame(window_id, VERTICAL_TABS_PANEL_POSITION_ID)
    {
        rects.push(rect);
    }
    rects
}

/// Renders the floating chip shown in the target window during a cross-window
/// ghost drag. The chip's contents come from the same render code paths used
/// by the source layout (`TabComponent` for horizontal, `render_tab_group`
/// for vertical) by reading the dragged tab from the source/preview
/// workspace, so the chip looks identical to the source tab. The chip is
/// constrained to `ghost.source_element_size` (the source tab's rendered
/// dimensions). Its top-left is placed at
/// `cursor_in_window - cursor_offset_in_element` by the caller so the cursor
/// sits at the same relative position inside the chip as it did in the
/// original tab when the drag was initiated.
fn render_cross_window_ghost_chip(
    ghost: &GhostState,
    appearance: &Appearance,
    app: &AppContext,
) -> Box<dyn Element> {
    use warpui::elements::DropShadow;

    let theme = appearance.theme();

    // Render the dragged tab using the same code path the source layout
    // uses. The dragged tab is always at index 0 in the preview workspace
    // (single-tab drags use the source window itself as the preview, which
    // by definition has only one tab; multi-tab drags move the dragged tab
    // to a dedicated preview window's index 0).
    let inner = WorkspaceRegistry::as_ref(app)
        .get(ghost.preview_window_id, app)
        .map(|ws| {
            ws.as_ref(app)
                .render_tab_for_drag_ghost(0, ghost.was_vertical_layout, app)
        })
        .unwrap_or_else(|| Empty::new().finish());

    // Wrap in a container with the source tab's background fill + a drop
    // shadow so the chip reads as a floating, detached element. The inner
    // tab/group renderer already paints its own background where applicable;
    // the drop shadow is applied at this outer layer.
    let chip = Container::new(inner)
        .with_background(internal_colors::fg_overlay_1(theme))
        .with_drop_shadow(DropShadow::default())
        .finish();

    // Constrain to the source tab's rendered dimensions so the chip matches
    // the size of the tab the user grabbed.
    let size = ghost.source_element_size;
    if size.x() > 0. && size.y() > 0. {
        ConstrainedBox::new(chip)
            .with_width(size.x())
            .with_height(size.y())
            .finish()
    } else {
        ConstrainedBox::new(chip).with_max_width(200.).finish()
    }
}

fn compute_default_panel_widths(
    app: &AppContext,
    window_id: WindowId,
    has_horizontal_split: bool,
) -> (f32, f32) {
    if let Some(bounds) = app.window_bounds(&window_id) {
        let window_width = bounds.width();
        let left_ratio = 0.15;
        let right_ratio = if has_horizontal_split { 0.3 } else { 0.5 };
        let left = window_width * left_ratio;
        let right = window_width * right_ratio;
        (left, right)
    } else {
        (DEFAULT_LEFT_PANEL_WIDTH, DEFAULT_RIGHT_PANEL_WIDTH)
    }
}

/// Idempotently sets the opencode-warp plugin entry in `~/.config/opencode/opencode.json`.
/// Removes any existing opencode-warp plugin entries (both local file:// and github:) and adds
/// the given `new_entry`. Creates the config file with a default structure if it doesn't exist.
#[cfg(debug_assertions)]
fn set_opencode_warp_plugin(new_entry: &str) -> String {
    let Some(home) = dirs::home_dir() else {
        return "Failed to determine home directory".to_string();
    };

    let config_dir = home.join(".config/opencode");
    let config_path = config_dir.join("opencode.json");

    let mut config: serde_json::Value = if config_path.exists() {
        match std::fs::read_to_string(&config_path) {
            Ok(contents) => match serde_json::from_str(&contents) {
                Ok(val) => val,
                Err(e) => return format!("Failed to parse opencode.json: {e}"),
            },
            Err(e) => return format!("Failed to read opencode.json: {e}"),
        }
    } else {
        serde_json::json!({
            "$schema": "https://opencode.ai/config.json"
        })
    };

    let plugins = config.as_object_mut().and_then(|obj| {
        obj.entry("plugin")
            .or_insert_with(|| serde_json::json!([]))
            .as_array_mut()
    });

    let Some(plugins) = plugins else {
        return "opencode.json has unexpected structure (plugin is not an array)".to_string();
    };

    // Remove any existing opencode-warp entries
    plugins.retain(|entry| {
        let s = entry.as_str().unwrap_or("");
        !s.contains("opencode-warp")
    });

    plugins.push(serde_json::Value::String(new_entry.to_string()));

    if let Err(e) = std::fs::create_dir_all(&config_dir) {
        return format!("Failed to create config directory: {e}");
    }

    match serde_json::to_string_pretty(&config) {
        Ok(json_str) => match std::fs::write(&config_path, format!("{json_str}\n")) {
            Ok(()) => format!("OpenCode plugin set to: {new_entry}"),
            Err(e) => format!("Failed to write opencode.json: {e}"),
        },
        Err(e) => format!("Failed to serialize opencode.json: {e}"),
    }
}
