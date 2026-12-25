mod actions;
mod input_widgets;
mod render;
mod session_widgets;
mod system_widgets;
mod terminal_widgets;

use crate::default_terminal::DefaultTerminal;
use crate::gpu_state::{GPUState, GPUStateEvent};
use crate::terminal::input::OPEN_COMPLETIONS_KEYBINDING_NAME;
#[cfg(feature = "local_tty")]
use crate::terminal::session_settings::WorkingDirectoryConfig;
use input_widgets::*;
use session_widgets::*;
use system_widgets::*;
use terminal_widgets::*;

use lazy_static::lazy_static;
use warpui::platform::GraphicsBackend;
use warpui::rendering::GPUPowerPreference;
use warpui::{elements::DispatchEventResult, platform::Cursor};
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
use {
    crate::settings::ForceX11, crate::settings::LinuxAppConfiguration,
    warpui::platform::linux::windowing_system_is_customizable,
};

use super::keybindings::KeyBindingModifyingState;
#[cfg(feature = "local_tty")]
use super::settings_page::render_sub_sub_header;
use super::settings_page::{
    add_setting, build_reset_button, render_dropdown_item_label, Category, LocalOnlyIconState,
    MatchData, PageType, SettingsWidget,
};
use super::settings_page::{
    render_body_item, render_dropdown_item, AdditionalInfo, SettingsPageMeta,
    SettingsPageViewHandle, ToggleState, HEADER_PADDING,
};
use super::{features, SettingsAction};
use super::{flags, DisplayCount};
use super::{SettingsSection, ToggleSettingActionPair};
use crate::editor::{
    Event as EditorEvent, SingleLineEditorOptions, TextOptions,
    ACCEPT_AUTOSUGGESTION_KEYBINDING_NAME,
};
use crate::search::command_search::settings::{
    CommandSearchSettings, ShowGlobalWorkflowsInUniversalSearch,
};
use crate::server::telemetry::TelemetryEvent;
use crate::settings::ai::AISettings;
use crate::settings::{
    AISettingsChangedEvent, ScrollSettingsChangedEvent, UserNativeRedirectPreference,
};
use crate::settings::{
    AliasExpansionEnabled, AliasExpansionSettings, AppEditorSettings, AtContextMenuInTerminalMode,
    AutocompleteSymbols, AutosuggestionKeybindingHint, CodeSettings, CommandCorrections,
    CompletionsOpenWhileTyping, CopyOnSelect, CtrlTabBehavior, DefaultSessionMode,
    EnableSlashCommandsInTerminal, EnableSshAutoDiscovery, EnableSshWrapper,
    ErrorUnderliningEnabled, ExtraMetaKeys, GPUSettings, GlobalHotkeyMode, InputSettings,
    InputSettingsChangedEvent, LinuxSelectionClipboard, MiddleClickPasteEnabled,
    MouseScrollMultiplier, PreferLowPowerGPU, PreferredGraphicsBackend, QuakeModeSettings,
    ScrollSettings, SelectionSettings, ShowAutosuggestionIgnoreButton, ShowTerminalInputMessageBar,
    SshSettings, SyntaxHighlighting, TabBehavior, DEFAULT_QUAKE_MODE_SIZE_PERCENTAGES,
    QUAKE_WINDOW_AUTOHIDE_SUPPORTED,
};
use crate::terminal::alt_screen_reporting::{
    AltScreenReporting, FocusReportingEnabled, MouseReportingEnabled, ScrollReportingEnabled,
};
use crate::terminal::general_settings::{
    AutoOpenCodeReviewPaneOnFirstAgentChange, GeneralSettings, LinkTooltip, PersistConversations,
    QuitOnLastWindowClosed, RestoreSession, ShowWarningBeforeQuitting,
};
use crate::terminal::keys_settings::{
    ActivationHotkeyEnabled, CtrlTabBehaviorSetting, KeysSettings, KeysSettingsChangedEvent,
};
#[cfg(feature = "local_tty")]
use crate::terminal::session_settings::StartupShellOverride;
use crate::terminal::session_settings::{
    Notifications, NotificationsMode, NotificationsSettings, SessionSettings,
    SessionSettingsChangedEvent,
};
use crate::terminal::settings::{
    MaximumGridSize, ShowTerminalZeroStateBlock, TerminalSettings, UseAudibleBell,
};
use crate::terminal::{BlockListSettings, SnackbarEnabled};
use crate::undo_close::UndoCloseSettings;
use crate::util::bindings::{
    keybinding_name_to_display_string, reset_keybinding_to_default, set_custom_keybinding,
};
use crate::view_components::{Dropdown, DropdownItem, FilterableDropdown};
use crate::workspace::tab_settings::{NewTabPlacement, TabSettings};
use crate::workspace::WorkspaceAction;
use crate::{appearance::Appearance, settings::native_preference::NativePreferenceSettings};
use crate::{editor::EditorView, settings::native_preference::UserNativePreference};
use crate::{features::FeatureFlag, terminal::settings::TerminalSettingsChangedEvent};
use crate::{report_if_error, send_telemetry_from_ctx, themes, GlobalResourceHandles};
use crate::{root_view::QuakeModePinPosition, workspace::tab_settings::TabSettingsChangedEvent};
use ::settings::{Setting, ToggleableSetting};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use strum::IntoEnumIterator;
use warp_core::channel::ChannelState;
use warp_core::semantic_selection::{
    SemanticSelection, SemanticSelectionChangedEvent, SmartSelectEnabled,
};
use warpui::elements::{
    Align, Border, ChildView, ConstrainedBox, Container, CornerRadius, CrossAxisAlignment, Dismiss,
    Element, Empty, EventHandler, Fill, Flex, Hoverable, MainAxisAlignment, MainAxisSize,
    MouseState, MouseStateHandle, ParentElement, Radius, Shrinkable, Text,
};
use warpui::keymap::{ContextPredicate, FixedBinding, Keystroke};
use warpui::ui_components::button::ButtonVariant;
use warpui::ui_components::components::{Coords, UiComponent, UiComponentStyles};
use warpui::ui_components::switch::SwitchStateHandle;
use warpui::{
    Action, AppContext, DisplayIdx, Entity, EventContext, ModelHandle, SingletonEntity, Tracked,
    TypedActionView, View, ViewContext, ViewHandle, WindowId,
};

fn extra_meta_keys_left_text() -> String {
    #[cfg(target_os = "macos")]
    {
        crate::t!("settings-features-extra-meta-key-left-mac")
    }
    #[cfg(not(target_os = "macos"))]
    {
        crate::t!("settings-features-extra-meta-key-left-other")
    }
}

fn extra_meta_keys_right_text() -> String {
    #[cfg(target_os = "macos")]
    {
        crate::t!("settings-features-extra-meta-key-right-mac")
    }
    #[cfg(not(target_os = "macos"))]
    {
        crate::t!("settings-features-extra-meta-key-right-other")
    }
}

fn quake_mode_pin_position_label(value: QuakeModePinPosition) -> String {
    match value {
        QuakeModePinPosition::Top => crate::t!("settings-features-pin-top"),
        QuakeModePinPosition::Bottom => crate::t!("settings-features-pin-bottom"),
        QuakeModePinPosition::Left => crate::t!("settings-features-pin-left"),
        QuakeModePinPosition::Right => crate::t!("settings-features-pin-right"),
    }
}

fn preferred_graphics_backend_label(backend: Option<GraphicsBackend>) -> String {
    backend
        .map(|backend| backend.to_label().to_string())
        .unwrap_or_else(|| crate::t!("settings-features-default-option"))
}

fn tab_behavior_dropdown_item_label(value: TabBehavior) -> String {
    match value {
        TabBehavior::Completions => crate::t!("settings-features-tab-behavior-completions"),
        TabBehavior::Autosuggestions => {
            crate::t!("settings-features-tab-behavior-autosuggestions")
        }
        TabBehavior::UserDefined => crate::t!("settings-features-tab-behavior-user-defined"),
    }
}

fn new_tab_placement_dropdown_item_label(value: NewTabPlacement) -> String {
    match value {
        NewTabPlacement::AfterAllTabs => crate::t!("settings-features-new-tab-placement-all"),
        NewTabPlacement::AfterCurrentTab => {
            crate::t!("settings-features-new-tab-placement-current")
        }
    }
}

