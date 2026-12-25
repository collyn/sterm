mod action;
mod banners;
mod block_banner;
mod bookmarks;
mod context_menus;
mod events;
mod find_and_filter;
mod focus;
mod git_and_review;
pub mod init;
pub mod inline_banner;
mod links;
mod notifications;
mod pty_input;
mod render;
mod scrolling;
mod selection;
mod ssh;
mod suggestions;

pub(crate) mod docker_sandbox;
mod link_detection;
mod open_in_warp;
mod pane_impl;
#[cfg(not(target_family = "wasm"))]
pub(crate) mod plugin_instructions_block;
pub mod rich_content;
mod shell_terminated_banner;
pub mod ssh_file_upload;
pub(crate) mod ssh_remote_server_choice_view;
pub(crate) mod ssh_remote_server_failed_banner;
mod tab_metadata;
#[cfg(any(test, feature = "integration_tests"))]
mod testing;
mod tooltips;

use std::ops::Deref as _;

use crate::terminal::input::inline_menu::InlineMenuPositioner;
pub use crate::terminal::view::rich_content::{
    RichContent, RichContentInsertionPosition, RichContentMetadata,
};

use super::cli_agent;
use super::CLIAgent;
use crate::ai::loading::shimmering_warp_loading_text;
#[cfg(feature = "local_fs")]
use crate::util::file::external_editor::{settings::EditorLayout, EditorSettings};

use crate::code_review::comments::{AttachedReviewComment, PendingImportedReviewComment};
use crate::code_review::diff_state::{DiffMode, GitDeltaPreference};
#[cfg(feature = "local_fs")]
use crate::code_review::git_status_update::{
    GitRepoStatusModel, GitStatusMetadata, GitStatusUpdateModel,
};
use crate::code_review::telemetry_event::CodeReviewPaneEntrypoint;
use crate::remote_server::manager::{
    RemoteServerInitPhase, RemoteServerManager, RemoteServerManagerEvent,
};
use crate::terminal::cli_agent_sessions::event::{
    parse_event, CLIAgentEvent, CLIAgentEventPayload, CLIAgentEventType,
    CLI_AGENT_NOTIFICATION_SENTINEL,
};
use crate::terminal::cli_agent_sessions::listener::{is_agent_supported, CLIAgentSessionListener};
#[cfg(not(target_family = "wasm"))]
use crate::terminal::cli_agent_sessions::plugin_manager::{plugin_manager_for, PluginModalKind};
use crate::terminal::cli_agent_sessions::{
    CLIAgentInputState, CLIAgentSession, CLIAgentSessionStatus, CLIAgentSessionsModel,
    CLIAgentSessionsModelEvent,
};
use crate::terminal::view::ssh_remote_server_choice_view::{
    SshRemoteServerChoiceView, SshRemoteServerChoiceViewEvent,
};
use crate::terminal::view::ssh_remote_server_failed_banner::{
    SshRemoteServerFailedBanner, SshRemoteServerFailedBannerEvent, SshRemoteServerFailureKind,
};

pub use self::link_detection::GridHighlightedLink;
pub use self::link_detection::{RichContentLink, RichContentLinkTooltipInfo};
use crate::settings::CodeSettings;

pub use action::TerminalAction;

pub use block_banner::{WithinBlockBanner, BLOCK_BANNER_HEIGHT};
pub use init::{init, CANCEL_COMMAND_KEYBINDING};
pub use inline_banner::{NotificationsDiscoveryBannerAction, NotificationsErrorBannerAction};
#[cfg(feature = "local_fs")]
use repo_metadata::repositories::{DetectedRepositories, RepoDetectionSource};
use ssh_file_upload::{FileUpload, FileUploadEvent};
use warp_core::channel::ChannelState;
use warpui::elements::{shimmering_text::ShimmeringTextStateHandle, ChildView};
use warpui::fonts::Properties;
use warpui::{ViewHandle, WeakModelHandle};

use crate::auth::AuthManager;
use crate::auth::AuthState;
use crate::auth::AuthStateProvider;
use crate::auth::AuthViewVariant;
use crate::autoupdate::{self, get_update_state, AutoupdateStage};
#[cfg(feature = "local_fs")]
use crate::code::editor_management::CodeSource;
use crate::context_chips::prompt::Prompt;
use crate::context_chips::prompt_type::PromptType;
use crate::context_chips::ContextChipKind;
use crate::pane_group::focus_state::PaneFocusHandle;
use crate::persistence::{self, FinishedCommandMetadata};
use crate::report_if_error;
use crate::safe_warn;
#[cfg(feature = "local_fs")]
use crate::settings::import::model::ImportedConfigModel;
use crate::settings::{
    AliasExpansionSettings, BlockVisibilitySettings, BlockVisibilitySettingsChangedEvent,
    DebugSettings, DebugSettingsChangedEvent, EmacsBindingsSettings, FontSettings,
    FontSettingsChangedEvent, InputModeSettings, InputModeSettingsChangedEvent, InputSettings,
    PaneSettings, PaneSettingsChangedEvent, SelectionSettings,
};
use crate::settings_view::flags;
use crate::settings_view::keybindings::KeybindingChangedNotifier;
use crate::settings_view::SettingsSection;
use crate::shell_indicator::ShellIndicatorType;
use crate::terminal::alias::{check_for_alias_async, AliasedCommand};
use crate::terminal::alt_screen_reporting::{AltScreenReporting, AltScreenReportingChangedEvent};
use crate::terminal::block_filter::{
    filter_button_position_id, BlockFilterEditor, BlockFilterEditorEvent, BlockFilterQuery,
    OpenedFromClick,
};
use crate::terminal::block_list_viewport::OverhangingBlock;
use crate::terminal::block_list_viewport::ScrollPositionUpdate;
use crate::terminal::block_list_viewport::ScrollState;
use crate::terminal::event::RemoteServerSetupState;
use crate::terminal::general_settings::GeneralSettings;
use crate::terminal::grid_size_util::grid_cell_dimensions;
use crate::terminal::input::decorations::InputBackgroundJobOptions;
use crate::terminal::input::{CommandExecutionSource, InputAction};
use crate::terminal::ligature_settings::{should_use_ligature_rendering, LigatureSettings};
#[cfg(feature = "local_tty")]
use crate::terminal::local_tty::get_shell_starter;
#[cfg(feature = "local_tty")]
use crate::terminal::local_tty::shell::ShellStarter;
#[cfg(all(windows, feature = "local_tty"))]
use crate::terminal::local_tty::windows::get_user_and_system_env_variable;
use crate::terminal::model::session::active_session::ActiveSession;
use crate::terminal::model::session::{Session, SessionId};
use crate::terminal::model::{ObfuscateSecrets, RespectObfuscatedSecrets, SecretHandle};
use crate::terminal::safe_mode_settings::get_secret_obfuscation_mode;
use crate::terminal::session_settings::{
    NotificationsMode, NotificationsSettings, SessionSettings,
};
use crate::terminal::session_settings::{
    SessionSettingsChangedEvent, DEFAULT_THRESHOLD_FOR_LONG_RUNNING_NOTIFICATION,
};
use crate::terminal::settings::{TerminalSettings, TerminalSettingsChangedEvent};
use crate::terminal::ssh::ssh_detection::SshInteractiveSessionDetected;
use crate::terminal::warpify::{
    render::render_subshell_separator, settings::WarpifySettings, SubshellSource,
};
use crate::terminal::ShellLaunchData;
use crate::terminal::{element_size_at_last_frame, HistoryEntry};
use crate::terminal::{height_in_range_approx, heights_approx_gt, SizeUpdate};
use crate::terminal::{heights_approx_eq, CellSizeAndWindowPadding};
use crate::terminal::{AudibleBell, SizeUpdateReason};
use crate::terminal::{BlockListSettings, BlockListSettingsChangedEvent};
use crate::themes::theme::WarpTheme;
use crate::ui_components::icons::{self};
use crate::util::bindings::{
    custom_tag_to_keystroke, keybinding_name_to_display_string, keybinding_name_to_keystroke,
    set_custom_keybinding, CustomAction,
};
use crate::util::clipboard::clipboard_content_with_escaped_paths;
#[cfg(feature = "local_fs")]
use crate::util::openable_file_type::{is_markdown_file, resolve_file_target, FileTarget};
use crate::view_components::{DismissibleToast, ToastFlavor};
use crate::workspace::sync_inputs::SyncedInputState;
use crate::workspace::{CommandSearchOptions, OneTimeModalModel, ToastStack, WorkspaceAction};
use crate::workspaces::user_workspaces::UserWorkspaces;
use crate::ActiveSession as WindowActiveSession;

use async_channel::{Receiver, Sender};
use chrono::{Local, NaiveDateTime};
use command_corrections::rules::{Rule, RuleId as CommandCorrectionsRuleId};
use command_corrections::{correct_command, Command, Correction, HistoryItem, SessionMetadata};
use enclose::enclose;
use instant::Instant;
use itertools::Itertools;
use lazy_static::lazy_static;
use markdown_parser::FormattedTextFragment;
use parking_lot::FairMutex;
use pathfinder_color::ColorU;
use regex::Regex;
use serde::Serialize;
use std::any::Any;
use std::borrow::Cow;
use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::hash::Hash;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::str::FromStr;
use std::sync::mpsc::SyncSender;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;
use vec1::vec1;
use warp_core::context_flag::ContextFlag;
use warp_core::user_preferences::GetUserPreferences as _;
#[cfg(feature = "local_fs")]
use warp_util::path::LineAndColumnArg;
use warp_util::path::ShellFamily;
use warpui::clipboard::ClipboardContent;
use warpui::elements::new_scrollable::{
    AxisConfiguration, ClippedAxisConfiguration, DualAxisConfig, NewScrollableElement,
    ScrollableAppearance, SingleAxisConfig,
};
use warpui::elements::{
    get_rich_content_position_id, ChildAnchor, ClippedScrollStateHandle, Container,
    CrossAxisAlignment, DispatchEventResult, DropTarget, DropTargetData, Empty, EventHandler, Flex,
    NewScrollable, OffsetPositioning, ParentAnchor, ParentElement, ParentOffsetBounds,
    PositionedElementAnchor, PositionedElementOffsetBounds, Radius, ScrollableElement,
    ScrollbarWidth, Shrinkable, Text,
};
use warpui::event::ModifiersState;
use warpui::keymap::Keystroke;
use warpui::notification::{NotificationSendError, RequestPermissionsOutcome, UserNotification};
use warpui::platform::{Cursor, OperatingSystem};
use warpui::r#async::Timer;
use warpui::windowing::WindowManager;

use warpui::assets::asset_cache::{AssetCache, AssetCacheEvent};
use warpui::image_cache::ImageType;
use warpui::units::{IntoLines, IntoPixels, Lines, Pixels};
use warpui::{
    accessibility::{AccessibilityContent, ActionAccessibilityContent, WarpA11yRole},
    elements::SavePosition,
    elements::{
        Align, Clipped, ConstrainedBox, CornerRadius, Fill, Hoverable, Icon, MouseStateHandle,
        Rect, ScrollStateHandle, Scrollable,
    },
    fonts::{Cache as FontCache, FamilyId},
    ui_components::components::UiComponent,
    AccessibilityData, AppContext, BlurContext, Element, Entity, FocusContext, ModelHandle,
    TypedActionView, UpdateView, View, ViewContext, WeakViewHandle,
};
use warpui::{
    elements::Stack,
    end_trace_after_next,
    geometry::vector::{vec2f, Vector2F},
    record_trace_event, WindowId,
};

use warpui::{windowing, CursorInfo, EntityId, EventContext, ModelAsRef, SingletonEntity, Tracked};

use crate::appearance::{Appearance, AppearanceEvent};
use crate::banner::{
    Banner, BannerAction, BannerEvent, BannerState, BannerTextButton, BannerTextContent,
    DismissalType,
};
use crate::debounce::debounce;
use crate::editor::{AutosuggestionType, EditorAction};
use crate::features::FeatureFlag;
use crate::pane_group::SplitPaneState;
use crate::pane_group::{CodeReviewPanelArg, PaneConfiguration, PaneEvent, PaneGroupAction};
use crate::server::telemetry::{
    CommandCorrectionAcceptedType, CommandCorrectionEvent, NotificationsTurnedOnSource,
    TelemetryEvent,
};
use crate::server::telemetry::{
    LinkOpenMethod, NotificationAgentVariant, PaletteSource, SecretInteraction, SlowBootstrapInfo,
    ToggleBlockFilterSource,
};
use crate::session_management::{CommandContext, SessionNavigationPromptElements};
use crate::terminal::alt_screen::alt_screen_element::AltScreenElement;
use crate::terminal::block_list_element::{
    render_hoverable_block_button, BlockListElement, BlockListMouseStates, BlockSelectAction,
    BlockTextSelectAction, SnackbarHeaderState, ToolbeltButtonTooltip,
};
use crate::terminal::block_list_viewport::AutoscrollBehavior;
use crate::terminal::block_list_viewport::{InputMode, ScrollPosition, ViewportState};
use crate::terminal::bootstrap::init_subshell_command;
use crate::terminal::event::TerminalMode;
use crate::terminal::event::UserBlockCompleted;
use crate::terminal::find::{BlockGridMatch, BlockListMatch, TerminalFindModel};
use crate::terminal::input::{InputState, MenuPositioning, MenuPositioningProvider};
use crate::terminal::model::block::Block;
use crate::terminal::model::block::BlockMetadata;
use crate::terminal::model::blocks::BlockList;
use crate::terminal::model::blocks::Gap;
use crate::terminal::model::escape_sequences::{self, EscCodes, ToEscapeSequence, C1};
use crate::terminal::model::grid::grid_handler::{FragmentBoundary, TermMode};
use crate::terminal::model::index::{Point, Side};
use crate::terminal::model::mouse::MouseState;
use crate::terminal::model::selection::{SelectAction, SelectionDirection};
use crate::terminal::model::session::{BootstrapSessionType, Sessions, SessionsEvent};
use crate::terminal::model::terminal_model::{BlockIndex, TerminalInputState};
use crate::terminal::model::terminal_model::{
    BlockSelectionCardinality, SelectedBlocks, WithinModel,
};
use crate::terminal::model::{
    ansi::{ClearMode, Handler},
    blocks::BlockListPoint,
};
use crate::terminal::view::inline_banner::{
    AliasExpansionBannerState, NotificationsDiscoveryBannerState, NotificationsErrorBannerState,
};
use crate::terminal::view::ssh_file_upload::FileUploadId;
use crate::terminal::waterfall_gap_element::WaterfallGapElement;
use crate::terminal::ShellHost;
use crate::terminal::{
    block_list_element::BlockHoverAction,
    // find::{Event as FindEvent, Find, FindDirection},
    input::{Event as InputEvent, Input, INPUT_A11Y_HELPER_KEY, INPUT_A11Y_LABEL_KEY},
    model::block::SerializedBlock,
    shell::ShellType,
    terminal_size_element::TerminalSizeElement,
    TerminalModel,
};
use crate::view_components::find::{Event as FindEvent, Find, FindDirection, FindWithinBlockState};
use settings::{Setting, ToggleableSetting};
use warp_core::semantic_selection::SemanticSelection;
use warpui::text::SelectionType;

use crate::menu::{Event as MenuEvent, Menu, MenuItem, MenuItemFields};
use crate::server::telemetry::{BlockLatencyInfo, BootstrappingInfo};
use crate::terminal::{block_list_element::BlockListMenuSource, prompt};
use crate::terminal::{color, History, SizeInfo};
use crate::terminal::{color::List, model::block::LONG_RUNNING_BOTTOM_PADDING_LINES};
use crate::terminal::{event::AfterBlockCompletedEvent, event::BlockLatencyData, event::BlockType};
use crate::throttle::throttle;
use crate::util::color::darken;
use crate::{send_telemetry_from_ctx, send_telemetry_on_executor, send_telemetry_sync_from_ctx};

use self::link_detection::HighlightedLinkOption;
use super::available_shells::AvailableShell;
use super::block_list_viewport::FindMatchScrollLocation;
use super::event::SshLoginStatus;
use super::find::FindOptions;
use super::model::ansi::{SystemDetails, WarpificationUnavailableReason};
use super::model::block::{BlockSection, LONG_RUNNING_COMMAND_DURATION_MS};
use super::model::completions::ShellCompletion;
use super::model::rich_content::RichContentType;
use super::model::secrets::RichContentSecretTooltipInfo;
use super::model::selection::ExpandedSelectionRange;
use super::model::session::SessionBootstrappedEvent;
use super::settings::AltScreenPaddingMode;
use super::ssh::error::{SshErrorBlock, SshErrorBlockEvent, SSH_ERROR_BLOCK_VISIBLE_KEY};
use super::ssh::install_tmux::{
    install_root_tmux_script, install_tmux_script, SshInstallTmuxBlock, SshInstallTmuxBlockEvent,
    SshKeyEvent, TmuxInstallMethod,
};
use super::ssh::root_access::RootAccess;
use super::ssh::ssh_detection::evaluate_warpify_ssh_host;
use super::ssh::util::{
    convert_script_to_one_line, parse_interactive_ssh_command, InteractiveSshCommand,
    SshWarpifyCommand,
};
use super::ssh::warpify::{
    begin_warpify_ssh_session_command, warpify_ssh_session_command, SshWarpifyBlock,
    SshWarpifyBlockEvent,
};
use super::ssh::SSH_WARPIFY_TIMEOUT_DURATION;
use super::warpify::success_block::{WarpifySuccessBlock, WarpifySuccessBlockEvent};
use super::warpify::trigger_state::{SshBlockState, WarpifyState};
use super::warpify::WarpificationSource;
use super::GridType;
use crate::antivirus::AntivirusInfo;
use crate::terminal::links::should_directly_open_link;
use crate::terminal::model_events::{AnsiHandlerEvent, ModelEvent, ModelEventDispatcher};
use action::RememberForWarpification;
use block_banner::{render_warpification_banner, WarpificationMode, WarpifyBannerState};
use bookmarks::render_floating_block_snapshot;
use command_corrections::rules::generic::history::History as CommandCorrectionsHistoryRule;
use init::{INPUT_BOX_VISIBLE_KEY, TOGGLE_BLOCK_FILTER_KEYBINDING};
use inline_banner::{
    render_alias_expansion_banner, render_inline_notifications_discovery_banner,
    render_inline_notifications_error_banner, render_inline_ssh_wrapper_banner,
    render_open_in_warp_banner, render_shell_process_terminated_banner, AliasExpansionBanner,
    AliasExpansionBannerAction, OpenInWarpBannerState, SSHBannerAction, SSHBannerState,
};
use warp_core::command::ExitCode;

lazy_static! {
    // A set of commands that perform minimal work that we use as a baseline to measure the latency of blocks.
    // Note that while the empty command doesn't invoke pre-exec, it still does get a newline from
    // the shell, and runs precmd.
    static ref BASELINE_COMMANDS: HashSet<&'static str> = HashSet::from(["", "pwd", "whoami", "cd"]);

    // A regex to detect a class of error strings indicating the ControlMaster connection is
    // broken.
    pub static ref CONTROL_MASTER_ERROR_REGEX: regex::Regex =
        regex::Regex::new(r"(?m)^channel (\d)+: open failed:")
        .expect("The regex should compile");

    /// A regex to detect Unix- or Windows-style line feeds in text.
    pub static ref LINEFEED_REGEX: Regex = Regex::new("\r?\n").expect("should not fail to compile regex");

    /// Show the jump to bottom of block button if more than this height of the block is in view.
    static ref JUMP_TO_BOTTOM_OVERHANG_THRESHOLD_PX: Pixels = (70.).into_pixels();

    static ref JUMP_TO_BOTTOM_OF_BLOCK_ICON_SIZE_PX: Pixels = (20.).into_pixels();
    static ref JUMP_TO_BOTTOM_OF_BLOCK_BUTTON_PADDING_PX: Pixels = (4.).into_pixels();
    static ref JUMP_TO_BOTTOM_OF_BLOCK_CORNER_RADIUS_PX: Pixels = (4.).into_pixels();
    static ref JUMP_TO_BOTTOM_OF_BLOCK_TOOLTIP_OFFSET_Y_PX: Pixels = (-5.).into_pixels();


    static ref SUBSHELL_BANNER_DELAY_DURATION: Duration = if cfg!(feature = "integration_tests") {
        Duration::from_secs(0)
    } else {
        Duration::from_secs(1)
    };

    /// The delay between receiving the RC file snippet for subshell bootstrap and writing the
    /// subshell InitShell command to the PTY.
    ///
    /// This is necessary because some subshells may execute initialization commands (for example,
    /// `poetry shell` executes a command that sources the project's python virtualenv), and we
    /// want to submit the InitShell command _after_ those commands have finished execution.
    ///
    /// This is purely a heuristic and may be subject to change based on user reports.
    static ref TRIGGER_RC_FILE_SUBSHELL_BOOTSTRAP_DELAY: Duration = Duration::from_millis(100);

    static ref DEFAULT_IGNORED_RULES_FOR_COMMAND_CORRECTIONS: [CommandCorrectionsRuleId; 1] = [
        CommandCorrectionsHistoryRule.id()
    ];

    /// A list of alt-screen apps that are known to cause problems when resizing
    /// during initialization.
    ///
    /// See [`TerminalView::resize_alt_screen_redundantly`] for more details.
    static ref ALT_SCREEN_APPS_WITH_RESIZE_PROBLEMS: HashSet<&'static str> = HashSet::from(["emacs"]);

    /// A list of alt-screen apps that should never use custom-padding in the alt-screen
    /// and should instead match blocklist padding.
    ///
    /// See [`TerminalView::resize_alt_screen_redundantly`] for more details.
    static ref ALT_SCREEN_APPS_THAT_MUST_MATCH_BLOCKLIST_PADDING: HashSet<&'static str> = HashSet::from(["k9s", "lazygit"]);
}

pub const AI_CONTROL_PANEL_MARGIN: f32 = 10.;

pub const OVERFLOW_BUTTON_OFFSET_X: f32 = -3.;
pub const MAX_WAKEUPS_PER_SECOND: u64 = 60;
pub const WAKEUP_THROTTLE_PERIOD: Duration =
    Duration::from_micros(1000 * 1000 / MAX_WAKEUPS_PER_SECOND);

pub const EXECUTE_PENDING_COMMAND_DELAY: Duration = Duration::from_millis(100);

pub const WARP_PROMPT_HEIGHT_LINES: f32 = 0.9;

const SCROLLBAR_WIDTH: ScrollbarWidth = ScrollbarWidth::Auto;

/// Width of the bookmark indicator
const BOOKMARK_INDICATOR_WIDTH: f32 = 15.;
/// Offset from the right for the bookmark preview
const BOOKMARK_PREVIEW_OFFSET: f32 = 20.;
/// Minimum gap between two bookmark indicators
const BOOKMARK_MIN_GAP: f32 = 4.;
/// Height of a bookmark indicator
const BOOKMARK_INDICATOR_HEIGHT: f32 = 4.;

const BRACKETED_PASTE_PREFIX: &str = "\x1b[200~";
const BRACKETED_PASTE_SUFFIX: &str = "\x1b[201~";

/// Duration before we consider a session to have failed bootstrapping.
const BOOTSTRAP_FAILED_DURATION: Duration = Duration::from_secs(7);
const KNOWN_ISSUES_URL: &str = "";

/// Link to supported custom prompts.
const PROMPT_COMPATIBILITY_URL: &str = "";

/// Link to troubleshooting steps for ControlMaster errors.
const CONTROLMASTER_ISSUES_URL: &str = "";

/// Link to instructions on how to update p10k.
const P10K_UPDATE_INSTRUCTIONS_URL: &str =
    "https://github.com/romkatv/powerlevel10k#how-do-i-update-powerlevel10k";

const CONTEXT_MENU_WIDTH: f32 = 280.;

/// The minimum amount of mouse-drag to consider a selection to
/// be a text-selection as opposed to mouse-drag noise.
/// Roughly determined by trial-and-error.
const MIN_DELTA_FOR_TEXT_SELECTION: f32 = 0.5;

/// Notifications-specific info
/// TODO (suraj): add documentation for notifications in gitbook
const NOTIFICATIONS_LEARN_MORE_URL: &str = "";
pub const NOTIFICATIONS_TROUBLESHOOT_URL: &str = "";

const DEBOUNCE_PERIOD: Duration = Duration::from_millis(40);

/// Key used in user defaults to save whether the user has seen the banner.
pub const ALIAS_EXPANSION_BANNER_SEEN_KEY: &str = "AliasExpansionBannerSeen";

/// Delay between receiving preexec hook for a command we want to auto-warpify
/// and triggering the warpification (subshell bootstrapping).
/// Reached this number after experimenting with different values to find a reliable delay.
const AUTO_WARPIFY_DELAY: u64 = 1000;

/// Binding names to be customized if the user indicates they prefer
/// Emacs-style keybindings instead of IDE-style keybindings.
/// These are specific to non-MacOS desktop platforms.
const SELECT_ALL_BINDING_NAME: &str = "editor_view:select_all";
const MOVE_LINE_START_BINDING_NAME: &str = "editor_view:move_to_line_start";
const MOVE_LINE_END_BINDING_NAME: &str = "editor_view:move_to_line_end";

pub const DEFAULT_ASK_AI_AUTOSUGGESTION_TEXT: &str = "What happened here?";