pub fn init_actions_from_parent_view<T: Action + Clone>(
    app: &mut AppContext,
    context: &ContextPredicate,
    builder: fn(SettingsAction) -> T,
) {
    use warpui::keymap::macros::*;

    // Add all of the toggle settings from the Features Page that you want to show up on the Command Palette here.
    let mut toggle_binding_pairs = vec![
        ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-copy-on-select"),
            builder(SettingsAction::FeaturesPageToggle(
                FeaturesPageAction::ToggleCopyOnSelect,
            )),
            context,
            flags::COPY_ON_SELECT_CONTEXT_FLAG,
        ),
        ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-linux-selection-clipboard"),
            builder(SettingsAction::FeaturesPageToggle(
                FeaturesPageAction::ToggleLinuxClipboardSelection,
            )),
            context,
            flags::LINUX_SELECTION_CLIPBOARD_FLAG,
        )
        .is_supported_on_current_platform(
            SelectionSettings::as_ref(app)
                .linux_selection_clipboard
                .is_supported_on_current_platform(),
        ),
        ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-autocomplete-symbols"),
            builder(SettingsAction::FeaturesPageToggle(
                FeaturesPageAction::ToggleAutocompleteSymbols,
            )),
            context,
            flags::AUTOCOMPLETE_SYMBOLS_CONTEXT_FLAG,
        )
        .is_supported_on_current_platform(
            AppEditorSettings::as_ref(app)
                .autocomplete_symbols
                .is_supported_on_current_platform(),
        ),
        ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-restore-session"),
            builder(SettingsAction::FeaturesPageToggle(
                FeaturesPageAction::ToggleRestoreSession,
            )),
            context,
            flags::RESTORE_SESSION_CONTEXT_FLAG,
        ),
        ToggleSettingActionPair::new(
            &{
                #[cfg(target_os = "macos")]
                {
                    crate::t!("toggle-suffix-left-option-meta")
                }
                #[cfg(not(target_os = "macos"))]
                {
                    crate::t!("toggle-suffix-left-alt-meta")
                }
            },
            builder(SettingsAction::FeaturesPageToggle(
                FeaturesPageAction::ToggleLeftMetaKey,
            )),
            context,
            flags::EXTRA_META_KEYS_LEFT_CONTEXT_FLAG,
        )
        .is_supported_on_current_platform(
            KeysSettings::as_ref(app)
                .extra_meta_keys
                .is_supported_on_current_platform(),
        ),
        ToggleSettingActionPair::new(
            &{
                #[cfg(target_os = "macos")]
                {
                    crate::t!("toggle-suffix-right-option-meta")
                }
                #[cfg(not(target_os = "macos"))]
                {
                    crate::t!("toggle-suffix-right-alt-meta")
                }
            },
            builder(SettingsAction::FeaturesPageToggle(
                FeaturesPageAction::ToggleRightMetaKey,
            )),
            context,
            flags::EXTRA_META_KEYS_RIGHT_CONTEXT_FLAG,
        )
        .is_supported_on_current_platform(
            KeysSettings::as_ref(app)
                .extra_meta_keys
                .is_supported_on_current_platform(),
        ),
        ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-scroll-reporting"),
            builder(SettingsAction::FeaturesPageToggle(
                FeaturesPageAction::ToggleScrollReporting,
            )),
            context,
            flags::SCROLL_REPORTING_CONTEXT_FLAG,
        )
        .is_supported_on_current_platform(
            AltScreenReporting::as_ref(app)
                .scroll_reporting_enabled
                .is_supported_on_current_platform(),
        ),
        ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-completions-while-typing"),
            builder(SettingsAction::FeaturesPageToggle(
                FeaturesPageAction::ToggleCompletionsOpenWhileTyping,
            )),
            context,
            flags::COMPLETIONS_OPEN_WHILE_TYPING_CONTEXT_FLAG,
        )
        .is_supported_on_current_platform(
            InputSettings::as_ref(app)
                .completions_open_while_typing
                .is_supported_on_current_platform(),
        ),
        ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-command-corrections"),
            builder(SettingsAction::FeaturesPageToggle(
                FeaturesPageAction::ToggleCommandCorrections,
            )),
            context,
            flags::COMMAND_CORRECTIONS_CONTEXT_FLAG,
        )
        .is_supported_on_current_platform(
            InputSettings::as_ref(app)
                .command_corrections
                .is_supported_on_current_platform(),
        ),
        ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-error-underlining"),
            builder(SettingsAction::FeaturesPageToggle(
                FeaturesPageAction::ToggleErrorUnderlining,
            )),
            context,
            flags::ERROR_UNDERLINING_FLAG,
        )
        .is_supported_on_current_platform(
            InputSettings::as_ref(app)
                .error_underlining
                .is_supported_on_current_platform(),
        ),
        ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-syntax-highlighting"),
            builder(SettingsAction::FeaturesPageToggle(
                FeaturesPageAction::ToggleSyntaxHighlighting,
            )),
            context,
            flags::SYNTAX_HIGHLIGHTING_FLAG,
        )
        .is_supported_on_current_platform(
            InputSettings::as_ref(app)
                .syntax_highlighting
                .is_supported_on_current_platform(),
        ),
        ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-audible-bell"),
            builder(SettingsAction::FeaturesPageToggle(
                FeaturesPageAction::ToggleUseAudibleBell,
            )),
            context,
            flags::USE_AUDIBLE_BELL_CONTEXT_FLAG,
        )
        .is_supported_on_current_platform(
            TerminalSettings::as_ref(app)
                .use_audible_bell
                .is_supported_on_current_platform(),
        ),
        ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-autosuggestions"),
            builder(SettingsAction::FeaturesPageToggle(
                FeaturesPageAction::ToggleAutosuggestions,
            )),
            context,
            flags::AUTOSUGGESTIONS_ENABLED_FLAG,
        ),
        ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-autosuggestion-keybinding-hint"),
            builder(SettingsAction::FeaturesPageToggle(
                FeaturesPageAction::ToggleAutosuggestionKeybindingHint,
            )),
            context,
            flags::AUTOSUGGESTION_KEYBINDING_HINT_FLAG,
        ),
    ];

    if !FeatureFlag::SSHTmuxWrapper.is_enabled() {
        toggle_binding_pairs.push(ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-ssh-wrapper"),
            builder(SettingsAction::FeaturesPageToggle(
                #[allow(deprecated)]
                FeaturesPageAction::ToggleSshWrapper,
            )),
            context,
            #[allow(deprecated)]
            flags::LEGACY_SSH_WRAPPER_CONTEXT_FLAG,
        ))
    }

    toggle_binding_pairs.push(ToggleSettingActionPair::new(
        &crate::t!("toggle-suffix-ssh-auto-discovery"),
        builder(SettingsAction::FeaturesPageToggle(
            FeaturesPageAction::ToggleSshAutoDiscovery,
        )),
        context,
        flags::SSH_AUTO_DISCOVERY_CONTEXT_FLAG,
    ));

    toggle_binding_pairs.push(ToggleSettingActionPair::new(
        &crate::t!("toggle-suffix-link-tooltip"),
        builder(SettingsAction::FeaturesPageToggle(
            FeaturesPageAction::ToggleLinkTooltip,
        )),
        context,
        flags::LINK_TOOLTIP_CONTEXT_FLAG,
    ));

    toggle_binding_pairs.push(
        ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-quit-warning"),
            builder(SettingsAction::FeaturesPageToggle(
                FeaturesPageAction::ToggleShowWarningBeforeQuitting,
            )),
            context,
            flags::QUIT_WARNING_MODAL,
        )
        .is_supported_on_current_platform(
            GeneralSettings::as_ref(app)
                .show_warning_before_quitting
                .is_supported_on_current_platform(),
        ),
    );

    toggle_binding_pairs.push(
        ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-alias-expansion"),
            builder(SettingsAction::FeaturesPageToggle(
                FeaturesPageAction::ToggleAliasExpansion,
            )),
            context,
            flags::ALIAS_EXPANSION_FLAG,
        )
        .is_supported_on_current_platform(
            AliasExpansionSettings::as_ref(app)
                .alias_expansion_enabled
                .is_supported_on_current_platform(),
        ),
    );

    toggle_binding_pairs.push(
        ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-middle-click-paste"),
            builder(SettingsAction::FeaturesPageToggle(
                FeaturesPageAction::ToggleMiddleClickPaste,
            )),
            context,
            flags::MIDDLE_CLICK_PASTE_FLAG,
        )
        .is_supported_on_current_platform(
            SelectionSettings::as_ref(app)
                .middle_click_paste_enabled
                .is_supported_on_current_platform(),
        ),
    );

    toggle_binding_pairs.push(
        ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-code-as-default-editor"),
            builder(SettingsAction::FeaturesPageToggle(
                FeaturesPageAction::ToggleCodeAsDefaultEditor,
            )),
            context,
            flags::CODE_AS_DEFAULT_EDITOR,
        )
        .is_supported_on_current_platform(
            CodeSettings::as_ref(app)
                .code_as_default_editor
                .is_supported_on_current_platform(),
        ),
    );

    toggle_binding_pairs.push(
        ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-input-hint-text"),
            builder(SettingsAction::FeaturesPageToggle(
                FeaturesPageAction::ToggleShowInputHintText,
            )),
            context,
            flags::SHOW_INPUT_HINT_TEXT_CONTEXT_FLAG,
        )
        .is_supported_on_current_platform(
            InputSettings::as_ref(app)
                .show_hint_text
                .is_supported_on_current_platform(),
        ),
    );

    toggle_binding_pairs.push(
        ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-focus-reporting"),
            builder(SettingsAction::FeaturesPageToggle(
                FeaturesPageAction::ToggleFocusReporting,
            )),
            context,
            flags::FOCUS_REPORTING_CONTEXT_FLAG,
        )
        .is_supported_on_current_platform(
            AltScreenReporting::as_ref(app)
                .focus_reporting_enabled
                .is_supported_on_current_platform(),
        ),
    );

    toggle_binding_pairs.push(ToggleSettingActionPair::new(
        &crate::t!("toggle-suffix-smart-select"),
        builder(SettingsAction::FeaturesPageToggle(
            FeaturesPageAction::ToggleSmartSelection,
        )),
        context,
        flags::SMART_SELECT_FLAG,
    ));

    toggle_binding_pairs.push(
        ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-input-message-line"),
            builder(SettingsAction::FeaturesPageToggle(
                FeaturesPageAction::ToggleShowTerminalInputMessageLine,
            )),
            context,
            flags::SHOW_TERMINAL_INPUT_MESSAGE_LINE_FLAG,
        )
        .with_enabled(|| FeatureFlag::AgentView.is_enabled()),
    );

    if FeatureFlag::AgentView.is_enabled() && AISettings::as_ref(app).is_any_ai_enabled(app) {
        toggle_binding_pairs.push(
            ToggleSettingActionPair::new(
                &crate::t!("toggle-suffix-slash-commands-terminal"),
                builder(SettingsAction::FeaturesPageToggle(
                    FeaturesPageAction::ToggleSlashCommandsInTerminalMode,
                )),
                context,
                flags::SLASH_COMMANDS_IN_TERMINAL_FLAG,
            )
            .is_supported_on_current_platform(
                InputSettings::as_ref(app)
                    .enable_slash_commands_in_terminal
                    .is_supported_on_current_platform(),
            ),
        );
    }

    if GPUState::as_ref(app).is_low_power_gpu_available() {
        toggle_binding_pairs.push(
            ToggleSettingActionPair::new(
                &crate::t!("toggle-suffix-integrated-gpu"),
                builder(SettingsAction::FeaturesPageToggle(
                    FeaturesPageAction::TogglePreferLowPowerGPU,
                )),
                context,
                flags::PREFER_LOW_POWER_GPU_FLAG,
            )
            .is_supported_on_current_platform(
                GPUSettings::as_ref(app)
                    .prefer_low_power_gpu
                    .is_supported_on_current_platform(),
            ),
        );
    }

    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    {
        if windowing_system_is_customizable(app) {
            toggle_binding_pairs.push(
                ToggleSettingActionPair::new(
                    &crate::t!("toggle-suffix-wayland"),
                    builder(SettingsAction::FeaturesPageToggle(
                        FeaturesPageAction::ToggleForceX11,
                    )),
                    context,
                    flags::ALLOW_NATIVE_WAYLAND,
                )
                .is_supported_on_current_platform(cfg!(any(
                    target_os = "linux",
                    target_os = "freebsd"
                ))),
            );
        }
    }

    ToggleSettingActionPair::add_toggle_setting_action_pairs_as_bindings(toggle_binding_pairs, app);

    app.register_fixed_bindings([FixedBinding::empty(
        crate::t!("settings-features-configure-global-hotkey"),
        WorkspaceAction::ScrollToSettingsWidget {
            page: SettingsSection::Features,
            widget_id: GlobalHotkeyWidget::static_widget_id(),
        },
        id!("Workspace"),
    )]);

    if DefaultTerminal::can_warp_become_default() {
        app.register_fixed_bindings([FixedBinding::empty(
            crate::t!("settings-features-make-default-terminal"),
            builder(SettingsAction::FeaturesPageToggle(
                FeaturesPageAction::MakeWarpDefaultTerminal,
            )),
            context.to_owned() & !id!(flags::WARP_IS_DEFAULT_TERMINAL),
        )]);
    }
}

#[derive(Clone, Debug)]
pub enum FeaturesPageAction {
    ToggleCopyOnSelect,
    ToggleNotifications,
    ToggleRestoreSession,
    TogglePersistConversations,
    ToggleAutocompleteSymbols,
    ToggleLinuxClipboardSelection,
    ToggleOpenLinksInDesktopApp,
    #[deprecated]
    ToggleSshWrapper,
    ToggleSshAutoDiscovery,
    ToggleSnackbar,
    ToggleLinkTooltip,
    ToggleCompletionsOpenWhileTyping,
    ToggleCommandCorrections,
    ToggleErrorUnderlining,
    ToggleSyntaxHighlighting,
    ToggleAliasExpansion,
    ToggleMiddleClickPaste,
    ToggleCodeAsDefaultEditor,
    ToggleShowInputHintText,
    ToggleUseAudibleBell,
    ToggleShowTerminalZeroStateBlock,
    TogglePreferLowPowerGPU,
    ActivationKeybindEditorClicked,
    ActivationKeybindEditorCancel,
    ActivationKeybindEditorSave,
    ActivationKeystrokeDefined(Keystroke),
    QuakeKeystrokeDefined(Keystroke),
    QuakeKeybindEditorClicked,
    QuakeKeybindEditorCancel,
    QuakeKeybindEditorSave,
    QuakeEditorSetPinPosition(QuakeModePinPosition),
    QuakeEditorSetPinScreen(Option<DisplayIdx>),
    QuakeEditorSetWidthPercentage,
    QuakeEditorSetHeightPercentage,
    QuakeEditorResetWidthHeight,
    QuakeEditorTogglePinWindow,
    OpenUrl(String),
    SetExtraMetaKeys(ExtraMetaKeys),
    ToggleLeftMetaKey,
    ToggleRightMetaKey,
    ToggleMouseReporting,
    ToggleGlobalWorkflowsInUniversalSearch,
    ToggleScrollReporting,
    ToggleFocusReporting,
    ToggleLongRunningNotifications,
    SetLongRunningNotificationThreshold,
    /// Legacy. To be combined with `ToggleNeedsAttentionNotifications` when desktop notifs are unflagged.
    TogglePasswordPromptNotifications,
    ToggleAgentTaskCompletedNotifications,
    ToggleNeedsAttentionNotifications,
    ToggleNotificationSound,
    SetNotificationToastDuration,
    ToggleShowWarningBeforeQuitting,
    ToggleQuitOnLastWindowClosed,
    ToggleSmartSelection,
    SetWordCharAllowlist,
    ResetWordCharAllowlist,
    SetGlobalHotkeyMode(GlobalHotkeyMode),
    SetTabBehavior(TabBehavior),
    SetCtrlTabBehavior(CtrlTabBehavior),
    SetPreferredGraphicsBackend(Option<GraphicsBackend>),
    SetNewTabPlacement(NewTabPlacement),
    SetDefaultSessionMode(DefaultSessionMode),
    SearchForKeybinding(String),
    ToggleAutosuggestions,
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    ToggleForceX11,
    ToggleAutosuggestionKeybindingHint,
    ToggleShowAutosuggestionIgnoreButton,
    ToggleAtContextMenuInTerminalMode,
    ToggleSlashCommandsInTerminalMode,
    // Zap:`ToggleOutlineCodebaseSymbolsForAtContextMenu` 随 outline / RAG 下线删除。
    ToggleAutoOpenCodeReviewPane,
    ToggleShowTerminalInputMessageLine,
    ToggleAgentInAppNotifications,
    MakeWarpDefaultTerminal,
}

lazy_static! {
    static ref TAB_KEYSTROKE: Keystroke = Keystroke {
        key: "tab".to_string(),
        ..Default::default()
    };
    static ref CTRL_SPACE_KEYSTROKE: Keystroke = Keystroke {
        key: " ".into(),
        ctrl: true,
        ..Default::default()
    };
}

/// Used for styling notification settings
const NOTIFICATION_CHECKBOX_MARGIN_RIGHT: f32 = 5.;
const NOTIFICATION_EDITOR_MARGIN: f32 = 5.;

const NOTIFICATIONS_DOCS_URL: &str = "";

/// WARNING: this constant was computed manually by determining the pixel width
/// of the quake mode dropdowns based on the number of expanded items in the flex row.
/// This should be adjusted if the flex row is changed in any way!
const QUAKE_DROPDOWN_WIDTH: f32 = 130.;

const MAX_BLOCK_SIZE_INPUT_BOX_WIDTH: f32 = 80.;

const MIN_MAX_GRID_SIZE: usize = 100;

const MOUSE_SCROLL_EDITOR_WIDTH: f32 = 40.;

const MIN_MOUSE_SCROLL_MULTIPLIER: f32 = 1.0;
const MAX_MOUSE_SCROLL_MULTIPLIER: f32 = 20.0;

const TAB_KEYSTROKE_STR: &str = "Tab";

/// Function to get maximum value for max grid size: 10 million for dogfood/dev builds,
/// 1 million for release builds.
///
/// TODO: address the use of f32 in blocklist rendering code that leads to precision errors
/// when the number of lines gets too high.
fn max_max_grid_size() -> usize {
    if ChannelState::enable_debug_features() {
        10_000_000
    } else {
        1_000_000
    }
}

fn block_maximum_rows_description() -> String {
    let max_rows = if ChannelState::enable_debug_features() {
        "10 million"
    } else {
        "1 million"
    };

    crate::t!(
        "settings-features-block-rows-description",
        max_rows = max_rows
    )
}