pub const LONG_RUNNING_AGENT_REQUESTED_COMMAND_CONTEXT_KEY: &str = "LongRunningRequestedCommand";
pub const LONG_RUNNING_AGENT_REQUESTED_COMMAND_USER_TOOK_OVER_CONTEXT_KEY: &str =
    "LongRunningRequestedUserTookOverCommand";

/// We only auto open the code review pane if the pane it's getting opened from has a certain width
const MINIMUM_WIDTH_TO_AUTO_OPEN_PANE: f32 = 600.0;

lazy_static! {
    static ref CTRL_SHIFT_A_KEYSTROKE: Keystroke = Keystroke {
        key: "A".into(),
        ctrl: true,
        shift: true,
        ..Default::default()
    };
    static ref CTRL_A_KEYSTROKE: Keystroke = Keystroke {
        key: "a".into(),
        ctrl: true,
        ..Default::default()
    };
    static ref CTRL_E_KEYSTROKE: Keystroke = Keystroke {
        key: "e".into(),
        ctrl: true,
        ..Default::default()
    };

    /// The padding between the left of the element and where the grid contents (either via the
    /// `BlockList` or the `AltScreen`) should be rendered.
    pub static ref PADDING_LEFT: f32 = if FeatureFlag::LessHorizontalTerminalPadding.is_enabled() {
        16.
    } else {
        20.
    };
}

#[derive(Default)]
pub struct ControlMasterErrorBannerState {
    /// Whether or not the control master error banner is currently visible to
    /// the user.
    pub is_open: bool,
    /// The session ID where the error occurred.  This is used to avoid making
    /// additional requests to check for control master errors if we've already
    /// showed the user the banner for this particular session.
    pub associated_session_id: Option<SessionId>,
}

/// Closed => No need for an error banner
/// Triggered => The banner is not open, but should be
/// Open => The banner error is currently open
#[derive(Default)]
pub enum NotificationsErrorBannerType {
    #[default]
    Closed,
    Triggered,
    Open {
        state: NotificationsErrorBannerState,
    },
}

#[derive(Default)]
/// Describes the current state of the notifications error banner
pub struct NotificationsErrorBanner {
    /// The error details
    pub error: Option<NotificationSendError>,
    /// The current state of the error banner (is it open or not)
    pub banner_type: NotificationsErrorBannerType,
}

#[derive(Debug, Clone)]
pub struct BlockNotification {
    pub title: String,
    pub body: String,
}

/// The reason for sending/discovering the notification
#[derive(Copy, Clone, Debug, Serialize)]
pub enum NotificationsTrigger {
    LongRunningCommand(bool /* command_succeeded */, Duration),
    AgentTaskCompleted(bool /* task_succeeded */),
    NeedsAttention,
    /// TODO: Remove this once desktop notifs are unflagged.
    PasswordPrompt,
}

impl NotificationsTrigger {
    pub fn discovery_banner_copy(&self) -> &'static str {
        match self {
            NotificationsTrigger::LongRunningCommand(..) => {
                "Zap can notify you when long-running commands finish."
            }
            NotificationsTrigger::AgentTaskCompleted(..) => {
                "Zap can notify you when an agent finishes responding."
            }
            NotificationsTrigger::NeedsAttention => {
                "Zap can notify you when a command or agent needs your attention."
            }
            NotificationsTrigger::PasswordPrompt => {
                "Zap can notify you when you're prompted to enter a password."
            }
        }
    }

    /// Notifications have the following format
    /// - title: "'{start_of_command}...' {trigger_specific_details}"
    /// - body: "{additional_context} ...{end_of_output}"
    ///
    /// For the command, we show the prefix (if not the whole command) since the user
    /// will likely be able to identify the command more easily by its prefix
    /// e.g. 'ssh user@...' vs '...nux.a.b.com'
    ///
    /// For the output, we show the suffix (if not the whole output) since
    /// the end of the output is what the user likely missed when the terminal
    /// wasn't focused.
    ///
    /// Note: we trim the ends of commands and outputs to remove whitespace
    /// which cause unpleasing gaps in the MacOS notifications.
    pub fn create_notification_content(
        &self,
        command: String,
        output: String,
    ) -> BlockNotification {
        use NotificationsTrigger::*;

        let (title_suffix, body_prefix) = match self {
            LongRunningCommand(command_succeeded, block_duration) => {
                let status = if *command_succeeded {
                    "finished"
                } else {
                    "failed"
                };

                let duration_seconds = block_duration.as_secs_f32();
                let duration_seconds = if duration_seconds >= 1. {
                    format!("{}", duration_seconds.round() as usize)
                } else {
                    format!("{duration_seconds:.1}")
                };

                (
                    format!(" {status} after {duration_seconds}s"),
                    "Latest output: ".to_string(),
                )
            }
            AgentTaskCompleted(command_succeeded) => {
                if *command_succeeded {
                    (" finished".to_string(), "Latest output: ".to_string())
                } else {
                    (" failed".to_string(), "Error: ".to_string())
                }
            }
            NotificationsTrigger::NeedsAttention => (" blocked".to_string(), "".to_string()),
            PasswordPrompt => (
                " is waiting for a password".to_string(),
                "Latest output: ".to_string(),
            ),
        };

        // Get rid of newlines in the command and output because it causes the
        // content of the MacOS notification to appear cutoff or janky.
        let command = command.replace('\n', "\\n");
        let output = output.replace('\n', " ");

        // TITLE

        // Trim off any whitespace from the beginning of the command
        let base_command = command.trim_start();
        let base_command_char_len = base_command.chars().count();

        // Reduce the max character count of the command by 2 for the surrounding quotes
        let title_prefix_max_char_length =
            UserNotification::MAX_TITLE_LENGTH - title_suffix.chars().count() - 2;

        let title_prefix = if title_prefix_max_char_length >= base_command_char_len {
            // The command fits entirely within the title so we can use it as is
            format!("'{}'", base_command.trim_end())
        } else {
            // Otherwise, the command doesn't fit and we need to take the first
            // few characters (minus 3 for the ellipsis) to show
            let end = base_command
                .chars()
                .take(title_prefix_max_char_length - 3)
                .map(|c| c.len_utf8())
                .sum();
            format!("'{}...'", base_command[..end].trim_end())
        };

        // BODY

        // Trim any whitespace off the end of the output
        let base_output = output.trim_end();
        let base_output_char_len = base_output.chars().count();

        let body_suffix_max_char_length =
            UserNotification::MAX_BODY_LENGTH - body_prefix.chars().count();

        let body_suffix = if body_suffix_max_char_length >= base_output_char_len {
            // The output fits entirely within the body so we can use it as is
            base_output.trim_start().to_string()
        } else {
            // Otherwise, the output doesn't fit and we need to take the last
            // few characters (minus 3 for the ellipsis) to show
            let start: usize = base_output.len()
                - base_output
                    .chars()
                    .rev()
                    .take(body_suffix_max_char_length - 3)
                    .map(|c| c.len_utf8())
                    .sum::<usize>();
            format!("...{}", base_output[start..].trim_start())
        };

        BlockNotification {
            title: format!("{title_prefix}{title_suffix}"),
            body: format!("{body_prefix}{body_suffix}"),
        }
    }
}

/// Closed => There is no need for a notifications discovery banner right now
/// Triggered => There is some reason to show the discovery banner, but it's not open yet.
///              For example, the discovery banner for password notifications won't be open
///              till the block completes, but the trigger is non-None
/// Open => The discovery banner is currently open
#[derive(Default)]
pub enum NotificationsDiscoveryBanner {
    #[default]
    Unset,
    Closed,
    Triggered(NotificationsTrigger),
    Open {
        trigger: NotificationsTrigger,
        // Track the request outcome to determine messaging in the banner.
        // None means that the request was not yet responded to.
        request_outcome: Option<RequestPermissionsOutcome>,
        state: NotificationsDiscoveryBannerState,
    },
}

struct ShellProcessTerminatedBanner {
    banner_id: InlineBannerId,
    was_premature_termination: bool,
}

/// A unique identifier for an inline banner.
pub type InlineBannerId = usize;

/// Type of inline banner - determines behavior like visibility in agent view.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum InlineBannerType {
    NotificationsDiscovery,
    NotificationsError,
    Ssh,
    PromptSuggestions,
    AliasExpansion,
    ShellProcessTerminated,
    OpenInWarp,
}

impl InlineBannerType {
    /// Returns whether this banner type should be visible when agent view is active.
    /// Exhaustive match ensures new banner types must define their visibility.
    pub fn is_visible_in_agent_view(&self) -> bool {
        match self {
            // Agent-related banners: visible in agent view
            Self::PromptSuggestions => true,
            // Terminal-context banners: hidden in agent view
            Self::NotificationsDiscovery
            | Self::NotificationsError
            | Self::Ssh
            | Self::AliasExpansion
            | Self::ShellProcessTerminated
            | Self::OpenInWarp => false,
        }
    }
}

/// An inline banner with its unique ID and type metadata.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct InlineBannerItem {
    pub id: InlineBannerId,
    pub banner_type: InlineBannerType,
}

impl InlineBannerItem {
    pub fn new(id: InlineBannerId, banner_type: InlineBannerType) -> Self {
        Self { id, banner_type }
    }
}

/// A unique identifier for a subshell separator.
pub type SeparatorId = usize;

#[derive(Default)]
struct InlineBannersState {
    /// The ID for the next inline banner to be created.
    next_banner_id: InlineBannerId,

    /// State for the different notification banners.
    notifications_discovery_banner: NotificationsDiscoveryBanner,
    notifications_error_banner: NotificationsErrorBanner,

    /// A mapping from banner ID to state information for all SSH banners in
    /// this view.
    ssh_banners: HashMap<InlineBannerId, SSHBannerState>,

    alias_expansion_banner: AliasExpansionBanner,

    /// Information for a banner which notifies the user that the
    /// shell process has terminated, or None if there is no
    /// banner to display.
    shell_process_terminated_banner: Option<ShellProcessTerminatedBanner>,

    open_in_warp_banner: Option<OpenInWarpBannerState>,
}

impl InlineBannersState {
    /// Returns the ID to assign to the next inline banner.
    fn next_banner_id(&mut self) -> InlineBannerId {
        let next_id = self.next_banner_id;
        self.next_banner_id += 1;
        next_id
    }

    /// Returns the ID of the last inline banner inserted.
    #[allow(dead_code)]
    fn last_banner_id(&self) -> Option<InlineBannerId> {
        #[allow(clippy::unnecessary_lazy_evaluations)]
        (self.next_banner_id > 0).then(|| self.next_banner_id - 1)
    }
}

/// Helper struct for creating SizeUpdates.
#[derive(Debug)]
struct SizeUpdateBuilder {
    /// The reason for the size update.
    update_reason: SizeUpdateReason,

    /// The last size info prior to the update.
    last_size: SizeInfo,

    /// The new pane size in pixels.
    new_pane_size_px: Vector2F,
}

impl SizeUpdateBuilder {
    fn for_refresh(last_size: SizeInfo) -> Self {
        // Refreshing doesn't actually change pane size or content element size.
        Self {
            update_reason: SizeUpdateReason::Refresh,
            last_size,
            new_pane_size_px: last_size.pane_size_px(),
        }
    }

    fn after_layout(last_size: SizeInfo, new_pane_size_px: Vector2F) -> Self {
        Self {
            update_reason: SizeUpdateReason::AfterLayout,
            last_size,
            new_pane_size_px,
        }
    }

    fn build(self, view: &TerminalView, ctx: &ViewContext<TerminalView>) -> SizeUpdate {
        let appearance = view.appearance(ctx);
        let input_mode = *InputModeSettings::as_ref(ctx).input_mode.value();
        let model = view.model.lock();

        let new_size = create_size_info(
            self.new_pane_size_px,
            &model,
            view.sessions.as_ref(ctx),
            ctx.font_cache(),
            appearance.monospace_font_family(),
            appearance.monospace_font_size(),
            appearance.line_height_ratio(),
            ctx,
        );

        // Adjust the gap size to maintain the model invariant that the height of the
        // gap + all block_heights after the gap equals the height of the current
        // space in which to render the blocklist.  Note that we also need to run this
        // same logic when the input mode switches to Waterfall.
        let viewport = view.viewport_state(model.block_list(), input_mode, ctx);
        let new_gap_height = match (input_mode, model.block_list().active_gap()) {
            (InputMode::Waterfall, Some(gap)) => {
                let block_list_height_without_gap =
                    model.block_list().block_heights().summary().height - gap.height();
                let max_scroll_top = viewport.max_scroll_top_in_lines();
                let input_id = view.input.as_ref(ctx).save_position_id();
                let mut input_height =
                    element_size_at_last_frame(input_id.as_str(), ctx.window_id(), ctx)
                        .map_or(0., |r| r.y())
                        .into_pixels()
                        .to_lines(new_size.cell_height_px());

                // Here there be dragons!!!
                //
                // When the inline menu is open in waterfall mode, we apply a paint-time
                // translation of the blocklist element to simulate the blocklist 'sliding'
                // upwards, which allows the inline menu to be rendered beneath the blocklist,
                // but preserves the input's vertical position.
                //
                // The fact that this is paint-time is important - it minimizes the surface area of
                // logic that needs to even be aware of the inline menu visibility.
                //
                // However, it also means that the blocklist datamodel (heights in the sumtree)
                // needs to be totally decoupled from inline menu visibility. This is the one place
                // where the rendered positioning/size of the input element (which includes the
                // inline menu) can actually affect sumtree heights -- when we recompute the 'gap'
                // size in waterfall mode, which depends on the rendered input element size.
                //
                // Thus, when there is a gap and the inline menu is open, the gap should not
                // account for the inline menu being open - it should remain the same size, and
                // we explicitly subtract the height of the inline menu from the height of the input
                // we use to determine the new gap height.
                input_height -= view
                    .inline_menu_positioner
                    .as_ref(ctx)
                    .blocklist_top_inset_when_in_waterfall_mode(ctx)
                    .unwrap_or_default()
                    .to_lines(new_size.cell_height_px());

                let new_height = max_scroll_top
                    + new_size
                        .pane_height_px()
                        .to_lines(new_size.cell_height_px())
                    - block_list_height_without_gap
                    - input_height;
                (!heights_approx_eq(new_height, gap.height())).then_some(new_height)
            }
            (_, _) => None,
        };

        SizeUpdate {
            update_reason: self.update_reason,
            last_size: self.last_size,
            new_size,
            new_gap_height,
        }
    }
}

struct FindLinkArg {
    position: WithinModel<Point>,
    from_editor: TerminalEditor,
}

#[derive(Debug, Clone, Copy)]
pub enum TerminalEditor {
    Yes,
    No,
}

/// Different modes for how we consider a block to be "visible"
#[derive(Debug, Clone, Copy)]
pub enum BlockVisibilityMode {
    /// A block is visible if its top is on screen
    TopOfBlockVisible,

    /// A block is visible if its bottom is on screen
    BottomOfBlockVisible,
}

#[derive(Clone)]
pub enum ContextMenuAction {
    InsertSelectedText,
    CopySelectedText,
    CopyUrl {
        url_content: String,
    },
    CopyBlocks,
    CopyBlockCommands,
    CopyBlockOutputs,
    CopyBlockFilteredOutputs,
    FindWithinBlock,
    ToggleBookmark,
    ScrollToBottomOfBlock,
    ScrollToTopOfBlock,
    CopyPrompt {
        position: PromptPosition,
        part: PromptPart,
    },
    CopyRprompt,
    EditPrompt,
}

#[derive(Clone)]
pub enum InputContextMenuAction {
    CutSelectedText,
    CopySelectedText,
    SelectAll,
    Paste,
    ShowCommandSearch,
    ToggleInputHintText,
}

// Manually implementing Debug to avoid leaking sensitive information in logs
impl fmt::Debug for ContextMenuAction {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        use ContextMenuAction::*;

        match self {
            InsertSelectedText => f.write_str("InsertSelectedText"),
            CopySelectedText => f.write_str("CopySelectedText"),
            CopyBlocks => f.write_str("CopyBlocks"),
            CopyBlockCommands => f.write_str("CopyBlockCommands"),
            CopyBlockOutputs => f.write_str("CopyBlockOutputs"),
            FindWithinBlock => f.write_str("FindWithinBlock"),
            ScrollToBottomOfBlock => f.write_str("ScrollToBottomOfBlock"),
            ScrollToTopOfBlock => f.write_str("ScrollToTopOfBlock"),
            ToggleBookmark => f.write_str("BookmarkBlock"),
            CopyPrompt { position, part } => {
                write!(f, "CopyPrompt {{ position: {position:?}, part: {part:?} }}")
            }
            CopyRprompt => f.write_str("CopyRprompt"),
            // CopyUrl's debug output is limited, since the URLs come from command output
            CopyUrl { .. } => f.write_str("CopyUrl"),
            EditPrompt => f.write_str("EditPrompt"),
            CopyBlockFilteredOutputs => f.write_str("CopyBlockFilteredOutput"),
        }
    }
}

// Manually implementing Debug to avoid leaking sensitive information in logs
impl fmt::Debug for InputContextMenuAction {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        use InputContextMenuAction::*;

        match self {
            CutSelectedText => f.write_str("CutSelectedText"),
            CopySelectedText => f.write_str("CopySelectedText"),
            SelectAll => f.write_str("SelectAll"),
            Paste => f.write_str("Paste"),
            ShowCommandSearch => f.write_str("CommandSearch"),
            ToggleInputHintText => f.write_str("ToggleInputHintText"),
        }
    }
}

#[derive(Debug, Copy, Clone)]
pub enum PromptPosition {
    Block(BlockIndex),
    Input,
}

impl PromptPosition {
    fn block<'a>(&self, model: &'a TerminalModel) -> Option<&'a Block> {
        match self {
            PromptPosition::Block(block_index) => model.block_list().block_at(*block_index),
            PromptPosition::Input => Some(model.block_list().active_block()),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub enum PromptPart {
    EntirePrompt,
    CondaContext,
    Pwd,
    GitBranch,
    VirtualEnv,
    ContextChip(ContextChipKind),
}

/// Arg for calculating the next bookmark position.
struct IndicatorPositionArg {
    remaining_indicator_count: usize,
    /// Previous rendered indicator top.
    previous_indicator_top: Pixels,
}

impl IndicatorPositionArg {
    fn next_indicator_top(
        &mut self,
        block_start: Lines,
        total_block_height: Lines,
        content_height: Pixels,
    ) -> Pixels {
        self.remaining_indicator_count -= 1;

        // Total height an indicator will take (its height + minimum gap between indicators).
        let indicator_height = BOOKMARK_INDICATOR_HEIGHT + BOOKMARK_MIN_GAP;
        let mut top = (content_height * (block_start / total_block_height).as_f64().into_pixels())
            .max(self.previous_indicator_top + indicator_height.into_pixels());

        let remaining_space = content_height - (top + indicator_height.into_pixels());
        let remaining_indicator_required_space =
            (self.remaining_indicator_count as f32 * indicator_height).into_pixels();

        // Only move the indicator up if there is not enough space for the remaining
        // indicators AND the new position won't cause the indicators' ordering to change
        // or result in a negative top.
        if remaining_space < remaining_indicator_required_space
            && content_height - remaining_indicator_required_space > self.previous_indicator_top
        {
            top = content_height - remaining_indicator_required_space;
        }

        self.previous_indicator_top = top;
        top
    }
}

#[derive(Clone)]
pub struct ExecuteAIRequestedCommandEvent {
    pub command: String,
    pub shell_type: ShellType,
}

#[derive(Clone)]
pub struct ExecuteCommandEvent {
    pub command: String,
    pub session_id: SessionId,

    /// `true` if the executed command should be added to session history.
    pub should_add_command_to_history: bool,

    pub source: CommandExecutionSource,
}

/// Actions that can be taken on a passive code diff via the input editor.
#[derive(Clone, Debug)]
pub enum CodeDiffAction {
    Accept,
    Reject,
    Edit,
    ScrollToExpand,
}

pub enum Event {
    AppStateChanged,
    Escape,
    Exited,
    BlockListCleared,
    SendNotification(BlockNotification),
    BlockCompleted {
        block: Arc<SerializedBlock>,
        is_local: bool,
    },
    Pane(PaneEvent),
    OpenSettings(SettingsSection),
    /// Event propagates terminal inputs up to the workspace,
    /// to be processed on the way back down through the view hierarchy.
    SyncInput(SyncEvent),
    /// Event used to propagate a state change for one of the terminal views
    /// inside this pane group.
    TerminalViewStateChanged,
    ShowCommandSearch(CommandSearchOptions),
    OpenPromptEditor,
    CtrlD,
    ShutdownPty,
    // TODO: break this event down into higher-level events that hide the
    // `bytes` detail from the view.
    WriteBytesToPty {
        bytes: Cow<'static, [u8]>,
    },
    Resize {
        size_update: SizeUpdate,
    },
    ExecuteCommand(ExecuteCommandEvent),
    BlockStarted {
        is_for_in_band_command: bool,
    },
    /// Tell the pane group to open a file within Zap.
    OpenFileInWarp {
        path: PathBuf,
        /// The session that the file belongs to.
        session: Arc<Session>,
    },
    #[cfg(feature = "local_fs")]
    OpenCodeInWarp {
        source: CodeSource,
        layout: EditorLayout,
    },
    #[cfg(feature = "local_fs")]
    PreviewCodeInWarp {
        source: CodeSource,
    },
    OpenCodeReviewPane(CodeReviewPanelArg),
    ToggleCodeReviewPane(CodeReviewPanelArg),
    InsertCodeReviewComments {
        repo_path: PathBuf,
        comments: Vec<PendingImportedReviewComment>,
        diff_mode: DiffMode,
        open_code_review: Option<CodeReviewPanelArg>,
    },
    OpenCodeReviewPaneAndScrollToComment {
        open_code_review: CodeReviewPanelArg,
        comment: AttachedReviewComment,
        diff_mode: DiffMode,
    },
    ImportAllCodeReviewComments {
        open_code_review: CodeReviewPanelArg,
        comments: Vec<AttachedReviewComment>,
        diff_mode: DiffMode,
    },
    CloseRequested,
    /// Used to focus and bring this session to the foreground.
    FocusSession,
    SelectedBlocksChanged,
    SelectedTextChanged,
    /// Emitted when a pending command (e.g. tab config setup commands) has
    /// been submitted and its block has completed.
    PendingCommandCompleted,
    SessionBootstrapped,
    ShellSpawned(ShellType),

    /// This terminal pane has initiated a file upload to a remote host.
    CopyFileToRemote {
        command: String,
        upload_id: FileUploadId,
    },
    /// This terminal pane is taking care of a file upload to a remote host
    /// and requires a password.
    FileUploadPasswordPending,
    /// This terminal pane was taking care of a file upload to a remote host
    /// and just finished a block.
    FileUploadFinished(ExitCode),
    /// Open the terminal pane that is taking care of a file upload to
    /// this pane's remote host.
    OpenFileUploadSession(FileUploadId),
    /// Terminate the session that took care of a file upload for this pane's
    /// remote host.
    TerminateFileUploadSession(FileUploadId),
    RunNativeShellCompletions {
        buffer_text: String,
        results_tx: async_channel::Sender<Vec<ShellCompletion>>,
    },
    /// Emitted when the user clicks "install" in the SSH remote-server choice block.
    RemoteServerInstallRequested {
        session_id: SessionId,
    },
    /// Emitted when the user clicks "skip" in the SSH remote-server choice block.
    RemoteServerSkipRequested {
        session_id: SessionId,
    },
    OpenThemeChooser,
    OpenFilesPalette {
        source: PaletteSource,
    },
    #[cfg(feature = "local_fs")]
    OpenFileWithTarget {
        path: PathBuf,
        target: FileTarget,
        line_col: Option<LineAndColumnArg>,
    },
    /// Zap:终端里 Ctrl/Cmd+点击远端 SSH 会话输出中的文件路径时发出。
    /// 走 buffer-sync 协议在编辑器里打开远端文件,而不是本地 `OpenFileWithTarget`。
    #[cfg(all(feature = "local_tty", feature = "local_fs"))]
    OpenRemoteFileFromTerminal {
        remote_path: crate::code::buffer_location::RemotePath,
        line_col: Option<LineAndColumnArg>,
    },
    /// Emitted when a file in the file tree is renamed.
    #[cfg(feature = "local_fs")]
    FileRenamed {
        old_path: PathBuf,
        new_path: PathBuf,
    },
    /// Emitted when a file in the file tree is deleted.
    #[cfg(feature = "local_fs")]
    FileDeleted {
        path: PathBuf,
    },
    /// Toggle the left panel to a specific view
    ToggleLeftPanel {
        target_view: LeftPanelTargetView,
        force_open: bool,
    },
    SlowBootstrap,
    #[cfg(not(target_family = "wasm"))]
    OpenPluginInstructionsPane(CLIAgent, PluginModalKind),
    ShowToast {
        message: String,
        flavor: ToastFlavor,
    },
    /// A pluggable notification triggered via OSC 9 or OSC 777 escape sequences.
    /// Used to show an in-app toast notification.
    PluggableNotification {
        title: Option<String>,
        body: String,
    },
}

#[derive(Clone, Copy, Debug)]
pub enum LeftPanelTargetView {
    FileTree,
}

#[derive(Clone)]
pub struct SyncEvent {
    /// Used to prevent updating the source of the changes.
    /// Note: `StartSyncing` and `StopSyncing` don't use `source_view_id`
    /// because they should be acted on regardless of where
    /// the event originated (e.g., a terminal view should sync itself).
    pub source_view_id: EntityId,
    pub data: SyncInputType,
}

/// Event used to propagate the keyboard events from one terminal to others.
#[derive(Clone)]
pub enum SyncInputType {
    /// Event for when the input editor's buffer contents changed.
    InputEditorContentsChanged {
        /// Note: Using Arc because to make efficient cloning of large string possible
        contents: Arc<String>,
    },
    /// Event to handle user keyboard input to
    /// the alt-screen or long-running commands/
    NonEditorTyped {
        /// Characters the user inputted
        /// Note: Using Arc because to make efficient cloning of large string possible
        chars: Arc<Vec<u8>>,
    },
    /// Event used to to run commands in all synced terminals with
    /// visible input editors.
    RanCommand,
    /// Event used to notify that this terminal should be synced but we don't
    /// need to update its input editor or write to its PTY.
    StartSyncing,
    /// Event tells us we should stop syncing this terminal.
    StopSyncing,
}

#[derive(Debug, Copy, Clone)]
pub enum ContextMenuType {
    /// Opened via right-clicking within any block or using a block's 3-dot menu.
    BlockList { menu_source: BlockListMenuSource },
    /// Opened via right-clicking anywhere on the alt-screen.
    AltScreen { position: Vector2F },
    /// Opened via right-clicking on the input prompt.
    Prompt { position: Vector2F },
    /// Opened via right-clicking on the input box.
    Input { position: Vector2F },
}

impl ContextMenuType {
    pub fn origin(&self) -> Option<Vector2F> {
        match self {
            ContextMenuType::BlockList { menu_source } => match menu_source {
                BlockListMenuSource::RegularBlockRightClick {
                    position_in_terminal_view,
                    ..
                } => Some(*position_in_terminal_view),
                BlockListMenuSource::OutsideBlockRightClick {
                    position_in_terminal_view,
                    ..
                } => Some(*position_in_terminal_view),
                // We may be able to get the point from the row/col
                BlockListMenuSource::BlockOverflowButton { .. } => None,
                BlockListMenuSource::BlockKeybinding { .. } => None,
                BlockListMenuSource::RegularTextRightClick {
                    position_in_terminal_view,
                } => Some(*position_in_terminal_view),
                BlockListMenuSource::RichContentBlockRightClick {
                    position_in_terminal_view,
                    ..
                } => Some(*position_in_terminal_view),
                BlockListMenuSource::RichContentTextRightClick { .. } => None,
            },
            ContextMenuType::AltScreen { position } => Some(*position),
            ContextMenuType::Prompt { position } => Some(*position),
            ContextMenuType::Input { position } => Some(*position),
        }
    }
}

#[derive(Copy, Clone)]
pub struct ContextMenuInfo {
    menu_type: ContextMenuType,
}

impl ContextMenuInfo {
    // This function should only be used for telemetry
    pub fn type_for_telemetry(&self) -> &'static str {
        match self.menu_type {
            ContextMenuType::BlockList { .. } => "Block",
            ContextMenuType::Prompt { .. } => "Prompt",
            ContextMenuType::Input { .. } => "Input",
            ContextMenuType::AltScreen { .. } => "AltScreen",
        }
    }

    // This function should only be used for telemetry
    pub fn open_method_for_telemetry(&self) -> &'static str {
        match self.menu_type {
            ContextMenuType::BlockList { menu_source } => match menu_source {
                BlockListMenuSource::BlockOverflowButton { .. } => "BlockOverflowButton",
                BlockListMenuSource::BlockKeybinding { .. } => "Keybinding",
                BlockListMenuSource::RegularBlockRightClick { .. } => "RightClick",
                BlockListMenuSource::RegularTextRightClick { .. } => "RightClick",
                BlockListMenuSource::RichContentBlockRightClick { .. } => "OutsideBlockRightClick",
                BlockListMenuSource::RichContentTextRightClick { .. } => "OutsideBlockRightClick",
                BlockListMenuSource::OutsideBlockRightClick { .. } => "OutsideBlockRightClick",
            },
            ContextMenuType::Prompt { .. } => "RightClick",
            ContextMenuType::Input { .. } => "RightClick",
            ContextMenuType::AltScreen { .. } => "AltScreen",
        }
    }
}

#[derive(Debug, Copy, Clone)]
struct ContextMenuState {
    menu_type: ContextMenuType,
}

#[derive(Copy, Clone)]
pub enum BlockEntity {
    Command,
    Output,
    FilteredOutput,
    CommandAndOutput,
}

impl BlockEntity {
    pub fn as_str(&self) -> &'static str {
        match self {
            BlockEntity::Command => "Command",
            BlockEntity::Output => "Output",
            BlockEntity::CommandAndOutput => "Both",
            BlockEntity::FilteredOutput => "FilteredOutput",
        }
    }
}

/// Groups together some structs to represent the state of the Terminal View for the
/// current frame. Passed to `AltScreenElement` and `BlockListElement`.
pub struct TerminalViewRenderContext {
    pub size_info: SizeInfo,
    pub scroll_position: ScrollPosition,
    pub highlighted_url: Option<GridHighlightedLink>,
    pub link_tool_tip: Option<GridHighlightedLink>,
    pub is_terminal_focused: bool,
    pub is_terminal_selecting: bool,
    pub is_context_menu_open: bool,
    pub is_waterfall_gap_mode: bool,
    pub pane_state: SplitPaneState,
    pub active_session_state: ActiveSessionState,
    pub selected_blocks: SelectedBlocks,
    /// Identifier for retrieving the position information of the input box element.
    pub input_box_element_key: String,
    /// Unique view id for saving active cursor position.
    pub terminal_view_id: EntityId,
    /// This map contains the IDs of sessions that were subshells as keys. Their corresponding
    /// values are the command that spawned the subshell, which is needed to paint the "flag"
    pub spawning_command_for_subshell_sessions: HashMap<SessionId, SubshellSource>,

    pub obfuscate_secrets: ObfuscateSecrets,
    pub hovered_secret: Option<SecretHandle>,

    pub horizontal_clipped_scroll_state: ClippedScrollStateHandle,
}

#[derive(Default)]
struct TerminalViewMouseStates {
    grid_link_tooltip: MouseStateHandle,
    rich_content_link_tooltip: MouseStateHandle,

    // Shared across Grid and Rich Content secrets tooltips (only 1 can be open at a time).
    toggle_secrets_tooltip: MouseStateHandle,
    copy_secrets_tooltip: MouseStateHandle,

    #[cfg_attr(not(feature = "local_fs"), allow(dead_code))]
    open_in_warp_tooltip: MouseStateHandle,
    #[cfg_attr(not(feature = "local_fs"), allow(dead_code))]
    show_in_file_explorer_tooltip: MouseStateHandle,
    jump_to_bottom_of_block_button: MouseStateHandle,

    // Mouse state for the pane header ambient agent indicator tooltip.
    ambient_agent_indicator_mouse_handle: MouseStateHandle,
    parent_conversation_header_link: MouseStateHandle,
}

/// Where content was routed when sent to a CLI agent.
/// Returned by [`TerminalView::try_send_text_to_cli_agent_or_rich_input`]
/// so callers can report the correct telemetry destination without a
/// separate read of the rich input state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CliAgentRouting {
    /// Content was inserted into CLI agent rich input.
    RichInput,
    /// Content was written directly to the PTY.
    Pty,
}

/// An enum representing the different states that a terminal view can be in,
/// based on any commands it's actively running and the result of the most
/// recent command that it finished.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum TerminalViewState {
    /// The most recent command had a non-successful exit code.
    Errored,
    /// Currently running a command.
    LongRunning,
    /// Not running any commands, and the last command it ran (if any) was
    /// successful.
    Normal,
}

/// A struct containing information about a state change event for a particular
/// terminal view.
#[derive(Copy, Clone)]
pub struct TerminalViewStateChange {
    pub state: TerminalViewState,
    pub timestamp: Instant,
}

impl Default for TerminalViewStateChange {
    fn default() -> TerminalViewStateChange {
        TerminalViewStateChange {
            state: TerminalViewState::Normal,
            timestamp: Instant::now(),
        }
    }
}

/// Whether or not this is the active terminal session. The active session for a pane group
/// is the one used for executing workflows, Zap AI suggestions, etc.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveSessionState {
    Active,
    Inactive,
}

enum SecretTooltip {
    Grid {
        is_agent_mode: bool,
        tooltip: WithinModel<SecretHandle>,
    },
    RichContent {
        is_agent_mode: bool,
        tooltip: RichContentSecretTooltipInfo,
    },
}

type TerminalViewCallback = Box<dyn FnOnce(&mut TerminalView, &mut ViewContext<TerminalView>)>;

#[derive(Debug, Clone)]
pub struct TerminalDropTargetData {
    pub terminal_view: WeakViewHandle<TerminalView>,
}

impl DropTargetData for TerminalDropTargetData {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub struct TerminalView {
    pub model: Arc<FairMutex<TerminalModel>>,
    view_handle: WeakViewHandle<Self>,

    /// The session's size data. This is wrapped in a [`Tracked`] to
    /// guarantee that the [`TerminalView`] is redrawn whenever the
    /// size info changes.
    size_info: Tracked<SizeInfo>,

    /// The input area at the bottom of the viewport.
    input: ViewHandle<Input>,

    inline_menu_positioner: ModelHandle<InlineMenuPositioner>,

    /// Colors used for rendering.
    colors: color::List,

    /// The current scroll position.
    scroll_position: ScrollState,

    /// Cached scroll position from before entering agent view, used to restore on exit.
    scroll_position_before_entering_agent_view: Option<ScrollPosition>,

    /// Scroll state for scrolling vertically in the blocklist.
    blocklist_vertical_scroll_state: ScrollStateHandle,

    /// Scroll state for scrolling vertically in the alt screen.
    /// This only happens if we're a shared session viewer and
    /// our window is smaller than the sharer's.
    alt_screen_vertical_scroll_state: ScrollStateHandle,
    /// Lines from the top of the content we are scrolled in the alt screen.
    alt_screen_scroll_top: Lines,

    /// Scroll state for scrolling horizontally.
    horizontal_clipped_scroll_state: ClippedScrollStateHandle,

    /// Whether there is an active text selection.
    is_selecting: bool,

    context_menu: ViewHandle<Menu<TerminalAction>>,

    /// None iff there is no context menu open currently.
    context_menu_state: Option<ContextMenuState>,

    /// The search bar at the top of the terminal view.
    find_bar: ViewHandle<Find<TerminalFindModel>>,

    /// The block whose filter we are actively editing.
    active_filter_editor_block_index: Option<BlockIndex>,
    block_filter_editor: ViewHandle<BlockFilterEditor>,

    hovered_block_index: Option<BlockIndex>,

    selected_blocks: SelectedBlocks,

    // Whether any session contains blocks from a remote session. Cached to improve performance.
    // Blocks don't necessarily need to be finished for this to be true (e.g. it's true for
    // an empty ssh session where just the active block is remote).
    any_session_contains_remote_blocks: bool,

    // Whether any session contains restored blocks from a remote session. Cached to improve performance.
    any_session_contains_restored_remote_blocks: bool,

    /// Mouse state for our block list element.
    block_list_mouse_states: BlockListMouseStates,

    /// All state related to the floating command header ("the snackbar")
    snackbar_header_state: SnackbarHeaderState,

    /// The block index of the block the user has moused down on. This is a
    /// temporary state to determine if a single block has been clicked.
    mouse_down_block_index: Option<BlockIndex>,

    mouse_states: TerminalViewMouseStates,

    auth_state: Arc<AuthState>,

    /// A sender used to handle messages for whenever the entire terminal view
    /// changes size.  Note that this size contains not just the content element
    /// but also the input.
    resize_tx: Sender<Vector2F>,

    find_link_tx: Sender<FindLinkArg>,

    /// Highlighted link (could be url or file path) on the screen.
    highlighted_link: HighlightedLinkOption,
    open_grid_link_tool_tip: Option<GridHighlightedLink>,

    open_rich_content_link_tool_tip: Option<RichContentLinkTooltipInfo>,

    last_hover_fragment_boundary: Option<WithinModel<FragmentBoundary>>,

    bootstrap_start: Option<Instant>,
    is_login_shell_bootstrapped: bool,
    /// Set when a pending command is submitted to the shell. Cleared on the
    /// next `AfterBlockCompleted`, at which point `Event::PendingCommandCompleted`
    /// is emitted so subscribers know the command has finished.
    awaiting_pending_command_completion: bool,
    slow_bootstrap_banner: ViewHandle<Banner<TerminalAction>>,
    is_slow_bootstrap_banner_open: bool,

    /// The handle to any currently hovered secret. Used to determine whether the
    /// secret gets a special hovered treatment.
    hovered_secret: Option<SecretHandle>,

    /// The details of a currently focused secret tooltip (either grid or rich content).
    open_secret_tool_tip: Option<SecretTooltip>,

    control_master_error_banner: ViewHandle<Banner<TerminalAction>>,
    control_master_error_banner_state: ControlMasterErrorBannerState,

    /// Banner to show if we detect a configuration in the user's rc files that
    /// is incompatible with Zap.
    incompatible_configuration_banner: ViewHandle<Banner<TerminalAction>>,
    is_incompatible_configuration_banner_open: bool,

    /// Non-MacOS banner to ask if the user prefers MacOS bindings
    /// or Emacs-style bindings for `ctrl-a` and `ctrl-e`.
    emacs_bindings_banner: ViewHandle<Banner<TerminalAction>>,
    is_emacs_bindings_banner_open: bool,

    pane_configuration: ModelHandle<PaneConfiguration>,
    focus_handle: Option<PaneFocusHandle>,

    sessions: ModelHandle<Sessions>,
    active_block_metadata: Option<BlockMetadata>,

    /// Root path of the git repository containing the current working directory, if any.
    current_repo_path: Option<PathBuf>,

    block_text_selection_start_position: Option<Vector2F>,

    inline_banners_state: InlineBannersState,

    /// Most recent command correction encountered, if any, used for the keyboard shortcut action.
    most_recent_command_correction: Option<Correction>,

    /// Set of block indexes that are bookmarked, including the mouse states for their indicators
    bookmarked_blocks: HashMap<BlockIndex, MouseStateHandle>,

    #[cfg_attr(not(feature = "local_fs"), allow(dead_code))]
    file_link_scanning_join_handle: Option<JoinHandle<()>>,

    /// Zap:远端 SSH 会话的 cwd 目录列表缓存,用于精确校验终端文件链接。
    ///
    /// 键是 `(session_id, cwd 绝对路径)`,值为该目录的真实子项列表;`None`
    /// 表示该 cwd 的列表正在异步拉取中(daemon `ListDirectory` RPC)。
    /// 用 `IndexMap` 保持插入顺序,容量上限定义在
    /// `link_detection::remote_dir_listing_context` 中的 `MAX_ENTRIES`,
    /// 拉取新 cwd 触发 FIFO 淘汰。本地会话永不写入此缓存。
    #[cfg(all(
        feature = "local_tty",
        feature = "local_fs",
        not(target_family = "wasm")
    ))]
    remote_dir_listing_cache: indexmap::IndexMap<
        (warp_core::SessionId, PathBuf),
        Option<std::sync::Arc<crate::util::file::RemoteDirListing>>,
    >,

    last_focus_ts: Option<NaiveDateTime>,

    /// Whether or not this terminal session was ever active.
    was_ever_visible: bool,

    /// The [`EntityId`] for this terminal view.
    view_id: EntityId,

    current_state: TerminalViewStateChange,

    /// Whether we've already emitted a chrome refresh for the active block after it crossed the
    /// long-running threshold. Reset when the active command starts and finishes.
    did_notify_long_running: bool,

    /// This field is an "&&" combination of two other pieces of state:
    ///   1. Whether this View (or one of its children) is the focused View.
    ///   2. Whether this View's window is the active window.
    ///
    /// We need to derive and cache this state on this View in order to correctly implement focus
    /// reporting. Because focus is window-scoped, i.e. warpui does not consider activating a
    /// different window as blurring the focused View in the previously active window, we cannot
    /// simply rely on the warpui::View::on_blur and on_focus methods to report focus-in/out to the
    /// PTY, as those methods will not trigger when changing active windows. The singleton model
    /// [`warpui::windowing::State`] will allow us to subscribe to active window change. So, we can
    /// subscribe to that and have that callback also report focus-in/out. However, that will still
    /// leave cases for potential double-reporting, as a single click can trigger both
    /// [`warpui::View::on_focus`] and emit a [`warpui::windowing::StateEvent`]. This field will
    /// guard against that double- reporting case, though it needs to be kept in sync with the
    /// focused view and active window.
    is_focused_and_active: bool,

    current_prompt: ModelHandle<PromptType>,

    model_event_sender: Option<SyncSender<persistence::ModelEvent>>,

    /// The child views that represent rich content. These can be inserted into the block list with
    /// the `insert_rich_content` helper function.
    rich_content_views: Vec<RichContent>,

    /// Cached view ids for usage footers keyed by the AI block view id that owns them.
    usage_footer_view_ids: HashMap<EntityId, EntityId>,

    /// The type of the subshell that we will bootstrap/"warpify"" on the next [`AfterBlockStarted`]
    /// terminal model event. Will only be `Some` with a [`ShellType`] we can bootstrap.
    pending_auto_bootstrap_shell_type: Option<ShellType>,

    show_snackbar: bool,
    hover_near_snackbar_area: bool,

    /// Whether we've already inserted the conversation-ended tombstone for this view.
    has_inserted_conversation_ended_tombstone: bool,

    /// The ID of the containing window.
    window_id: WindowId,

    /// The position ID of the currently rendered terminal "content" element; either the blocklist
    /// element or the alt screen element depending on which is currently rendered.
    content_element_position_id: String,

    /// The position ID of the terminal input.
    ///
    /// This is cached, as opposed to read from `Input` on demand, to prevent otherwise-possible
    /// circular view references that could occur because `TerminalView` implements the `MenuPositioningProvider`
    /// that's used as a dependency of certain `Input` methods. `MenuPositioningProvider`
    /// internally relies on reading the last-frame position of `Input`, which would otherwise
    /// require reading the position ID directly from `Input` and cause a circular ref panic.
    input_position_id: String,

    /// A handle for the [`Hoverable`] that we render the [`Input`] view in.
    ///
    /// While the [`Input`] itself might internally render with a [`Hoverable`]
    /// around it, we use a dedicated [`Hoverable`] at the [`TerminalView`] level because
    /// 1. the [`Input`] implementation might change, and
    /// 2. we have specific hover behaviour at the [`TerminalView`] level
    ///    (e.g. a hover-out delay)
    input_hoverable_handle: MouseStateHandle,

    find_model: ModelHandle<TerminalFindModel>,

    warpify_state: WarpifyState,

    /// The keystroke bound to canceling a command.
    ///
    /// This is cached on the view because the UI framework APIs needed to lookup keystroke for an
    /// action only exist on `AppContext`, which is not accessible at render time. Sigh.
    cancel_command_keystroke: Option<Keystroke>,

    /// Whether the terminal view is currently a drop target for a file. If it is, we render an overlay.
    is_file_drop_target: bool,

    /// Whether this terminal pane is taking care of uploading a file over SSH.
    is_ssh_file_uploader: bool,

    /// The file uploads initiated in this terminal pane.
    ssh_file_upload: ViewHandle<FileUpload>,

    /// The type of the shell that this terminal pane is running, derived and
    /// cached on the view from [`ShellLaunchdata`]. Used to render an indicator
    /// in the tab bar.
    shell_indicator_type: Option<ShellIndicatorType>,

    /// Used to describe the active shell to the user.
    shell_detail: Option<String>,

    /// Position ID for this view.
    position_id: String,

    /// Position ID for the active terminal cursor.
    cursor_position_id: String,

    #[cfg_attr(not(test), allow(unused))]
    active_session: ModelHandle<ActiveSession>,

    pty_spawn_failed: bool,

    model_events_handle: ModelHandle<ModelEventDispatcher>,

    is_todo_popup_visible: bool,

    /// Per-repo git status model for the current repository, if any.
    #[cfg(feature = "local_fs")]
    git_repo_status: Option<ModelHandle<GitRepoStatusModel>>,

    /// Deferred code review open request, stashed when [`GitDeltaPreference::OnlyDirty`] is
    /// requested but git status metadata has not loaded yet. Consumed in
    /// [`Self::handle_git_repo_status_event`].
    #[cfg(feature = "local_fs")]
    deferred_code_review_open: Option<DeferredCodeReviewOpen>,

    /// A list of callbacks to run on the next [`ModelEvent::AfterBlockCompleted`] received.
    block_completed_callbacks: Vec<TerminalViewCallback>,

    /// The title of the terminal view to show when there is no selected conversation.
    terminal_title: String,

    // If there is a selected conversation in the view before bootstrapping (from loading a conversation into a new pane),
    // we want to keep the title as the conversation title, so we should ignore the model event setting the title after bootstrapping finishes
    ignore_next_set_title_event: bool,

    /// Mouse state handle for the ambient agent cancel button in the pane header.

    /// Weak handle to the [`PaneStack`] this view is part of, allowing push/pop operations.
    pane_stack: Option<WeakModelHandle<crate::pane_group::pane::PaneStack<Self>>>,

    /// If set, indicates a ambient-agent entry is waiting for the fullscreen agent view to be exited.
    /// This is used to ensure rich content inserted for ambient-agent content is scoped to the top-level
    /// terminal view (not a specific agent view conversation).

    /// Whether we're waiting for the result of an AWS CLI login command.
    /// Used to detect "command not found" errors when AWS CLI isn't installed.
    /// TODO: In the future, when we support GCP/Azure cloud CLIs, this should be
    /// converted to `pending_cloud_cli_login: Option<CloudProvider>` where CloudProvider
    /// is an enum with variants like Aws, Gcp, Azure.
    /// `true` if this view explicitly requested a PTY shutdown.
    ///
    /// Once set, this remains true for the rest of the view's lifecycle and
    /// suppresses `AgentExitedShellProcess` telemetry so manual shutdown paths
    /// (tab close, update relaunch, etc.) are not attributed to agent commands.
    manual_pty_shutdown_requested: bool,

    /// Tracks the view ID of an inserted pending user query block, if any.
    /// Used to remove the block when summarization completes or is cancelled.
    pending_user_query_view_id: Option<EntityId>,

    /// State handle for the shimmering text animation in the remote server loading footer.
    /// Persisted across renders so the animation doesn't restart.
    remote_server_shimmer_handle: ShimmeringTextStateHandle,
}

/// Parameters stashed when a code review pane open is requested with
/// [`GitDeltaPreference::OnlyDirty`] but git status metadata is not yet available.
/// Consumed once the per-repo [`GitRepoStatusModel`] delivers its first update.
#[cfg(feature = "local_fs")]
struct DeferredCodeReviewOpen {
    git_delta_preference: GitDeltaPreference,
    focus_new_pane: bool,
}

#[derive(Copy, Clone, Serialize)]
pub enum BlockSelectionDelta {
    // User first selects a block, or selects a block with click
    New,
    // User already has block selected, and selects previous block
    Previous,
    // User already has block selected, and selects next block
    Next,
}

#[derive(Copy, Clone, Serialize)]
pub struct BlockSelectionDetails {
    cardinality: BlockSelectionCardinality,
    delta: BlockSelectionDelta,
    is_cmd_down: bool,
    is_shift_down: bool,
}

impl TerminalView {
    /// Create a SyncEvent for other terminals to use based on
    /// the state of this terminal. If this terminal view has an active input
    /// editor, other terminals should match those contents.
    /// Otherwise, they should just start syncing.
    pub fn create_sync_event_based_on_terminal_state(&self, app_ctx: &AppContext) -> SyncEvent {
        if !matches!(
            self.model.lock().terminal_input_state(),
            TerminalInputState::InputEditor,
        ) {
            return SyncEvent {
                source_view_id: self.view_id,
                data: SyncInputType::StartSyncing,
            };
        }

        let input_buffer = self.input().as_ref(app_ctx).buffer_text(app_ctx);

        SyncEvent {
            source_view_id: self.view_id,
            data: SyncInputType::InputEditorContentsChanged {
                contents: Arc::new(input_buffer),
            },
        }
    }