fn to_string(b: bool) -> String {
    format!("{b}")
}

impl FeaturesPageAction {
    fn telemetry_event(&self, ctx: &AppContext) -> TelemetryEvent {
        let workflow_settings = CommandSearchSettings::as_ref(ctx);
        let reporting_settings = AltScreenReporting::as_ref(ctx);
        let selection_settings = SelectionSettings::as_ref(ctx);
        let input_settings = InputSettings::as_ref(ctx);
        let ssh_settings = SshSettings::as_ref(ctx);
        let keys_settings = KeysSettings::as_ref(ctx);
        match self {
            Self::ToggleCopyOnSelect => TelemetryEvent::FeaturesPageAction {
                action: "ToggleCopyOnSelect".to_string(),
                value: to_string(selection_settings.copy_on_select_enabled()),
            },
            Self::ToggleOpenLinksInDesktopApp => TelemetryEvent::FeaturesPageAction {
                action: "ToggleOpenLinksInDesktopApp".to_string(),
                value: to_string(matches!(
                    NativePreferenceSettings::as_ref(ctx)
                        .user_native_redirect_preference
                        .value(),
                    UserNativePreference::Desktop
                )),
            },
            Self::ToggleSnackbar => {
                let settings = BlockListSettings::as_ref(ctx);
                TelemetryEvent::FeaturesPageAction {
                    action: "ToggleSnackbar".to_string(),
                    value: to_string(*settings.snackbar_enabled),
                }
            }
            Self::ToggleGlobalWorkflowsInUniversalSearch => TelemetryEvent::FeaturesPageAction {
                action: "ToggleGlobalWorkflowsInUniversalSearch".to_string(),
                value: to_string(*workflow_settings.show_global_workflows_in_universal_search),
            },
            Self::ToggleNotifications => TelemetryEvent::FeaturesPageAction {
                action: "ToggleNotifications".to_string(),
                value: to_string(matches!(
                    SessionSettings::as_ref(ctx).notifications.mode,
                    NotificationsMode::Enabled
                )),
            },
            Self::ToggleRestoreSession => {
                TelemetryEvent::ToggleRestoreSession(*GeneralSettings::as_ref(ctx).restore_session)
            }
            Self::TogglePersistConversations => TelemetryEvent::FeaturesPageAction {
                action: "TogglePersistConversations".to_string(),
                value: to_string(*GeneralSettings::as_ref(ctx).persist_conversations),
            },
            Self::ToggleAutocompleteSymbols => TelemetryEvent::FeaturesPageAction {
                action: "ToggleAutocompleteSymbols".to_string(),
                value: to_string(*AppEditorSettings::as_ref(ctx).autocomplete_symbols),
            },
            #[allow(deprecated)]
            Self::ToggleSshWrapper => TelemetryEvent::FeaturesPageAction {
                action: "ToggleSshWrapper".to_string(),
                value: to_string(*ssh_settings.enable_legacy_ssh_wrapper.value()),
            },
            Self::ToggleSshAutoDiscovery => TelemetryEvent::FeaturesPageAction {
                action: "ToggleSshAutoDiscovery".to_string(),
                value: to_string(*ssh_settings.enable_ssh_auto_discovery.value()),
            },
            Self::SetGlobalHotkeyMode(mode) => TelemetryEvent::FeaturesPageAction {
                action: "SetGlobalHotkeyMode".to_string(),
                value: format!("{mode:?}"),
            },
            Self::ToggleLinkTooltip => TelemetryEvent::FeaturesPageAction {
                action: "ToggleLinkTooltip".to_string(),
                value: to_string(*GeneralSettings::as_ref(ctx).link_tooltip),
            },
            Self::ToggleCompletionsOpenWhileTyping => TelemetryEvent::FeaturesPageAction {
                action: "ToggleCompletionsOpenWhileTyping".to_string(),
                value: to_string(*input_settings.completions_open_while_typing.value()),
            },
            Self::ToggleCommandCorrections => TelemetryEvent::FeaturesPageAction {
                action: "ToggleCommandCorrections".to_string(),
                value: to_string(*input_settings.command_corrections.value()),
            },
            Self::ToggleErrorUnderlining => TelemetryEvent::FeaturesPageAction {
                action: "ToggleErrorUnderlining".to_string(),
                value: to_string(*input_settings.error_underlining.value()),
            },
            Self::ToggleSyntaxHighlighting => TelemetryEvent::FeaturesPageAction {
                action: "ToggleSyntaxHighlighting".to_string(),
                value: to_string(*input_settings.syntax_highlighting.value()),
            },
            Self::ToggleAliasExpansion => {
                let settings = AliasExpansionSettings::as_ref(ctx);
                TelemetryEvent::FeaturesPageAction {
                    action: "ToggleAliasExpansion".to_string(),
                    value: to_string(*settings.alias_expansion_enabled),
                }
            }
            Self::ToggleMiddleClickPaste => {
                let settings = SelectionSettings::as_ref(ctx);
                TelemetryEvent::FeaturesPageAction {
                    action: "ToggleMiddleClickPaste".to_string(),
                    value: to_string(*settings.middle_click_paste_enabled),
                }
            }
            Self::ToggleCodeAsDefaultEditor => TelemetryEvent::FeaturesPageAction {
                action: "ToggleCodeAsDefaultEditor".to_string(),
                value: to_string(*CodeSettings::as_ref(ctx).code_as_default_editor.value()),
            },
            Self::ToggleShowInputHintText => {
                let settings = InputSettings::as_ref(ctx);
                TelemetryEvent::FeaturesPageAction {
                    action: "ToggleShowInputHintText".to_string(),
                    value: to_string(*settings.show_hint_text),
                }
            }
            Self::ToggleShowTerminalInputMessageLine => {
                let settings = InputSettings::as_ref(ctx);
                TelemetryEvent::FeaturesPageAction {
                    action: "ToggleShowTerminalInputMessageLine".to_string(),
                    value: to_string(settings.is_terminal_input_message_bar_enabled()),
                }
            }
            Self::ActivationKeybindEditorClicked => TelemetryEvent::FeaturesPageAction {
                action: "ActivationKeybindEditorClicked".to_string(),
                value: String::new(),
            },
            Self::ActivationKeybindEditorCancel => TelemetryEvent::FeaturesPageAction {
                action: "ActivationKeybindEditorCancel".to_string(),
                value: String::new(),
            },
            Self::ActivationKeybindEditorSave => TelemetryEvent::FeaturesPageAction {
                action: "ActivationKeybindEditorSave".to_string(),
                value: String::new(),
            },
            Self::ActivationKeystrokeDefined(keystroke) => TelemetryEvent::FeaturesPageAction {
                action: "ActivationKeystrokeDefined".to_string(),
                value: keystroke.normalized(),
            },
            Self::QuakeKeybindEditorClicked => TelemetryEvent::FeaturesPageAction {
                action: "QuakeKeybindEditorClicked".to_string(),
                value: String::new(),
            },
            Self::QuakeKeystrokeDefined(keystroke) => TelemetryEvent::FeaturesPageAction {
                action: "QuakeKeystrokeDefined".to_string(),
                value: keystroke.normalized(),
            },
            Self::QuakeKeybindEditorCancel => TelemetryEvent::FeaturesPageAction {
                action: "QuakeKeybindEditorCancel".to_string(),
                value: String::new(),
            },
            Self::QuakeKeybindEditorSave => TelemetryEvent::FeaturesPageAction {
                action: "QuakeKeybindEditorSave".to_string(),
                value: String::new(),
            },
            Self::OpenUrl(url) => TelemetryEvent::FeaturesPageAction {
                action: "OpenUrl".to_string(),
                value: url.clone(),
            },
            Self::SetExtraMetaKeys(extra_metas) => TelemetryEvent::FeaturesPageAction {
                action: "SetExtraMetaKeys".to_string(),
                value: format!("{extra_metas:?}"),
            },
            Self::ToggleLeftMetaKey => TelemetryEvent::FeaturesPageAction {
                action: "ToggleLeftMetaKey".to_string(),
                value: to_string(keys_settings.extra_meta_keys.left_alt),
            },
            Self::ToggleRightMetaKey => TelemetryEvent::FeaturesPageAction {
                action: "ToggleRightMetaKey".to_string(),
                value: to_string(keys_settings.extra_meta_keys.right_alt),
            },
            Self::ToggleMouseReporting => TelemetryEvent::FeaturesPageAction {
                action: "ToggleMouseReporting".to_string(),
                value: to_string(*reporting_settings.mouse_reporting_enabled),
            },
            Self::ToggleScrollReporting => TelemetryEvent::FeaturesPageAction {
                action: "ToggleScrollReporting".to_string(),
                value: to_string(*reporting_settings.scroll_reporting_enabled),
            },
            Self::ToggleFocusReporting => TelemetryEvent::FeaturesPageAction {
                action: "ToggleFocusReporting".to_string(),
                value: to_string(*reporting_settings.focus_reporting_enabled),
            },
            Self::QuakeEditorSetPinPosition(position) => TelemetryEvent::FeaturesPageAction {
                action: "QuakeEditorSetPinPosition".to_string(),
                value: format!("{position:?}"),
            },
            Self::QuakeEditorSetPinScreen(screen) => TelemetryEvent::FeaturesPageAction {
                action: "QuakeEditorSetPinScreen".to_string(),
                value: screen
                    .map(|idx| format!("{idx}"))
                    .unwrap_or_else(|| "Active Screen".into()),
            },
            Self::QuakeEditorResetWidthHeight => TelemetryEvent::FeaturesPageAction {
                action: "QuakeEditorResetWidthHeight".to_string(),
                value: String::new(),
            },
            Self::QuakeEditorSetWidthPercentage | Self::QuakeEditorSetHeightPercentage => {
                TelemetryEvent::FeaturesPageAction {
                    action: "QuakeEditorSetSizePercentage".to_string(),
                    value: format!(
                        "width: {:?}, height: {:?}",
                        KeysSettings::handle(ctx)
                            .as_ref(ctx)
                            .quake_mode_settings
                            .width_percentage(),
                        KeysSettings::handle(ctx)
                            .as_ref(ctx)
                            .quake_mode_settings
                            .height_percentage()
                    ),
                }
            }
            Self::QuakeEditorTogglePinWindow => TelemetryEvent::FeaturesPageAction {
                action: "QuakeEditorTogglePinWindow".to_string(),
                value: to_string(
                    KeysSettings::as_ref(ctx)
                        .quake_mode_settings
                        .hide_window_when_unfocused,
                ),
            },
            Self::ToggleLongRunningNotifications => TelemetryEvent::FeaturesPageAction {
                action: "ToggleLongRunningNotifications".to_string(),
                value: to_string(
                    SessionSettings::as_ref(ctx)
                        .notifications
                        .is_long_running_enabled,
                ),
            },
            Self::SetLongRunningNotificationThreshold => TelemetryEvent::FeaturesPageAction {
                action: "SetLongRunningNotificationThreshold".to_string(),
                value: format!(
                    "{}s",
                    SessionSettings::handle(ctx)
                        .as_ref(ctx)
                        .notifications
                        .long_running_threshold
                        .as_secs_f32()
                ),
            },
            Self::TogglePasswordPromptNotifications => TelemetryEvent::FeaturesPageAction {
                action: "TogglePasswordPromptNotifications".to_string(),
                value: to_string(
                    SessionSettings::as_ref(ctx)
                        .notifications
                        .is_password_prompt_enabled,
                ),
            },
            Self::ToggleAgentTaskCompletedNotifications => TelemetryEvent::FeaturesPageAction {
                action: "ToggleAgentTaskCompletedNotifications".to_string(),
                value: to_string(
                    SessionSettings::as_ref(ctx)
                        .notifications
                        .is_agent_task_completed_enabled,
                ),
            },
            Self::ToggleNeedsAttentionNotifications => TelemetryEvent::FeaturesPageAction {
                action: "ToggleNeedsAttentionNotifications".to_string(),
                value: to_string(
                    SessionSettings::as_ref(ctx)
                        .notifications
                        .is_needs_attention_enabled,
                ),
            },
            Self::ToggleNotificationSound => TelemetryEvent::FeaturesPageAction {
                action: "ToggleNotificationSound".to_string(),
                value: to_string(
                    SessionSettings::as_ref(ctx)
                        .notifications
                        .play_notification_sound,
                ),
            },
            Self::ToggleShowWarningBeforeQuitting => TelemetryEvent::FeaturesPageAction {
                action: "ToggleShowWarningBeforeQuitting".to_string(),
                value: to_string(
                    *GeneralSettings::as_ref(ctx)
                        .show_warning_before_quitting
                        .value(),
                ),
            },
            Self::ToggleQuitOnLastWindowClosed => TelemetryEvent::FeaturesPageAction {
                action: "ToggleQuitOnLastWindowClosed".to_string(),
                value: to_string(
                    *GeneralSettings::as_ref(ctx)
                        .quit_on_last_window_closed
                        .value(),
                ),
            },
            Self::ToggleSmartSelection => TelemetryEvent::FeaturesPageAction {
                action: "ToggleSmartSelection".to_string(),
                value: to_string(SemanticSelection::as_ref(ctx).smart_select_enabled()),
            },
            Self::SetWordCharAllowlist => TelemetryEvent::FeaturesPageAction {
                action: "SetWordCharAllowlist".to_string(),
                value: SemanticSelection::as_ref(ctx).word_char_allowlist_string(),
            },
            Self::ResetWordCharAllowlist => TelemetryEvent::FeaturesPageAction {
                action: "ResetWordCharAllowlist".to_string(),
                value: String::new(),
            },
            Self::ToggleUseAudibleBell => {
                let terminal_settings = TerminalSettings::as_ref(ctx);
                TelemetryEvent::FeaturesPageAction {
                    action: "ToggleUseAudibleBell".to_string(),
                    value: to_string(*terminal_settings.use_audible_bell),
                }
            }
            Self::SetTabBehavior(tab_behavior) => TelemetryEvent::FeaturesPageAction {
                action: "SetTabBehavior".to_string(),
                value: format!("{tab_behavior:?}"),
            },
            Self::SetCtrlTabBehavior(ctrl_tab_behavior) => TelemetryEvent::FeaturesPageAction {
                action: "SetCtrlTabBehavior".to_string(),
                value: format!("{ctrl_tab_behavior:?}"),
            },
            Self::SetNewTabPlacement(new_tab_placement) => TelemetryEvent::FeaturesPageAction {
                action: "SetNewTabPlacement".to_string(),
                value: format!("{new_tab_placement:?}"),
            },
            Self::SetDefaultSessionMode(mode) => TelemetryEvent::FeaturesPageAction {
                action: "SetDefaultSessionMode".to_string(),
                value: format!("{mode:?}"),
            },
            Self::SearchForKeybinding(page_name) => TelemetryEvent::FeaturesPageAction {
                action: "SearchForKeybinding".to_string(),
                value: page_name.clone(),
            },
            Self::ToggleAutosuggestions => TelemetryEvent::FeaturesPageAction {
                action: "ToggleAutosuggestions".to_string(),
                value: to_string(*AppEditorSettings::as_ref(ctx).enable_autosuggestions),
            },
            Self::ToggleAutosuggestionKeybindingHint => TelemetryEvent::FeaturesPageAction {
                action: "ToggleHideAutosuggestionKeybindingHint".to_string(),
                value: to_string(
                    *AppEditorSettings::as_ref(ctx)
                        .autosuggestion_keybinding_hint
                        .value(),
                ),
            },
            Self::ToggleShowAutosuggestionIgnoreButton => TelemetryEvent::FeaturesPageAction {
                action: "ToggleShowAutosuggestionIgnoreButton".to_string(),
                value: to_string(
                    *AppEditorSettings::as_ref(ctx)
                        .show_autosuggestion_ignore_button
                        .value(),
                ),
            },
            Self::TogglePreferLowPowerGPU => {
                let gpu_settings = GPUSettings::as_ref(ctx);
                TelemetryEvent::FeaturesPageAction {
                    action: "TogglePreferLowPowerGPU".to_string(),
                    value: to_string(*gpu_settings.prefer_low_power_gpu.value()),
                }
            }
            Self::SetPreferredGraphicsBackend(backend) => TelemetryEvent::FeaturesPageAction {
                action: "SetPreferredGraphicsBackend".to_string(),
                value: format!("{backend:?}"),
            },
            Self::ToggleShowTerminalZeroStateBlock => TelemetryEvent::FeaturesPageAction {
                action: "ToggleShowTerminalZeroStateBlock".to_string(),
                value: to_string(*TerminalSettings::as_ref(ctx).show_terminal_zero_state_block),
            },
            Self::ToggleLinuxClipboardSelection => {
                let selection_setting =
                    SelectionSettings::as_ref(ctx).linux_selection_clipboard_enabled();
                TelemetryEvent::FeaturesPageAction {
                    action: "ToggleLinuxClipboardSelection".to_string(),
                    value: to_string(selection_setting),
                }
            }
            #[cfg(any(target_os = "linux", target_os = "freebsd"))]
            Self::ToggleForceX11 => {
                let setting = *LinuxAppConfiguration::as_ref(ctx).force_x11.value();
                TelemetryEvent::FeaturesPageAction {
                    action: "ToggleForceX11".to_string(),
                    value: to_string(setting),
                }
            }
            Self::ToggleAtContextMenuInTerminalMode => TelemetryEvent::FeaturesPageAction {
                action: "ToggleAtContextMenuInTerminalMode".to_string(),
                value: to_string(
                    *InputSettings::as_ref(ctx)
                        .at_context_menu_in_terminal_mode
                        .value(),
                ),
            },
            Self::ToggleSlashCommandsInTerminalMode => TelemetryEvent::FeaturesPageAction {
                action: "ToggleSlashCommandsInTerminalMode".to_string(),
                value: to_string(
                    *InputSettings::as_ref(ctx)
                        .enable_slash_commands_in_terminal
                        .value(),
                ),
            },
            // Zap:ToggleOutlineCodebaseSymbolsForAtContextMenu 已下线,
            // telemetry 分支一并删除。
            Self::MakeWarpDefaultTerminal => TelemetryEvent::FeaturesPageAction {
                action: "MakeWarpDefaultTerminal".to_string(),
                value: to_string(DefaultTerminal::as_ref(ctx).is_warp_default()),
            },
            Self::ToggleAutoOpenCodeReviewPane => TelemetryEvent::FeaturesPageAction {
                action: "ToggleAutoOpenCodeReviewPane".to_string(),
                value: to_string(
                    *GeneralSettings::as_ref(ctx).auto_open_code_review_pane_on_first_agent_change,
                ),
            },
            Self::SetNotificationToastDuration => TelemetryEvent::FeaturesPageAction {
                action: "SetNotificationToastDuration".to_string(),
                value: format!(
                    "{}s",
                    *SessionSettings::as_ref(ctx).notification_toast_duration_secs
                ),
            },
            Self::ToggleAgentInAppNotifications => TelemetryEvent::FeaturesPageAction {
                action: "ToggleAgentInAppNotifications".to_string(),
                value: to_string(*AISettings::as_ref(ctx).show_agent_notifications),
            },
        }
    }
}