    /// Receives a SyncEvent and performs actions dictated by that event
    /// on this terminal view.
    pub fn receive_sync_input_event(&mut self, event: &SyncEvent, ctx: &mut ViewContext<Self>) {
        // The source terminal shouldn't process it's own data sync event.
        if event.source_view_id == self.view_id {
            return;
        }

        let terminal_input_state = self.model.lock().terminal_input_state();

        match &event.data {
            SyncInputType::InputEditorContentsChanged { contents } => {
                if matches!(
                    terminal_input_state,
                    TerminalInputState::InputEditor | TerminalInputState::NotBootstrapped
                ) {
                    self.input.update(ctx, |input, ctx| {
                        input.send_input_buffer_to_terminal_editor(Arc::clone(contents), ctx);
                    })
                }
            }
            SyncInputType::NonEditorTyped { chars: typed_chars } => {
                if matches!(
                    terminal_input_state,
                    TerminalInputState::LongRunningCommand | TerminalInputState::AltScreen,
                ) {
                    self.write_to_pty_for_syncing_long_running_commands(typed_chars.to_vec(), ctx);
                }
            }
            SyncInputType::RanCommand => {
                if terminal_input_state == TerminalInputState::InputEditor {
                    self.input.update(ctx, |input, ctx| {
                        input.run_command_in_synced_terminal_input(ctx);
                    });
                }
            }
            // For start and stop syncing we only need to change the input box
            // show/hide logic and that's handled before this match statement.
            SyncInputType::StartSyncing => (),
            SyncInputType::StopSyncing => {}
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new(
        wakeups_rx: Receiver<()>,
        model_events_handle: ModelHandle<ModelEventDispatcher>,
        model: Arc<FairMutex<TerminalModel>>,
        sessions: ModelHandle<Sessions>,
        size_info: SizeInfo,
        colors: List,
        model_event_sender: Option<SyncSender<persistence::ModelEvent>>,
        current_prompt: ModelHandle<PromptType>,
        _inactive_pty_reads_rx: Option<async_broadcast::InactiveReceiver<Arc<Vec<u8>>>>,
        ctx: &mut ViewContext<Self>,
    ) -> Self {
        let terminal_view_id = ctx.view_id();
        let active_session = ctx.add_model(|ctx| {
            ActiveSession::new(sessions.clone(), model_events_handle.clone(), ctx)
        });

        let find_model = ctx.add_model(|_| TerminalFindModel::new(model.clone()));

        ctx.subscribe_to_model(
            &TerminalSettings::handle(ctx),
            |me, terminal_settings, event, ctx| match event {
                TerminalSettingsChangedEvent::MaximumGridSize { .. } => {
                    let mut model = me.model.lock();
                    model.update_max_grid_size(
                        *terminal_settings.as_ref(ctx).maximum_grid_size.value(),
                    );
                }
                TerminalSettingsChangedEvent::Spacing { .. } => {
                    let appearance = Appearance::as_ref(ctx);
                    let terminal_spacing = terminal_settings
                        .as_ref(ctx)
                        .terminal_spacing(appearance.line_height_ratio(), ctx);
                    me.model.lock().update_blockheight_items(
                        terminal_spacing.block_padding,
                        terminal_spacing.subshell_separator_height,
                    );
                    ctx.notify();
                }
                TerminalSettingsChangedEvent::AltScreenPadding { .. } => {
                    if me.model.lock().is_alt_screen_active() {
                        me.refresh_size(ctx);
                    }
                }
                _ => {}
            },
        );

        ctx.subscribe_to_model(&PaneSettings::handle(ctx), |_, _, event, ctx| {
            if matches!(
                event,
                PaneSettingsChangedEvent::ShouldDimInactivePanes { .. }
            ) {
                ctx.notify();
            }
        });

        ctx.subscribe_to_model(
            &Appearance::handle(ctx),
            move |me, _, event, ctx| match event {
                AppearanceEvent::ThemeChanged => {
                    me.handle_theme_change(ctx);
                }
                AppearanceEvent::MonospaceFontSizeChanged { .. }
                | AppearanceEvent::LineHeightRatioChanged { .. }
                | AppearanceEvent::MonospaceFontFamilyChanged { .. }
                | AppearanceEvent::MonospaceFontWeightChanged { .. }
                | AppearanceEvent::UiFontFamilyChanged { .. }
                | AppearanceEvent::UiFontSizeChanged { .. } => {
                    me.refresh_size(ctx);
                }
            },
        );

        ctx.subscribe_to_model(&FontSettings::handle(ctx), |_, _, event, ctx| {
            if matches!(
                event,
                FontSettingsChangedEvent::EnforceMinimumContrast { .. }
            ) {
                ctx.notify();
            }
        });

        ctx.subscribe_to_model(&GeneralSettings::handle(ctx), move |_, _, _, ctx| {
            ctx.notify();
        });

        ctx.subscribe_to_model(&InputModeSettings::handle(ctx), |me, _, event, ctx| {
            if matches!(event, InputModeSettingsChangedEvent::InputModeState { .. }) {
                let current_mode = *InputModeSettings::as_ref(ctx).input_mode.value();
                if current_mode == InputMode::Waterfall {
                    // Run the resize logic when switching into Waterfall to potentially update the gap size.
                    me.refresh_size(ctx);
                }

                me.model
                    .lock()
                    .block_list_mut()
                    .set_is_inverted(current_mode.is_inverted_blocklist());

                ctx.notify();
            }
        });

        ctx.subscribe_to_model(
            &DebugSettings::handle(ctx),
            |me, debug_settings, event, ctx| {
                if let DebugSettingsChangedEvent::ShowMemoryStats { .. } = event {
                    me.model.lock().block_list_mut().set_show_memory_stats(
                        debug_settings.as_ref(ctx).should_show_memory_stats(),
                    );
                }
            },
        );

        let (resize_tx, resize_rx) = async_channel::unbounded();
        let (find_link_tx, find_link_rx) = async_channel::unbounded();
        ctx.subscribe_to_model(&model_events_handle, |me, _, event, ctx| {
            me.handle_terminal_event(event, ctx);
        });

        let _ = ctx.spawn_stream_local(
            throttle(WAKEUP_THROTTLE_PERIOD, wakeups_rx),
            Self::handle_terminal_wakeup,
            |_, _| {}, /* on_done */
        );

        let _ = ctx.spawn_stream_local(
            debounce(DEBOUNCE_PERIOD, find_link_rx),
            Self::handle_find_link,
            |_, _| {}, /* on_done */
        );

        let _ = ctx.spawn_stream_local(resize_rx, Self::after_terminal_view_layout, |_, _| {});

        let menu_positioning_provider = Arc::new(TerminalViewMenuPositioningProvider {
            parent: ctx.handle(),
        });

        let terminal_content_element_position_id =
            format!("terminal_content_element_{}", ctx.view_id());

        let input: ViewHandle<Input> = ctx.add_typed_action_view(|ctx| {
            Input::new(
                model.clone(),
                sessions.clone(),
                size_info,
                menu_positioning_provider,
                current_prompt.clone(),
                terminal_view_id,
                None, // current_repo_path - will be set when CWD is determined
                model_events_handle.clone(),
                active_session.clone(),
                ctx,
            )
        });

        let inline_menu_positioner = input.as_ref(ctx).inline_terminal_menu_positioner().clone();
        ctx.subscribe_to_model(&inline_menu_positioner, |_, _, _, ctx| {
            ctx.notify();
        });
        let suggestions_mode_model = input.as_ref(ctx).suggestions_mode_model().clone();
        ctx.subscribe_to_model(&suggestions_mode_model, |_, _, _, ctx| {
            ctx.notify();
        });

        let input_position_id = input.read(ctx, |input, _| input.save_position_id());
        ctx.subscribe_to_view(&input, move |me, _, event, ctx| {
            me.handle_input_event(event, ctx);
        });

        ctx.subscribe_to_model(&CLIAgentSessionsModel::handle(ctx), |me, _, event, ctx| {
            me.handle_cli_agent_sessions_event(event, ctx)
        });
        let find_bar = ctx.add_typed_action_view(|ctx| Find::new(find_model.clone(), ctx));
        ctx.subscribe_to_view(&find_bar, move |me, _, event, ctx| {
            me.handle_find_event(event, ctx);
        });

        let block_filter_editor = ctx.add_typed_action_view(BlockFilterEditor::new);
        ctx.subscribe_to_view(&block_filter_editor, move |me, _, event, ctx| {
            me.handle_block_filter_event(event, ctx);
        });

        let context_menu = ctx.add_typed_action_view(|_| {
            Menu::new()
                .prevent_interaction_with_other_elements()
                .with_drop_shadow()
        });
        ctx.subscribe_to_view(&context_menu, move |me, _, event, ctx| {
            me.handle_menu_event(event, ctx);
        });

        let slow_bootstrap_banner = ctx.add_typed_action_view(|_| {
            Banner::<TerminalAction>::new_with_buttons(
                BannerTextContent::formatted_text(vec![
                    FormattedTextFragment::plain_text(crate::t!(
                        "terminal-slow-shell-startup-banner-prefix"
                    )),
                    FormattedTextFragment::hyperlink(
                        crate::t!("terminal-more-info"),
                        KNOWN_ISSUES_URL,
                    ),
                ]),
                vec![BannerTextButton::new(
                    crate::t!("terminal-show-initialization-block"),
                    Rc::new(|event_ctx, _ctx, _position| {
                        event_ctx.dispatch_typed_action(BannerAction::<TerminalAction>::Action(
                            TerminalAction::ShowInitializationBlock,
                        ));
                    }),
                )],
                true,
            )
        });
        ctx.subscribe_to_view(&slow_bootstrap_banner, |me, _, event, ctx| {
            me.handle_slow_bootstrap_banner_event(event, ctx);
        });

        ctx.subscribe_to_model(&sessions, |me, _, event, ctx| {
            me.handle_sessions_event(event.clone(), ctx);
        });

        let control_master_error_banner = ctx.add_typed_action_view(|_| {
            Banner::new(BannerTextContent::formatted_text(vec![
                FormattedTextFragment::plain_text(crate::t!(
                    "terminal-banner-completions-not-working-prefix"
                )),
                FormattedTextFragment::hyperlink(
                    crate::t!("terminal-banner-more-info-lower"),
                    CONTROLMASTER_ISSUES_URL,
                ),
                FormattedTextFragment::plain_text(crate::t!(
                    "terminal-banner-completions-not-working-middle"
                )),
                FormattedTextFragment::hyperlink_action(
                    crate::t!("terminal-banner-settings"),
                    TerminalAction::ShowWarpifySettings,
                ),
                FormattedTextFragment::plain_text(crate::t!(
                    "terminal-banner-completions-not-working-suffix"
                )),
            ]))
        });

        ctx.subscribe_to_view(&control_master_error_banner, |me, _, event, ctx| {
            me.handle_controlmaster_error_banner_event(event, ctx);
        });

        let incompatible_configuration_banner = ctx.add_typed_action_view(|_| {
            Banner::new(BannerTextContent::formatted_text(vec![
                FormattedTextFragment::plain_text(crate::t!(
                    "terminal-banner-shell-config-incompatible"
                )),
                FormattedTextFragment::hyperlink(
                    crate::t!("terminal-banner-more-info"),
                    KNOWN_ISSUES_URL,
                ),
            ]))
        });

        ctx.subscribe_to_view(&incompatible_configuration_banner, |me, _, event, ctx| {
            me.handle_incompatible_configuration_banner_event(event, ctx);
        });

        let emacs_bindings_banner = ctx.add_typed_action_view(|_| {
            Banner::new_with_buttons(
                BannerTextContent::formatted_text(vec![
                    FormattedTextFragment::plain_text(crate::t!("terminal-banner-did-you-intend")),
                    FormattedTextFragment::inline_code("ctrl-a"),
                    FormattedTextFragment::plain_text("/"),
                    FormattedTextFragment::inline_code("ctrl-e"),
                    FormattedTextFragment::plain_text(crate::t!("terminal-banner-move-cursor")),
                ]),
                // Here, we use DismissalType::Temporary and DismissalType::Permanent variants
                // as stand-ins for changing bindings vs. leaving them as-is.
                // TODO(Linear PLAT-512): update Banner to support generic event type.
                vec![
                    BannerTextButton::new(
                        String::from("Yes, use Emacs-style bindings"),
                        Rc::new(|event_ctx, _app_ctx, _| {
                            event_ctx.dispatch_typed_action(
                                BannerAction::<TerminalAction>::Dismiss(DismissalType::Temporary),
                            );
                        }),
                    ),
                    BannerTextButton::new(
                        String::from("No, keep IDE bindings"),
                        Rc::new(|event_ctx, _app_ctx, _| {
                            event_ctx.dispatch_typed_action(
                                BannerAction::<TerminalAction>::Dismiss(DismissalType::Permanent),
                            );
                        }),
                    ),
                ],
                /* with_close_button */ false,
            )
            .with_icon(icons::Icon::HelpCircle)
        });

        if OperatingSystem::get().is_linux() {
            ctx.subscribe_to_view(&emacs_bindings_banner, |me, _, event, ctx| {
                me.handle_emacs_bindings_banner_clicked(event, ctx);
            });
        }

        let windowing_state_handle = WindowManager::handle(ctx);
        ctx.subscribe_to_model(&windowing_state_handle, |me, _handle, evt, ctx| match evt {
            windowing::StateEvent::ValueChanged { current, previous } => {
                me.handle_windowing_state_update((current, previous), ctx);
            }
        });

        let ligature_handle = LigatureSettings::handle(ctx);
        ctx.subscribe_to_model(&ligature_handle, |_, _, _, ctx| ctx.notify());

        let block_visibility_settings_handle = BlockVisibilitySettings::handle(ctx);
        ctx.subscribe_to_model(
            &block_visibility_settings_handle,
            |me, block_visibility_settings_handle, event, ctx| match event {
                BlockVisibilitySettingsChangedEvent::ShouldShowBootstrapBlock { .. } => {
                    let should_show_bootstrap_block = *block_visibility_settings_handle
                        .as_ref(ctx)
                        .should_show_bootstrap_block
                        .value();
                    let mut model = me.model.lock();
                    model
                        .block_list_mut()
                        .set_show_bootstrap_block(should_show_bootstrap_block);
                    ctx.notify();
                }
                BlockVisibilitySettingsChangedEvent::ShouldShowInBandCommandBlocks { .. } => {
                    let should_show_in_band_command_blocks = *block_visibility_settings_handle
                        .as_ref(ctx)
                        .should_show_in_band_command_blocks
                        .value();
                    let mut model = me.model.lock();
                    model
                        .block_list_mut()
                        .set_show_in_band_command_blocks(should_show_in_band_command_blocks);
                    ctx.notify();
                }
                BlockVisibilitySettingsChangedEvent::ShouldShowSSHBlock { .. } => {}
            },
        );

        let block_list_settings_handle = BlockListSettings::handle(ctx);
        ctx.subscribe_to_model(&block_list_settings_handle, |_, _, evt, ctx| match evt {
            BlockListSettingsChangedEvent::ShowJumpToBottomOfBlockButton { .. } => ctx.notify(),
            BlockListSettingsChangedEvent::SnackbarEnabled { .. } => ctx.notify(),
            BlockListSettingsChangedEvent::ShowBlockDividers { .. } => ctx.notify(),
        });

        ctx.subscribe_to_model(&SessionSettings::handle(ctx), move |me, _, evt, ctx| {
            me.handle_session_settings_event(evt, ctx);
        });

        // Re-evaluate git status subscription when the prompt configuration
        // changes (e.g. chips added/removed, input type toggled).
        ctx.subscribe_to_model(&Prompt::handle(ctx), |me, _, _, ctx| {
            me.update_git_status_subscription(ctx);
        });

        ctx.subscribe_to_model(&AltScreenReporting::handle(ctx), move |me, _, evt, ctx| {
            me.handle_reporting_settings_event(evt, ctx);
        });

        let initial_title = model.lock().shell_launch_state().display_name().to_string();

        let pane_configuration = ctx.add_model(|_| PaneConfiguration::new(initial_title));

        ctx.observe(
            &WindowActiveSession::handle(ctx),
            |me, active_session, ctx| {
                let active_session = active_session.as_ref(ctx);
                let state =
                    if active_session.terminal_view_id(ctx.window_id()) == Some(ctx.view_id()) {
                        ActiveSessionState::Active
                    } else {
                        ActiveSessionState::Inactive
                    };
                me.set_active_session_state(state, ctx);
            },
        );
        ctx.subscribe_to_model(&KeybindingChangedNotifier::handle(ctx), |me, _, _, ctx| {
            me.cancel_command_keystroke =
                keybinding_name_to_keystroke(CANCEL_COMMAND_KEYBINDING, ctx);

            me.refresh_pane_header(ctx);
            ctx.notify();
        });

        let ssh_file_upload = ctx.add_typed_action_view(|_| FileUpload::new());

        if FeatureFlag::SshDragAndDrop.is_enabled() {
            ctx.subscribe_to_view(&ssh_file_upload, |_terminal, _file_upload, event, ctx| {
                // Pass the file upload events up so they can be processed by the pane group.
                match event {
                    FileUploadEvent::CopyFileToRemote { command, upload_id } => {
                        ctx.emit(Event::CopyFileToRemote {
                            command: command.clone(),
                            upload_id: *upload_id,
                        });
                    }
                    FileUploadEvent::OpenUploadSession(upload_id) => {
                        ctx.emit(Event::OpenFileUploadSession(*upload_id));
                    }
                    FileUploadEvent::TerminateUploadSession(upload_id) => {
                        ctx.emit(Event::TerminateFileUploadSession(*upload_id));
                    }
                }
            });
        }

        // Here we initialize the block list mouse states for block zero.
        // Afterwards, we initialize all block list mouse states for a block when the
        // previous block sends a `BlockCompleted` event.
        let mut block_list_mouse_states = BlockListMouseStates::default();
        block_list_mouse_states
            .label_mouse_states
            .entry(BlockIndex::zero())
            .or_default();
        block_list_mouse_states
            .bookmark_mouse_states
            .entry(BlockIndex::zero())
            .or_default();
        block_list_mouse_states
            .filter_mouse_states
            .entry(BlockIndex::zero())
            .or_default();

        ctx.subscribe_to_model(&AssetCache::handle(ctx), |me, _, event, _| match event {
            AssetCacheEvent::ImagesEvicted { image_ids } => {
                let mut terminal_model = me.model.lock();
                for &image_id in image_ids {
                    terminal_model.remove_image_id_to_metadata_entry(image_id);
                }
            }
        });

        let window_id = ctx.window_id();
        let mut terminal_view = Self {
            model,
            input,
            inline_menu_positioner,
            view_handle: ctx.handle(),
            size_info: size_info.into(),
            snackbar_header_state: Default::default(),
            colors,
            scroll_position: ScrollState::new(ScrollPosition::FollowsBottomOfMostRecentBlock),
            scroll_position_before_entering_agent_view: None,
            blocklist_vertical_scroll_state: Default::default(),
            alt_screen_vertical_scroll_state: Default::default(),
            alt_screen_scroll_top: Lines::zero(),
            horizontal_clipped_scroll_state: Default::default(),
            is_selecting: false,
            context_menu_state: None,
            context_menu,
            hovered_secret: None,
            open_secret_tool_tip: None,
            hovered_block_index: None,
            selected_blocks: Default::default(),
            block_list_mouse_states,
            any_session_contains_remote_blocks: false,
            any_session_contains_restored_remote_blocks: false,
            mouse_down_block_index: None,
            mouse_states: Default::default(),
            open_grid_link_tool_tip: None,
            open_rich_content_link_tool_tip: None,
            auth_state: AuthStateProvider::as_ref(ctx).get().clone(),
            find_bar,
            resize_tx,
            find_link_tx,
            highlighted_link: HighlightedLinkOption::default(),
            last_hover_fragment_boundary: None,
            bootstrap_start: None,
            is_login_shell_bootstrapped: false,
            awaiting_pending_command_completion: false,
            slow_bootstrap_banner,
            is_slow_bootstrap_banner_open: false,
            incompatible_configuration_banner,
            is_incompatible_configuration_banner_open: false,
            emacs_bindings_banner,
            is_emacs_bindings_banner_open: false,
            control_master_error_banner,
            control_master_error_banner_state: Default::default(),
            pane_configuration,
            focus_handle: None,
            sessions,
            remote_server_shimmer_handle: ShimmeringTextStateHandle::new(),
            active_block_metadata: None,
            current_repo_path: None,
            content_element_position_id: terminal_content_element_position_id,
            input_position_id,
            #[cfg(feature = "local_fs")]
            deferred_code_review_open: None,
            block_text_selection_start_position: None,
            inline_banners_state: Default::default(),
            bookmarked_blocks: Default::default(),
            file_link_scanning_join_handle: None,
            #[cfg(all(
                feature = "local_tty",
                feature = "local_fs",
                not(target_family = "wasm")
            ))]
            remote_dir_listing_cache: indexmap::IndexMap::new(),
            last_focus_ts: None,
            was_ever_visible: false,
            view_id: ctx.view_id(),
            current_state: TerminalViewStateChange::default(),
            did_notify_long_running: false,
            is_focused_and_active: true,
            current_prompt,
            model_event_sender,
            block_filter_editor,
            active_filter_editor_block_index: None,
            rich_content_views: Vec::new(),
            usage_footer_view_ids: Default::default(),
            pending_auto_bootstrap_shell_type: None,
            show_snackbar: true,
            hover_near_snackbar_area: false,
            has_inserted_conversation_ended_tombstone: false,
            window_id,
            input_hoverable_handle: Default::default(),
            find_model,
            warpify_state: Default::default(),
            cancel_command_keystroke: keybinding_name_to_keystroke(CANCEL_COMMAND_KEYBINDING, ctx),
            is_file_drop_target: false,
            is_ssh_file_uploader: false,
            ssh_file_upload,
            most_recent_command_correction: None,
            shell_indicator_type: None,
            shell_detail: None,
            position_id: format!("terminal_view_{}", ctx.view_id()),
            cursor_position_id: format!("terminal_view:cursor_{}", ctx.view_id()),
            active_session,
            pty_spawn_failed: false,
            model_events_handle,
            is_todo_popup_visible: false,
            #[cfg(feature = "local_fs")]
            git_repo_status: None,
            block_completed_callbacks: Default::default(),
            terminal_title: Default::default(),
            ignore_next_set_title_event: false,

            manual_pty_shutdown_requested: false,
            pane_stack: None,
            pending_user_query_view_id: None,
        };

        // Forward RemoteServerManager setup events into the terminal event stream
        // so the ModelEventDispatcher can gate session initialization on them.
        if FeatureFlag::SshRemoteServer.is_enabled() {
            let mgr_handle = RemoteServerManager::handle(ctx);
            ctx.subscribe_to_model(&mgr_handle, |me, _, event, ctx| {
                // `RemoteServerManager` is a singleton, so every `TerminalView` receives every event.
                // Filter for session-scoped events that are specifically tracked by this view.
                // Host-scoped variants return `None` and pass through unfiltered.
                if let Some(sid) = event.session_id() {
                    if !me.sessions.as_ref(ctx).tracks_session(sid) {
                        return;
                    }
                }
                match event {
                    RemoteServerManagerEvent::SetupStateChanged { .. } => {
                        // Sessions handles the state update directly via its own
                        // subscription to the manager. Notify the view so the
                        // loading footer re-renders with the updated message.
                        ctx.notify();
                    }
                    RemoteServerManagerEvent::SessionConnected { session_id, .. } => {
                        me.model.lock().event_proxy.send_terminal_event(
                            crate::terminal::event::Event::RemoteServerReady {
                                session_id: *session_id,
                            },
                        );
                        let (remote_os, remote_arch) = RemoteServerManager::handle(ctx)
                            .as_ref(ctx)
                            .platform_for_session(*session_id)
                            .map(|p| {
                                (
                                    Some(p.os.as_str().to_owned()),
                                    Some(p.arch.as_str().to_owned()),
                                )
                            })
                            .unwrap_or((None, None));
                        send_telemetry_from_ctx!(
                            TelemetryEvent::RemoteServerInitialization {
                                phase: RemoteServerInitPhase::Initialize,
                                error: None,
                                remote_os,
                                remote_arch,
                            },
                            ctx
                        );
                    }
                    RemoteServerManagerEvent::SessionConnectionFailed {
                        session_id,
                        phase,
                        error,
                    } => {
                        me.model.lock().event_proxy.send_terminal_event(
                            crate::terminal::event::Event::RemoteServerFailed {
                                session_id: *session_id,
                                error: error.clone(),
                            },
                        );
                        let (remote_os, remote_arch) = RemoteServerManager::handle(ctx)
                            .as_ref(ctx)
                            .platform_for_session(*session_id)
                            .map(|p| {
                                (
                                    Some(p.os.as_str().to_owned()),
                                    Some(p.arch.as_str().to_owned()),
                                )
                            })
                            .unwrap_or((None, None));
                        send_telemetry_from_ctx!(
                            TelemetryEvent::RemoteServerInitialization {
                                phase: *phase,
                                error: Some(error.clone()),
                                remote_os,
                                remote_arch,
                            },
                            ctx
                        );
                        me.show_ssh_remote_server_failed_banner(
                            *session_id,
                            SshRemoteServerFailureKind::Launch,
                            error,
                            ctx,
                        );
                    }
                    RemoteServerManagerEvent::SessionDisconnected { session_id, .. } => {
                        let (remote_os, remote_arch) = RemoteServerManager::handle(ctx)
                            .as_ref(ctx)
                            .platform_for_session(*session_id)
                            .map(|p| {
                                (
                                    Some(p.os.as_str().to_owned()),
                                    Some(p.arch.as_str().to_owned()),
                                )
                            })
                            .unwrap_or((None, None));
                        send_telemetry_from_ctx!(
                            TelemetryEvent::RemoteServerDisconnection {
                                remote_os,
                                remote_arch,
                            },
                            ctx
                        );
                    }
                    RemoteServerManagerEvent::SessionDeregistered { session_id } => {
                        // Clean up any stale SSH remote-server choice block if the
                        // session disappears (e.g. network drop, Ctrl-C, `exit`)
                        // before the user picks an option.
                        me.remove_ssh_remote_server_choice_block(*session_id, ctx);
                        me.remove_ssh_remote_server_failed_banner(*session_id, ctx);
                    }
                    RemoteServerManagerEvent::BinaryInstallComplete { session_id, result } => {
                        let (remote_os, remote_arch) = RemoteServerManager::handle(ctx)
                            .as_ref(ctx)
                            .platform_for_session(*session_id)
                            .map(|p| {
                                (
                                    Some(p.os.as_str().to_owned()),
                                    Some(p.arch.as_str().to_owned()),
                                )
                            })
                            .unwrap_or((None, None));
                        send_telemetry_from_ctx!(
                            TelemetryEvent::RemoteServerInstallation {
                                error: result.as_ref().err().cloned(),
                                remote_os,
                                remote_arch,
                            },
                            ctx
                        );
                        if let Err(error) = result {
                            me.show_ssh_remote_server_failed_banner(
                                *session_id,
                                SshRemoteServerFailureKind::BinaryInstall,
                                error,
                                ctx,
                            );
                        }
                    }
                    RemoteServerManagerEvent::BinaryCheckComplete {
                        session_id,
                        result,
                        remote_platform,
                        preinstall_check: _,
                        has_old_binary: _,
                    } => {
                        let (remote_os, remote_arch) = remote_platform
                            .as_ref()
                            .map(|p| {
                                (
                                    Some(p.os.as_str().to_owned()),
                                    Some(p.arch.as_str().to_owned()),
                                )
                            })
                            .unwrap_or((None, None));
                        send_telemetry_from_ctx!(
                            TelemetryEvent::RemoteServerBinaryCheck {
                                found: matches!(result, Ok(true)),
                                error: result.as_ref().err().cloned(),
                                remote_os,
                                remote_arch,
                            },
                            ctx
                        );
                        if let Err(error) = result {
                            me.show_ssh_remote_server_failed_banner(
                                *session_id,
                                SshRemoteServerFailureKind::BinaryCheck,
                                error,
                                ctx,
                            );
                        }
                    }
                    RemoteServerManagerEvent::ClientRequestFailed {
                        session_id,
                        operation,
                        error_kind,
                    } => {
                        let (remote_os, remote_arch) = RemoteServerManager::handle(ctx)
                            .as_ref(ctx)
                            .platform_for_session(*session_id)
                            .map(|p| {
                                (
                                    Some(p.os.as_str().to_owned()),
                                    Some(p.arch.as_str().to_owned()),
                                )
                            })
                            .unwrap_or((None, None));
                        send_telemetry_from_ctx!(
                            TelemetryEvent::RemoteServerClientRequestError {
                                operation: *operation,
                                error_type: *error_kind,
                                remote_os,
                                remote_arch,
                            },
                            ctx
                        );
                    }
                    RemoteServerManagerEvent::ServerMessageDecodingError { session_id } => {
                        let (remote_os, remote_arch) = RemoteServerManager::handle(ctx)
                            .as_ref(ctx)
                            .platform_for_session(*session_id)
                            .map(|p| {
                                (
                                    Some(p.os.as_str().to_owned()),
                                    Some(p.arch.as_str().to_owned()),
                                )
                            })
                            .unwrap_or((None, None));
                        send_telemetry_from_ctx!(
                            TelemetryEvent::RemoteServerMessageDecodingError {
                                remote_os,
                                remote_arch,
                            },
                            ctx
                        );
                    }
                    RemoteServerManagerEvent::NavigatedToDirectory {
                        session_id: nav_session_id,
                        host_id,
                        indexed_path,
                        ..
                    } => {
                        // Check if this navigation belongs to our active session
                        // using exact session_id match (no CWD heuristics).
                        let is_relevant = me
                            .active_block_session_id()
                            .is_some_and(|sid| sid == *nav_session_id);
                        if is_relevant {
                            ctx.emit(Event::Pane(PaneEvent::RemoteRepoNavigated {
                                host_id: host_id.clone(),
                                indexed_path: indexed_path.clone(),
                            }));
                        }
                    }
                    RemoteServerManagerEvent::SessionConnecting { .. }
                    | RemoteServerManagerEvent::SessionReconnected { .. }
                    | RemoteServerManagerEvent::HostConnected { .. }
                    | RemoteServerManagerEvent::HostDisconnected { .. }
                    | RemoteServerManagerEvent::RepoMetadataSnapshot { .. }
                    | RemoteServerManagerEvent::RepoMetadataUpdated { .. }
                    | RemoteServerManagerEvent::BufferUpdated { .. }
                    | RemoteServerManagerEvent::RepoMetadataDirectoryLoaded { .. } => {}
                }
            });
        }
        terminal_view.any_session_contains_restored_remote_blocks =
            terminal_view.contains_restored_remote_blocks();

        send_telemetry_from_ctx!(TelemetryEvent::SessionCreation, ctx);

        terminal_view
    }

    pub fn attach_path_as_context(&mut self, path: &Path, ctx: &mut ViewContext<Self>) {
        // If a CLI agent is running, write the path directly to the PTY.
        if self.active_cli_agent(ctx).is_some() {
            let content = path.to_string_lossy().to_string();
            self.write_to_pty(content.into_bytes(), ctx);
            self.focus_terminal(ctx);
            return;
        }

        self.input.update(ctx, |input, ctx| {
            let content = path.to_string_lossy();
            input.append_to_buffer(content.as_ref(), ctx);
            ctx.notify();
        });
    }

    /// Returns true if the window is wide enough to auto-open side panels.
    pub fn can_auto_open_panel(&self) -> bool {
        self.size_info.pane_width_px().as_f32() > MINIMUM_WIDTH_TO_AUTO_OPEN_PANE
    }

    fn handle_windowing_state_update(
        &mut self,
        (current, previous): (&windowing::State, &windowing::State),
        ctx: &mut ViewContext<Self>,
    ) {
        let window_changed = previous.active_window != current.active_window;
        let is_active_window_current_window = Some(ctx.window_id()) == current.active_window;

        if window_changed {
            if let Some(focus_out_window_id) = previous.active_window {
                if focus_out_window_id == ctx.window_id() && ctx.is_self_or_child_focused() {
                    self.maybe_report_focus_out(ctx);
                }
            }

            if let Some(focus_in_window_id) = current.active_window {
                if focus_in_window_id == ctx.window_id() && ctx.is_self_or_child_focused() {
                    self.maybe_report_focus_in(ctx);
                }
            }
        }

        // When we change windows, we need to update the timestamp of the newly focused terminal view.
        if window_changed && is_active_window_current_window && ctx.is_self_or_child_focused() {
            self.last_focus_ts = Some(chrono::Local::now().naive_local());
        }
    }

    #[cfg(any(test, feature = "integration_tests"))]
    pub fn sessions<'a, A: warpui::ModelAsRef>(&self, ctx: &'a A) -> &'a Sessions {
        self.sessions.as_ref(ctx)
    }

    #[cfg(test)]
    pub fn model_event_dispatcher(&self) -> &ModelHandle<ModelEventDispatcher> {
        &self.model_events_handle
    }

    pub fn sessions_model(&self) -> &ModelHandle<Sessions> {
        &self.sessions
    }

    /// Returns `None` for local sessions, `Some("user@hostname")` for remote.
    /// Used to key per-host plugin install failure tracking.
    /// Returns the detected CLI agent for the active block's command, if any.
    /// Aliases are resolved first, so `foo` aliased to `claude` detects Claude.
    fn detect_cli_agent_from_model(
        &self,
        model: &TerminalModel,
        ctx: &AppContext,
    ) -> Option<(CLIAgent, Option<String>)> {
        let active_block = model.block_list().active_block();

        if !active_block.is_active_and_long_running() {
            return None;
        }

        let command = active_block.command_with_secrets_obfuscated(false);

        self.active_block_session_id()
            .and_then(|session_id| {
                self.sessions.read(ctx, |sessions, _| {
                    let session = sessions.get(session_id)?;
                    CLIAgent::detect(
                        &command,
                        Some(session.shell_family().escape_char()),
                        Some(session.aliases()),
                        ctx,
                    )
                })
            })
            .map(|agent| (agent, None))
    }

    fn active_session_remote_host<C: ModelAsRef>(&self, ctx: &C) -> Option<String> {
        self.active_block_session_id().and_then(|session_id| {
            let session = self.sessions.as_ref(ctx).get(session_id)?;
            if session.is_local() {
                None
            } else {
                Some(format!("{}@{}", session.user(), session.hostname()))
            }
        })
    }

    /// Returns whether or not the active session is a local session.  Returns
    /// None if there is no active session.
    pub fn active_session_is_local<C: ModelAsRef>(&self, ctx: &C) -> Option<bool> {
        // Ensure shared session viewers and conversation transcript viewers are not
        // considered local, even if the session hasn't been joined yet.
        let model = self.model.lock();
        if model.is_conversation_transcript_viewer() {
            return Some(false);
        }
        drop(model);

        self.active_block_session_id().and_then(|session_id| {
            let current_session = self.sessions.as_ref(ctx).get(session_id)?;
            Some(current_session.is_local())
        })
    }

    /// Returns the active session's launch shell, if it is specified.
    /// Returns None if there is no active session or if the current session does not
    /// have a launch shell.
    pub fn active_session_shell<C: ModelAsRef>(&self, ctx: &C) -> Option<ShellLaunchData> {
        self.active_block_session_id().and_then(|session_id| {
            let current_session = self.sessions.as_ref(ctx).get(session_id)?;
            current_session.launch_data().cloned()
        })
    }

    /// Returns the active session's WSL distribution information, if it exists.
    /// Returns None if there is no active session or if the current session is
    /// not a WSL session.
    pub fn active_session_wsl_distro<C: ModelAsRef>(&self, ctx: &C) -> Option<String> {
        self.active_block_session_id().and_then(|session_id| {
            let current_session = self.sessions.as_ref(ctx).get(session_id)?;
            let distro_name = current_session.wsl_distro_name();
            distro_name.map(|name| name.to_string())
        })
    }

    pub fn active_block_session_id(&self) -> Option<SessionId> {
        self.active_block_metadata
            .as_ref()
            .and_then(BlockMetadata::session_id)
    }

    pub fn active_session_shell_type<C: ModelAsRef>(&self, ctx: &C) -> Option<ShellType> {
        self.active_block_session_id()
            .and_then(|id| self.sessions.as_ref(ctx).get(id))
            .map(|s| s.shell().shell_type())
    }

    pub fn active_session_path_if_local<C: ModelAsRef>(&self, ctx: &C) -> Option<PathBuf> {
        if self.active_session_is_local(ctx) == Some(true) {
            self.active_block_metadata
                .as_ref()
                .and_then(BlockMetadata::current_working_directory)
                .and_then(|cwd| {
                    self.active_block_session_id()
                        .and_then(|active_session_id| {
                            self.sessions.as_ref(ctx).get(active_session_id)
                        })
                        .and_then(|active_session| {
                            active_session
                                .launch_data()
                                .and_then(|data| data.maybe_convert_absolute_path(cwd))
                        })
                })
                // Checking if the pwd from the active session actually exists
                // and if not (ie. directory was removed) - return None.
                .filter(|path| path.is_dir())
        } else {
            None
        }
    }

    pub fn input(&self) -> &ViewHandle<Input> {
        &self.input
    }

    pub fn active_session(&self) -> &ModelHandle<ActiveSession> {
        &self.active_session
    }

    pub fn has_highlighted_link(&self) -> bool {
        self.highlighted_link.is_some()
    }

    pub fn is_read_only(&self) -> bool {
        self.model.lock().is_read_only()
    }

    fn contains_restored_remote_blocks(&self) -> bool {
        !self
            .model
            .lock()
            .block_list()
            .blocks()
            .iter()
            .all(|block| block.restored_block_was_local().unwrap_or(true))
    }

    /// Returns the `EntityId` of this view.
    pub fn id(&self) -> EntityId {
        self.view_id
    }

    pub fn pane_configuration(&self) -> &ModelHandle<PaneConfiguration> {
        &self.pane_configuration
    }

    pub fn is_input_box_visible(&self, model: &TerminalModel, app: &AppContext) -> bool {
        if model.is_read_only() {
            return false;
        }
        if model.is_alt_screen_active() {
            return false;
        }

        // Hide the input box while the SSH remote-server choice block is shown.
        // User must choose to install or skip before any shell input is possible.
        if self.active_ssh_remote_server_choice_block().is_some() {
            return false;
        }

        // Hide the input box during the entire remote-server setup flow.
        // The loading footer renders instead.
        if FeatureFlag::SshRemoteServer.is_enabled() {
            if let Some(pending_sid) = model.pending_session_id() {
                if self
                    .sessions
                    .as_ref(app)
                    .remote_server_setup_state(pending_sid)
                    .is_some_and(|state| state.is_in_progress())
                {
                    return false;
                }
            }
        }

        let active_command_block = model.block_list().active_block();
        let is_active_and_long_running = active_command_block.is_active_and_long_running();
        let is_running_in_band_command =
            model.block_list().is_writing_or_executing_in_band_command();

        if is_active_and_long_running
            && !is_running_in_band_command
            && model.block_list().is_bootstrapped()
        {
            // A long running command owns the pty: input goes to it, not the editor.
            return false;
        }

        true
    }

    pub fn is_long_running(&self) -> bool {
        let model = self.model.lock();
        model
            .block_list()
            .active_block()
            .is_active_and_long_running()
            && !model.is_read_only()
    }

    /// Like `is_long_running`, but also requires the user to be in control of the command
    /// (i.e. the user ran it, or took it over from the agent). Returns `false` for commands
    /// that are currently being driven by the agent.
    pub fn is_long_running_and_user_controlled(&self) -> bool {
        let model = self.model.lock();
        let active_block = model.block_list().active_block();
        active_block.is_active_and_long_running() && !model.is_read_only()
    }

    pub fn was_ever_visible(&self) -> bool {
        self.was_ever_visible
    }

    pub fn content_element_height_lines(&self, app: &AppContext) -> Lines {
        element_size_at_last_frame(&self.content_element_position_id, self.window_id, app)
            .map(|size| Pixels::new(size.y()))
            .unwrap_or(self.size_info.pane_height_px())
            .to_lines(self.size_info.cell_height_px)
    }

    pub fn content_element_height_px(&self, app: &AppContext) -> f32 {
        element_size_at_last_frame(&self.content_element_position_id, self.window_id, app)
            .map(|size| size.y())
            .unwrap_or(self.size_info.pane_height_px().as_f32())
    }

    pub fn content_element_width_px(&self, app: &AppContext) -> f32 {
        element_size_at_last_frame(&self.content_element_position_id, self.window_id, app)
            .map(|size| size.x())
            .unwrap_or(self.size_info.pane_height_px().as_f32())
    }

    pub fn set_show_pane_accent_border(
        &mut self,
        show_accent_border: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        self.pane_configuration.update(ctx, |pane_config, ctx| {
            pane_config.set_show_accent_border(show_accent_border, ctx);
            ctx.notify();
        });
    }

    /// Handles a file-tree drag-and-drop onto the terminal by piping the dropped text
    /// through the same path as user-typed characters for the active command.
    pub fn handle_file_tree_drop_on_active_command(
        &mut self,
        text: &str,
        ctx: &mut ViewContext<Self>,
    ) {
        self.typed_characters_on_terminal(text, ctx);
    }

    pub fn set_pending_command(&self, exec: &str, ctx: &mut ViewContext<Self>) {
        self.input.update(ctx, |input, ctx| {
            input.set_pending_command(exec, ctx);
        })
    }

    pub fn input_size_at_last_frame(&self, app: &AppContext) -> Option<Vector2F> {
        app.element_position_by_id_at_last_frame(self.window_id, &self.input_position_id)
            .map(|bounds| bounds.size())
    }

    /// Dismisses any open tooltips on the grid, returning whether any were actually closed.
    pub fn dismiss_tooltips(&mut self, ctx: &mut ViewContext<Self>) -> bool {
        let was_open = self.is_any_tooltip_open();
        self.open_grid_link_tool_tip = None;
        self.open_secret_tool_tip = None;
        self.open_rich_content_link_tool_tip = None;
        if was_open {
            ctx.notify();
            // The mouse cursor may have been over the tooltip before it was dismissed. Reset it to
            // clear any lingering alternate pointers.
            ctx.reset_cursor();
        }
        was_open
    }

    fn is_any_tooltip_open(&self) -> bool {
        self.open_grid_link_tool_tip.is_some()
            || self.open_secret_tool_tip.is_some()
            || self.open_rich_content_link_tool_tip.is_some()
    }

    /// Recomputes the chip values for the Zap prompt (i.e. _not_ PS1).
    fn refresh_warp_prompt(&mut self, ctx: &mut ViewContext<Self>) {
        // Ask the per-repo sub-model to re-fetch metadata so the chip values
        // reflect the latest git state (branch, diff stats, etc.).
        #[cfg(feature = "local_fs")]
        if let Some(handle) = &self.git_repo_status {
            handle.update(ctx, |model, ctx| {
                model.refresh_metadata(ctx);
            });
        }

        self.input.update(ctx, |input, ctx| {
            input.update_prompt_display_chips(ctx);
        });

        self.current_prompt.update(ctx, |prompt_type, ctx| {
            if let PromptType::Dynamic { prompt } = prompt_type {
                prompt.update(ctx, |current_prompt, ctx| {
                    current_prompt
                        .update_context(self.model.lock().block_list().active_block(), ctx);
                });
            }
        });
    }

    pub fn current_state(&self) -> TerminalViewStateChange {
        self.current_state
    }

    #[cfg(feature = "integration_tests")]
    pub fn current_prompt(&self) -> ModelHandle<PromptType> {
        self.current_prompt.clone()
    }

    fn set_current_state(&mut self, new_state: TerminalViewState, ctx: &mut ViewContext<Self>) {
        self.current_state = TerminalViewStateChange {
            state: new_state,
            timestamp: Instant::now(),
        };

        ctx.emit(Event::TerminalViewStateChanged);

        // Notify pane header to re-render (error indicator may change).
        self.pane_configuration.update(ctx, |config, ctx| {
            config.notify_header_content_changed(ctx);
        });
    }

    fn maybe_emit_terminal_view_state_changed_for_long_running_block(
        &mut self,
        ctx: &mut ViewContext<Self>,
    ) {
        if self.did_notify_long_running || !self.is_long_running() {
            return;
        }

        self.did_notify_long_running = true;
        ctx.emit(Event::TerminalViewStateChanged);
        self.update_pane_configuration(ctx);

        // Redetermine focus when the block becomes long-running. This recovers focus for
        // queued commands: when the previous block completes, focus moves to the input box
        // (because no new block is live yet), and nothing moves it back once the queued
        // block starts. By the time we arrive here `is_active_and_long_running()` is true,
        // so `redetermine_global_focus` correctly returns focus to the terminal view.
        //
        // Skip this pre-bootstrap: long-running pre-bootstrap blocks (e.g. a `.zshrc` that
        // issues a `read` prompt) need the input box to remain focused so the user can type
        // a response to unblock bootstrap.
        if self.model.lock().block_list().is_bootstrapped() {
            self.redetermine_terminal_focus(ctx);
        }
    }

    fn on_user_block_completed(&mut self) {
        {
            self.model
                .lock()
                .clear_pending_warp_initiated_control_mode();
        }
        self.model.lock().end_notify_on_ssh_login_complete();
    }

    fn active_block_is_considered_remote(&self, app: &AppContext) -> bool {
        let model = self.model.lock();
        let active_block = model.block_list().active_block();
        self.is_block_considered_remote(
            active_block.session_id(),
            Some(&active_block.command_to_string()),
            app,
        )
    }

    /// Returns true if the block is considered remote.
    ///
    /// Note that we don't know for sure if a block is remote, because we can only detect
    /// warpified remote blocks.
    ///
    /// For some organizations, we accept a regex list that we run against commands to
    /// further make the determination.
    fn is_block_considered_remote(
        &self,
        session_id: Option<SessionId>,
        command: Option<&str>,
        app: &AppContext,
    ) -> bool {
        let is_warpified_remote = session_id
            .map(|id| {
                self.sessions
                    .as_ref(app)
                    .get(id)
                    .map(|session| !session.is_local())
                    .unwrap_or_default()
            })
            .unwrap_or_default();

        if is_warpified_remote {
            return true;
        }

        // If there's a command present and this user is subject to the regex list policy from their
        // organization, check the command against the regex list.

        let Some(command) = command else {
            return false;
        };

        if UserWorkspaces::as_ref(app).is_ai_allowed_in_remote_sessions() {
            // We don't check any regexes if the user is allowed to run AI in remote sessions.
            return false;
        }

        let remote_session_regex_list = UserWorkspaces::as_ref(app).get_remote_session_regex_list();

        // First check if the command matches any of the regexes in the list.
        if remote_session_regex_list
            .iter()
            .any(|regex| regex.is_match(command))
        {
            return true;
        }

        // Then check if there's an alias for the top level command that matches the regex.
        let Some(session_id) = session_id else {
            return false;
        };
        let Some(session) = self.sessions.as_ref(app).get(session_id) else {
            return false;
        };
        let escape_char = session.shell_family().escape_char();
        let Some(top_level_command) =
            warp_completer::parsers::simple::top_level_command(command, escape_char)
        else {
            return false;
        };
        let Some(alias) = session.alias_value(top_level_command.as_str()) else {
            return false;
        };

        if remote_session_regex_list
            .iter()
            .any(|regex| regex.is_match(alias))
        {
            return true;
        }

        false
    }
}

impl TerminalView {
    // Redundantly issues resize changes to increase the chances that the alt-screen program
    // gets the latest winsize when it has a resize handler setup.
    //
    // When the alt-screen is activated, the terminal size changes because the blocklist has
    // padding that the alt-screen doesn't. So we do this to avoid a race condition between
    // (1) resizing right after swapping terminal modes, and
    // (2) the alt-screen app registering its resize handler
    #[cfg(feature = "local_tty")]
    fn resize_alt_screen_redundantly(&mut self, ctx: &mut ViewContext<Self>) {
        use futures_lite::StreamExt;

        // Resize twice, half a second apart.
        ctx.spawn_stream_local(
            async_io::Timer::interval(Duration::from_millis(500)).take(2),
            |view, _, ctx| {
                let model = view.model.lock();

                // If the alt-screen was exited since the timer expired,
                // there's nothing to do.
                if !model.is_alt_screen_active() {
                    return;
                }

                let correct_size_info = *view.size_info;
                let active_command = model
                    .block_list()
                    .active_block()
                    .top_level_command(view.sessions.as_ref(ctx));

                // Drop the lock since the resize methods will take an explicit lock.
                drop(model);

                // This is a workaround for alt-screen programs that _cache_ resizes during init
                // but don't actually redraw the contents. For example, we've seen this happen with
                // certain emacs setups. So we fake a winsize before immediately correcting it to
                // invalidate that cache.
                if active_command
                    .is_some_and(|cmd| ALT_SCREEN_APPS_WITH_RESIZE_PROBLEMS.contains(cmd.as_str()))
                {
                    let mut wrong_size_info = *view.size_info;
                    wrong_size_info.pane_width_px += 1.;
                    view.resize_internal(
                        SizeUpdateBuilder::for_refresh(wrong_size_info).build(view, ctx),
                        ctx,
                    );
                }

                // Send the resize as a refresh to force a size update.
                view.resize_internal(
                    SizeUpdateBuilder::for_refresh(correct_size_info).build(view, ctx),
                    ctx,
                );
            },
            |_, _| {},
        );
    }

    #[cfg(not(target_family = "wasm"))]
    pub(crate) fn remove_plugin_instructions_block(
        &mut self,
        block_handle: ViewHandle<plugin_instructions_block::PluginInstructionsBlock>,
        ctx: &mut ViewContext<Self>,
    ) {
        let block_id = block_handle.id();
        self.rich_content_views
            .retain(|rich_content| rich_content.view_id() != block_id);
        self.model
            .lock()
            .block_list_mut()
            .remove_rich_content(block_id);
        ctx.notify();
    }

    #[cfg(not(target_family = "wasm"))]
    pub(super) fn on_shell_determined(&self, ctx: &mut ViewContext<Self>) {
        // Start a timer for the initial session bootstrapping, so that we can log and show a
        // banner to the user if the bootstrapping takes too long
        self.start_bootstrap_timer(BOOTSTRAP_FAILED_DURATION, ctx);
    }
    pub fn has_pending_command_or_awaiting_completion(&self, ctx: &AppContext) -> bool {
        self.awaiting_pending_command_completion || self.input.as_ref(ctx).has_pending_command()
    }

    pub fn size_info(&self) -> &SizeInfo {
        &self.size_info
    }

    pub fn colors(&self) -> &color::List {
        &self.colors
    }

    pub fn override_colors(&self) -> color::OverrideList {
        let override_colors = self.model.lock().override_colors();
        override_colors
    }