#[derive(Default)]
struct MouseStateHandles {
    local_only_icon_tooltip_states: RefCell<HashMap<String, MouseStateHandle>>,
    tab_behavior_local_only_icon: MouseStateHandle,
    activation_hotkey_keybinding_editor: MouseStateHandle,
    activation_hotkey_save: MouseStateHandle,
    activation_hotkey_cancel: MouseStateHandle,
    quake_mode_keybinding_editor: MouseStateHandle,
    quake_mode_save: MouseStateHandle,
    quake_mode_cancel: MouseStateHandle,
    quake_mode_width_height_reset: MouseStateHandle,
    quake_mode_pin_window_check: MouseStateHandle,
    long_running_notifications_checkbox: MouseStateHandle,
    agent_task_completed_notifications_checkbox: MouseStateHandle,
    agent_needs_attention_notifications_checkbox: MouseStateHandle,
    agent_in_app_notifications_switch: SwitchStateHandle,
    #[cfg(target_os = "macos")]
    notification_sound_checkbox: MouseStateHandle,
    change_keybinding: MouseStateHandle,
    global_hotkey_link: MouseStateHandle,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum KeybindingEditorState {
    /// The editor needs to be clicked first before you can record a keybinding
    Idle,
    /// The editor is active and currently recording a keybinding
    Recording,
}

pub struct FeaturesPageView {
    page: PageType<Self>,

    global_resource_handles: GlobalResourceHandles,

    button_mouse_states: MouseStateHandles,
    ctrl_tab_behavior_dropdown: ViewHandle<Dropdown<FeaturesPageAction>>,

    global_hotkey_dropdown: ViewHandle<Dropdown<FeaturesPageAction>>,
    activation_hotkey_keybinding_editor_state: KeybindingEditorState,
    activation_hotkey_keybinding: KeyBindingModifyingState,
    quake_mode_keybinding_editor_state: KeybindingEditorState,
    quake_mode_keybinding: KeyBindingModifyingState,
    quake_mode_pin_position_dropdown: ViewHandle<Dropdown<FeaturesPageAction>>,
    quake_mode_pin_screen_dropdown: ViewHandle<Dropdown<FeaturesPageAction>>,
    quake_mode_width_editor: ViewHandle<EditorView>,
    quake_mode_height_editor: ViewHandle<EditorView>,

    notifications_long_running_threshold_editor: ViewHandle<EditorView>,
    notification_toast_duration_editor: ViewHandle<EditorView>,

    #[cfg(feature = "local_tty")]
    working_directory_view: ViewHandle<features::WorkingDirectoryView>,
    #[cfg(feature = "local_tty")]
    startup_shell_view: ViewHandle<features::StartupShellView>,
    undo_close_view: ViewHandle<features::UndoCloseView>,

    max_block_size_input_editor: ViewHandle<EditorView>,
    valid_max_block_size: bool,

    mouse_scroll_input_editor: ViewHandle<EditorView>,
    valid_mouse_scroll_multiplier: bool,

    // Whether or not the SSH wrapper value was changed while the page has been
    // open.
    ssh_wrapper_toggled: bool,

    #[cfg(feature = "local_fs")]
    external_editor_view: ViewHandle<features::ExternalEditorView>,
    word_boundary_editor: ViewHandle<EditorView>,

    tab_behavior_dropdown: ViewHandle<Dropdown<FeaturesPageAction>>,
    graphics_backend_dropdown: ViewHandle<Dropdown<FeaturesPageAction>>,
    new_tab_placement_dropdown: ViewHandle<Dropdown<FeaturesPageAction>>,
    default_session_mode_dropdown: ViewHandle<FilterableDropdown<FeaturesPageAction>>,
    tab_behavior: Tracked<TabBehavior>,
    completions_keystroke: Tracked<String>,
    autosuggestions_keystroke: Tracked<String>,

    window_id: WindowId,

    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    force_x11_changed: bool,
    gpu_power_preference_changed: bool,
    graphics_backend_preference_changed: bool,
}

pub enum FeaturesSettingsPageEvent {
    SearchForKeybinding(String),
    FocusModal,
}

impl Entity for FeaturesPageView {
    type Event = FeaturesSettingsPageEvent;
}

impl TypedActionView for FeaturesPageView {
    type Action = FeaturesPageAction;