    fn appearance<'a>(&self, ctx: &'a ViewContext<Self>) -> &'a Appearance {
        Appearance::as_ref(ctx)
    }

    fn refresh_size(&mut self, ctx: &mut ViewContext<Self>) {
        self.resize_internal(
            SizeUpdateBuilder::for_refresh(*self.size_info).build(self, ctx),
            ctx,
        )
    }

    fn resize_internal(&mut self, size_update: SizeUpdate, ctx: &mut ViewContext<Self>) {
        // If this isn't an actionable resize, there's nothing to do.
        if !(size_update.anything_changed() || size_update.is_refresh()) {
            return;
        }

        let new_size = size_update.new_size.pane_size_px();
        if new_size.x() == 0. || new_size.y() == 0. {
            log::info!("Tried to resize with size {new_size:?}. Skipping resize");
            return;
        }

        // Update model with new size info.
        self.model.lock().resize(size_update);
        self.find_model.update(ctx, |find_model, ctx| {
            find_model.rerun_find_on_active_grid(ctx);
        });
        // Resizing the model already clears selected text, but
        // we also need to clear selections in any rich content blocks (e.g. AI blocks).
        if size_update.rows_or_columns_changed() {
            self.clear_selected_text(ctx);
        }

        // Update view data with new size info.
        self.input.update(ctx, |view, ctx| {
            view.set_size_info(size_update.new_size, ctx);
            view.notify_and_notify_children(ctx);
        });
        self.inline_menu_positioner.update(ctx, |positioner, ctx| {
            positioner.set_size_info(size_update.new_size, ctx);
        });
        *self.size_info = size_update.new_size;
        self.update_scroll_position_locking(ScrollPositionUpdate::AfterResize, ctx);

        // Notify subscribers.
        ctx.emit(Event::Resize { size_update });
    }

    /// If we're a viewer eligible for viewer-driven sizing, report our natural
    /// terminal size to the sharer — but only when the resize was NOT caused by
    /// the sharer (which would create a loop).
    /// This handler is called after *every* terminal view layout with the
    /// size of the entire terminal (block_list + input OR alt-grid OR shared session viewer loading) as its
    /// argument.
    fn after_terminal_view_layout(&mut self, size: Vector2F, ctx: &mut ViewContext<Self>) {
        let size_update = SizeUpdateBuilder::after_layout(*self.size_info, size).build(self, ctx);
        self.resize_internal(size_update, ctx);

        // Update the height of the "gap" - the space we would need to clear
        // in the terminal to accommodate a clear or ctrl-L.
        let mut model = self.model.lock();
        let input_mode = *InputModeSettings::as_ref(ctx).input_mode.value();
        let gap_height_in_lines = match (
            model.is_alt_screen_active(),
            input_mode,
            model.block_list().active_gap(),
        ) {
            (false, InputMode::Waterfall, Some(_)) => {
                let last_frame_input_height = ctx
                    .element_position_by_id(self.input.as_ref(ctx).save_position_id())
                    .map_or(Pixels::zero(), |r| r.height().into_pixels());

                // If there is already a gap in waterfall mode, we can't use the block list element's size
                // to figure out the next gap and so we have to do some math to figure out
                // the space available for the clear.
                self.size_info.pane_height_px() - last_frame_input_height
            }
            (_, _, _) => {
                // If there is no gap, then the height of the next gap is just the
                // entire height of the block list or alt grid.
                Pixels::new(self.content_element_height_px(ctx))
            }
        }
        .to_lines(self.size_info.cell_height_px);
        model
            .block_list_mut()
            .set_next_gap_height_in_lines(gap_height_in_lines);
    }

    fn is_block_visible_locking(
        &self,
        block_index: BlockIndex,
        block_visibility: BlockVisibilityMode,
        input_mode: InputMode,
        app: &AppContext,
    ) -> bool {
        let model = self.model.lock();
        self.is_block_visible(
            block_index,
            model.block_list(),
            block_visibility,
            input_mode,
            app,
        )
    }

    // Whether a block is visible. We define a block to be visible if its command is in the
    // viewport.
    fn is_block_visible(
        &self,
        block_index: BlockIndex,
        block_list: &BlockList,
        block_visibility: BlockVisibilityMode,
        input_mode: InputMode,
        app: &AppContext,
    ) -> bool {
        self.viewport_state(block_list, input_mode, app)
            .is_block_in_view(block_index, block_visibility)
    }

    pub fn mark_as_visible(&mut self) {
        self.was_ever_visible = true;
    }

    pub fn set_active_session_state(
        &mut self,
        _state: ActiveSessionState,
        ctx: &mut ViewContext<Self>,
    ) {
        self.on_pane_state_change(ctx);
    }

    fn toggle_left_panel_file_tree(&self, force_open: bool, ctx: &mut ViewContext<Self>) {
        ctx.emit(Event::ToggleLeftPanel {
            target_view: LeftPanelTargetView::FileTree,
            force_open,
        });
    }

    pub fn shell_family(&self, ctx: &mut ViewContext<Self>) -> ShellFamily {
        self.active_block_session_id()
            .and_then(|session_id| self.sessions.as_ref(ctx).get(session_id))
            .map(|session| session.shell().shell_type().into())
            .unwrap_or_else(|| {
                SessionSettings::handle(ctx).read(ctx, |settings, _| {
                    settings
                        .new_session_shell_override
                        .value()
                        .clone()
                        .unwrap_or_default()
                        .shell_family()
                })
            })
    }

    fn has_active_cli_agent_session(&self, ctx: &AppContext) -> bool {
        CLIAgentSessionsModel::as_ref(ctx)
            .session(self.view_id)
            .is_some()
    }

    fn is_inverted_blocklist(&self, ctx: &ViewContext<Self>) -> bool {
        let input_mode = *InputModeSettings::as_ref(ctx).input_mode.value();
        input_mode.is_inverted_blocklist()
    }

    fn input_is_on_git_branch(&self, model: &TerminalModel) -> bool {
        PromptPosition::Input
            .block(model)
            .and_then(Block::git_branch)
            .is_some()
    }

    fn is_rprompt_shown(&self, model: &TerminalModel) -> bool {
        model
            .block_list()
            .active_block()
            .should_display_rprompt(&self.size_info)
    }

    /// Closes all overlays managed by the terminal view and its input. Does not change what
    /// element is focused.
    pub fn close_overlays(&mut self, ctx: &mut ViewContext<Self>) {
        self.close_context_menu(ctx, false);
        self.close_block_filter_editor(ctx);
        self.close_find_bar(ctx);
        self.input.update(ctx, |input, ctx| {
            input.close_overlays(true, ctx);
        });
    }

    fn alt_mouse_action(&mut self, mouse_state: &MouseState, ctx: &mut ViewContext<Self>) {
        let escape_sequences = mouse_state
            .to_escape_sequence(self.model.lock().deref())
            .unwrap();
        self.write_user_bytes_to_pty(escape_sequences, ctx);
    }

    /// Zap:若当前活动 block 所属会话是 remote-server 会话,返回其 `HostId`。
    ///
    /// 用于在终端里 Ctrl/Cmd+点击文件路径时,判断应当走本地还是远端 buffer-sync
    /// 打开流程。非 remote-server 会话返回 `None`(保持本地行为不变)。
    #[cfg(all(feature = "local_tty", feature = "local_fs"))]
    fn active_session_remote_host_id(&self, ctx: &AppContext) -> Option<warp_core::HostId> {
        #[cfg(not(target_family = "wasm"))]
        {
            if !FeatureFlag::SshRemoteServer.is_enabled() {
                return None;
            }
            let session_id = self.active_block_session_id()?;
            let mgr = RemoteServerManager::handle(ctx);
            mgr.as_ref(ctx).host_id_for_session(session_id).cloned()
        }
        #[cfg(target_family = "wasm")]
        {
            let _ = ctx;
            None
        }
    }

    pub fn toggle_snackbar_in_active_pane(&mut self, ctx: &mut ViewContext<Self>) {
        self.show_snackbar = !self.show_snackbar;

        send_telemetry_from_ctx!(
            TelemetryEvent::ToggleSnackbarInActivePane {
                show_snackbar: self.show_snackbar
            },
            ctx
        );

        ctx.notify()
    }

    #[cfg(test)]
    pub fn clear_buffer_for_testing(&mut self, ctx: &mut ViewContext<Self>) {
        self.clear_buffer(ctx);
    }

    fn clear_buffer(&mut self, ctx: &mut ViewContext<Self>) {
        self.clear_selected_blocks(ctx);

        // Focus the appropriate part of the terminal view (possibly a
        // long-running block, possibly the input field) depending on its
        // current state.
        self.redetermine_global_focus(ctx);

        self.model.lock().clear_screen(ClearMode::ResetAndClear);
        self.find_model.update(ctx, |find_model, ctx| {
            find_model.clear_matches(ctx);
        });

        self.block_list_mouse_states.label_mouse_states.clear();
        self.block_list_mouse_states.bookmark_mouse_states.clear();
        self.block_list_mouse_states.filter_mouse_states.clear();
        self.bookmarked_blocks.clear();

        self.rich_content_views.clear();

        // Clear screen will remove all blocks except the started block so insert
        // the label mouse state here to make sure this is handled.
        self.block_list_mouse_states
            .label_mouse_states
            .insert(BlockIndex::zero(), Default::default());
        self.block_list_mouse_states
            .bookmark_mouse_states
            .insert(BlockIndex::zero(), Default::default());
        self.block_list_mouse_states
            .filter_mouse_states
            .insert(BlockIndex::zero(), Default::default());

        self.update_find_selection(ctx);

        // don't consider the terminal view to be in an error state if we cmd+k
        // the failing block away
        if matches!(self.current_state.state, TerminalViewState::Errored) {
            self.set_current_state(TerminalViewState::Normal, ctx);
        }

        self.input.update(ctx, |input, ctx| {
            input
                .editor()
                .update(ctx, |editor, ctx| editor.clear_autosuggestion(ctx))
        });
        // Note: we set this here since clear_screen at the TerminalModel and BlockList levels is
        // called much more often (on every new session/block it seems), and we only want to track explicit
        // clear screen actions e.g. Cmd-k.
        self.model.lock().blocklist_has_been_cleared = true;
        ctx.emit(Event::BlockListCleared);

        // If we're currently in a subshell, add another flag to indicate that because we just
        // cleared the existing one.
        if let Some(session) = self
            .active_block_session_id()
            .and_then(|id| self.sessions.as_ref(ctx).get(id))
        {
            if let Some(info) = session.subshell_info() {
                self.warpify_state
                    .add_subshell_separator(info, self.model.clone(), ctx);
            }
        }

        // No more restored blocks, since we just cleared the buffer
        log::info!("Clearing buffer.  resetting any_session_contains_restored_remote_blocks");
        self.any_session_contains_restored_remote_blocks = false;

        // Since we just cleared blocks, we can just look at the state of the active block
        self.any_session_contains_remote_blocks = self.active_block_is_considered_remote(ctx);

        ctx.notify();
    }

    pub fn full_prompt(&self, app: &AppContext) -> String {
        self.input.as_ref(app).prompt_and_rprompt_text(app).0
    }

    pub fn prompt_elements(&self, app: &AppContext) -> SessionNavigationPromptElements {
        self.input.as_ref(app).create_prompt_elements(app)
    }

    pub fn session_command_context(&self, _app: &AppContext) -> CommandContext {
        let model = self.model.lock();
        let block_list = model.block_list();

        // Fall back to existing command context logic for terminal blocks
        let active_block = block_list.active_block();
        let last_block = block_list.last_non_hidden_block();

        match (active_block.is_active_and_long_running(), last_block) {
            // There is an active block running, so we should return the running command.
            (true, _) => CommandContext::RunningCommand {
                running_command: active_block.command_to_string(),
            },
            // There is not active block, so we try to retrieve the last non-hidden block and get its command and timestamp.
            (false, Some(last_block)) => {
                let last_run_command = last_block.command_to_string();

                let mins_since_completion = last_block.completed_ts().map(|completed_ts| {
                    let now = chrono::Local::now();
                    let diff = now.signed_duration_since(*completed_ts);
                    diff.num_minutes()
                });
                CommandContext::LastRunCommand {
                    last_run_command,
                    mins_since_completion,
                }
            }
            // There is no active block and no last non-hidden block, so it is an empty session with no CommandContext.
            (false, None) => CommandContext::None,
        }
    }

    fn command_search_from_input(&mut self, ctx: &mut ViewContext<Self>) {
        send_telemetry_from_ctx!(TelemetryEvent::InputCommandSearch, ctx);
        ctx.emit(Event::ShowCommandSearch(Default::default()))
    }

    fn toggle_input_hint_text(&mut self, ctx: &mut ViewContext<Self>) {
        let new_val = InputSettings::handle(ctx).update(ctx, |input_settings, ctx| {
            report_if_error!(input_settings.show_hint_text.toggle_and_save_value(ctx));
            *input_settings.show_hint_text
        });

        // Send the same telemetry event that we do from the features page to make data analysis easier.
        send_telemetry_from_ctx!(
            // We purposely keep the FeaturesPageAction event, even though we have moved the setting to AI settings.
            TelemetryEvent::FeaturesPageAction {
                action: "ToggleShowInputHintText".to_string(),
                value: new_val.to_string()
            },
            ctx
        );
    }

    fn edit_prompt(&mut self, ctx: &mut ViewContext<Self>) {
        ctx.emit(Event::OpenPromptEditor);
    }

    fn input_command(&mut self, ctx: &mut ViewContext<Self>, command: String) {
        send_telemetry_from_ctx!(
            TelemetryEvent::ReinputCommands(self.selected_blocks.cardinality()),
            ctx
        );
        self.input.update(ctx, |input, ctx| {
            input.replace_buffer_content((command).trim(), ctx);
            ctx.focus_self();
        });
    }

    fn is_navigated_away_from_window(&self, ctx: &mut ViewContext<Self>) -> bool {
        let active_window = ctx.windows().active_window();
        Some(ctx.window_id()) != active_window
    }

    fn is_block_active_and_running(&self, model: &TerminalModel, block_index: BlockIndex) -> bool {
        let active_block = model.block_list().active_block();
        active_block.index() == block_index && active_block.is_active_and_long_running()
    }

    /// Returns the CLI agent currently active in this terminal, if any.
    pub fn active_cli_agent(&self, ctx: &AppContext) -> Option<super::CLIAgent> {
        if !FeatureFlag::HoaCodeReview.is_enabled() {
            return None;
        }

        CLIAgentSessionsModel::as_ref(ctx)
            .session(self.view_id)
            .map(|s| s.agent)
    }

    /// Returns `true` if CLI agent rich input is currently open.
    pub fn is_cli_agent_rich_input_open(&self, ctx: &AppContext) -> bool {
        CLIAgentSessionsModel::as_ref(ctx).is_input_open(self.view_id)
    }

    /// Appends `text` to CLI agent rich input and focuses it.
    fn append_to_rich_input(&mut self, text: &str, ctx: &mut ViewContext<Self>) {
        self.input.update(ctx, |input, ctx| {
            input.append_to_buffer(text, ctx);
        });
        self.focus_input_box(ctx);
    }

    /// Sends `text` to the active CLI agent, routing to rich input when it is open
    /// or directly to the PTY when it is closed.
    ///
    /// Returns `Some(CliAgentRouting)` indicating how the text was sent, or
    /// `None` if no CLI agent is active.
    pub fn try_send_text_to_cli_agent_or_rich_input(
        &mut self,
        text: String,
        ctx: &mut ViewContext<Self>,
    ) -> Option<CliAgentRouting> {
        self.active_cli_agent(ctx)?;
        if self.is_cli_agent_rich_input_open(ctx) {
            self.append_to_rich_input(&text, ctx);
            Some(CliAgentRouting::RichInput)
        } else {
            self.write_to_pty(text.into_bytes(), ctx);
            self.focus_terminal(ctx);
            Some(CliAgentRouting::Pty)
        }
    }

    fn handle_theme_change(&mut self, ctx: &mut ViewContext<Self>) {
        let appearance = Appearance::as_ref(ctx);
        let colors = color::List::from(&appearance.theme().clone().into());
        let mut model = self.model.lock();
        model.update_colors(colors);
        self.colors = colors;
        ctx.notify();
    }

    fn handle_reporting_settings_event(
        &mut self,
        _evt: &AltScreenReportingChangedEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        ctx.notify();
    }

    fn block_prompt(model: &TerminalModel, sessions: &Sessions, block_index: BlockIndex) -> String {
        let block = match model.block_list().block_at(block_index) {
            None => return String::new(),
            Some(block) => block,
        };

        let mut prompt = if block.honor_ps1() {
            block.prompt_contents_to_string(false)
        } else if block.prompt_snapshot().is_some() {
            // Note that we're checking not only for the flag being enabled but also ensuring the
            // prompt_snapshot is defined. This is because some historical blocks from the restored
            // session may not have yet their prompt_snapshot value, and we still want to show them
            // nicely.
            block
                .prompt_snapshot()
                .map(|prompt| prompt.to_string())
                .unwrap_or_default()
        } else {
            let session = block
                .session_id()
                .and_then(|session_id| sessions.get(session_id));
            let user_and_host_name_string = session.as_ref().and_then(|session| {
                prompt::user_and_host_name_string(
                    session.session_type().clone(),
                    session.hostname(),
                    session.user(),
                )
            });
            let home_dir = session
                .and_then(|session| session.home_dir().map(|directory| directory.to_owned()));

            format!(
                "{}{}{}{}{}",
                block
                    .conda_env()
                    .map_or_else(String::new, |b| format!("({b}) ")),
                block
                    .virtual_env_short_name()
                    .map_or_else(String::new, |b| format!("({b}) ")),
                user_and_host_name_string.unwrap_or_default(),
                prompt::display_path_string(block.pwd(), home_dir.as_deref()),
                block
                    .git_branch()
                    .map_or_else(String::new, |b| format!(" git:({b})")),
            )
        };

        // On Local and Dev channels, append an indicator when NLD was overridden.
        // Skip the honor_ps1 case since there's no good place to display the extra text.
        if !block.honor_ps1() && block.nld_overridden() && ChannelState::enable_debug_features() {
            prompt.push_str(" (nld overridden)");
        }

        prompt
    }

    /// Returns the duration as an std::time::Duration struct
    fn block_duration(&self, serialized_block: &SerializedBlock) -> Option<Duration> {
        (serialized_block.completed_ts? - serialized_block.start_ts?)
            .to_std()
            .ok()
    }

    fn block_duration_text(model: &TerminalModel, block_index: BlockIndex) -> Option<String> {
        model
            .block_list()
            .block_at(block_index)?
            .formatted_duration_string()
    }

    fn block_start_and_completed_ts(model: &TerminalModel, block_index: BlockIndex) -> String {
        let block = match model.block_list().block_at(block_index) {
            None => return String::new(),
            Some(block) => block,
        };

        let start = block.start_ts().map_or_else(String::new, |b| {
            format!("Started at: {}", b.format("%a %b %-d at %-I:%M %p"))
        });
        let end = block.completed_ts().map_or_else(String::new, |b| {
            format!("\nCompleted at: {}", b.format("%a %b %-d at %-I:%M %p"))
        });
        format!("{start}{end}")
    }

    pub fn pwd(&self) -> Option<String> {
        self.active_block_metadata
            .as_ref()
            .and_then(BlockMetadata::current_working_directory)
            .map(|pwd| pwd.to_string())
    }

    pub fn pwd_if_local(&self, ctx: &AppContext) -> Option<String> {
        self.active_session_path_if_local(ctx)
            .map(|path| path.to_string_lossy().into_owned())
    }

    pub fn shell_launch_data_if_local(&self, ctx: &AppContext) -> Option<ShellLaunchData> {
        if !FeatureFlag::ShellSelector.is_enabled() {
            return None;
        }

        let session_id = self.active_block_session_id()?;
        let Some(session) = self.sessions.as_ref(ctx).get(session_id) else {
            log::warn!("Expected to have session for session ID {session_id:?}, but doesn't exist");
            return None;
        };
        if !session.is_local() {
            return None;
        }

        session.launch_data().cloned()
    }

    fn is_waterfall_gap_mode(&self, model: &TerminalModel, app: &AppContext) -> bool {
        let input_mode = *InputModeSettings::as_ref(app).input_mode.value();
        self.viewport_state(model.block_list(), input_mode, app)
            .is_waterfall_gap_mode()
    }

    #[cfg(feature = "integration_tests")]
    pub fn content_element_position_id(&self) -> &String {
        &self.content_element_position_id
    }

    /// Returns true when cursor rendering should be suppressed because the
    /// CLI agent rich input is open.
    fn should_hide_cli_agent_cursor_cell(&self, app: &AppContext) -> bool {
        CLIAgentSessionsModel::as_ref(app)
            .session(self.view_id)
            .is_some_and(|s| matches!(s.input_state, CLIAgentInputState::Open { .. }))
    }

    pub fn waterfall_background_position_id(&self) -> String {
        format!("waterfall_background__{}", self.view_id)
    }

    pub fn terminal_position_id(&self) -> String {
        self.position_id.clone()
    }

    // Invokes the on_next_frame_drawn API to time from the provided block started at to the moment
    // the frame is drawn.
    // It doesn't matter when this method is called, as long as it's before the next frame is drawn.
    fn install_block_latency_telemetry_callback(
        &mut self,
        block_latency_data: BlockLatencyData,
        ctx: &mut ViewContext<Self>,
    ) {
        let session_info = self
            .active_block_session_id()
            .and_then(|session_id| self.sessions.as_ref(ctx).get(session_id))
            .map(|session| {
                let shell_name = session.shell().shell_type().name();
                (session.is_legacy_ssh_session(), shell_name)
            });

        if let Some((is_ssh, shell)) = session_info {
            let auth_state = self.auth_state.clone();
            let executor = ctx.background_executor().clone();
            ctx.on_next_frame_drawn(move || {
                let block_event = TelemetryEvent::BaselineCommandLatency(BlockLatencyInfo {
                    command: block_latency_data.command,
                    shell,
                    is_ssh,
                    // The execution time is from the time the block started (i.e. user hit
                    // enter) to when the first frame after the block completed is finished
                    // drawing.
                    execution_ms: block_latency_data.started_at.elapsed().as_millis() as u64,
                });
                send_telemetry_on_executor!(auth_state, block_event, executor);
            })
        } else {
            log::warn!("Could not log block latency telemetry since session info was none");
        }
    }

    #[allow(unused_variables)]
    fn get_shell_starter_local(&self, ctx: &mut ViewContext<Self>) -> Option<(String, ShellType)> {
        #[cfg(feature = "local_tty")]
        {
            // TODO(CORE-2300): This appears to be used for invoking env vars.
            // Before we close out CORE-2300, we should evaluate if we need to add
            // shell info here.
            let shell_starter = get_shell_starter(None, &self.auth_state, ctx)?;
            let shell_path = match &shell_starter {
                ShellStarter::Direct(direct_shell_starter)
                | ShellStarter::MSYS2(direct_shell_starter) => direct_shell_starter
                    .shell_path()
                    .to_string_lossy()
                    .to_string(),
                ShellStarter::DockerSandbox(docker_shell_starter) => docker_shell_starter
                    .direct
                    .shell_path()
                    .to_string_lossy()
                    .to_string(),
                ShellStarter::Wsl(wsl_shell_starter) => wsl_shell_starter.shell_path(),
            };
            Some((shell_path, shell_starter.shell_type()))
        }

        #[cfg(not(feature = "local_tty"))]
        None
    }

    fn cursor_position_id(&self) -> String {
        self.cursor_position_id.clone()
    }

    pub fn propagate_password_request(&mut self, ctx: &mut ViewContext<Self>) {
        ctx.emit(Event::FileUploadPasswordPending)
    }

    pub fn propagate_upload_finished_event(
        &mut self,
        exit_code: ExitCode,
        ctx: &mut ViewContext<Self>,
    ) {
        ctx.emit(Event::FileUploadFinished(exit_code))
    }

    /// Parses the shell launch data and sets the necessary fields so a shell
    /// indicator is rendered in the tab bar and pane header. Does nothing on
    /// non-Windows platforms.
    pub fn on_active_shell_launch_data_updated(
        &mut self,
        shell_launch_data: Option<ShellLaunchData>,
        ctx: &mut ViewContext<Self>,
    ) {
        if !cfg!(windows) {
            return;
        }

        let shell_indicator_type = shell_launch_data
            .as_ref()
            .and_then(|data| ShellIndicatorType::try_from(data).ok());
        self.shell_indicator_type = shell_indicator_type;
        self.shell_detail = shell_launch_data.map(|launch_data| launch_data.shell_detail());

        // Notify pane header to re-render with updated shell indicator.
        self.pane_configuration.update(ctx, |config, ctx| {
            config.notify_header_content_changed(ctx);
        });
    }

    pub fn shell_indicator_type(&self) -> Option<ShellIndicatorType> {
        self.shell_indicator_type
    }

    fn show_initialization_block(&mut self) {
        self.model
            .lock()
            .block_list_mut()
            .set_show_bootstrap_block(true);
    }
}

impl Entity for TerminalView {
    type Event = Event;
}

impl TypedActionView for TerminalView {
    type Action = TerminalAction;

    fn action_accessibility_contents(
        &mut self,
        action: &TerminalAction,
        ctx: &mut ViewContext<Self>,
    ) -> ActionAccessibilityContent {
        use ActionAccessibilityContent::*;
        use TerminalAction::*;

        match action {
            BlockHover(_)
            | BlockSnackbarHover { .. }
            | BlockNearSnackbarHover { .. }
            | MaybeLinkHover { .. } => Empty,
            BlockTextSelect(_) => {
                let semantic_selection = SemanticSelection::as_ref(ctx);
                let model = self.model.lock();
                model
                    .selection_to_string(semantic_selection, self.is_inverted_blocklist(ctx), ctx)
                    .map_or(Empty, |selected| {
                        Custom(AccessibilityContent::new_without_help(
                            selected,
                            WarpA11yRole::TextRole,
                        ))
                    })
            }
            BlockSelect { .. }
            | SelectPriorBlock
            | SelectNextBlock
            | SelectBookmarkUp
            | SelectBookmarkDown
            | Up
            | Down
            | JumpToBookmark(_)
            | ScrollToTopOfBlock { topmost_block: _ } => {
                if let Some(content) = self
                    .selected_blocks
                    .tail()
                    .and_then(|index| self.selected_block_accessibility_content(index))
                {
                    Custom(content)
                } else {
                    Empty
                }
            }
            BookmarkBlock(_) | BookmarkSelectedBlock => {
                Custom(AccessibilityContent::new_without_help(
                    "Toggle Bookmark block",
                    WarpA11yRole::TextRole,
                ))
            }
            ExpandBlockSelectionAbove | ExpandBlockSelectionBelow => {
                if let Some(mut content) = self
                    .selected_blocks
                    .tail()
                    .and_then(|index| self.selected_block_accessibility_content(index))
                {
                    let num_selected_text =
                        format!("Selected {} blocks.", self.num_non_hidden_selected_blocks());
                    content.value = format!("{}\n{}", num_selected_text, content.value);
                    Custom(content)
                } else {
                    Empty
                }
            }
            SelectAllBlocks => Custom(AccessibilityContent::new_without_help(
                format!(
                    "Selected all {} blocks.",
                    self.num_non_hidden_selected_blocks()
                ),
                WarpA11yRole::TextRole,
            )),
            ScrollToBottomOfSelectedBlocks => Custom(AccessibilityContent::new_without_help(
                "Scrolled to bottom of selected block".to_string(),
                WarpA11yRole::TextRole,
            )),
            ScrollToTopOfSelectedBlocks => Custom(AccessibilityContent::new_without_help(
                "Scrolled to top of selected block".to_string(),
                WarpA11yRole::TextRole,
            )),
            ScrollToBottomOfOverhangingBlock(_) => Custom(AccessibilityContent::new_without_help(
                "Scrolled to bottom of bottommost visible block".to_string(),
                WarpA11yRole::TextRole,
            )),
            CopyOutputs => {
                let mut outputs = vec![];
                self.with_non_hidden_selected_blocks(
                    |block| {
                        outputs.push(format!(
                            "Block {}.\nOutput: {}",
                            block.index(),
                            block.output_to_string()
                        ));
                    },
                    ctx,
                );
                let text = format!(
                    "Copied {} block outputs.\n{}",
                    outputs.len(),
                    outputs.join("\n")
                );
                Custom(AccessibilityContent::new_without_help(
                    text,
                    WarpA11yRole::TextRole,
                ))
            }
            Copy => {
                let mut blocks = vec![];
                self.with_non_hidden_selected_blocks(
                    |block| {
                        blocks.push(format!(
                            "Block {}: {}. Output: {}",
                            block.index(),
                            block.command_to_string(),
                            block.output_to_string()
                        ));
                    },
                    ctx,
                );
                let text = format!("Copied {} blocks.\n{}", blocks.len(), blocks.join("\n"));
                Custom(AccessibilityContent::new_without_help(
                    text,
                    WarpA11yRole::TextRole,
                ))
            }
            FocusInputAndClearSelection => {
                Custom(AccessibilityContent::new(
                    crate::i18n::t_or(INPUT_A11Y_LABEL_KEY, INPUT_A11Y_LABEL_KEY),
                    // TODO (a11y) use bindings from user settings
                    crate::i18n::t_or(INPUT_A11Y_HELPER_KEY, INPUT_A11Y_HELPER_KEY),
                    WarpA11yRole::TextareaRole,
                ))
            }
            KeyDown(key) => {
                let label = if key.eq("\x1b") {
                    crate::i18n::t_or(INPUT_A11Y_LABEL_KEY, INPUT_A11Y_LABEL_KEY)
                } else {
                    key.to_string()
                };
                Custom(AccessibilityContent::new_without_help(
                    label,
                    WarpA11yRole::TextareaRole,
                ))
            }
            OpenBlockFilterEditor(block_index) => Custom(AccessibilityContent::new_without_help(
                format!("Open block filter editor for block {block_index}"),
                WarpA11yRole::TextRole,
            )),
            ShowInitializationBlock => Custom(AccessibilityContent::new_without_help(
                "Showed initialization block",
                WarpA11yRole::TextareaRole,
            )),
            ShowWarpifySettings => Custom(AccessibilityContent::new_without_help(
                "Opened Warpify Settings",
                WarpA11yRole::ButtonRole,
            )),
            OpenFilesPalette { .. } => Custom(AccessibilityContent::new_without_help(
                "Opened file search palette",
                WarpA11yRole::ButtonRole,
            )),
            InsertCommandCorrection { .. }
            | BlockListContextMenu(_)
            | CloseContextMenu
            | Paste
            | MiddleClickOnGrid { .. }
            | MiddleClickOnInput
            | CopyCommands
            | MaybeHoverSecret { .. }
            | CopyGitBranch
            | ReinputCommands
            | ReinputCommandsWithSudo
            | ClearBuffer
            | Focus
            | ShowFindBar
            | PageUp
            | PageDown
            | Home
            | End
            | KeyboardSelectText(_)
            | ContextMenu(_)
            | SplitRight(_)
            | SplitLeft(_)
            | SplitDown(_)
            | SplitUp(_)
            | OpenGridLink(_)
            | OpenRichContentLink(_)
            | ToggleGridSecret { .. }
            | ToggleRichContentSecret { .. }
            | CopyGridSecret(_)
            | CopyRichContentSecret(_)
            | ShowInFileExplorer(_)
            | OpenFileInWarp(_)
            | CtrlD
            | CtrlC
            | ClearSelectionsWhenShellMode
            | Close
            | TypedCharacters(_)
            | UserInputSequence(_)
            | ControlSequence(_)
            | TriggerSubshellBootstrap
            | ShowSubshellBanner(_)
            | DismissWarpifyBanner(_)
            | OpenBlockListContextMenu
            | AliasExpansionBanner(_)
            | InsertMostRecentCommandCorrection
            | DragAndDropFiles(_)
            | WarpifySSHSession
            | ShowWarpifySshBanner(_, _)
            | NotifySshErrorBlock(_)
            | ToggleBlockFilterOnSelectedOrLastBlock(_)
            | SetMarkedText { .. }
            | ClearMarkedText => ActionAccessibilityContent::from_debug(),
            #[cfg(feature = "local_fs")]
            OpenCodeInWarp { .. } => ActionAccessibilityContent::from_debug(),
            OpenInWarpBanner(action) => self.open_in_warp_banner_accessibility_content(*action),
            PickRepoToOpen => Custom(AccessibilityContent::new_without_help(
                "Use file picker to select a git repository".to_owned(),
                WarpA11yRole::PopoverRole,
            )),
            // Below are actions that are most likely irrelevant to users or are very noisy and the
            // debug version shouldn't be announced.
            Scroll { .. }
            | AltScroll { .. }
            | ClickOnGrid { .. }
            | MaybeDismissToolTip { .. }
            | MaybeClearAltSelect
            | AltScreenContextMenu { .. }
            | AltSelect(_)
            | AltMouseAction(_)
            | ToggleMaximizePane
            | PromptContextMenu { .. }
            | OpenInputContextMenu { .. }
            | InputContextMenuItem(_)
            | NotificationsDiscoveryBanner(_)
            | NotificationsErrorBanner(_)
            | LegacySSHBanner(_)
            | ToggleSnackbarInActivePane
            | HyperlinkClick { .. }
            | AttemptLoginGatedFeature
            | StartFileDropTarget
            | StopFileDropTarget
            | RunNativeShellCompletions { .. }
            | ToggleCodeReviewPane { .. }
            | DismissCodeToolbeltTooltip
            | OpenInlineHistoryMenu => Empty,
        }
    }

    fn handle_action(&mut self, action: &TerminalAction, ctx: &mut ViewContext<Self>) {
        use TerminalAction::*;
        let input_mode = *InputModeSettings::as_ref(ctx).input_mode.value();

        match action {
            Scroll { delta } => self.scroll(*delta, ctx),
            AltScroll { delta } => self.alt_scroll(*delta, ctx),
            ScrollToTopOfBlock { topmost_block } => {
                self.jump_to_previous_command(*topmost_block, ctx)
            }
            ScrollToTopOfSelectedBlocks => self.scroll_to_top_of_topmost_selected_block(ctx),
            ScrollToBottomOfOverhangingBlock(overhanging_block) => {
                self.scroll_to_bottom_of_overhanging_block(overhanging_block, ctx)
            }
            ScrollToBottomOfSelectedBlocks => {
                self.scroll_to_bottom_of_bottommost_selected_block(ctx)
            }
            BlockTextSelect(select_action) => self.block_text_select(select_action, ctx),
            BlockSelect {
                action,
                should_redetermine_focus,
            } => self.block_select(action, *should_redetermine_focus, ctx),
            BlockHover(hover_action) => self.block_hover(hover_action, ctx),
            BlockSnackbarHover { is_hovered } => self.block_snackbar_hover(*is_hovered, ctx),
            BlockNearSnackbarHover { is_hovered } => {
                self.block_near_snackbar_hover(*is_hovered, ctx)
            }
            ClickOnGrid {
                position,
                modifiers,
            } => self.click_on_grid(position, modifiers, ctx),
            MaybeLinkHover {
                position,
                from_editor,
            } => self.maybe_link_hover(position, *from_editor, ctx),
            MaybeHoverSecret { secret_handle } => self.maybe_hover_secret(*secret_handle, ctx),
            MaybeDismissToolTip { from_keybinding } => {
                if !self.dismiss_tooltips(ctx) && *from_keybinding {
                    // If we are not dismissing the link tooltip, pass the esc escape sequence
                    // down to the terminal.
                    self.keydown_on_terminal("\u{1b}", ctx)
                }
            }
            MaybeClearAltSelect => {
                let mut model = self.model.lock();
                if model.alt_screen().selection().is_some() {
                    model.alt_screen_mut().clear_selection();
                    ctx.notify();
                }
            }
            AltSelect(select_action) => self.alt_select(select_action, ctx),
            AltScreenContextMenu { position } => self.alt_screen_context_menu(*position, ctx),
            AltMouseAction(mouse_state) => self.alt_mouse_action(mouse_state, ctx),
            BlockListContextMenu(menu_state) => self.block_list_context_menu(menu_state, ctx),
            CloseContextMenu => self.close_context_menu(ctx, true),
            Paste => self.paste(false, ctx),
            Copy => self.copy(ctx),
            CopyOutputs => self.copy_outputs(ctx),
            CopyCommands => self.copy_commands(ctx),
            CopyGitBranch => {
                let prompt_position = match self.selected_blocks.tail() {
                    Some(selected_block_index) => PromptPosition::Block(selected_block_index),
                    None => PromptPosition::Input,
                };
                self.copy_prompt(&prompt_position, &PromptPart::GitBranch, ctx)
            }
            ReinputCommands => self.reinput_commands(false, ctx),
            ReinputCommandsWithSudo => self.reinput_commands(true, ctx),
            ClearBuffer => self.clear_buffer(ctx),
            Focus => self.redetermine_global_focus(ctx),
            FocusInputAndClearSelection => self.focus_input_and_clear_selections(ctx),
            ShowFindBar => self.show_find_bar(ctx),
            SelectPriorBlock => {
                let _is_first_selection = self.selected_blocks.is_empty();
                match input_mode {
                    InputMode::PinnedToBottom | InputMode::Waterfall => {
                        self.select_less_recent_block(false /* is_shift_down */, ctx)
                    }
                    InputMode::PinnedToTop => {
                        self.select_more_recent_block(
                            true,  /* is_cmd_down */
                            false, /* is_shift_down */
                            ctx,
                        )
                    }
                }
            }
            SelectNextBlock => {
                match input_mode {
                    InputMode::PinnedToBottom | InputMode::Waterfall => self
                        .select_more_recent_block(
                            true,  /* is_cmd_down */
                            false, /* is_shift_down */
                            ctx,
                        ),
                    InputMode::PinnedToTop => {
                        self.select_less_recent_block(false /* is_shift_down */, ctx)
                    }
                }
            }
            Up => self.terminal_up(ctx),
            Down => self.terminal_down(ctx),
            PageUp => self.page_up(ctx),
            PageDown => self.page_down(ctx),
            Home => self.move_home(ctx),
            End => self.move_end(ctx),
            KeyboardSelectText(direction) => self.keyboard_select_text(ctx, direction),
            SelectBookmarkUp => match input_mode {
                InputMode::PinnedToBottom | InputMode::Waterfall => self.bookmark_up(ctx),
                InputMode::PinnedToTop => self.bookmark_down(ctx),
            },
            SelectBookmarkDown => match input_mode {
                InputMode::PinnedToBottom | InputMode::Waterfall => self.bookmark_down(ctx),
                InputMode::PinnedToTop => self.bookmark_up(ctx),
            },
            BookmarkSelectedBlock => self.bookmark_selected_block(ctx),
            UserInputSequence(bytes) => self.user_input_sequence(bytes, ctx),
            ControlSequence(bytes) => self.control_sequence_on_terminal(bytes, ctx),
            KeyDown(chars) => self.keydown_on_terminal(chars, ctx),
            TypedCharacters(chars) => self.typed_characters_on_terminal(chars, ctx),
            CtrlD => self.ctrl_d(ctx),
            CtrlC => self.handle_ctrl_c_input_event(0, ctx),
            ClearSelectionsWhenShellMode => self.clear_selections_when_shell_mode(ctx),
            ContextMenu(context_action) => self.context_menu_action(context_action, ctx),
            Close => ctx.emit(Event::CloseRequested),
            SplitRight(chosen_shell) => {
                ctx.emit(Event::Pane(PaneEvent::SplitRight(chosen_shell.to_owned())))
            }
            SplitLeft(chosen_shell) => {
                ctx.emit(Event::Pane(PaneEvent::SplitLeft(chosen_shell.to_owned())))
            }
            SplitDown(chosen_shell) => {
                ctx.emit(Event::Pane(PaneEvent::SplitDown(chosen_shell.to_owned())))
            }
            SplitUp(chosen_shell) => {
                ctx.emit(Event::Pane(PaneEvent::SplitUp(chosen_shell.to_owned())))
            }
            ToggleMaximizePane => ctx.emit(Event::Pane(PaneEvent::ToggleMaximized)),
            PromptContextMenu {
                position_offset_from_prompt,
            } => self.show_prompt_context_menu(*position_offset_from_prompt, ctx),
            OpenInputContextMenu { position } => self.show_input_context_menu(*position, ctx),
            InputContextMenuItem(action) => self.handle_input_context_menu_action(action, ctx),
            SelectAllBlocks => self.select_all_blocks(ctx),
            BookmarkBlock(index) => self.bookmark_block(index, ctx),
            ExpandBlockSelectionAbove => {
                match input_mode {
                    InputMode::PinnedToBottom | InputMode::Waterfall => {
                        self.select_less_recent_block(true /* is_shift_down */, ctx)
                    }
                    InputMode::PinnedToTop => {
                        self.select_more_recent_block(
                            false, /* is_cmd_down */
                            true,  /* is_shift_down */
                            ctx,
                        )
                    }
                }
            }
            ExpandBlockSelectionBelow => {
                match input_mode {
                    InputMode::PinnedToBottom | InputMode::Waterfall => self
                        .select_more_recent_block(
                            false, /* is_cmd_down */
                            true,  /* is_shift_down */
                            ctx,
                        ),
                    InputMode::PinnedToTop => {
                        self.select_less_recent_block(true /* is_shift_down */, ctx)
                    }
                }
            }
            NotificationsErrorBanner(action) => {
                self.notifications_error_banner_action(*action, ctx)
            }
            NotificationsDiscoveryBanner(action) => {
                self.notifications_discovery_banner_action(*action, ctx)
            }
            LegacySSHBanner(action) => self.ssh_banner_action(*action, ctx),
            JumpToBookmark(index) => self.jump_to_bookmark(*index, ctx),
            InsertCommandCorrection { correction } => {
                self.insert_command_correction(correction, ctx);
            }
            ToggleGridSecret {
                handle,
                show_secret,
            } => self.toggle_grid_secret(handle, *show_secret, ctx),
            ToggleRichContentSecret {
                rich_content_tooltip_info,
                show_secret,
            } => self.toggle_rich_content_secret(
                rich_content_tooltip_info.clone(),
                *show_secret,
                ctx,
            ),
            CopyGridSecret(secret_handle) => self.copy_grid_secret(secret_handle, ctx),
            CopyRichContentSecret(rich_content_tooltip_info) => {
                self.copy_rich_content_secret(rich_content_tooltip_info.clone(), ctx)
            }
            OpenGridLink(link) => {
                self.open_highlighted_link(link, ctx);
            }
            OpenRichContentLink(link) => {
                self.open_rich_content_link(link, ctx);
            }
            ShowInFileExplorer(path) => {
                send_telemetry_from_ctx!(TelemetryEvent::ShowInFileExplorer, ctx);

                ctx.open_file_path_in_explorer(path);
            }
            OpenFileInWarp(path) => {
                self.open_file_in_warp(path.clone(), ctx);
            }
            #[cfg(feature = "local_fs")]
            OpenCodeInWarp {
                path,
                layout,
                line_col,
            } => {
                self.open_code_in_warp(
                    CodeSource::Link {
                        path: path.clone(),
                        range_start: *line_col,
                        range_end: None,
                    },
                    *layout,
                    ctx,
                );
            }
            OpenBlockListContextMenu => self.open_block_list_context_menu_via_keybinding(ctx),
            TriggerSubshellBootstrap => self.trigger_subshell_bootstrap(None, false, ctx),
            ShowSubshellBanner(command) => {
                // Abort handle is no longer needed since we've waited the 1s already.
                self.warpify_state.take_subshell_banner_abort_handle();

                let warpify_keybinding =
                    keybinding_name_to_keystroke("terminal:warpify_subshell", ctx);
                self.show_warpify_banner(
                    WarpificationMode::subshell(command.to_owned()),
                    "Subshell",
                    "subshell",
                    warpify_keybinding,
                    TelemetryEvent::ShowSubshellBanner,
                    ctx,
                );
            }
            ShowWarpifySshBanner(command, host) => {
                let warpify_keybinding =
                    keybinding_name_to_keystroke("terminal:warpify_ssh_session", ctx);
                self.show_warpify_banner(
                    WarpificationMode::ssh(command.to_string(), host.to_owned()),
                    "SSH Session",
                    "SSH session",
                    warpify_keybinding,
                    TelemetryEvent::SshTmuxWarpifyBannerDisplayed,
                    ctx,
                );
            }
            DismissWarpifyBanner(remember) => {
                self.dismiss_warpify_banner(remember, ctx);
                if remember.is_ssh() {
                    send_telemetry_from_ctx!(TelemetryEvent::SshTmuxWarpifyBlockDismissed, ctx);
                } else {
                    send_telemetry_from_ctx!(
                        TelemetryEvent::DeclineSubshellBootstrap {
                            remember: remember.as_bool()
                        },
                        ctx
                    );
                }
            }
            InsertMostRecentCommandCorrection => self.insert_most_recent_command_correction(ctx),
            AliasExpansionBanner(action) => self.alias_expansion_banner_action(*action, ctx),
            OpenInWarpBanner(action) => self.handle_open_in_warp_banner_action(*action, ctx),
            OpenBlockFilterEditor(block_index) => {
                self.open_block_filter_editor(*block_index, OpenedFromClick::Yes, ctx)
            }
            ToggleBlockFilterOnSelectedOrLastBlock(source) => {
                self.toggle_block_filter_on_selected_or_last_block(*source, ctx);
            }
            ToggleSnackbarInActivePane => self.toggle_snackbar_in_active_pane(ctx),
            MiddleClickOnGrid { position } => self.middle_click_on_grid(position, ctx),
            MiddleClickOnInput => self.middle_click_on_input(ctx),
            DragAndDropFiles(paths) => {
                self.drag_and_drop_files(paths, ctx);
            }
            WarpifySSHSession => self.add_ssh_warpifying_block(ctx),
            NotifySshErrorBlock(action) => {
                if let Some(SshBlockState::Error {
                    handle: ssh_error_block_handle,
                }) = self.warpify_state.ssh_block_state()
                {
                    ssh_error_block_handle.update(ctx, |error_block, ctx| {
                        error_block.handle_action(action, ctx);
                    });
                }
            }
            HyperlinkClick(hyperlink) => {
                ctx.notify();
                ctx.open_url(&hyperlink.url);
            }
            AttemptLoginGatedFeature => {
                AuthManager::handle(ctx).update(ctx, |auth_manager, ctx| {
                    auth_manager.attempt_login_gated_feature(
                        "Upgrade AI Usage",
                        AuthViewVariant::RequireLoginCloseable,
                        ctx,
                    )
                });
            }
            StartFileDropTarget => {
                let Some(session) = self
                    .active_block_session_id()
                    .and_then(|session_id| self.sessions.as_ref(ctx).get(session_id))
                else {
                    return;
                };
                let sshed = self.model.lock().is_warpified_ssh() || session.is_legacy_ssh_session();
                if sshed && !self.is_file_drop_target {
                    self.is_file_drop_target = true;
                    ctx.notify();
                }
            }
            StopFileDropTarget => {
                if self.is_file_drop_target {
                    self.is_file_drop_target = false;
                    ctx.notify();
                }
            }
            RunNativeShellCompletions {
                buffer_text,
                results_tx,
            } => {
                ctx.emit(Event::RunNativeShellCompletions {
                    buffer_text: buffer_text.clone(),
                    results_tx: results_tx.clone(),
                });
            }
            SetMarkedText {
                marked_text,
                selected_range,
            } => self.set_marked_text_on_terminal(marked_text, selected_range, ctx),
            ClearMarkedText => self.clear_marked_text_on_terminal(ctx),
            ShowInitializationBlock => self.show_initialization_block(),
            ShowWarpifySettings => ctx.emit(Event::OpenSettings(SettingsSection::Warpify)),
            ToggleCodeReviewPane { entrypoint } => {
                ctx.emit(Event::ToggleCodeReviewPane(CodeReviewPanelArg {
                    terminal_view: self.view_handle.clone(),
                    entrypoint: *entrypoint,
                    focus_new_pane: true,
                    cli_agent: None,
                    repo_path: self.current_repo_path.clone(),
                }));
            }
            PickRepoToOpen => {
                ctx.dispatch_typed_action(&WorkspaceAction::OpenRepository { path: None });
            }
            OpenFilesPalette { source } => ctx.emit(Event::OpenFilesPalette { source: *source }),
            DismissCodeToolbeltTooltip => {
                CodeSettings::handle(ctx).update(ctx, |settings, ctx| {
                    if let Err(e) = settings
                        .dismissed_code_toolbelt_new_feature_popup
                        .set_value(true, ctx)
                    {
                        log::warn!(
                            "Failed to mark code toolbelt new feature popup as dismissed: {e}"
                        );
                    }
                });
                ctx.notify();
            }
            OpenInlineHistoryMenu => {
                self.input.update(ctx, |input, ctx| {
                    input.handle_action(&InputAction::OpenInlineHistoryMenu, ctx);
                });
            }
        }
    }
}

impl View for TerminalView {
    fn ui_name() -> &'static str {
        "Terminal"
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        // Grab this here, before we take the terminal model lock.
        let _menu_positioning = self.input.as_ref(app).menu_positioning(app);

        let appearance = Appearance::as_ref(app);
        let semantic_selection = SemanticSelection::as_ref(app);
        let model = self.model.lock();
        let input_mode = *InputModeSettings::as_ref(app).input_mode.value();
        let viewport = self.viewport_state(model.block_list(), input_mode, app);
        let is_alt_screen_active = { model.is_alt_screen_active() };
        let is_long_running_command = {
            model
                .block_list()
                .active_block()
                .is_active_and_long_running()
        };

        let mut column = match input_mode {
            InputMode::PinnedToTop => Flex::column().with_reverse_orientation(),
            InputMode::PinnedToBottom | InputMode::Waterfall => Flex::column(),
        };

        let mut did_wrap_terminal_size = false;

        fn wrap_in_terminal_size_element(
            resize_tx: &Sender<Vector2F>,
            element: Box<dyn Element>,
        ) -> Box<dyn Element> {
            TerminalSizeElement::new(resize_tx.clone(), element).finish()
        }

        let mut stack = match (
            input_mode,
            model.block_list().active_gap(),
            is_alt_screen_active,
        ) {
            (InputMode::Waterfall, Some(active_gap), false) => {
                self.render_waterfall_gap_element(&model, &viewport, active_gap, appearance, app)
            }
            (input_mode, _, _) => {
                let output_area = if model.is_loading_conversation_transcript() {
                    self.render_viewer_loading(app)
                } else if is_alt_screen_active {
                    did_wrap_terminal_size = true;
                    wrap_in_terminal_size_element(
                        &self.resize_tx,
                        self.render_alt_screen_element(
                            app,
                            &model,
                            model.alt_screen().selection_range(semantic_selection),
                        ),
                    )
                } else {
                    self.render_block_list_element(&model, input_mode, true, app)
                };

                column.add_child(Shrinkable::new(1., output_area).finish());

                if self.is_input_box_visible(&model, app) {
                    column.add_child(self.render_input());
                } else if self.show_remote_server_loading_footer(&model, app) {
                    column.add_child(
                        self.render_remote_server_loading_footer(&model, appearance, app),
                    );
                }

                let stack = Stack::new()
                    .with_constrain_absolute_children()
                    .with_child(column.finish());
                if matches!(input_mode, InputMode::Waterfall) && !is_alt_screen_active {
                    self.render_waterfall_mode_background(&model, stack, app)
                } else {
                    stack
                }
            }
        };