    fn handle_action(&mut self, action: &FeaturesPageAction, ctx: &mut ViewContext<Self>) {
        use FeaturesPageAction::*;

        match action {
            SetCtrlTabBehavior(ctrl_tab_behavior) => {
                KeysSettings::handle(ctx).update(ctx, |keys_settings, ctx| {
                    report_if_error!(keys_settings
                        .ctrl_tab_behavior
                        .set_value(*ctrl_tab_behavior, ctx));
                });
            }
            ToggleCopyOnSelect => {
                SelectionSettings::handle(ctx).update(ctx, |selection_settings, ctx| {
                    report_if_error!(selection_settings.copy_on_select.toggle_and_save_value(ctx));
                });
            }
            ToggleSnackbar => {
                BlockListSettings::handle(ctx).update(ctx, |blocklist_settings, ctx| {
                    report_if_error!(blocklist_settings
                        .snackbar_enabled
                        .toggle_and_save_value(ctx));
                });
            }
            ToggleGlobalWorkflowsInUniversalSearch => {
                CommandSearchSettings::handle(ctx).update(ctx, |workflow_settings, ctx| {
                    report_if_error!(workflow_settings
                        .show_global_workflows_in_universal_search
                        .toggle_and_save_value(ctx));
                });
            }
            ToggleCodeAsDefaultEditor => {
                CodeSettings::handle(ctx).update(ctx, |code_settings, ctx| {
                    report_if_error!(code_settings
                        .code_as_default_editor
                        .toggle_and_save_value(ctx));
                })
            }
            ToggleOpenLinksInDesktopApp => {
                NativePreferenceSettings::handle(ctx).update(
                    ctx,
                    |native_preference_settings, ctx| {
                        let new_value = match native_preference_settings
                            .user_native_redirect_preference
                            .value()
                        {
                            UserNativePreference::Desktop => UserNativePreference::Web,
                            UserNativePreference::NotSelected | UserNativePreference::Web => {
                                UserNativePreference::Desktop
                            }
                        };
                        report_if_error!(native_preference_settings
                            .user_native_redirect_preference
                            .set_value(new_value, ctx));
                    },
                );
            }
            ToggleNotifications => {
                ctx.dispatch_typed_action(&WorkspaceAction::ToggleNotifications);
            }
            ToggleRestoreSession => {
                GeneralSettings::handle(ctx).update(ctx, |general_settings, ctx| {
                    report_if_error!(general_settings.restore_session.toggle_and_save_value(ctx))
                })
            }
            TogglePersistConversations => {
                GeneralSettings::handle(ctx).update(ctx, |general_settings, ctx| {
                    report_if_error!(general_settings
                        .persist_conversations
                        .toggle_and_save_value(ctx))
                })
            }
            ToggleAutocompleteSymbols => {
                AppEditorSettings::handle(ctx).update(ctx, |editor_settings, ctx| {
                    report_if_error!(editor_settings
                        .autocomplete_symbols
                        .toggle_and_save_value(ctx));
                })
            }
            #[allow(deprecated)]
            ToggleSshWrapper => {
                self.ssh_wrapper_toggled = true;
                SshSettings::handle(ctx).update(ctx, |ssh_settings, ctx| {
                    report_if_error!(ssh_settings
                        .enable_legacy_ssh_wrapper
                        .toggle_and_save_value(ctx));
                });
            }
            ToggleSshAutoDiscovery => {
                SshSettings::handle(ctx).update(ctx, |ssh_settings, ctx| {
                    report_if_error!(ssh_settings
                        .enable_ssh_auto_discovery
                        .toggle_and_save_value(ctx));
                });
            }
            OpenUrl(url) => {
                ctx.open_url(url.as_str());
            }
            SetGlobalHotkeyMode(mode) => self.set_global_hotkey_mode(mode, ctx),
            ActivationKeybindEditorClicked => {
                ctx.disable_key_bindings_dispatching();
                self.activation_hotkey_keybinding_editor_state = KeybindingEditorState::Recording;
                ctx.notify();
            }
            ActivationKeybindEditorCancel => {
                self.reset_activation_hotkey_keybinding_editor();
                ctx.enable_key_bindings_dispatching();
                ctx.notify();
            }
            ActivationKeybindEditorSave => {
                ctx.enable_key_bindings_dispatching();

                if !self.activation_hotkey_keybinding.is_dirty() {
                    self.activation_hotkey_keybinding_editor_state = KeybindingEditorState::Idle;
                    ctx.notify();
                    return;
                }

                self.disable_activation_hotkey_global_shortcut(ctx);

                self.activation_hotkey_keybinding
                    .current_binding
                    .clone_from(&self.activation_hotkey_keybinding.unsaved_binding);
                self.activation_hotkey_keybinding_editor_state = KeybindingEditorState::Idle;

                self.enable_activation_hotkey_global_shortcut(ctx);

                KeysSettings::handle(ctx).update(ctx, |key_settings, ctx| {
                    key_settings.set_activation_hotkey_keybinding_and_write_to_user_defaults(
                        self.activation_hotkey_keybinding.current_binding.clone(),
                        ctx,
                    )
                });

                ctx.notify();
            }
            ActivationKeystrokeDefined(keystroke) => {
                self.activation_hotkey_keybinding.unsaved_binding = Some(keystroke.clone());
                ctx.notify();
            }
            QuakeKeybindEditorClicked => {
                ctx.disable_key_bindings_dispatching();
                self.quake_mode_keybinding_editor_state = KeybindingEditorState::Recording;
                ctx.notify();
            }
            QuakeKeystrokeDefined(keystroke) => {
                self.quake_mode_keybinding.unsaved_binding = Some(keystroke.clone());
                ctx.notify();
            }
            QuakeKeybindEditorCancel => {
                self.reset_quake_mode_keybinding_editor();
                ctx.enable_key_bindings_dispatching();
                ctx.notify();
            }
            QuakeKeybindEditorSave => {
                ctx.enable_key_bindings_dispatching();

                if !self.quake_mode_keybinding.is_dirty() {
                    self.quake_mode_keybinding_editor_state = KeybindingEditorState::Idle;
                    ctx.notify();
                    return;
                }

                self.disable_quake_mode_global_shortcut(ctx);

                self.quake_mode_keybinding
                    .current_binding
                    .clone_from(&self.quake_mode_keybinding.unsaved_binding);
                self.quake_mode_keybinding_editor_state = KeybindingEditorState::Idle;

                self.enable_quake_mode_global_shortcut(ctx);

                KeysSettings::handle(ctx).update(ctx, |key_settings, ctx| {
                    key_settings.set_quake_mode_keybinding_and_write_to_user_defaults(
                        self.quake_mode_keybinding.current_binding.clone(),
                        ctx,
                    )
                });

                ctx.notify();
            }
            QuakeEditorSetPinPosition(pin_position) => {
                KeysSettings::handle(ctx).update(ctx, |keys_settings, ctx| {
                    keys_settings
                        .set_quake_mode_pin_position_and_write_to_user_defaults(*pin_position, ctx)
                });

                let new_size = KeysSettings::as_ref(ctx)
                    .quake_mode_settings
                    .size_percentages_for_pin_position(pin_position);
                self.quake_mode_width_editor.update(ctx, |editor, ctx| {
                    editor.set_buffer_text(&format!("{}", new_size.width), ctx);
                });
                self.quake_mode_height_editor.update(ctx, |editor, ctx| {
                    editor.set_buffer_text(&format!("{}", new_size.height), ctx);
                });

                ctx.notify();
            }
            QuakeEditorSetPinScreen(pin_screen) => {
                KeysSettings::handle(ctx).update(ctx, |keys_settings, ctx| {
                    keys_settings
                        .set_quake_mode_pin_screen_and_write_to_user_defaults(*pin_screen, ctx)
                });
                ctx.notify();
            }
            QuakeEditorSetHeightPercentage => self.set_height_ratio(ctx),
            QuakeEditorSetWidthPercentage => self.set_width_ratio(ctx),
            QuakeEditorResetWidthHeight => self.reset_size_percentage(ctx),
            QuakeEditorTogglePinWindow => {
                KeysSettings::handle(ctx).update(ctx, |keys_settings, ctx| {
                    keys_settings
                        .toggle_hide_quake_mode_window_when_unfocused_and_write_to_user_defaults(
                            ctx,
                        )
                });
            }
            SetExtraMetaKeys(extra_meta_keys) => {
                KeysSettings::handle(ctx).update(ctx, |keys_settings, ctx| {
                    report_if_error!(keys_settings
                        .extra_meta_keys
                        .set_value(*extra_meta_keys, ctx))
                });
            }
            ToggleLeftMetaKey => {
                let current_meta_keys = *KeysSettings::as_ref(ctx).extra_meta_keys;
                KeysSettings::handle(ctx).update(ctx, |keys_settings, ctx| {
                    report_if_error!(keys_settings
                        .extra_meta_keys
                        .set_value(current_meta_keys.toggle_left_key(), ctx))
                });
            }
            ToggleRightMetaKey => {
                let current_meta_keys = *KeysSettings::as_ref(ctx).extra_meta_keys;
                KeysSettings::handle(ctx).update(ctx, |keys_settings, ctx| {
                    report_if_error!(keys_settings
                        .extra_meta_keys
                        .set_value(current_meta_keys.toggle_right_key(), ctx))
                });
            }
            ToggleMouseReporting => {
                AltScreenReporting::handle(ctx).update(ctx, |reporting, ctx| {
                    reporting
                        .mouse_reporting_enabled
                        .toggle_and_save_value(ctx)
                        .expect("MouseReportingEnabled failed to serialize");
                });
                ctx.notify();
            }
            ToggleScrollReporting => {
                AltScreenReporting::handle(ctx).update(ctx, |reporting, ctx| {
                    reporting
                        .scroll_reporting_enabled
                        .toggle_and_save_value(ctx)
                        .expect("ScrollReportingEnabled failed to serialize");
                });
                ctx.notify();
            }
            ToggleFocusReporting => {
                AltScreenReporting::handle(ctx).update(ctx, |reporting, ctx| {
                    reporting
                        .focus_reporting_enabled
                        .toggle_and_save_value(ctx)
                        .expect("FocusReportingEnabled failed to serialize");
                });
                ctx.notify();
            }
            ToggleLongRunningNotifications => {
                let current_settings = SessionSettings::as_ref(ctx).notifications.value().clone();

                let is_long_running_enabled = !current_settings.is_long_running_enabled;

                SessionSettings::handle(ctx).update(ctx, |settings, ctx| {
                    let new_settings = NotificationsSettings {
                        is_long_running_enabled,
                        ..current_settings
                    };

                    if let Err(e) = settings.notifications.set_value(new_settings, ctx) {
                        log::error!("Failed to persist Notifications setting: {e}");
                    }
                });
                ctx.notify();
            }
            SetLongRunningNotificationThreshold => {
                let user_input = self
                    .notifications_long_running_threshold_editor
                    .as_ref(ctx)
                    .buffer_text(ctx);

                if let Ok(long_running_threshold) = user_input.parse::<f32>() {
                    if long_running_threshold > 0.0 {
                        // TODO: use try_from_secs_32 in the future to avoid previous cmp
                        let current_settings =
                            SessionSettings::as_ref(ctx).notifications.value().clone();
                        SessionSettings::handle(ctx).update(ctx, |settings, ctx| {
                            let new_settings = NotificationsSettings {
                                long_running_threshold: Duration::from_secs_f32(
                                    long_running_threshold,
                                ),
                                ..current_settings
                            };
                            if let Err(e) = settings.notifications.set_value(new_settings, ctx) {
                                log::error!("Error persisting notifications setting: {e}");
                            }
                        });
                    }
                }
            }
            TogglePasswordPromptNotifications => {
                let current_settings = SessionSettings::as_ref(ctx).notifications.value().clone();
                let is_password_prompt_enabled = !current_settings.is_password_prompt_enabled;

                SessionSettings::handle(ctx).update(ctx, |settings, ctx| {
                    let new_settings = NotificationsSettings {
                        is_password_prompt_enabled,
                        ..current_settings
                    };
                    if let Err(e) = settings.notifications.set_value(new_settings, ctx) {
                        log::error!("Error persisting notifications setting: {e}");
                    }
                });
                ctx.notify();
            }
            ToggleAgentTaskCompletedNotifications => {
                let current_settings = SessionSettings::as_ref(ctx).notifications.value().clone();
                let is_agent_task_completed_enabled =
                    !current_settings.is_agent_task_completed_enabled;

                SessionSettings::handle(ctx).update(ctx, |settings, ctx| {
                    let new_settings = NotificationsSettings {
                        is_agent_task_completed_enabled,
                        ..current_settings
                    };
                    if let Err(e) = settings.notifications.set_value(new_settings, ctx) {
                        log::error!("Error persisting notifications setting: {e}");
                    }
                });
                ctx.notify();
            }
            ToggleNeedsAttentionNotifications => {
                let current_settings = SessionSettings::as_ref(ctx).notifications.value().clone();
                let is_agent_needs_attention_enabled = !current_settings.is_needs_attention_enabled;

                SessionSettings::handle(ctx).update(ctx, |settings, ctx| {
                    let new_settings = NotificationsSettings {
                        is_needs_attention_enabled: is_agent_needs_attention_enabled,
                        ..current_settings
                    };
                    if let Err(e) = settings.notifications.set_value(new_settings, ctx) {
                        log::error!("Error persisting notifications setting: {e}");
                    }
                });
                ctx.notify();
            }
            ToggleNotificationSound => {
                let current_settings = SessionSettings::as_ref(ctx).notifications.value().clone();
                let play_notification_sound = !current_settings.play_notification_sound;

                SessionSettings::handle(ctx).update(ctx, |settings, ctx| {
                    let new_settings = NotificationsSettings {
                        play_notification_sound,
                        ..current_settings
                    };
                    if let Err(e) = settings.notifications.set_value(new_settings, ctx) {
                        log::error!("Error persisting notification sound setting: {e}");
                    }
                });
                ctx.notify();
            }
            ToggleAgentInAppNotifications => {
                AISettings::handle(ctx).update(ctx, |settings, ctx| {
                    report_if_error!(settings.show_agent_notifications.toggle_and_save_value(ctx));
                });
                ctx.notify();
            }
            ToggleCompletionsOpenWhileTyping => {
                InputSettings::handle(ctx).update(ctx, |input_settings, ctx| {
                    report_if_error!(input_settings
                        .completions_open_while_typing
                        .toggle_and_save_value(ctx));
                });
            }
            ToggleCommandCorrections => {
                InputSettings::handle(ctx).update(ctx, |input_settings, ctx| {
                    report_if_error!(input_settings
                        .command_corrections
                        .toggle_and_save_value(ctx));
                });
            }
            ToggleErrorUnderlining => {
                InputSettings::handle(ctx).update(ctx, |input_settings, ctx| {
                    report_if_error!(input_settings.error_underlining.toggle_and_save_value(ctx));
                });
            }
            ToggleSyntaxHighlighting => {
                InputSettings::handle(ctx).update(ctx, |input_settings, ctx| {
                    report_if_error!(input_settings
                        .syntax_highlighting
                        .toggle_and_save_value(ctx));
                });
            }
            ToggleAliasExpansion => {
                AliasExpansionSettings::handle(ctx).update(ctx, |alias_expansion_settings, ctx| {
                    report_if_error!(alias_expansion_settings
                        .alias_expansion_enabled
                        .toggle_and_save_value(ctx));
                });
            }
            ToggleMiddleClickPaste => {
                SelectionSettings::handle(ctx).update(ctx, |selection_settings, ctx| {
                    report_if_error!(selection_settings
                        .middle_click_paste_enabled
                        .toggle_and_save_value(ctx));
                });
            }
            ToggleShowInputHintText => {
                InputSettings::handle(ctx).update(ctx, |input_settings, ctx| {
                    report_if_error!(input_settings.show_hint_text.toggle_and_save_value(ctx));
                });
            }
            ToggleShowTerminalInputMessageLine => {
                InputSettings::handle(ctx).update(ctx, |input_settings, ctx| {
                    report_if_error!(input_settings
                        .show_terminal_input_message_bar
                        .toggle_and_save_value(ctx));
                });
            }
            ToggleLinkTooltip => {
                GeneralSettings::handle(ctx).update(ctx, |settings, ctx| {
                    report_if_error!(settings.link_tooltip.toggle_and_save_value(ctx));
                });
            }
            ToggleShowWarningBeforeQuitting => {
                GeneralSettings::handle(ctx).update(ctx, |warning_settings, ctx| {
                    report_if_error!(warning_settings
                        .show_warning_before_quitting
                        .toggle_and_save_value(ctx));
                })
            }
            ToggleSmartSelection => {
                SemanticSelection::handle(ctx).update(ctx, |selection, ctx| {
                    report_if_error!(selection.smart_select_enabled.toggle_and_save_value(ctx));
                });
            }
            SetWordCharAllowlist => {
                let word_boundary_allowlist = self
                    .word_boundary_editor
                    .read(ctx, |editor, ctx| editor.buffer_text(ctx));

                SemanticSelection::handle(ctx).update(ctx, |selection, ctx| {
                    report_if_error!(selection
                        .word_char_allowlist
                        .set_value(word_boundary_allowlist, ctx));
                });
            }
            ResetWordCharAllowlist => {
                SemanticSelection::handle(ctx).update(ctx, |selection, ctx| {
                    report_if_error!(selection.word_char_allowlist.set_value_to_default(ctx));
                });
            }
            ToggleUseAudibleBell => {
                TerminalSettings::handle(ctx).update(ctx, |terminal_settings, ctx| {
                    report_if_error!(terminal_settings
                        .use_audible_bell
                        .toggle_and_save_value(ctx));
                })
            }
            SetTabBehavior(tab_behavior) => self.set_tab_behavior_setting(tab_behavior, ctx),
            SetNewTabPlacement(new_tab_placement) => {
                self.set_new_tab_placement(new_tab_placement, ctx)
            }
            SetDefaultSessionMode(mode) => self.set_default_session_mode(mode, ctx),
            SearchForKeybinding(query) => {
                ctx.emit(FeaturesSettingsPageEvent::SearchForKeybinding(
                    query.clone(),
                ));
                ctx.notify();
            }
            ToggleAutosuggestions => {
                AppEditorSettings::handle(ctx).update(ctx, |editor_settings, ctx| {
                    editor_settings
                        .enable_autosuggestions
                        .toggle_and_save_value(ctx)
                        .expect("failed to serialize EnableAutosuggestions");
                    ctx.notify();
                })
            }
            ToggleAutosuggestionKeybindingHint => {
                AppEditorSettings::handle(ctx).update(ctx, |editor_settings, ctx| {
                    editor_settings
                        .autosuggestion_keybinding_hint
                        .toggle_and_save_value(ctx)
                        .expect("failed to serialize HideAutosuggestionKeybindingHint");
                    ctx.notify();
                })
            }
            ToggleShowAutosuggestionIgnoreButton => {
                AppEditorSettings::handle(ctx).update(ctx, |editor_settings, ctx| {
                    editor_settings
                        .show_autosuggestion_ignore_button
                        .toggle_and_save_value(ctx)
                        .expect("failed to serialize ShowAutosuggestionIgnoreButton");
                    ctx.notify();
                })
            }
            TogglePreferLowPowerGPU => {
                let new_value = GPUSettings::handle(ctx).update(ctx, |gpu_settings, ctx| {
                    report_if_error!(gpu_settings.prefer_low_power_gpu.toggle_and_save_value(ctx));
                    *gpu_settings.prefer_low_power_gpu.value()
                });
                ctx.update_rendering_config(|config| {
                    config.gpu_power_preference = if new_value {
                        GPUPowerPreference::LowPower
                    } else {
                        GPUPowerPreference::default()
                    }
                });
                self.gpu_power_preference_changed = true;
            }
            SetPreferredGraphicsBackend(graphics_backend) => {
                GPUSettings::handle(ctx).update(ctx, |gpu_settings, ctx| {
                    report_if_error!(gpu_settings
                        .preferred_backend
                        .set_value(*graphics_backend, ctx));
                });
                ctx.update_rendering_config(|config| config.backend_preference = *graphics_backend);
                self.graphics_backend_preference_changed = true;
            }
            ToggleShowTerminalZeroStateBlock => {
                TerminalSettings::handle(ctx).update(ctx, |terminal_settings, ctx| {
                    report_if_error!(terminal_settings
                        .show_terminal_zero_state_block
                        .toggle_and_save_value(ctx));
                });
            }
            ToggleLinuxClipboardSelection => {
                SelectionSettings::handle(ctx).update(ctx, |selection_settings, ctx| {
                    report_if_error!(selection_settings
                        .linux_selection_clipboard
                        .toggle_and_save_value(ctx));
                });
            }
            #[cfg(any(target_os = "linux", target_os = "freebsd"))]
            ToggleForceX11 => {
                LinuxAppConfiguration::handle(ctx).update(ctx, |linux_app_configuration, ctx| {
                    report_if_error!(linux_app_configuration.force_x11.toggle_and_save_value(ctx));
                });
                self.force_x11_changed = true;
                // This is a workaround to make sure the user sees the new text that is added to the description after changing the setting.
                // Without scrolling, the new description text gets cut off.
                self.page.scroll_by(warpui::units::Pixels::new(40.));
                ctx.notify();
            }
            ToggleQuitOnLastWindowClosed => {
                GeneralSettings::handle(ctx).update(ctx, |settings, ctx| {
                    report_if_error!(settings
                        .quit_on_last_window_closed
                        .toggle_and_save_value(ctx));
                })
            }
            ToggleAtContextMenuInTerminalMode => {
                InputSettings::handle(ctx).update(ctx, |input_settings, ctx| {
                    report_if_error!(input_settings
                        .at_context_menu_in_terminal_mode
                        .toggle_and_save_value(ctx));
                });
            }
            ToggleSlashCommandsInTerminalMode => {
                InputSettings::handle(ctx).update(ctx, |input_settings, ctx| {
                    report_if_error!(input_settings
                        .enable_slash_commands_in_terminal
                        .toggle_and_save_value(ctx));
                });
            }
            // Zap:`ToggleOutlineCodebaseSymbolsForAtContextMenu` action 随 outline
            // 下线推退删除。
            ToggleAutoOpenCodeReviewPane => {
                GeneralSettings::handle(ctx).update(ctx, |settings, ctx| {
                    report_if_error!(settings
                        .auto_open_code_review_pane_on_first_agent_change
                        .toggle_and_save_value(ctx));
                })
            }
            SetNotificationToastDuration => {
                let user_input = self
                    .notification_toast_duration_editor
                    .as_ref(ctx)
                    .buffer_text(ctx);

                if let Ok(duration_secs) = user_input.parse::<u64>() {
                    if duration_secs > 0 {
                        SessionSettings::handle(ctx).update(ctx, |settings, ctx| {
                            if let Err(e) = settings
                                .notification_toast_duration_secs
                                .set_value(duration_secs, ctx)
                            {
                                log::error!("Error persisting notification toast duration: {e}");
                            }
                        });
                    }
                }
            }
            MakeWarpDefaultTerminal => {
                DefaultTerminal::handle(ctx).update(ctx, |default_terminal, ctx| {
                    default_terminal.make_warp_default(ctx);
                });
            }
        }

        send_telemetry_from_ctx!(action.telemetry_event(ctx), ctx);
    }
}

impl View for FeaturesPageView {
    fn ui_name() -> &'static str {
        "FeaturesPage"
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        self.page.render(self, app)
    }
}

impl FeaturesPageView {
    pub fn new(
        global_resource_handles: GlobalResourceHandles,
        ctx: &mut ViewContext<FeaturesPageView>,
    ) -> Self {
        ctx.observe(
            &DisplayCount::handle(ctx),
            Self::on_display_count_model_changed,
        );

        // Listen for model changes on all the settings that are used in this view.
        ctx.subscribe_to_model(&AppEditorSettings::handle(ctx), |_, _, _, ctx| ctx.notify());

        ctx.subscribe_to_model(&SelectionSettings::handle(ctx), |_, _, _, ctx| ctx.notify());

        // TODO(CORE-3029): Remove when we launch the new SSH Warpification.
        ctx.subscribe_to_model(&SshSettings::handle(ctx), |_, _, _, ctx| ctx.notify());
        ctx.subscribe_to_model(&AltScreenReporting::handle(ctx), |_, _, _, ctx| {
            ctx.notify()
        });
        ctx.subscribe_to_model(&BlockListSettings::handle(ctx), |_, _, _, ctx| ctx.notify());
        ctx.subscribe_to_model(&AliasExpansionSettings::handle(ctx), |_, _, _, ctx| {
            ctx.notify()
        });
        ctx.subscribe_to_model(&CommandSearchSettings::handle(ctx), |_, _, _, ctx| {
            ctx.notify()
        });
        ctx.subscribe_to_model(&GPUSettings::handle(ctx), |me, _, _, ctx| {
            me.refresh_preferred_graphics_backend_dropdown(ctx);
            ctx.notify();
        });
        ctx.subscribe_to_model(&InputSettings::handle(ctx), |me, _, event, ctx| {
            if matches!(
                event,
                InputSettingsChangedEvent::CompletionsOpenWhileTyping { .. }
            ) {
                me.refresh_tab_behavior_dropdown(ctx);
            }
            ctx.notify();
        });
        ctx.subscribe_to_model(
            &ScrollSettings::handle(ctx),
            |me, scroll_settings, event, ctx| {
                if matches!(
                    event,
                    ScrollSettingsChangedEvent::MouseScrollMultiplier { .. }
                ) {
                    me.mouse_scroll_input_editor.update(ctx, |editor, ctx| {
                        editor.set_buffer_text(
                            format!("{}", *scroll_settings.as_ref(ctx).mouse_scroll_multiplier)
                                .as_str(),
                            ctx,
                        );
                    })
                }
                ctx.notify()
            },
        );
        ctx.subscribe_to_model(&GeneralSettings::handle(ctx), |_, _, _, ctx| ctx.notify());
        ctx.subscribe_to_model(&KeysSettings::handle(ctx), |me, _, _, ctx| {
            me.handle_hotkey_settings_update(ctx);
        });
        ctx.subscribe_to_model(&SessionSettings::handle(ctx), |me, _, event, ctx| {
            match event {
                SessionSettingsChangedEvent::Notifications { .. } => {
                    // Update the value of the notifications threshold input to match the new setting
                    me.notifications_long_running_threshold_editor
                        .update(ctx, |editor, ctx| {
                            editor.set_buffer_text(
                                &format!(
                                    "{}",
                                    SessionSettings::handle(ctx)
                                        .as_ref(ctx)
                                        .notifications
                                        .long_running_threshold
                                        .as_secs_f32()
                                ),
                                ctx,
                            );
                        });
                }
                SessionSettingsChangedEvent::NotificationToastDurationSecs { .. } => {
                    me.notification_toast_duration_editor
                        .update(ctx, |editor, ctx| {
                            editor.set_buffer_text(
                                &format!(
                                    "{}",
                                    *SessionSettings::as_ref(ctx).notification_toast_duration_secs
                                ),
                                ctx,
                            );
                        });
                }
                SessionSettingsChangedEvent::NewSessionShellOverride { .. } => {
                    #[cfg(feature = "local_tty")]
                    {
                        use super::features::startup_shell::NewSessionShellAction;
                        use crate::terminal::session_settings::StartupShell;
                        me.startup_shell_view.update(ctx, |_, ctx| {
                            if matches!(
                                *SessionSettings::as_ref(ctx).startup_shell_override.value(),
                                StartupShell::Custom(_),
                            ) {
                                ctx.dispatch_typed_action(
                                    &NewSessionShellAction::ShowCustomPathInput,
                                );
                            }
                            ctx.notify();
                        });
                    }
                }
                _ => {}
            }
            ctx.notify()
        });
        ctx.subscribe_to_model(
            &TerminalSettings::handle(ctx),
            |me, terminal_settings, event, ctx| {
                if matches!(event, TerminalSettingsChangedEvent::MaximumGridSize { .. }) {
                    me.max_block_size_input_editor.update(ctx, |editor, ctx| {
                        editor.set_buffer_text(
                            &format!("{}", *terminal_settings.as_ref(ctx).maximum_grid_size),
                            ctx,
                        );
                    });
                }
                ctx.notify()
            },
        );

        ctx.subscribe_to_model(&UndoCloseSettings::handle(ctx), |_, _, _, ctx| ctx.notify());

        ctx.subscribe_to_model(&DefaultTerminal::handle(ctx), |_, _, _, ctx| {
            ctx.notify();
        });

        ctx.subscribe_to_model(&AISettings::handle(ctx), |me, _, event, ctx| {
            if matches!(
                event,
                AISettingsChangedEvent::IsAnyAIEnabled { .. }
                    | AISettingsChangedEvent::DefaultSessionMode { .. }
            ) {
                Self::update_default_session_mode_dropdown(
                    me.default_session_mode_dropdown.clone(),
                    ctx,
                );
                ctx.notify();
            }
        });

        let pin_position_dropdown = ctx.add_typed_action_view(|ctx| {
            let mut dropdown = Dropdown::new(ctx);

            let top = DropdownItem::new(
                quake_mode_pin_position_label(QuakeModePinPosition::Top),
                FeaturesPageAction::QuakeEditorSetPinPosition(QuakeModePinPosition::Top),
            );

            let bottom = DropdownItem::new(
                quake_mode_pin_position_label(QuakeModePinPosition::Bottom),
                FeaturesPageAction::QuakeEditorSetPinPosition(QuakeModePinPosition::Bottom),
            );

            let left = DropdownItem::new(
                quake_mode_pin_position_label(QuakeModePinPosition::Left),
                FeaturesPageAction::QuakeEditorSetPinPosition(QuakeModePinPosition::Left),
            );

            let right = DropdownItem::new(
                quake_mode_pin_position_label(QuakeModePinPosition::Right),
                FeaturesPageAction::QuakeEditorSetPinPosition(QuakeModePinPosition::Right),
            );

            // Note that the index here has to correspond to the ordering of the items.
            let selected_index = match KeysSettings::as_ref(ctx)
                .quake_mode_settings
                .active_pin_position
            {
                QuakeModePinPosition::Top => 0,
                QuakeModePinPosition::Bottom => 1,
                QuakeModePinPosition::Left => 2,
                QuakeModePinPosition::Right => 3,
            };
            dropdown.add_items(vec![top, bottom, left, right], ctx);

            dropdown.set_selected_by_index(selected_index, ctx);
            dropdown
        });

        let pin_screen_dropdown = ctx.add_typed_action_view(|ctx| {
            let mut dropdown = Dropdown::new(ctx);
            init_display_count_dropdown(
                &KeysSettings::as_ref(ctx)
                    .quake_mode_settings
                    .value()
                    .clone(),
                DisplayCount::as_ref(ctx).num_displays(),
                &mut dropdown,
                ctx,
            );
            dropdown
        });

        let new_tab_placement_dropdown = ctx.add_typed_action_view(Dropdown::new);

        Self::update_new_tab_placement_dropdown(new_tab_placement_dropdown.clone(), ctx);

        ctx.subscribe_to_model(&TabSettings::handle(ctx), |me, _, event, ctx| {
            if matches!(event, TabSettingsChangedEvent::NewTabPlacement { .. }) {
                Self::update_new_tab_placement_dropdown(me.new_tab_placement_dropdown.clone(), ctx);
            }
            ctx.notify();
        });

        let default_session_mode_dropdown = ctx.add_typed_action_view(FilterableDropdown::new);
        Self::update_default_session_mode_dropdown(default_session_mode_dropdown.clone(), ctx);

        #[cfg(feature = "local_fs")]
        let external_editor_view = ctx.add_typed_action_view(features::ExternalEditorView::new);

        let global_hotkey_mode =
            KeysSettings::handle(ctx).read(ctx, |settings, ctx| settings.global_hotkey_mode(ctx));
        let global_hotkey_dropdown = ctx.add_typed_action_view(|ctx| {
            let mut dropdown = Dropdown::new(ctx);
            init_global_hotkey_dropdown(global_hotkey_mode, &mut dropdown, ctx);
            dropdown
        });

        // The state for this dropdown is initialized by `refresh_tab_behavior_state`.
        let tab_behavior_dropdown = ctx.add_typed_action_view(Dropdown::new);

        let ctrl_tab_behavior_dropdown = ctx.add_typed_action_view(Dropdown::new);
        Self::update_ctrl_tab_behavior_dropdown(ctrl_tab_behavior_dropdown.clone(), ctx);

        ctx.subscribe_to_model(&KeysSettings::handle(ctx), |me, _, event, ctx| {
            if matches!(
                event,
                KeysSettingsChangedEvent::CtrlTabBehaviorSetting { .. }
            ) {
                Self::update_ctrl_tab_behavior_dropdown(me.ctrl_tab_behavior_dropdown.clone(), ctx);
            }
            ctx.notify();
        });

        let graphics_backend_dropdown = ctx.add_typed_action_view(Dropdown::new);

        #[cfg(feature = "local_tty")]
        let working_directory_view = ctx.add_typed_action_view(features::WorkingDirectoryView::new);

        #[cfg(feature = "local_tty")]
        let startup_shell_view = ctx.add_typed_action_view(features::StartupShellView::new);

        let undo_close_view = ctx.add_typed_action_view(features::UndoCloseView::new);

        let appearance_handle = Appearance::handle(ctx);

        let width_and_height_editor_options = SingleLineEditorOptions {
            text: TextOptions::ui_font_size(appearance_handle.as_ref(ctx)),
            ..Default::default()
        };

        let width_editor = {
            ctx.add_typed_action_view(|ctx| {
                EditorView::single_line(width_and_height_editor_options.clone(), ctx)
            })
        };
        width_editor.update(ctx, |editor, ctx| {
            editor.set_buffer_text(
                &format!(
                    "{}",
                    &KeysSettings::handle(ctx)
                        .as_ref(ctx)
                        .quake_mode_settings
                        .value()
                        .width_percentage()
                ),
                ctx,
            );
        });
        ctx.subscribe_to_view(&width_editor, move |me, _, event, ctx| {
            me.handle_width_editor_event(event, ctx);
        });

        let word_boundary_editor = ctx.add_typed_action_view(|ctx| {
            EditorView::single_line(width_and_height_editor_options.clone(), ctx)
        });

        word_boundary_editor.update(ctx, |editor, ctx| {
            let word_char_allowlist = SemanticSelection::as_ref(ctx).word_char_allowlist_string();
            editor.set_buffer_text(&word_char_allowlist, ctx);
        });

        ctx.subscribe_to_model(&SemanticSelection::handle(ctx), |me, _, event, ctx| {
            if matches!(
                event,
                SemanticSelectionChangedEvent::WordCharAllowlist { .. }
            ) {
                me.word_boundary_editor.update(ctx, |editor, ctx| {
                    let word_char_allowlist =
                        SemanticSelection::as_ref(ctx).word_char_allowlist_string();
                    editor.set_buffer_text(&word_char_allowlist, ctx);
                });
            }
            ctx.notify();
        });

        let height_editor = {
            ctx.add_typed_action_view(|ctx| {
                EditorView::single_line(width_and_height_editor_options.clone(), ctx)
            })
        };
        height_editor.update(ctx, |editor, ctx| {
            editor.set_buffer_text(
                &format!(
                    "{}",
                    &KeysSettings::handle(ctx)
                        .as_ref(ctx)
                        .quake_mode_settings
                        .value()
                        .height_percentage()
                ),
                ctx,
            );
        });
        ctx.subscribe_to_view(&height_editor, move |me, _, event, ctx| {
            me.handle_height_editor_event(event, ctx);
        });

        // Editor for configuring max block size
        let block_size_editor = {
            ctx.add_typed_action_view(|ctx| {
                EditorView::single_line(width_and_height_editor_options.clone(), ctx)
            })
        };
        block_size_editor.update(ctx, |editor, ctx| {
            editor.set_buffer_text(
                &format!(
                    "{}",
                    *TerminalSettings::handle(ctx)
                        .as_ref(ctx)
                        .maximum_grid_size
                        .value()
                ),
                ctx,
            );
        });
        ctx.subscribe_to_view(&block_size_editor, move |me, _, event, ctx| {
            me.handle_block_size_editor_event(event, ctx);
        });

        let mouse_scroll_input_editor = ctx.add_typed_action_view(|ctx| {
            EditorView::single_line(width_and_height_editor_options.clone(), ctx)
        });
        mouse_scroll_input_editor.update(ctx, |editor, ctx| {
            editor.set_buffer_text(
                format!(
                    "{}",
                    ScrollSettings::handle(ctx)
                        .as_ref(ctx)
                        .mouse_scroll_multiplier
                        .value()
                )
                .as_str(),
                ctx,
            );
        });
        ctx.subscribe_to_view(&mouse_scroll_input_editor, |me, _, event, ctx| {
            me.handle_mouse_scroll_input_editor_event(event, ctx);
        });

        let notifications_long_running_threshold_editor = {
            ctx.add_typed_action_view(|ctx| {
                let options = SingleLineEditorOptions {
                    text: TextOptions {
                        font_size_override: Some(appearance_handle.as_ref(ctx).ui_font_footnote()),
                        ..Default::default()
                    },
                    ..Default::default()
                };

                EditorView::single_line(options, ctx)
            })
        };
        notifications_long_running_threshold_editor.update(ctx, |editor, ctx| {
            editor.set_buffer_text(
                &format!(
                    "{}",
                    SessionSettings::handle(ctx)
                        .as_ref(ctx)
                        .notifications
                        .long_running_threshold
                        .as_secs_f32()
                ),
                ctx,
            );
        });

        let notification_toast_duration_editor = ctx.add_typed_action_view(|ctx| {
            let options = SingleLineEditorOptions {
                text: TextOptions {
                    font_size_override: Some(appearance_handle.as_ref(ctx).ui_font_footnote()),
                    ..Default::default()
                },
                ..Default::default()
            };
            EditorView::single_line(options, ctx)
        });
        notification_toast_duration_editor.update(ctx, |editor, ctx| {
            editor.set_buffer_text(
                &format!(
                    "{}",
                    *SessionSettings::as_ref(ctx).notification_toast_duration_secs
                ),
                ctx,
            );
        });

        ctx.subscribe_to_model(&GPUState::handle(ctx), |me, _, event, ctx| {
            if matches!(event, GPUStateEvent::LowPowerGPUAvailable) {
                me.page = Self::build_page(ctx);
                ctx.notify();
            }
        });

        let mut features_page_view = FeaturesPageView {
            page: Self::build_page(ctx),
            global_resource_handles,
            button_mouse_states: Default::default(),
            activation_hotkey_keybinding_editor_state: KeybindingEditorState::Idle,
            completions_keystroke: Default::default(),
            autosuggestions_keystroke: Default::default(),
            activation_hotkey_keybinding: KeyBindingModifyingState::new(
                KeysSettings::as_ref(ctx)
                    .activation_hotkey_keybinding
                    .value()
                    .clone(),
            ),
            quake_mode_keybinding_editor_state: KeybindingEditorState::Idle,
            quake_mode_keybinding: KeyBindingModifyingState::new(
                KeysSettings::as_ref(ctx)
                    .quake_mode_settings
                    .value()
                    .keybinding
                    .clone(),
            ),
            quake_mode_pin_position_dropdown: pin_position_dropdown,
            quake_mode_pin_screen_dropdown: pin_screen_dropdown,
            quake_mode_width_editor: width_editor,
            quake_mode_height_editor: height_editor,

            notifications_long_running_threshold_editor,
            notification_toast_duration_editor,

            #[cfg(feature = "local_tty")]
            working_directory_view,
            #[cfg(feature = "local_tty")]
            startup_shell_view,
            undo_close_view,

            max_block_size_input_editor: block_size_editor,
            valid_max_block_size: true,

            ssh_wrapper_toggled: false,

            #[cfg(feature = "local_fs")]
            external_editor_view,
            word_boundary_editor,
            global_hotkey_dropdown,

            tab_behavior_dropdown,
            ctrl_tab_behavior_dropdown,
            graphics_backend_dropdown,
            new_tab_placement_dropdown,
            default_session_mode_dropdown,
            tab_behavior: Default::default(),

            window_id: ctx.window_id(),

            mouse_scroll_input_editor,
            valid_mouse_scroll_multiplier: true,

            #[cfg(any(target_os = "linux", target_os = "freebsd"))]
            force_x11_changed: false,
            gpu_power_preference_changed: false,
            graphics_backend_preference_changed: false,
        };

        features_page_view.refresh_tab_behavior_state(ctx);
        features_page_view.refresh_tab_behavior_dropdown(ctx);
        features_page_view.refresh_preferred_graphics_backend_dropdown(ctx);
        features_page_view
    }