        if self.is_any_tooltip_open() {
            self.render_grid_tooltip(&mut stack, &model, appearance, app);
        }

        match &self.context_menu_state.map(|c| c.menu_type) {
            Some(ContextMenuType::BlockList { menu_source }) => match menu_source {
                BlockListMenuSource::BlockOverflowButton { block_index }
                | BlockListMenuSource::BlockKeybinding { block_index } => stack
                    .add_positioned_overlay_child(
                        ChildView::new(&self.context_menu).finish(),
                        OffsetPositioning::offset_from_save_position_element(
                            format!("context_menu_button_{block_index}").as_str(),
                            vec2f(OVERFLOW_BUTTON_OFFSET_X, 0.),
                            PositionedElementOffsetBounds::WindowByPosition,
                            PositionedElementAnchor::TopLeft,
                            ChildAnchor::TopRight,
                        ),
                    ),

                BlockListMenuSource::RegularBlockRightClick {
                    position_in_terminal_view,
                    ..
                }
                | BlockListMenuSource::RegularTextRightClick {
                    position_in_terminal_view,
                }
                | BlockListMenuSource::RichContentBlockRightClick {
                    position_in_terminal_view,
                    ..
                }
                | BlockListMenuSource::OutsideBlockRightClick {
                    position_in_terminal_view,
                } => stack.add_positioned_overlay_child(
                    ChildView::new(&self.context_menu).finish(),
                    OffsetPositioning::offset_from_parent(
                        *position_in_terminal_view,
                        ParentOffsetBounds::WindowByPosition,
                        ParentAnchor::TopLeft,
                        ChildAnchor::TopLeft,
                    ),
                ),

                BlockListMenuSource::RichContentTextRightClick {
                    rich_content_view_id,
                    position_in_rich_content,
                } => stack.add_positioned_overlay_child(
                    ChildView::new(&self.context_menu).finish(),
                    OffsetPositioning::offset_from_save_position_element(
                        get_rich_content_position_id(rich_content_view_id),
                        *position_in_rich_content,
                        PositionedElementOffsetBounds::WindowByPosition,
                        PositionedElementAnchor::TopLeft,
                        ChildAnchor::TopLeft,
                    ),
                ),
            },
            Some(ContextMenuType::Prompt { position }) => stack.add_positioned_overlay_child(
                ChildView::new(&self.context_menu).finish(),
                OffsetPositioning::offset_from_save_position_element(
                    format!("prompt_area_{}", self.input.id()),
                    *position,
                    PositionedElementOffsetBounds::WindowByPosition,
                    PositionedElementAnchor::TopLeft,
                    ChildAnchor::BottomLeft,
                ),
            ),
            Some(ContextMenuType::AltScreen { position }) => stack.add_positioned_overlay_child(
                ChildView::new(&self.context_menu).finish(),
                OffsetPositioning::offset_from_parent(
                    *position,
                    ParentOffsetBounds::WindowByPosition,
                    ParentAnchor::TopLeft,
                    ChildAnchor::TopLeft,
                ),
            ),
            Some(ContextMenuType::Input { position }) => stack.add_positioned_overlay_child(
                ChildView::new(&self.context_menu).finish(),
                match input_mode {
                    InputMode::PinnedToBottom => {
                        OffsetPositioning::offset_from_save_position_element(
                            self.input.as_ref(app).editor_save_position_id(),
                            *position,
                            PositionedElementOffsetBounds::WindowByPosition,
                            PositionedElementAnchor::TopLeft,
                            ChildAnchor::BottomLeft,
                        )
                    }
                    InputMode::PinnedToTop | InputMode::Waterfall => {
                        OffsetPositioning::offset_from_save_position_element(
                            self.input.as_ref(app).editor_save_position_id(),
                            *position,
                            PositionedElementOffsetBounds::WindowByPosition,
                            PositionedElementAnchor::TopLeft,
                            ChildAnchor::TopLeft,
                        )
                    }
                },
            ),
            None => {}
        }

        if self.find_model.as_ref(app).is_find_bar_open() {
            stack.add_child(ChildView::new(&self.find_bar).finish());
        }

        if let Some(active_filter_editor_block_index) = self.active_filter_editor_block_index {
            stack.add_positioned_overlay_child(
                ChildView::new(&self.block_filter_editor).finish(),
                OffsetPositioning::offset_from_save_position_element(
                    filter_button_position_id(active_filter_editor_block_index),
                    vec2f(34., 12.),
                    PositionedElementOffsetBounds::ParentByPosition,
                    PositionedElementAnchor::BottomRight,
                    ChildAnchor::TopRight,
                ),
            );
        }

        {
            // Only show one of these banners at a time, to avoid them visually
            // stacking on top of each other.
            if self.is_slow_bootstrap_banner_open
                && ContextFlag::ShowSlowShellStartupBanner.is_enabled()
            {
                stack.add_child(ChildView::new(&self.slow_bootstrap_banner).finish());
            } else if self.control_master_error_banner_state.is_open {
                stack.add_child(ChildView::new(&self.control_master_error_banner).finish());
            } else if self.is_incompatible_configuration_banner_open {
                stack.add_child(ChildView::new(&self.incompatible_configuration_banner).finish());
            } else if self.is_emacs_bindings_banner_open {
                stack.add_child(ChildView::new(&self.emacs_bindings_banner).finish());
            }
        }

        let block_list_settings = BlockListSettings::handle(app);
        let is_jump_to_bottom_enabled = *block_list_settings
            .as_ref(app)
            .show_jump_to_bottom_of_block_button
            .value();
        if is_jump_to_bottom_enabled {
            if let Some(overhanging_block) = viewport.overhanging_bottom_block(app) {
                let button_hovered = self.is_jump_to_bottom_of_block_element_hovered();
                let block_hovered = self
                    .hovered_block_index
                    .is_some_and(|hovered_index| hovered_index == overhanging_block.block_index());
                if (button_hovered || block_hovered)
                    && overhanging_block.visible_block_height_px()
                        > *JUMP_TO_BOTTOM_OVERHANG_THRESHOLD_PX
                {
                    let positioning = match (input_mode, self.is_input_box_visible(&model, app)) {
                        (InputMode::PinnedToBottom | InputMode::Waterfall, true) => {
                            // In waterfall or pinned to bottom mode, the button is positioned relative to the top right
                            // of the input area
                            OffsetPositioning::offset_from_save_position_element(
                                self.input.as_ref(app).save_position_id(),
                                vec2f(-10. - SCROLLBAR_WIDTH.as_f32(), -10.),
                                PositionedElementOffsetBounds::WindowByPosition,
                                PositionedElementAnchor::TopRight,
                                ChildAnchor::BottomRight,
                            )
                        }
                        // In pinned to top mode or the input is not visible, the button is positioned relative to the bottom right
                        // of the parent element
                        (_, _) => OffsetPositioning::offset_from_parent(
                            vec2f(-10. - SCROLLBAR_WIDTH.as_f32(), -10.),
                            ParentOffsetBounds::ParentByPosition,
                            ParentAnchor::BottomRight,
                            ChildAnchor::BottomRight,
                        ),
                    };
                    stack.add_positioned_child(
                        self.render_jump_to_bottom_of_block_element(
                            overhanging_block,
                            is_long_running_command,
                            appearance,
                            app,
                        ),
                        positioning,
                    );
                }
            }
        }

        // Add a border above the input view when there's an overhanging block (or below in input at the top
        // mode).
        if ((viewport.overhanging_bottom_block(app).is_some()
            && FeatureFlag::MinimalistUI.is_enabled())
            || *BlockListSettings::as_ref(app).show_block_dividers.value())
            && self.is_input_box_visible(&model, app)
            && !self
                .input
                .as_ref(app)
                .should_show_universal_developer_input(app)
        {
            let positioning = match input_mode {
                _ => OffsetPositioning::offset_from_save_position_element(
                    self.input.as_ref(app).save_position_id(),
                    vec2f(0., 0.),
                    PositionedElementOffsetBounds::WindowByPosition,
                    PositionedElementAnchor::BottomLeft,
                    ChildAnchor::BottomLeft,
                ),
            };
            stack.add_positioned_child(
                ConstrainedBox::new(
                    Container::new(Empty::new().finish())
                        .with_background(appearance.theme().outline())
                        .finish(),
                )
                .with_height(1.)
                .finish(),
                positioning,
            );
        }

        if self.ssh_file_upload.as_ref(app).has_upload() {
            stack.add_child(
                Align::new(ChildView::new(&self.ssh_file_upload).finish())
                    .bottom_right()
                    .finish(),
            );
        }

        let element = if !did_wrap_terminal_size {
            wrap_in_terminal_size_element(
                &self.resize_tx,
                SavePosition::new(stack.finish(), &self.terminal_position_id()).finish(),
            )
        } else {
            SavePosition::new(stack.finish(), &self.terminal_position_id()).finish()
        };

        let final_element = if self.is_file_drop_target && FeatureFlag::SshDragAndDrop.is_enabled()
        {
            Container::new(element)
                .with_foreground_overlay(appearance.theme().accent_overlay())
                .finish()
        } else {
            element
        };

        final_element
    }

    fn on_focus(&mut self, focus_ctx: &FocusContext, ctx: &mut ViewContext<Self>) {
        if focus_ctx.is_self_focused() {
            self.maybe_report_focus_in(ctx);
            ctx.dispatch_typed_action(&PaneGroupAction::HandleFocusChange);

            // Forward focus to the active SSH remote-server choice block so
            // its keyboard-navigable buttons stay interactive.
            if let Some(ssh_choice_view) = self.active_ssh_remote_server_choice_block() {
                ctx.focus(&ssh_choice_view);
            }

            ctx.notify();
        }
    }

    fn on_blur(&mut self, blur_ctx: &BlurContext, ctx: &mut ViewContext<Self>) {
        if blur_ctx.is_self_blurred() {
            // Make sure to close link tooltips when terminal view is not in focus.
            self.open_grid_link_tool_tip.take();

            self.maybe_report_focus_out(ctx);
            ctx.notify();
        }
    }

    fn keymap_context(&self, app: &AppContext) -> warpui::keymap::Context {
        let mut context = Self::default_keymap_context();
        context.map.insert(
            "TerminalView_BlockSelectionCardinality",
            self.selected_blocks.cardinality().as_keymap_context_value(),
        );

        let model_lock = self.model.lock();
        if model_lock.is_block_list_empty() {
            context.set.insert("TerminalView_EmptyBlockList");
        } else {
            context.set.insert("TerminalView_NonEmptyBlockList");
        }

        if self.is_input_box_visible(&model_lock, app) {
            context.set.insert(INPUT_BOX_VISIBLE_KEY);
        }

        if self.input.as_ref(app).editor().as_ref(app).is_focused() {
            context.set.insert("EditorFocused");
        }

        if model_lock.block_list().selection().is_some() {
            context.set.insert("ActiveBlockTextSelection");
        }

        if model_lock.alt_screen().selection().is_some() {
            context.set.insert("ActiveAltScreenSelection");
        }

        if model_lock.is_alt_screen_active() {
            context.set.insert("AltScreen");
        }

        let active_block = model_lock.block_list().active_block();
        if active_block.is_active_and_long_running() {
            if !model_lock.is_alt_screen_active() {
                context.set.insert("LongRunningCommand");
            }
        }

        // Add keyboard protocol context if enabled.
        if model_lock.is_term_mode_set(TermMode::KEYBOARD_PROTOCOL) {
            context.set.insert(init::KEYBOARD_PROTOCOL_ENABLED_KEY);
        }

        if CLIAgentSessionsModel::as_ref(app)
            .session(self.view_id)
            .is_some()
        {
            context.set.insert(init::CLI_AGENT_SESSION_ACTIVE_KEY);
        }

        if let Some(WithinBlockBanner::WarpifyBanner(state)) =
            model_lock.block_list().active_block().block_banner()
        {
            if state.is_ssh() {
                context.set.insert("SshWarpificationBanner");
            } else {
                context.set.insert("SubshellBanner");
            }
        }

        if let Some(SshBlockState::Error { .. }) = self.warpify_state.ssh_block_state() {
            context.set.insert(SSH_ERROR_BLOCK_VISIBLE_KEY);
        }

        if self.current_repo_path.is_some() {
            context.set.insert("InsideRepository");
        }

        #[cfg(feature = "local_fs")]
        {
            let imported_config_model = ImportedConfigModel::as_ref(app);
            if !imported_config_model.finished_searching_for_settings()
                || imported_config_model.configs().count() >= 1
            {
                context.set.insert(flags::HAS_SETTINGS_TO_IMPORT_FLAG);
            }
        }

        context
    }

    fn active_cursor_position(&self, ctx: &ViewContext<Self>) -> Option<CursorInfo> {
        let cursor_id = self.cursor_position_id();
        let appearance = Appearance::as_ref(ctx);
        let font_size = appearance.monospace_font_size();

        ctx.element_position_by_id(cursor_id)
            .map(|position| CursorInfo {
                position,
                font_size,
            })
    }

    fn self_or_child_interacted_with(&self, _ctx: &mut ViewContext<Self>) {}

    fn accessibility_data(&self, ctx: &mut ViewContext<Self>) -> Option<AccessibilityData> {
        const PER_BLOCK_LINE_LIMIT: usize = 5000;

        let terminal_session_content = if self.model.lock().is_alt_screen_active() {
            self.model.lock().alt_screen().output_to_string()
        } else {
            let last_five_blocks_content = {
                let model = self.model.lock();
                let blocks = model
                    .block_list()
                    .blocks()
                    .iter()
                    .filter(|block| block.is_visible())
                    .rev()
                    .take(5)
                    .collect_vec();

                // Produce a final string of the contents of each block, followed by the input.
                blocks
                    .iter()
                    .rev()
                    .map(|block| block.contents_to_string_with_line_limit(PER_BLOCK_LINE_LIMIT))
                    .collect_vec()
            };

            if self.is_input_box_visible(&self.model.lock(), ctx) {
                let (prompt_text, _rprompt) = self.input.as_ref(ctx).prompt_and_rprompt_text(ctx);
                let input_text = self.input.as_ref(ctx).buffer_text(ctx);
                last_five_blocks_content
                    .into_iter()
                    .chain([format!("{prompt_text} {input_text}")])
                    .join("\n")
            } else {
                last_five_blocks_content.join("\n")
            }
        };

        Some(AccessibilityData {
            content: terminal_session_content,
        })
    }
}

/// A menu positioning provider for when the input is rendered within the terminal.
struct TerminalViewMenuPositioningProvider {
    parent: WeakViewHandle<TerminalView>,
}

impl MenuPositioningProvider for TerminalViewMenuPositioningProvider {
    fn menu_position(&self, app: &AppContext) -> MenuPositioning {
        if let Some(terminal_view) = self.parent.upgrade(app) {
            let view_ref = terminal_view.as_ref(app);
            let TerminalView {
                model, size_info, ..
            } = view_ref;
            let model = model.lock();
            let input_mode = *InputModeSettings::as_ref(app).input_mode.value();
            let total_block_height_px = (model.block_list().block_heights().summary().height)
                .to_pixels(size_info.cell_height_px);

            // Menus are positioned as follows:
            // - Always above the input for pinned to bottom
            // - Always below the input for pinned to top
            // - In Waterfall mode with no-gap, conditionally above or below depending
            //   on whether the blocks take up more or less than half of the viewport size.
            // - In Waterfall mode with a gap, conditionally above or below depending
            //   on the size of the gap and the scroll position.  Basically, if the input is
            //   is more than halfway down the screen, the menus render above; otherwise they render below.
            let positioning = match (input_mode, model.block_list().active_gap()) {
                (InputMode::PinnedToBottom, _) => MenuPositioning::AboveInputBox,
                (InputMode::PinnedToTop, _) => MenuPositioning::BelowInputBox,
                (InputMode::Waterfall, None) => {
                    let height_ratio =
                        total_block_height_px.as_f32() / size_info.pane_height_px().as_f32();
                    if height_ratio < 0.5 {
                        MenuPositioning::BelowInputBox
                    } else {
                        MenuPositioning::AboveInputBox
                    }
                }
                (InputMode::Waterfall, Some(gap)) => {
                    let viewport = view_ref.viewport_state(model.block_list(), input_mode, app);
                    let scroll_top_px = viewport
                        .scroll_top_in_lines()
                        .to_pixels(size_info.cell_height_px());
                    // Calculate how far into the viewport the input is (in pixels from the top).
                    let input_position_in_viewport_px = total_block_height_px
                        - gap.height().to_pixels(size_info.cell_height_px())
                        - scroll_top_px;
                    let height_ratio = input_position_in_viewport_px.as_f32()
                        / size_info.pane_height_px().as_f32();
                    if height_ratio < 0.5 {
                        MenuPositioning::BelowInputBox
                    } else {
                        MenuPositioning::AboveInputBox
                    }
                }
            };
            return positioning;
        }

        // If we can't upgrade the terminal view reference, fall back to using just the InputMode setting
        let input_mode = *InputModeSettings::as_ref(app).input_mode.value();

        match input_mode {
            InputMode::PinnedToBottom => MenuPositioning::AboveInputBox,
            InputMode::PinnedToTop => MenuPositioning::BelowInputBox,
            InputMode::Waterfall => {
                // For Waterfall mode without terminal view context, default to BelowInputBox
                MenuPositioning::BelowInputBox
            }
        }
    }

    fn inline_menu_position(&self, inline_menu_height: f32, app: &AppContext) -> MenuPositioning {
        let Some(terminal_view) = self.parent.upgrade(app) else {
            return MenuPositioning::AboveInputBox;
        };

        let terminal_content_height = terminal_view.as_ref(app).content_element_height_px(app);
        if terminal_content_height > inline_menu_height {
            MenuPositioning::AboveInputBox
        } else {
            MenuPositioning::BelowInputBox
        }
    }
}

impl Drop for TerminalView {
    fn drop(&mut self) {
        if let Some((is_bootstrapped, pending_shell, has_pending_ssh_session)) =
            self.model.try_lock().map(|model| {
                (
                    model.block_list().is_bootstrapped(),
                    model.pending_shell_type(),
                    model.has_pending_ssh_session(),
                )
            })
        {
            if has_pending_ssh_session || !is_bootstrapped {
                // Only treat session abandonment as an error if the session was
                // visible to the user at some point.  This filters out
                // bootstrap "failures" such as oh-my-zsh prompting the user
                // about an update while we're sourcing their rcfiles - we'll
                // never technically finish bootstrapping the shell.  If that
                // occurs in some non-visible tab, we don't want to conflate it
                // (an unanswered prompt) with an actual failure to bootstrap
                // the shell.
                let log_level = if self.was_ever_visible {
                    log::Level::Error
                } else {
                    log::Level::Warn
                };
                log::log!(
                    log_level,
                    "Session abandoned before bootstrap for shell {pending_shell:?} on ssh {has_pending_ssh_session}"
                );

                let duration_since_start =
                    self.bootstrap_start.unwrap_or_else(Instant::now).elapsed();
                log::debug!(
                    "Session abandoned before bootstrap details: pending_shell={pending_shell:?}, has_pending_ssh_session={has_pending_ssh_session}, was_ever_visible={}, duration_since_start={duration_since_start:?}",
                    self.was_ever_visible,
                );
            }
        };
    }
}

/// Returns an instance of [`SizeInfo`] that is to be used
/// when in the blocklist.
///
/// This should really only be used when it's only possible to be
/// in the blocklist (e.g. starting a session / creating a [`TerminalModel`]).
/// Otherwise, use [`create_size_info`].
pub fn create_size_info_for_blocklist(
    pane_size: Vector2F,
    font_cache: &FontCache,
    font_family_id: FamilyId,
    font_size: f32,
    line_height_ratio: f32,
) -> SizeInfo {
    let cell_size_px =
        grid_cell_dimensions(font_cache, font_family_id, font_size, line_height_ratio);

    // Note: `SizeInfo` treats the padding as symmetric, so for bottom-only padding we divide by 2
    let padding_x = PADDING_LEFT.into_pixels();
    let padding_y = (cell_size_px.y() * LONG_RUNNING_BOTTOM_PADDING_LINES / 2.).into_pixels();

    SizeInfo::new(
        pane_size,
        cell_size_px.x().into_pixels(),
        cell_size_px.y().into_pixels(),
        padding_x,
        padding_y,
    )
}

/// Returns an instance of [`SizeInfo`] that accounts for the current
/// terminal mode (alt-screen vs. blocklist).
#[allow(clippy::too_many_arguments)]
pub fn create_size_info(
    pane_size: Vector2F,
    model: &TerminalModel,
    sessions: &Sessions,
    font_cache: &FontCache,
    font_family_id: FamilyId,
    font_size: f32,
    line_height_ratio: f32,
    ctx: &AppContext,
) -> SizeInfo {
    let cell_size_px =
        grid_cell_dimensions(font_cache, font_family_id, font_size, line_height_ratio);
    let active_command = model
        .block_list()
        .active_block()
        .top_level_command(sessions);

    match *TerminalSettings::as_ref(ctx).alt_screen_padding {
        AltScreenPaddingMode::Custom { uniform_padding }
            if FeatureFlag::RemoveAltScreenPadding.is_enabled()
                && model.is_alt_screen_active()
                // If we don't know what the top-level command is,
                // it's not denylisted so we use the custom padding.
                && active_command.is_none_or(|cmd| {
                    !ALT_SCREEN_APPS_THAT_MUST_MATCH_BLOCKLIST_PADDING.contains(cmd.as_str())
                }) =>
        {
            SizeInfo::new(
                pane_size,
                cell_size_px.x().into_pixels(),
                cell_size_px.y().into_pixels(),
                uniform_padding,
                uniform_padding,
            )
        }
        _ => create_size_info_for_blocklist(
            pane_size,
            font_cache,
            font_family_id,
            font_size,
            line_height_ratio,
        ),
    }
}

/// Returns CellSizeAndWindowPadding for the given font params and line height.
pub fn cell_size_and_padding(
    font_cache: &FontCache,
    font_family_id: FamilyId,
    font_size: f32,
    line_height_ratio: f32,
) -> CellSizeAndWindowPadding {
    let cell_size_px =
        grid_cell_dimensions(font_cache, font_family_id, font_size, line_height_ratio);
    let (padding_x_px, padding_y_px) = (
        *PADDING_LEFT,
        cell_size_px.y() * LONG_RUNNING_BOTTOM_PADDING_LINES / 2.,
    );

    CellSizeAndWindowPadding {
        cell_width_px: cell_size_px.x().into_pixels(),
        cell_height_px: cell_size_px.y().into_pixels(),
        padding_x_px: padding_x_px.into_pixels(),
        padding_y_px: padding_y_px.into_pixels(),
    }
}

fn command_first_word_and_suffix(command: &str) -> Option<(&str, &str)> {
    let first_word = command.split_whitespace().next()?;
    let word_start = command.find(first_word)?;
    let rest = &command[word_start + first_word.len()..];
    Some((first_word, rest))
}

/// Conditionally wrap a terminal element (altscreen / blocklist element) in a scrollable element.
/// TODO: We should not conditionally composite the scrollable element.
#[allow(clippy::too_many_arguments)]
fn maybe_wrap_terminal_element_in_scrollable(
    is_scrollable_vertical: bool,
    is_scrollable_horizontal: bool,
    vertical_scroll_handle: ScrollStateHandle,
    horizontal_scroll_handle: ClippedScrollStateHandle,
    required_terminal_width: f32,
    theme: &WarpTheme,
    element: impl NewScrollableElement + 'static,
) -> Box<dyn Element> {
    let nonactive_thumb_background = theme.disabled_text_color(theme.background()).into();
    let active_thumb_background = theme.main_text_color(theme.background()).into();
    let track_background = Fill::None;
    let scrollbar_appearance = ScrollableAppearance::new(SCROLLBAR_WIDTH, true);
    match (is_scrollable_vertical, is_scrollable_horizontal) {
        (true, true) => {
            let config = DualAxisConfig::Manual {
                horizontal: AxisConfiguration::Clipped(ClippedAxisConfiguration {
                    handle: horizontal_scroll_handle,
                    max_size: Some(required_terminal_width),
                    stretch_child: false,
                }),
                vertical: AxisConfiguration::Manual(vertical_scroll_handle),
                child: NewScrollableElement::finish_scrollable(element),
            };

            NewScrollable::horizontal_and_vertical(
                config,
                nonactive_thumb_background,
                active_thumb_background,
                track_background,
            )
            .with_horizontal_scrollbar(scrollbar_appearance)
            .with_vertical_scrollbar(scrollbar_appearance)
            .finish()
        }
        (true, false) => {
            let config = SingleAxisConfig::Manual {
                handle: vertical_scroll_handle,
                child: NewScrollableElement::finish_scrollable(element),
            };
            NewScrollable::vertical(
                config,
                nonactive_thumb_background,
                active_thumb_background,
                track_background,
            )
            .with_vertical_scrollbar(scrollbar_appearance)
            .finish()
        }
        (false, true) => {
            let config = SingleAxisConfig::Clipped {
                handle: horizontal_scroll_handle,
                child: ConstrainedBox::new(element.finish())
                    .with_max_width(required_terminal_width)
                    .finish(),
            };
            NewScrollable::horizontal(
                config,
                nonactive_thumb_background,
                active_thumb_background,
                track_background,
            )
            .with_horizontal_scrollbar(scrollbar_appearance)
            .finish()
        }
        (false, false) => element.finish(),
    }
}