    fn build_page(ctx: &mut ViewContext<Self>) -> PageType<Self> {
        let mut general_widgets: Vec<Box<dyn SettingsWidget<View = Self>>> =
            vec![Box::new(DefaultSessionModeWidget::default())];

        let native_preference_settings = NativePreferenceSettings::as_ref(ctx);
        if native_preference_settings
            .user_native_redirect_preference
            .is_supported_on_current_platform()
        {
            general_widgets.push(Box::new(NativeRedirectWidget::default()));
        }

        let general_settings = &GeneralSettings::as_ref(ctx);
        if general_settings
            .restore_session
            .is_supported_on_current_platform()
        {
            general_widgets.push(Box::new(SessionRestorationWidget::default()))
        }

        if general_settings
            .persist_conversations
            .is_supported_on_current_platform()
        {
            general_widgets.push(Box::new(ConversationPersistenceWidget::default()))
        }

        general_widgets.push(Box::new(SnackbarHeaderWidget::default()));
        general_widgets.push(Box::new(LinkTooltipWidget::default()));

        #[cfg(feature = "local_fs")]
        {
            if !FeatureFlag::ZapNewSettingsModes.is_enabled() {
                let external_editor_settings =
                    crate::util::file::external_editor::EditorSettings::as_ref(ctx);
                if external_editor_settings
                    .open_file_editor
                    .is_supported_on_current_platform()
                {
                    general_widgets.push(Box::new(ExternalEditorWidget::default()));
                }
            }
        }

        if general_settings
            .show_warning_before_quitting
            .is_supported_on_current_platform()
        {
            general_widgets.push(Box::new(QuitWarningModalWidget::default()));
        }

        if general_settings
            .quit_on_last_window_closed
            .is_supported_on_current_platform()
        {
            general_widgets.push(Box::new(QuitWhenAllWindowsClosedWidget::default()));
        }

        let scroll_settings = ScrollSettings::as_ref(ctx);
        if scroll_settings
            .mouse_scroll_multiplier
            .is_supported_on_current_platform()
        {
            general_widgets.push(Box::new(MouseScrollMultiplierWidget::default()));
        }

        if FeatureFlag::AutoOpenCodeReviewPane.is_enabled()
            && !FeatureFlag::ZapNewSettingsModes.is_enabled()
        {
            general_widgets.push(Box::new(AutoOpenCodeReviewPaneWidget::default()));
        }

        if DefaultTerminal::can_warp_become_default() {
            general_widgets.push(Box::new(DefaultTerminalWidget::default()));
        }

        let notifications_widgets: Vec<Box<dyn SettingsWidget<View = Self>>> =
            vec![Box::new(DesktopNotificationsWidget::default())];

        let mut session_widgets: Vec<Box<dyn SettingsWidget<View = Self>>> = vec![];

        session_widgets.push(Box::new(BlockLimitWidget::default()));

        if !FeatureFlag::SSHTmuxWrapper.is_enabled()
            && SshSettings::as_ref(ctx)
                .enable_legacy_ssh_wrapper
                .is_supported_on_current_platform()
        {
            session_widgets.push(Box::new(SSHWrapperWidget::default()));
        }

        if SshSettings::as_ref(ctx)
            .enable_ssh_auto_discovery
            .is_supported_on_current_platform()
        {
            session_widgets.push(Box::new(SSHAutoDiscoveryWidget::default()));
        }

        let session_settings = SessionSettings::as_ref(ctx);

        #[cfg(feature = "local_tty")]
        {
            if session_settings
                .startup_shell_override
                .is_supported_on_current_platform()
            {
                session_widgets.push(Box::new(StartupShellWidget::default()));
            }
            if session_settings
                .working_directory_config
                .is_supported_on_current_platform()
            {
                session_widgets.push(Box::new(WorkingDirectoryWidget::default()));
            }
        }

        let undo_close_settings = UndoCloseSettings::as_ref(ctx);
        if undo_close_settings
            .enabled
            .is_supported_on_current_platform()
        {
            session_widgets.push(Box::new(UndoCloseWidget::default()));
        }

        let mut keys_widgets: Vec<Box<dyn SettingsWidget<View = Self>>> = vec![];
        let keys_settings = KeysSettings::as_ref(ctx);
        if keys_settings
            .extra_meta_keys
            .is_supported_on_current_platform()
        {
            keys_widgets.push(Box::new(ExtraMetaKeysWidget::default()))
        }

        if keys_settings
            .ctrl_tab_behavior
            .is_supported_on_current_platform()
        {
            keys_widgets.push(Box::new(CtrlTabBehaviorWidget::default()));
        }

        if keys_settings
            .activation_hotkey_enabled
            .is_supported_on_current_platform()
        {
            keys_widgets.push(Box::new(GlobalHotkeyWidget::default()));
        }

        let text_editing_widgets: Vec<Box<dyn SettingsWidget<View = Self>>> =
            vec![Box::new(AutocompleteSymbolsWidget::default())];

        let mut editor_widgets: Vec<Box<dyn SettingsWidget<View = Self>>> = vec![];

        let input_settings = InputSettings::as_ref(ctx);
        if input_settings
            .error_underlining
            .is_supported_on_current_platform()
        {
            editor_widgets.push(Box::new(ErrorUnderliningWidget::default()))
        }
        if input_settings
            .syntax_highlighting
            .is_supported_on_current_platform()
        {
            editor_widgets.push(Box::new(SyntaxHighlightingWidget::default()))
        }
        if input_settings
            .completions_open_while_typing
            .is_supported_on_current_platform()
        {
            editor_widgets.push(Box::new(CompletionsMenuWhileTypingWidget::default()));
        }
        if input_settings
            .command_corrections
            .is_supported_on_current_platform()
        {
            editor_widgets.push(Box::new(CommandCorrectionsWidget::default()));
        }

        let alias_expansion_settings = AliasExpansionSettings::as_ref(ctx);
        if alias_expansion_settings
            .alias_expansion_enabled
            .is_supported_on_current_platform()
        {
            editor_widgets.push(Box::new(AliasExpansionWidget::default()));
        }

        let selection_settings = SelectionSettings::as_ref(ctx);
        if selection_settings
            .middle_click_paste_enabled
            .is_supported_on_current_platform()
        {
            editor_widgets.push(Box::new(MiddleClickPasteWidget::default()));
        }

        editor_widgets.push(Box::new(AutosuggestionKeybindingHintWidget::default()));

        if FeatureFlag::AllowIgnoringInputSuggestions.is_enabled() {
            editor_widgets.push(Box::new(AutosuggestionIgnoreButtonWidget::default()));
        }

        if input_settings
            .at_context_menu_in_terminal_mode
            .is_supported_on_current_platform()
        {
            editor_widgets.push(Box::new(AtContextMenuInTerminalModeWidget::default()));
        }

        if FeatureFlag::AgentView.is_enabled()
            && input_settings
                .enable_slash_commands_in_terminal
                .is_supported_on_current_platform()
        {
            editor_widgets.push(Box::new(SlashCommandsInTerminalModeWidget::default()));
        }

        if FeatureFlag::AgentView.is_enabled() {
            editor_widgets.push(Box::new(ShowTerminalInputMessageLineWidget::default()));
        }

        editor_widgets.push(Box::new(TabKeyBehaviorWidget::default()));

        let mut terminal_widgets: Vec<Box<dyn SettingsWidget<View = Self>>> = vec![];

        let reporting_settings = AltScreenReporting::as_ref(ctx);
        if reporting_settings
            .mouse_reporting_enabled
            .is_supported_on_current_platform()
        {
            terminal_widgets.push(Box::new(MouseReportingWidget::default()));
        }
        if reporting_settings
            .scroll_reporting_enabled
            .is_supported_on_current_platform()
        {
            terminal_widgets.push(Box::new(ScrollReportingWidget::default()));
        }
        if reporting_settings
            .focus_reporting_enabled
            .is_supported_on_current_platform()
        {
            terminal_widgets.push(Box::new(FocusReportingWidget::default()));
        }

        let terminal_settings = TerminalSettings::as_ref(ctx);
        if terminal_settings
            .use_audible_bell
            .is_supported_on_current_platform()
        {
            terminal_widgets.push(Box::new(AudibleBellWidget::default()));
        }

        if FeatureFlag::AgentView.is_enabled() {
            terminal_widgets.push(Box::new(ShowTerminalZeroStateBlockWidget::default()));
        }

        terminal_widgets.push(Box::new(SmartSelectWidget::default()));
        terminal_widgets.push(Box::new(CopyOnSelectWidget::default()));
        terminal_widgets.push(Box::new(NewTabPlacementWidget::default()));

        let mut system_widgets: Vec<Box<dyn SettingsWidget<View = Self>>> = vec![];
        let selection_settings = SelectionSettings::as_ref(ctx);
        if selection_settings
            .linux_selection_clipboard
            .is_supported_on_current_platform()
        {
            system_widgets.push(Box::new(LinuxSelectionClipboardWidget::default()));
        }

        let gpu_settings = GPUSettings::as_ref(ctx);
        if gpu_settings
            .prefer_low_power_gpu
            .is_supported_on_current_platform()
            && GPUState::as_ref(ctx).is_low_power_gpu_available()
        {
            system_widgets.push(Box::new(GPUWidget::default()));
        }

        if gpu_settings
            .preferred_backend
            .is_supported_on_current_platform()
        {
            system_widgets.push(Box::new(GraphicsBackendWidget::default()));
        }

        #[cfg(any(target_os = "linux", target_os = "freebsd"))]
        {
            if windowing_system_is_customizable(ctx) {
                system_widgets.push(Box::new(WindowSystemWidget::default()));
            }
        }

        let categories = vec![
            Category::new(
                Box::leak(crate::t!("settings-features-category-general").into_boxed_str()),
                general_widgets,
            ),
            Category::new(
                Box::leak(crate::t!("settings-features-category-session").into_boxed_str()),
                session_widgets,
            ),
            Category::new(
                Box::leak(crate::t!("settings-features-category-keys").into_boxed_str()),
                keys_widgets,
            ),
            Category::new(
                Box::leak(crate::t!("settings-features-category-text-editing").into_boxed_str()),
                text_editing_widgets,
            ),
            Category::new(
                Box::leak(crate::t!("settings-features-category-terminal-input").into_boxed_str()),
                editor_widgets,
            ),
            Category::new(
                Box::leak(crate::t!("settings-features-category-terminal").into_boxed_str()),
                terminal_widgets,
            ),
            Category::new(
                Box::leak(crate::t!("settings-features-category-notifications").into_boxed_str()),
                notifications_widgets,
            ),
            Category::new(
                Box::leak(crate::t!("settings-features-category-workflows").into_boxed_str()),
                vec![Box::new(WorkflowsInCommandSearch::default())],
            ),
            Category::new(
                Box::leak(crate::t!("settings-features-category-system").into_boxed_str()),
                system_widgets,
            ),
        ];

        PageType::new_categorized(categories, None)
    }
}

impl SettingsPageMeta for FeaturesPageView {
    fn section() -> SettingsSection {
        SettingsSection::Features
    }

    fn should_render(&self, _ctx: &AppContext) -> bool {
        true
    }

    fn on_page_selected(&mut self, _: bool, ctx: &mut ViewContext<Self>) {
        // On MacOS, we rely on [`warpui::platform::AppCallbacks::on_screen_changed`] to update and
        // notify on the [`DisplayCount`] model. However, no mechanism exists on Linux to trigger
        // that callback. As a workaround, we check for updates here where quake mode is
        // configured.
        #[cfg(any(target_os = "linux", target_os = "freebsd"))]
        DisplayCount::handle(ctx).update(ctx, |display_count, ctx| {
            display_count.0 = ctx.windows().display_count();
            ctx.notify();
        });

        // Make sure we're not already showing the hint text for the SSH wrapper
        // toggle when the user switches to the page.
        self.ssh_wrapper_toggled = false;

        // Fetch the latest tab behavior state in case the user changed their keybindings
        // since we last loaded this page.
        self.refresh_tab_behavior_state(ctx);
        self.refresh_tab_behavior_dropdown(ctx);
        self.refresh_preferred_graphics_backend_dropdown(ctx);
    }

    fn update_filter(&mut self, query: &str, ctx: &mut ViewContext<Self>) -> MatchData {
        self.page.update_filter(query, ctx)
    }

    fn scroll_to_widget(&mut self, widget_id: &'static str) {
        self.page.scroll_to_widget(widget_id)
    }

    fn clear_highlighted_widget(&mut self) {
        self.page.clear_highlighted_widget();
    }
}

impl From<ViewHandle<FeaturesPageView>> for SettingsPageViewHandle {
    fn from(view_handle: ViewHandle<FeaturesPageView>) -> Self {
        SettingsPageViewHandle::Features(view_handle)
    }
}

pub(super) fn render_group(
    children: impl IntoIterator<Item = Box<dyn Element>>,
    appearance: &Appearance,
) -> Box<dyn Element> {
    let bar = Container::new(
        ConstrainedBox::new(Empty::new().finish())
            .with_width(4.)
            .finish(),
    )
    .with_background(appearance.theme().outline())
    .with_corner_radius(CornerRadius::with_all(Radius::Percentage(50.)))
    .with_margin_right(8.)
    .with_margin_left(8.)
    .finish();

    Container::new(
        Flex::row()
            .with_main_axis_size(MainAxisSize::Max)
            .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_child(bar)
            .with_child(
                Shrinkable::new(1., Flex::column().with_children(children).finish()).finish(),
            )
            .finish(),
    )
    .with_margin_top(-4.)
    .with_margin_bottom(HEADER_PADDING)
    .finish()
}

fn init_global_hotkey_dropdown(
    hotkey_mode: GlobalHotkeyMode,
    dropdown: &mut Dropdown<FeaturesPageAction>,
    ctx: &mut ViewContext<Dropdown<FeaturesPageAction>>,
) {
    let items = vec![
        DropdownItem::new(
            GlobalHotkeyMode::Disabled.as_dropdown_label(),
            FeaturesPageAction::SetGlobalHotkeyMode(GlobalHotkeyMode::Disabled),
        ),
        DropdownItem::new(
            GlobalHotkeyMode::QuakeMode.as_dropdown_label(),
            FeaturesPageAction::SetGlobalHotkeyMode(GlobalHotkeyMode::QuakeMode),
        ),
        DropdownItem::new(
            GlobalHotkeyMode::ActivationHotkey.as_dropdown_label(),
            FeaturesPageAction::SetGlobalHotkeyMode(GlobalHotkeyMode::ActivationHotkey),
        ),
    ];

    dropdown.set_items(items, ctx);
    dropdown.set_selected_by_name(hotkey_mode.as_dropdown_label(), ctx);
}

fn init_display_count_dropdown(
    quake_mode_settings: &QuakeModeSettings,
    display_count: usize,
    dropdown: &mut Dropdown<FeaturesPageAction>,
    ctx: &mut ViewContext<Dropdown<FeaturesPageAction>>,
) {
    let no_preference = DropdownItem::new(
        crate::t!("settings-features-active-screen"),
        //|| {
        FeaturesPageAction::QuakeEditorSetPinScreen(None), //}
    );
    let mut items = vec![no_preference];
    items.push(DropdownItem::new(
        format!("{}", DisplayIdx::Primary),
        //move ||
        FeaturesPageAction::QuakeEditorSetPinScreen(Some(DisplayIdx::Primary)),
    ));

    (1..display_count).for_each(|idx| {
        items.push(DropdownItem::new(
            format!("{}", DisplayIdx::External(idx - 1)),
            //move || {
            FeaturesPageAction::QuakeEditorSetPinScreen(Some(DisplayIdx::External(idx - 1))), //},
        ));
    });

    dropdown.set_items(items, ctx);
    match quake_mode_settings.pin_screen {
        Some(idx) if idx.is_valid_given_display_count(display_count) => {
            dropdown.set_selected_by_name(format!("{idx}"), ctx)
        }
        _ => dropdown.set_selected_by_name(crate::t!("settings-features-active-screen"), ctx),
    };
}
