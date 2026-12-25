mod actions;
mod block_widgets;
mod dropdowns;
mod font_widgets;
mod tab_widgets;
mod window_widgets;

use super::directory_color_add_picker::{DirectoryColorAddPicker, DirectoryColorAddPickerEvent};
use super::settings_page::{
    AdditionalInfo, Category, LocalOnlyIconState, MatchData, PageType, SettingsWidget,
};
use super::{flags, SettingsSection};
use super::{
    settings_page::{
        build_reset_button, render_body_item, render_body_item_label, render_dropdown_item,
        SettingsPageEvent, SettingsPageMeta, SettingsPageViewHandle, ToggleState, HEADER_PADDING,
    },
    SettingsAction,
};
use super::{SettingActionPairContexts, SettingActionPairDescriptions, ToggleSettingActionPair};
use crate::appearance::{Appearance, AppearanceEvent};
use crate::channel::{Channel, ChannelState};
use crate::context_chips::prompt::PromptEvent;
use crate::context_chips::renderer::ChipDragState;
use crate::context_chips::{
    prompt::Prompt, renderer::Renderer as ContextChipRenderer, ChipAvailability,
};
use crate::editor::{
    EditOrigin, Event as EditorEvent, InteractionState, SingleLineEditorOptions, TextOptions,
};
use crate::gpu_state::{GPUState, GPUStateEvent};
use crate::prompt::editor_modal::OpenSource as PromptEditorOpenSource;
use crate::server::telemetry::InputUXChangeOrigin;
use crate::settings::{
    active_theme_kind,
    app_icon::{AppIcon, AppIconSettings},
    language::{Language, LanguageSettings},
    respect_system_theme, AIFontName, AppEditorSettings, CursorBlink, CursorBlinkEnabled,
    EnforceMinimumContrast, FocusPaneOnHover, FontSettings, FontSettingsChangedEvent, InputBoxType,
    InputModeSettings, InputModeState, MonospaceFontName, PaneSettings, ShouldDimInactivePanes,
    ThemeSettings, UiFontName, UseSystemTheme, DEFAULT_MONOSPACE_FONT_NAME, UI_FONT_SIZE_MAX,
    UI_FONT_SIZE_MIN,
};
use crate::settings::{CursorDisplayType, GPUSettings, InputSettings, InputSettingsChangedEvent};
use crate::terminal::block_list_viewport::InputMode;
use crate::terminal::blockgrid_element::BlockGridElement;
use crate::terminal::ligature_settings::{LigatureRenderingEnabled, LigatureSettings};
use crate::terminal::model::blockgrid::BlockGrid;
use crate::terminal::model::ObfuscateSecrets;
use crate::terminal::session_settings::SessionSettings;
use crate::terminal::settings::{
    AltScreenPadding, AltScreenPaddingMode, Spacing, SpacingMode, TerminalSettings,
};
use crate::terminal::{BlockListSettings, ShowBlockDividers};
use crate::terminal::{ShowJumpToBottomOfBlockButton, SizeInfo};
use crate::themes::theme::{self, RespectSystemTheme, SelectedSystemThemes, ThemeKind, WarpTheme};
use crate::user_config::WarpConfig;
use crate::util::bindings;
use crate::window_settings::{
    BackgroundBlurRadius, BackgroundBlurTexture, BackgroundOpacity, LeftPanelVisibilityAcrossTabs,
    OpenWindowsAtCustomSize, WindowSettings, WindowSettingsChangedEvent, ZoomLevel,
};
use crate::workspace::header_toolbar_editor::HeaderToolbarInlineEditor;
use crate::workspace::tab_settings::{
    DirectoryTabColor, PreserveActiveTabColor, ShowCodeReviewButton, ShowIndicatorsButton,
    ShowTitleBarSearchBar, ShowVerticalTabPanelInRestoredWindows, TabCloseButtonPosition,
    TabSettings, TabSettingsChangedEvent, UseLatestUserPromptAsConversationTitleInTabNames,
    UseVerticalTabs, WorkspaceDecorationVisibility,
};
use crate::workspace::WorkspaceAction;
use crate::{editor::EditorView, themes::theme_chooser::ThemeChooserMode};
use crate::{
    features::FeatureFlag,
    view_components::{Dropdown, DropdownItem, FilterableDropdown},
};
use crate::{report_error, report_if_error, themes};
use crate::{send_telemetry_from_ctx, server::telemetry::TelemetryEvent};
use ::settings::{Setting, SettingSection, ToggleableSetting};
use block_widgets::*;
use enum_iterator::all;
use font_widgets::*;
use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use tab_widgets::*;
use warp_core::ui::theme::color::internal_colors;
use warp_util::path::user_friendly_path;
use warpui::elements::{
    Clipped, Empty, FormattedTextElement, MainAxisAlignment, MainAxisSize, Text, Wrap,
};
use warpui::fonts::{FamilyId, FontInfo, Weight};
use warpui::keymap::{ContextPredicate, FixedBinding};
use warpui::platform::{Cursor, FilePickerConfiguration, GraphicsBackend};
use warpui::ui_components::button::ButtonVariant;
use warpui::ui_components::components::{Coords, UiComponent, UiComponentStyles};
use warpui::ui_components::radio_buttons::{
    RadioButtonItem, RadioButtonLayout, RadioButtonStateHandle,
};
use warpui::ui_components::slider::SliderStateHandle;
use warpui::ui_components::switch::SwitchStateHandle;
use warpui::units::IntoPixels;
use window_widgets::*;

use warpui::id;
use warpui::{
    elements::{
        Align, Border, ChildView, ConstrainedBox, Container, CornerRadius, CrossAxisAlignment,
        Dismiss, Element, Fill, Flex, Hoverable, MouseStateHandle, ParentElement, Radius,
        Shrinkable, DEFAULT_UI_LINE_HEIGHT_RATIO,
    },
    rendering::ThinStrokes,
};
use warpui::{platform::SystemTheme, Action};
use warpui::{
    AppContext, Entity, ModelHandle, SingletonEntity, TypedActionView, UpdateModel, View,
    ViewContext, ViewHandle, WindowId,
};

use crate::settings::UseThinStrokes;
use crate::ui_components::color_dot::{render_color_dot, TAB_COLOR_OPTIONS};
use crate::ui_components::icons::Icon;
use crate::view_components::action_button::{ActionButton, ButtonSize, NakedTheme};

const FONT_SIZE_INPUT_BOX_WIDTH: f32 = 80.;
const NOTEBOOK_FONT_SIZE_INPUT_BOX_WIDTH: f32 = 50.;
const FONT_FAMILY_DROPDOWN_WIDTH: f32 = 225.;
const FONT_WEIGHT_DROPDOWN_WIDTH: f32 = 100.;
const LINE_HEIGHT_INPUT_BOX_WIDTH: f32 = 80.;
const OPACITY_SLIDER_WIDTH: f32 = 150.;
const MIN_FONT_SIZE: usize = 1;
const MAX_FONT_SIZE: usize = 120;
const MIN_LINE_SPACING: f32 = 0.1;
const MAX_LINE_SPACING: f32 = 5.;

const INPUT_MODE_DROPDOWN_WIDTH: f32 = 225.;

// Max and min sizes for new window creation in terms of rows and cols
const MIN_NEW_WINDOW_ROWS_OR_COLS: u16 = 5;
const MAX_NEW_WINDOW_ROWS_OR_COLS: u16 = 2000;

fn default_font_label(is_ai_font: bool) -> String {
    if is_ai_font {
        format!("{} (default)", AIFontName::default_value())
    } else {
        format!("{} (default)", MonospaceFontName::default_value())
    }
}

pub fn init_actions_from_parent_view<T: Action + Clone>(
    app: &mut AppContext,
    context: &ContextPredicate,
    builder: fn(SettingsAction) -> T,
) {
    // Add all the toggle settings from the Appearance Page that you want to show up on the Command Palette here.
    let mut toggle_binding_pairs = vec![
        ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-compact-mode"),
            builder(SettingsAction::AppearancePageToggle(
                AppearancePageAction::ToggleCompactMode,
            )),
            context,
            flags::COMPACT_MODE_CONTEXT_FLAG,
        ),
        ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-themes-sync-os"),
            builder(SettingsAction::AppearancePageToggle(
                AppearancePageAction::ToggleRespectSystemTheme,
            )),
            context,
            flags::RESPECT_SYSTEM_THEME_CONTEXT_FLAG,
        ),
    ];

    toggle_binding_pairs.push(
        ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-cursor-blink"),
            builder(SettingsAction::AppearancePageToggle(
                AppearancePageAction::ToggleCursorBlink,
            )),
            context,
            flags::CURSOR_BLINK_CONTEXT_FLAG,
        )
        .is_supported_on_current_platform(
            AppEditorSettings::as_ref(app)
                .cursor_blink
                .is_supported_on_current_platform(),
        ),
    );

    toggle_binding_pairs.push(
        ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-jump-bottom-block"),
            builder(SettingsAction::AppearancePageToggle(
                AppearancePageAction::ToggleJumpToBottomOfBlockButton,
            )),
            context,
            flags::JUMP_TO_BOTTOM_OF_BLOCK_BUTTON_CONTEXT_FLAG,
        )
        .is_supported_on_current_platform(
            BlockListSettings::as_ref(app)
                .show_jump_to_bottom_of_block_button
                .is_supported_on_current_platform(),
        ),
    );

    toggle_binding_pairs.push(
        ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-block-dividers"),
            builder(SettingsAction::AppearancePageToggle(
                AppearancePageAction::ToggleShowBlockDividers,
            )),
            context,
            flags::BLOCK_DIVIDERS_CONTEXT_FLAG,
        )
        .is_supported_on_current_platform(
            BlockListSettings::as_ref(app)
                .show_block_dividers
                .is_supported_on_current_platform(),
        ),
    );

    toggle_binding_pairs.push(ToggleSettingActionPair::new(
        &crate::t!("toggle-suffix-dim-inactive-panes"),
        builder(SettingsAction::AppearancePageToggle(
            AppearancePageAction::ToggleDimInactivePanes,
        )),
        context,
        flags::DIM_INACTIVE_PANES_FLAG,
    ));

    app.register_fixed_bindings(vec![FixedBinding::empty(
        "Start Input at the Top".to_string(),
        builder(SettingsAction::AppearancePageToggle(
            AppearancePageAction::SetInputMode {
                new_mode: InputMode::Waterfall,
                from_binding: true,
            },
        )),
        context.to_owned(),
    )
    .with_group(bindings::BindingGroup::Settings.as_str())]);

    app.register_fixed_bindings(vec![FixedBinding::empty(
        "Pin Input to the Top".to_string(),
        builder(SettingsAction::AppearancePageToggle(
            AppearancePageAction::SetInputMode {
                new_mode: InputMode::PinnedToTop,
                from_binding: true,
            },
        )),
        context.to_owned(),
    )
    .with_group(bindings::BindingGroup::Settings.as_str())]);

    app.register_fixed_bindings(vec![FixedBinding::empty(
        "Pin Input to the Bottom".to_string(),
        builder(SettingsAction::AppearancePageToggle(
            AppearancePageAction::SetInputMode {
                new_mode: InputMode::PinnedToBottom,
                from_binding: true,
            },
        )),
        context.to_owned(),
    )]);

    // Add command palette entry for toggling between Zap and Classic input modes
    app.register_fixed_bindings(vec![FixedBinding::empty(
        "Toggle Input Mode (Zap/Classic)".to_string(),
        builder(SettingsAction::AppearancePageToggle(
            AppearancePageAction::ToggleInputMode,
        )),
        context.to_owned(),
    )
    .with_group(bindings::BindingGroup::Settings.as_str())]);

    toggle_binding_pairs.push(
        ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-tab-indicators"),
            builder(SettingsAction::AppearancePageToggle(
                AppearancePageAction::ToggleTabIndicators,
            )),
            context,
            flags::TAB_INDICATORS_FLAG,
        )
        .is_supported_on_current_platform(
            TabSettings::as_ref(app)
                .show_indicators
                .is_supported_on_current_platform(),
        ),
    );

    if !FeatureFlag::ZapNewSettingsModes.is_enabled() {
        toggle_binding_pairs.push(
            ToggleSettingActionPair::custom(
                SettingActionPairDescriptions::new(
                    "Show code review button in tab bar",
                    "Hide code review button in tab bar",
                ),
                builder(SettingsAction::AppearancePageToggle(
                    AppearancePageAction::ToggleShowCodeReviewButton,
                )),
                SettingActionPairContexts::new(
                    context.to_owned() & !id!(flags::SHOW_CODE_REVIEW_BUTTON_FLAG),
                    context.to_owned() & id!(flags::SHOW_CODE_REVIEW_BUTTON_FLAG),
                ),
                None,
            )
            .is_supported_on_current_platform(
                TabSettings::as_ref(app)
                    .show_code_review_button
                    .is_supported_on_current_platform(),
            ),
        );
    }

    toggle_binding_pairs.push(
        ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-focus-follows-mouse"),
            builder(SettingsAction::AppearancePageToggle(
                AppearancePageAction::ToggleFocusPaneOnHover,
            )),
            context,
            flags::FOCUS_PANES_ON_HOVER_CONTEXT_FLAG,
        )
        .is_supported_on_current_platform(
            PaneSettings::as_ref(app)
                .focus_panes_on_hover
                .is_supported_on_current_platform(),
        ),
    );

    if FeatureFlag::FullScreenZenMode.is_enabled() {
        // Add bindings for each visibility option.
        app.register_fixed_bindings([
            FixedBinding::empty(
                "Always show tab bar".to_string(),
                builder(SettingsAction::AppearancePageToggle(
                    AppearancePageAction::SetWorkspaceDecorationVisibility(
                        WorkspaceDecorationVisibility::AlwaysShow,
                    ),
                )),
                context.to_owned(),
            )
            .with_group(bindings::BindingGroup::Settings.as_str()),
            FixedBinding::empty(
                "Hide tab bar if fullscreen".to_string(),
                builder(SettingsAction::AppearancePageToggle(
                    AppearancePageAction::SetWorkspaceDecorationVisibility(
                        WorkspaceDecorationVisibility::HideFullscreen,
                    ),
                )),
                context.to_owned(),
            )
            .with_group(bindings::BindingGroup::Settings.as_str()),
            FixedBinding::empty(
                "Only show tab bar on hover".to_string(),
                builder(SettingsAction::AppearancePageToggle(
                    AppearancePageAction::SetWorkspaceDecorationVisibility(
                        WorkspaceDecorationVisibility::OnHover,
                    ),
                )),
                context.to_owned(),
            )
            .with_group(bindings::BindingGroup::Settings.as_str()),
        ]);

        // Add a toggle alias for "Zen mode".
        toggle_binding_pairs.push(
            ToggleSettingActionPair::new(
                &crate::t!("toggle-suffix-zen-mode"),
                builder(SettingsAction::AppearancePageToggle(
                    AppearancePageAction::ToggleWorkspaceDecorationVisibility,
                )),
                context,
                flags::HIDE_WORKSPACE_DECORATIONS_CONTEXT_FLAG,
            )
            .is_supported_on_current_platform(
                TabSettings::as_ref(app)
                    .workspace_decoration_visibility
                    .is_supported_on_current_platform(),
            ),
        )
    }

    if FeatureFlag::VerticalTabs.is_enabled() {
        toggle_binding_pairs.push(ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-vertical-tabs"),
            builder(SettingsAction::AppearancePageToggle(
                AppearancePageAction::ToggleVerticalTabs,
            )),
            context,
            flags::USE_VERTICAL_TABS_FLAG,
        ));
        toggle_binding_pairs.push(ToggleSettingActionPair::new(
            "show vertical tabs panel in restored windows",
            builder(SettingsAction::AppearancePageToggle(
                AppearancePageAction::ToggleShowVerticalTabPanelInRestoredWindows,
            )),
            context,
            flags::USE_VERTICAL_TABS_FLAG,
        ));
    }

    if FeatureFlag::Ligatures.is_enabled() {
        toggle_binding_pairs.push(ToggleSettingActionPair::new(
            &crate::t!("toggle-suffix-ligature-rendering"),
            builder(SettingsAction::AppearancePageToggle(
                AppearancePageAction::ToggleLigatureRendering,
            )),
            context,
            flags::LIGATURE_RENDERING_CONTEXT_FLAG,
        ));
    }

    ToggleSettingActionPair::add_toggle_setting_action_pairs_as_bindings(toggle_binding_pairs, app);
}

#[derive(Clone, Copy, Default, Eq, PartialEq)]
pub enum FontType {
    Any,
    #[default]
    Monospace,
}

impl FontType {
    fn toggle(self) -> Self {
        match self {
            Self::Monospace => Self::Any,
            Self::Any => Self::Monospace,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AppearancePageAction {
    LineHeightEditorResetRatio,
    SetNewWindowsCustomColumns,
    SetNewWindowsCustomRows,
    SetFontSize,
    SetFontWeight(Weight),
    SetNotebookFontSize,
    SetLineHeight,
    SetOpacity(f32),
    SetBlur(f32),
    OpacitySliderDragged(f32),
    BlurSliderDragged(f32),
    SetFontFamily(String),
    SetAIFontFamily(String),
    SetUIFontFamily(String),
    SetUIFontSize,
    SetThinStrokes(ThinStrokes),
    SetInputMode {
        new_mode: InputMode,
        from_binding: bool,
    },
    SetInputType(InputBoxType),
    SetAppIcon(AppIcon),
    SetLanguage(Language),
    SetCursorType(CursorDisplayType),
    SetWorkspaceDecorationVisibility(WorkspaceDecorationVisibility),
    ToggleWorkspaceDecorationVisibility,
    ToggleJumpToBottomOfBlockButton,
    ToggleShowBlockDividers,
    ToggleCompactMode,
    ToggleCursorBlink,
    ToggleRespectSystemTheme,
    ToggleOpenWindowsAtCustomSize,
    ToggleDimInactivePanes,
    ToggleAllAvailableFonts,
    ToggleMatchNotebookToMonospaceFontSize,
    ToggleMatchAIToTerminalFontFamily,
    ToggleTabIndicators,
    ToggleShowCodeReviewButton,
    TogglePreserveActiveTabColor,
    ToggleVerticalTabs,
    ToggleShowVerticalTabPanelInRestoredWindows,
    ToggleShowTitleBarSearchBar,
    ToggleUseLatestUserPromptAsConversationTitleInTabNames,
    ToggleLigatureRendering,
    ToggleBlurTexture,
    ToggleLeftPanelVisibility,
    SetEnforceMinimumContrast(EnforceMinimumContrast),
    OpenUrl(String),
    ToggleFocusPaneOnHover,
    ToggleInputMode,
    UpdateAltScreenPaddingMode(AltScreenPaddingMode),
    SetTabCloseButtonPosition(TabCloseButtonPosition),
    SetZoomLevel(u16),
    ResetZoomLevel,
    SetDefaultDirectoryTabColor {
        path: PathBuf,
        color: DirectoryTabColor,
    },
    RemoveDefaultDirectoryTabColor {
        path: PathBuf,
    },
}

pub struct AppearanceSettingsPageView {
    page: PageType<Self>,
    window_id: WindowId,
    local_only_icon_tooltip_states: RefCell<HashMap<String, MouseStateHandle>>,
    font_size_editor: ViewHandle<EditorView>,
    line_height_editor: ViewHandle<EditorView>,
    notebook_font_size_editor: ViewHandle<EditorView>,
    ai_font_family_dropdown: ViewHandle<FilterableDropdown<AppearancePageAction>>,
    ui_font_family_dropdown: ViewHandle<FilterableDropdown<AppearancePageAction>>,
    ui_font_size_editor: ViewHandle<EditorView>,
    new_window_columns_editor: ViewHandle<EditorView>,
    valid_new_window_columns: bool,
    new_window_rows_editor: ViewHandle<EditorView>,
    valid_new_window_rows: bool,
    opacity_state: SliderStateHandle,
    blur_state: SliderStateHandle,
    font_family_dropdown: ViewHandle<FilterableDropdown<AppearancePageAction>>,
    font_weight_dropdown: ViewHandle<Dropdown<AppearancePageAction>>,
    #[allow(dead_code)]
    thin_strokes_dropdown: ViewHandle<Dropdown<AppearancePageAction>>,
    enforce_min_contrast_dropdown: ViewHandle<Dropdown<AppearancePageAction>>,
    input_mode_dropdown: ViewHandle<Dropdown<AppearancePageAction>>,
    input_type_radio_state: RadioButtonStateHandle,
    app_icon_dropdown: ViewHandle<Dropdown<AppearancePageAction>>,
    language_dropdown: ViewHandle<Dropdown<AppearancePageAction>>,
    workspace_decorations_dropdown: ViewHandle<Dropdown<AppearancePageAction>>,
    tab_close_button_position_dropdown: ViewHandle<Dropdown<AppearancePageAction>>,
    zoom_level_dropdown: ViewHandle<Dropdown<AppearancePageAction>>,
    zoom_reset_button_mouse_state: MouseStateHandle,
    available_families: HashMap<String, (Option<FamilyId>, FontType)>,
    view_font_type: FontType,
    alt_screen_padding_editor: ViewHandle<EditorView>,
    color_picker_dot_states: Vec<Vec<MouseStateHandle>>,
    directory_tab_color_delete_buttons: Vec<ViewHandle<ActionButton>>,
    header_toolbar_inline_editor: ViewHandle<HeaderToolbarInlineEditor>,

    /// The context chip renderers based on the most recently
    /// selected Zap prompt configuration.
    context_chips: Vec<ContextChipRenderer>,

    /// The information we need to render the PS1 as a grid when we're
    /// honoring the user's PS1.
    ps1_grid_info: Option<(BlockGrid, SizeInfo)>,
}

impl Entity for AppearanceSettingsPageView {
    type Event = SettingsPageEvent;
}

impl TypedActionView for AppearanceSettingsPageView {
    type Action = AppearancePageAction;

    fn handle_action(&mut self, action: &Self::Action, ctx: &mut ViewContext<Self>) {
        use AppearancePageAction::*;

        match action {
            LineHeightEditorResetRatio => self.reset_line_height_ratio(ctx),
            SetNewWindowsCustomColumns => self.update_new_windows_num_columns(true, ctx),
            SetNewWindowsCustomRows => self.update_new_windows_num_rows(true, ctx),
            SetFontSize => self.set_font_size(ctx),
            SetFontWeight(value) => self.set_font_weight(*value, ctx),
            ToggleMatchNotebookToMonospaceFontSize => {
                FontSettings::handle(ctx).update(ctx, |font_settings, ctx| {
                    report_if_error!(font_settings
                        .match_notebook_to_monospace_font_size
                        .toggle_and_save_value(ctx));
                });
            }
            ToggleMatchAIToTerminalFontFamily => self.toggle_match_ai_font_to_terminal_font(ctx),
            SetNotebookFontSize => self.set_notebook_font_size(ctx),
            SetLineHeight => self.set_line_height_ratio(ctx),
            SetOpacity(value) => self.set_opacity(*value, true, ctx),
            SetBlur(value) => self.set_blur(*value, true, ctx),
            SetFontFamily(name) => self.set_font_family(name, ctx),
            SetAIFontFamily(name) => {
                self.set_ai_font_family(name, ctx);
                FontSettings::handle(ctx).update(ctx, |font_settings, ctx| {
                    report_if_error!(font_settings
                        .match_ai_font_to_terminal_font
                        .set_value(false, ctx));
                });
            }
            SetUIFontFamily(name) => {
                self.set_ui_font_family_setting(name, ctx);
            }
            SetUIFontSize => self.set_ui_font_size_setting(ctx),
            SetThinStrokes(value) => self.set_thin_strokes(value, ctx),
            SetEnforceMinimumContrast(value) => {
                FontSettings::handle(ctx).update(ctx, |font_settings, ctx| {
                    report_if_error!(font_settings
                        .enforce_minimum_contrast
                        .set_value(*value, ctx,));
                });
            }
            SetWorkspaceDecorationVisibility(value) => {
                self.set_workspace_decoration_visibility(*value, ctx)
            }
            ToggleWorkspaceDecorationVisibility => self.toggle_workspace_decoration_visiblity(ctx),
            ToggleJumpToBottomOfBlockButton => self.toggle_jump_to_bottom_of_block_button(ctx),
            ToggleShowBlockDividers => self.toggle_show_block_dividers(ctx),
            ToggleCompactMode => self.toggle_compact_mode(ctx),
            ToggleCursorBlink => self.toggle_cursor_blink(ctx),
            ToggleOpenWindowsAtCustomSize => self.toggle_open_windows_at_custom_size(ctx),
            ToggleRespectSystemTheme => self.toggle_respect_system_theme(ctx),
            ToggleAllAvailableFonts => self.toggle_all_available_fonts(ctx),
            ToggleDimInactivePanes => self.toggle_dim_inactive_panes(ctx),
            ToggleBlurTexture => self.toggle_blur_texture(ctx),
            ToggleLeftPanelVisibility => self.toggle_left_panel_visibility(ctx),
            SetInputMode {
                new_mode,
                from_binding,
            } => self.set_input_mode(*new_mode, *from_binding, ctx),
            SetInputType(input_type) => self.set_input_type(*input_type, ctx),
            SetAppIcon(new_icon) => self.set_app_icon(*new_icon, ctx),
            SetLanguage(new_lang) => self.set_language(*new_lang, ctx),
            SetCursorType(cursor_display_type) => self.set_cursor_type(*cursor_display_type, ctx),
            OpacitySliderDragged(val) => self.set_opacity(*val, false, ctx),
            BlurSliderDragged(val) => self.set_blur(*val, false, ctx),
            OpenUrl(url) => {
                ctx.open_url(url);
            }
            ToggleTabIndicators => self.toggle_tab_indicators(ctx),
            ToggleShowCodeReviewButton => self.toggle_show_code_review_button(ctx),
            TogglePreserveActiveTabColor => self.toggle_preserve_active_tab_color(ctx),
            ToggleVerticalTabs => self.toggle_vertical_tabs(ctx),
            ToggleShowVerticalTabPanelInRestoredWindows => {
                self.toggle_show_vertical_tab_panel_in_restored_windows(ctx)
            }
            ToggleShowTitleBarSearchBar => self.toggle_show_title_bar_search_bar(ctx),
            ToggleUseLatestUserPromptAsConversationTitleInTabNames => {
                self.toggle_use_latest_user_prompt_as_conversation_title_in_tab_names(ctx)
            }
            ToggleLigatureRendering => self.toggle_ligature_rendering(ctx),
            ToggleFocusPaneOnHover => {
                PaneSettings::handle(ctx).update(ctx, |pane_settings, ctx| {
                    match pane_settings
                        .focus_panes_on_hover
                        .toggle_and_save_value(ctx)
                    {
                        Ok(new_val) => {
                            send_telemetry_from_ctx!(
                                TelemetryEvent::ToggleFocusPaneOnHover { enabled: new_val },
                                ctx
                            );
                        }
                        Err(e) => {
                            report_error!(e);
                        }
                    }
                });
                ctx.notify();
            }
            ToggleInputMode => {
                self.toggle_input_mode(ctx);
            }
            UpdateAltScreenPaddingMode(new_mode) => {
                TerminalSettings::handle(ctx).update(ctx, |terminal_settings, ctx| {
                    report_if_error!(terminal_settings
                        .alt_screen_padding
                        .set_value(*new_mode, ctx));
                });
                self.set_alt_screen_padding_editor_text(ctx);
                send_telemetry_from_ctx!(
                    TelemetryEvent::UpdateAltScreenPaddingMode {
                        new_mode: *new_mode,
                    },
                    ctx
                );
            }
            SetTabCloseButtonPosition(position) => {
                self.update_tab_close_button_position(*position, ctx);
            }
            SetZoomLevel(zoom_level) => {
                WindowSettings::handle(ctx).update(ctx, |window_settings, ctx| {
                    report_if_error!(window_settings.zoom_level.set_value(*zoom_level, ctx));
                });
                ctx.notify();
            }
            ResetZoomLevel => {
                WindowSettings::handle(ctx).update(ctx, |window_settings, ctx| {
                    report_if_error!(window_settings.zoom_level.clear_value(ctx));
                });
                ctx.notify();
            }
            SetDefaultDirectoryTabColor { path, color } => {
                let path = path.clone();
                TabSettings::handle(ctx).update(ctx, |settings, ctx| {
                    let new_value = settings
                        .directory_tab_colors
                        .value()
                        .with_color(&path, *color);
                    let _ = settings.directory_tab_colors.set_value(new_value, ctx);
                });
                ctx.notify();
            }
            RemoveDefaultDirectoryTabColor { path } => {
                let path = path.clone();
                TabSettings::handle(ctx).update(ctx, |settings, ctx| {
                    let new_value = settings
                        .directory_tab_colors
                        .value()
                        .with_color(&path, DirectoryTabColor::Suppressed);
                    let _ = settings.directory_tab_colors.set_value(new_value, ctx);
                });
                ctx.notify();
            }
        }
    }
}

impl View for AppearanceSettingsPageView {
    fn ui_name() -> &'static str {
        "AppearanceSettingsPage"
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        self.page.render(self, app)
    }
}

impl AppearanceSettingsPageView {
    fn editor<F>(
        mut event_handler: F,
        buffer_text: &str,
        ui_font_size: f32,
        ctx: &mut ViewContext<Self>,
    ) -> ViewHandle<EditorView>
    where
        F: 'static + FnMut(&mut AppearanceSettingsPageView, &EditorEvent, &mut ViewContext<Self>),
    {
        let editor = ctx.add_typed_action_view(|ctx| {
            let options = SingleLineEditorOptions {
                text: TextOptions {
                    font_size_override: Some(ui_font_size),
                    ..Default::default()
                },
                ..Default::default()
            };
            EditorView::single_line(options, ctx)
        });

        editor.update(ctx, |editor, ctx| {
            editor.set_buffer_text(buffer_text, ctx);
        });

        ctx.subscribe_to_view(&editor, move |me, _, event, ctx| {
            event_handler(me, event, ctx);
        });

        editor
    }

    pub fn new(ctx: &mut ViewContext<AppearanceSettingsPageView>) -> Self {
        let (
            ui_font_size,
            monospace_font_size,
            line_height_ratio,
            monospace_font_weight,
            notebook_font_size,
            match_notebook_to_monospace_font_size,
            ui_font_size_setting,
        ) = {
            let appearance = Appearance::as_ref(ctx);
            let font_settings = FontSettings::as_ref(ctx);
            (
                appearance.ui_font_size(),
                appearance.monospace_font_size(),
                appearance.line_height_ratio(),
                appearance.monospace_font_weight(),
                *font_settings.notebook_font_size,
                *font_settings.match_notebook_to_monospace_font_size,
                *font_settings.ui_font_size,
            )
        };

        let font_size_editor = Self::editor(
            |me, event, ctx| me.handle_font_size_editor_event(event, ctx),
            &format!("{monospace_font_size}"),
            ui_font_size,
            ctx,
        );

        let ui_font_size_editor = Self::editor(
            |me, event, ctx| me.handle_ui_font_size_editor_event(event, ctx),
            &format!("{ui_font_size_setting}"),
            ui_font_size,
            ctx,
        );

        let notebook_font_size_editor = Self::editor(
            |me, event, ctx| me.handle_notebook_font_size_editor_event(event, ctx),
            &format!("{notebook_font_size}"),
            ui_font_size,
            ctx,
        );

        if match_notebook_to_monospace_font_size {
            notebook_font_size_editor.update(ctx, |editor_view, ctx| {
                editor_view.set_interaction_state(InteractionState::Disabled, ctx);
            })
        }

        ctx.subscribe_to_model(&GPUState::handle(ctx), |_, _, event, ctx| {
            if matches!(event, GPUStateEvent::LowPowerGPUAvailable) {
                ctx.notify();
            }
        });

        let appearance_handle = Appearance::handle(ctx);
        ctx.subscribe_to_model(&appearance_handle, Self::handle_appearance_update);

        ctx.subscribe_to_model(&PaneSettings::handle(ctx), |_, _, _, ctx| {
            ctx.notify();
        });

        ctx.subscribe_to_model(&TerminalSettings::handle(ctx), |_, _, _, ctx| {
            ctx.notify();
        });

        ctx.subscribe_to_model(
            &FontSettings::handle(ctx),
            |me, font_settings, event, ctx| match event {
                FontSettingsChangedEvent::NotebookFontSize { .. }
                | FontSettingsChangedEvent::MatchNotebookToMonospaceFontSize { .. } => {
                    let font_settings = font_settings.as_ref(ctx);
                    let should_match_notebook_to_monospace_font_size =
                        *font_settings.match_notebook_to_monospace_font_size;
                    let notebook_font_size = *font_settings.notebook_font_size;

                    me.notebook_font_size_editor
                        .update(ctx, move |editor, ctx| {
                            let interaction_state = if should_match_notebook_to_monospace_font_size
                            {
                                InteractionState::Disabled
                            } else {
                                InteractionState::Editable
                            };
                            editor.set_buffer_text(&format!("{notebook_font_size}"), ctx);
                            editor.set_interaction_state(interaction_state, ctx);
                        });

                    ctx.notify();
                }
                FontSettingsChangedEvent::EnforceMinimumContrast { .. } => {
                    me.enforce_min_contrast_dropdown
                        .update(ctx, |dropdown, ctx| {
                            let enforce_minimum_contrast =
                                *FontSettings::as_ref(ctx).enforce_minimum_contrast;
                            let name = Self::enforce_minimum_contrast_dropdown_item_label(
                                enforce_minimum_contrast,
                            );
                            dropdown.set_selected_by_name(name, ctx);
                        });
                    ctx.notify();
                }
                FontSettingsChangedEvent::UseThinStrokes { .. } => {
                    me.thin_strokes_dropdown.update(ctx, |dropdown, ctx| {
                        let thin_strokes = *FontSettings::as_ref(ctx).use_thin_strokes;
                        dropdown.set_selected_by_name(
                            Self::thin_strokes_dropdown_item_label(thin_strokes),
                            ctx,
                        );
                    });
                    ctx.notify();
                }
                _ => {}
            },
        );

        let block_list_settings_handle = BlockListSettings::handle(ctx);
        ctx.subscribe_to_model(&block_list_settings_handle, |_, _, _, ctx| {
            ctx.notify();
        });

        ctx.subscribe_to_model(&Prompt::handle(ctx), Self::handle_prompt_update);

        let ligature_settings_handle = LigatureSettings::handle(ctx);
        ctx.subscribe_to_model(&ligature_settings_handle, |_, _, _, ctx| ctx.notify());

        ctx.subscribe_to_model(&InputModeSettings::handle(ctx), |me, _, _, ctx| {
            me.input_mode_dropdown.update(ctx, |dropdown, ctx| {
                let input_mode = *InputModeSettings::as_ref(ctx).input_mode;
                dropdown
                    .set_selected_by_name(Self::input_mode_dropdown_item_label(input_mode), ctx);
                ctx.notify();
            });
            ctx.notify()
        });

        ctx.subscribe_to_model(&InputSettings::handle(ctx), |me, _, event, ctx| {
            if matches!(event, InputSettingsChangedEvent::InputBoxTypeSetting { .. }) {
                let input_type = *InputSettings::as_ref(ctx).input_box_type;
                me.input_type_radio_state
                    .set_selected_idx(input_type as usize);
                ctx.notify();
            }
        });
        ctx.subscribe_to_model(&AppIconSettings::handle(ctx), |me, _, _, ctx| {
            me.app_icon_dropdown.update(ctx, |dropdown, ctx| {
                let app_icon = *AppIconSettings::as_ref(ctx).app_icon;
                dropdown.set_selected_by_name(Self::app_icon_dropdown_item_label(app_icon), ctx);
                ctx.notify();
            });
            ctx.notify()
        });
        ctx.subscribe_to_model(&LanguageSettings::handle(ctx), |me, _, _, ctx| {
            me.language_dropdown.update(ctx, |dropdown, ctx| {
                let lang = *LanguageSettings::as_ref(ctx).language;
                dropdown.set_selected_by_name(Self::language_dropdown_item_label(lang), ctx);
                ctx.notify();
            });
            ctx.notify()
        });
        ctx.subscribe_to_model(&SessionSettings::handle(ctx), |_, _, _, ctx| ctx.notify());
        ctx.subscribe_to_model(&BlockListSettings::handle(ctx), |_, _, _, ctx| ctx.notify());
        ctx.subscribe_to_model(&WindowSettings::handle(ctx), |me, _, evt, ctx| {
            match evt {
                WindowSettingsChangedEvent::NewWindowsNumColumns { .. } => {
                    // Update the value of the columns input to match the new setting
                    me.new_window_columns_editor.update(ctx, |editor, ctx| {
                        editor.set_buffer_text(
                            &format!(
                                "{}",
                                WindowSettings::handle(ctx)
                                    .as_ref(ctx)
                                    .new_windows_num_columns
                                    .value()
                            ),
                            ctx,
                        );
                    });
                }
                WindowSettingsChangedEvent::NewWindowsNumRows { .. } => {
                    // Update the value of the rows input to match the new setting
                    me.new_window_rows_editor.update(ctx, |editor, ctx| {
                        editor.set_buffer_text(
                            &format!(
                                "{}",
                                WindowSettings::handle(ctx)
                                    .as_ref(ctx)
                                    .new_windows_num_rows
                                    .value()
                            ),
                            ctx,
                        );
                    });
                }
                WindowSettingsChangedEvent::BackgroundOpacity { .. } => {
                    // Reset the slider state so that it uses the current opacity value on the next render.
                    me.opacity_state.reset_offset();
                }
                WindowSettingsChangedEvent::BackgroundBlurRadius { .. } => {
                    // Reset the slider state so that it uses the current opacity value on the next render.
                    me.blur_state.reset_offset();
                }
                WindowSettingsChangedEvent::ZoomLevel { .. } => {
                    let zoom_level = *WindowSettings::as_ref(ctx).zoom_level;

                    me.zoom_level_dropdown.update(ctx, |dropdown, ctx| {
                        dropdown.set_selected_by_action(
                            AppearancePageAction::SetZoomLevel(zoom_level),
                            ctx,
                        );
                    });

                    let zoom_factor = WindowSettings::as_ref(ctx).zoom_level.as_zoom_factor();
                    ctx.set_zoom_factor(zoom_factor);
                }
                _ => {}
            };
            ctx.notify();
        });
        ctx.subscribe_to_model(&TabSettings::handle(ctx), |me, _, event, ctx| {
            me.handle_tab_settings_event(event, ctx)
        });

        // we need to update the switch if the setting gets changed elsewhere, like command palette
        ctx.subscribe_to_model(&AppEditorSettings::handle(ctx), |_, _, _, ctx| {
            ctx.notify();
        });

        let line_height_editor = Self::editor(
            |me, event, ctx| me.handle_line_editor_event(event, ctx),
            &format!("{line_height_ratio}"),
            ui_font_size,
            ctx,
        );

        let window_settings = WindowSettings::as_ref(ctx);
        let (num_columns, num_rows) = (
            *window_settings.new_windows_num_columns.value(),
            *window_settings.new_windows_num_rows.value(),
        );
        let new_window_columns_editor = Self::editor(
            |me, event, ctx| {
                me.update_new_windows_num_columns(
                    matches!(event, EditorEvent::Blurred | EditorEvent::Enter),
                    ctx,
                );
                if let EditorEvent::Escape = event {
                    ctx.emit(SettingsPageEvent::FocusModal);
                }
            },
            &format!("{num_columns}"),
            ui_font_size,
            ctx,
        );

        let new_window_rows_editor = Self::editor(
            |me, event, ctx| {
                me.update_new_windows_num_rows(
                    matches!(event, EditorEvent::Blurred | EditorEvent::Enter),
                    ctx,
                );
                if let EditorEvent::Escape = event {
                    ctx.emit(SettingsPageEvent::FocusModal);
                }
            },
            &format!("{num_rows}"),
            ui_font_size,
            ctx,
        );

        // Don't load all available system fonts in integration tests; we don't
        // have any integration tests which interact with the font dropdown, and
        // loading them in the background slows down test execution.
        if ChannelState::channel() != Channel::Integration {
            // There's no such thing as a "system font" on the web, so the
            // `all_system_fonts` API doesn't exist.
            #[cfg(not(target_family = "wasm"))]
            {
                let all_system_fonts = warpui::fonts::Cache::handle(ctx)
                    .update(ctx, |font_cache, ctx| font_cache.all_system_fonts(ctx));
                ctx.spawn(all_system_fonts, Self::set_system_fonts);
            }
        }
        let font_family_dropdown = ctx.add_typed_action_view(|ctx| {
            let mut dropdown = FilterableDropdown::new(ctx);
            dropdown.set_top_bar_max_width(FONT_FAMILY_DROPDOWN_WIDTH);
            dropdown.set_menu_width(FONT_FAMILY_DROPDOWN_WIDTH, ctx);

            // Initialize dropdown with the default font in case system fonts failed to load.
            dropdown.add_items(vec![Self::default_font_item(ctx, false)], ctx);
            dropdown.set_selected_by_index(0, ctx);
            dropdown
        });

        let ai_font_family_dropdown = ctx.add_typed_action_view(|ctx| {
            let mut dropdown = FilterableDropdown::new(ctx);
            dropdown.set_top_bar_max_width(FONT_FAMILY_DROPDOWN_WIDTH);
            dropdown.set_menu_width(FONT_FAMILY_DROPDOWN_WIDTH, ctx);

            // Initialize dropdown with the default font in case system fonts failed to load.
            dropdown.add_items(vec![Self::default_font_item(ctx, true)], ctx);
            dropdown.set_selected_by_index(0, ctx);
            dropdown
        });

        let ui_font_family_dropdown = ctx.add_typed_action_view(|ctx| {
            let mut dropdown = FilterableDropdown::new(ctx);
            dropdown.set_top_bar_max_width(FONT_FAMILY_DROPDOWN_WIDTH);
            dropdown.set_menu_width(FONT_FAMILY_DROPDOWN_WIDTH, ctx);

            // Initialize dropdown with the default font in case system fonts failed to load.
            dropdown.add_items(vec![Self::default_ui_font_item(ctx)], ctx);
            dropdown.set_selected_by_index(0, ctx);
            dropdown
        });

        let font_weight_dropdown = ctx.add_typed_action_view(|ctx| {
            let mut dropdown = Dropdown::new(ctx);
            dropdown.set_top_bar_max_width(FONT_WEIGHT_DROPDOWN_WIDTH);
            dropdown.set_menu_width(FONT_WEIGHT_DROPDOWN_WIDTH, ctx);

            let selectable_weights = [Weight::Normal, Weight::Bold];
            let items = selectable_weights
                .iter()
                .map(|weight| {
                    DropdownItem::new(
                        weight.to_string(),
                        AppearancePageAction::SetFontWeight(*weight),
                    )
                })
                .collect();
            dropdown.add_items(items, ctx);
            dropdown.set_selected_by_name(monospace_font_weight.to_string(), ctx);
            dropdown
        });

        let thin_strokes_dropdown = ctx.add_typed_action_view(|ctx| {
            let mut dropdown = Dropdown::new(ctx);

            let values = vec![
                ThinStrokes::Never,
                ThinStrokes::OnLowDpiDisplays,
                ThinStrokes::OnHighDpiDisplays,
                ThinStrokes::Always,
            ];

            let current_value = ctx.rendering_config().glyphs.use_thin_strokes;
            let selected_index = values
                .iter()
                .position(|val| *val == current_value)
                .unwrap_or_else(|| {
                    log::error!("Could not find current ThinStrokes value in dropdown option list");
                    0
                });

            dropdown.add_items(
                values
                    .into_iter()
                    .map(|val| {
                        DropdownItem::new(
                            Self::thin_strokes_dropdown_item_label(val),
                            AppearancePageAction::SetThinStrokes(val),
                        )
                    })
                    .collect(),
                ctx,
            );
            dropdown.set_selected_by_index(selected_index, ctx);

            dropdown
        });

        let input_mode_dropdown = ctx.add_typed_action_view(|ctx| {
            let mut dropdown = Dropdown::new(ctx);
            dropdown.set_top_bar_max_width(INPUT_MODE_DROPDOWN_WIDTH);
            dropdown.set_menu_width(INPUT_MODE_DROPDOWN_WIDTH, ctx);

            let values = vec![
                InputMode::PinnedToBottom,
                InputMode::Waterfall,
                InputMode::PinnedToTop,
            ];
            let current_value = *InputModeSettings::as_ref(ctx).input_mode.value();
            let selected_index: usize = values
                .iter()
                .position(|val| *val == current_value)
                .unwrap_or_else(|| {
                    log::error!("Could not find current InputMode value in dropdown option list");
                    0
                });

            dropdown.add_items(
                values
                    .into_iter()
                    .map(|val| {
                        DropdownItem::new(
                            Self::input_mode_dropdown_item_label(val),
                            AppearancePageAction::SetInputMode {
                                new_mode: val,
                                from_binding: false,
                            },
                        )
                    })
                    .collect(),
                ctx,
            );
            dropdown.set_selected_by_index(selected_index, ctx);

            dropdown
        });

        let language_dropdown = ctx.add_typed_action_view(|ctx| {
            let mut dropdown = Dropdown::new(ctx);
            dropdown.set_top_bar_max_width(INPUT_MODE_DROPDOWN_WIDTH);
            dropdown.set_menu_width(INPUT_MODE_DROPDOWN_WIDTH, ctx);

            let values: Vec<Language> = all::<Language>().collect();
            let current_value = *LanguageSettings::as_ref(ctx).language;
            let selected_index = values
                .iter()
                .position(|val| *val == current_value)
                .unwrap_or(0);

            dropdown.add_items(
                values
                    .into_iter()
                    .map(|val| {
                        DropdownItem::new(
                            Self::language_dropdown_item_label(val),
                            AppearancePageAction::SetLanguage(val),
                        )
                    })
                    .collect(),
                ctx,
            );
            dropdown.set_selected_by_index(selected_index, ctx);
            dropdown
        });

        let app_icon_dropdown = ctx.add_typed_action_view(|ctx| {
            let mut dropdown = Dropdown::new(ctx);
            dropdown.set_top_bar_max_width(INPUT_MODE_DROPDOWN_WIDTH);
            dropdown.set_menu_width(INPUT_MODE_DROPDOWN_WIDTH, ctx);

            let values: Vec<AppIcon> = all::<AppIcon>().collect();
            let current_value = *AppIconSettings::as_ref(ctx).app_icon;
            let selected_index = values
                .iter()
                .position(|val| *val == current_value)
                .unwrap_or_else(|| {
                    log::error!("Could not find current AppIcon value in dropdown option list");
                    0
                });

            dropdown.add_items(
                values
                    .into_iter()
                    .map(|val| {
                        DropdownItem::new(
                            Self::app_icon_dropdown_item_label(val),
                            AppearancePageAction::SetAppIcon(val),
                        )
                    })
                    .collect(),
                ctx,
            );
            dropdown.set_selected_by_index(selected_index, ctx);

            dropdown
        });

        let enforce_min_contrast_dropdown = ctx.add_typed_action_view(|ctx| {
            let mut dropdown = Dropdown::new(ctx);

            let values = vec![
                EnforceMinimumContrast::Always,
                EnforceMinimumContrast::OnlyNamedColors,
                EnforceMinimumContrast::Never,
            ];
            let current_value = *FontSettings::as_ref(ctx)
                .enforce_minimum_contrast;
            let selected_index = values.iter().position(|val| *val == current_value).unwrap_or_else(|| {
                log::error!("Could not find current EnforceMinimumContrast value in dropdown option list");
                0
            });

            dropdown.add_items(
                values.into_iter().map(|val| {
                    DropdownItem::new(
                        Self::enforce_minimum_contrast_dropdown_item_label(val),
                        AppearancePageAction::SetEnforceMinimumContrast(val),
                    )
                }).collect(),
                ctx,
            );
            dropdown.set_selected_by_index(selected_index, ctx);
            dropdown
        });

        let context_chips = Self::get_context_chip_renderers(ctx);

        let alt_screen_padding_editor = {
            let width_and_height_editor_options = SingleLineEditorOptions {
                text: TextOptions::ui_font_size(appearance_handle.as_ref(ctx)),
                ..Default::default()
            };
            ctx.add_typed_action_view(|ctx| {
                let mut editor =
                    EditorView::single_line(width_and_height_editor_options.clone(), ctx);
                if let AltScreenPaddingMode::Custom { uniform_padding } =
                    *TerminalSettings::as_ref(ctx).alt_screen_padding
                {
                    let val = format!("{:.1}", uniform_padding.as_f32());
                    // Do a system edit to avoid counting this update as part of telemetry.
                    editor.system_reset_buffer_text(val.trim_end_matches(".0"), ctx);
                }
                editor
            })
        };
        ctx.subscribe_to_view(&alt_screen_padding_editor, |me, _, event, ctx| {
            me.handle_alt_screen_padding_editor_event(event, ctx);
        });

        // Initialize the input type radio state
        let input_type = InputSettings::as_ref(ctx).input_type(ctx);
        let input_type_radio_state = RadioButtonStateHandle::default();
        input_type_radio_state.set_selected_idx(input_type as usize);
        let header_toolbar_inline_editor =
            ctx.add_typed_action_view(HeaderToolbarInlineEditor::new);

        AppearanceSettingsPageView {
            page: Self::build_page(ctx),
            window_id: ctx.window_id(),
            local_only_icon_tooltip_states: Default::default(),
            ai_font_family_dropdown,
            ui_font_family_dropdown,
            ui_font_size_editor,
            notebook_font_size_editor,
            font_size_editor,
            line_height_editor,
            new_window_columns_editor,
            valid_new_window_columns: true,
            new_window_rows_editor,
            valid_new_window_rows: true,
            opacity_state: Default::default(),
            blur_state: Default::default(),
            font_family_dropdown,
            font_weight_dropdown,
            thin_strokes_dropdown,
            input_mode_dropdown,
            input_type_radio_state,
            app_icon_dropdown,
            language_dropdown,
            enforce_min_contrast_dropdown,
            workspace_decorations_dropdown: Self::build_workspace_decoration_visibility_dropdown(
                ctx,
            ),
            tab_close_button_position_dropdown: Self::build_tab_close_button_position_dropdown(ctx),
            zoom_level_dropdown: Self::build_zoom_level_dropdown(ctx),
            zoom_reset_button_mouse_state: MouseStateHandle::default(),
            available_families: Default::default(),
            view_font_type: Default::default(),
            color_picker_dot_states: (0..directory_tab_colors(ctx).len())
                .map(|_| {
                    (0..TAB_COLOR_OPTIONS.len() + 1)
                        .map(|_| MouseStateHandle::default())
                        .collect()
                })
                .collect(),
            directory_tab_color_delete_buttons: build_directory_delete_buttons(ctx),
            header_toolbar_inline_editor,
            alt_screen_padding_editor,
            context_chips,
            ps1_grid_info: None,
        }
    }

    fn build_page(ctx: &mut ViewContext<Self>) -> PageType<Self> {
        let mut categories = vec![Category::new(
            Box::leak(crate::t!("settings-appearance-category-themes").into_boxed_str()),
            vec![
                Box::new(CreateCustomThemeWidget::default()),
                Box::new(ThemeSelectWidget::default()),
            ],
        )];

        categories.push(Category::new(
            Box::leak(crate::t!("settings-appearance-category-language").into_boxed_str()),
            vec![Box::new(LanguageWidget::default())],
        ));

        if AppIconSettings::as_ref(ctx).is_supported_on_current_platform() {
            categories.push(Category::new(
                Box::leak(crate::t!("settings-appearance-category-icon").into_boxed_str()),
                vec![Box::new(CustomAppIconWidget::default())],
            ));
        }

        let window_settings = WindowSettings::as_ref(ctx);
        let mut window_settings_widgets: Vec<Box<dyn SettingsWidget<View = Self>>> = vec![];
        if window_settings
            .open_windows_at_custom_size
            .is_supported_on_current_platform()
        {
            window_settings_widgets.push(Box::new(CustomWindowSizeWidget::default()));
        }
        if window_settings
            .background_opacity
            .is_supported_on_current_platform()
        {
            window_settings_widgets.push(Box::new(WindowOpacityWidget::default()));
        }
        if window_settings
            .background_blur_radius
            .is_supported_on_current_platform()
        {
            window_settings_widgets.push(Box::new(WindowBlurWidget::default()));
        }
        if window_settings
            .background_blur_texture
            .is_supported_on_current_platform()
        {
            window_settings_widgets.push(Box::new(WindowBlurTextureWidget::default()));
        }

        if FeatureFlag::UIZoom.is_enabled() {
            window_settings_widgets.push(Box::new(ZoomLevelWidget));
        }

        if window_settings
            .left_panel_visibility_across_tabs
            .is_supported_on_current_platform()
        {
            window_settings_widgets.push(Box::new(ToolsPanelStateScopeWidget::default()));
        }

        if !window_settings_widgets.is_empty() {
            categories.push(Category::new(
                Box::leak(crate::t!("settings-appearance-category-window").into_boxed_str()),
                window_settings_widgets,
            ));
        }

        // Create the Input category with all widgets
        // The PromptWidget and InputModeWidget will handle their own visibility

        let category_widgets: Vec<Box<dyn SettingsWidget<View = Self>>> = vec![
            Box::new(InputTypeWidget::default()),
            Box::new(PromptWidget::default()),
            Box::new(InputModeWidget::default()),
        ];

        categories.push(Category::new(
            Box::leak(crate::t!("settings-appearance-category-input").into_boxed_str()),
            category_widgets,
        ));

        categories.push(Category::new(
            Box::leak(crate::t!("settings-appearance-category-panes").into_boxed_str()),
            vec![
                Box::new(DimInactivePanesWidget::default()),
                Box::new(FocusFollowsMouseWidget::default()),
            ],
        ));

        let mut block_settings_widgets: Vec<Box<dyn SettingsWidget<View = Self>>> = vec![
            Box::new(CompactModeWidget::default()),
            Box::new(JumpToBottomOfBlockWidget::default()),
        ];
        if FeatureFlag::MinimalistUI.is_enabled() {
            block_settings_widgets.push(Box::new(ShowBlockDividersWidget::default()));
        }
        categories.push(Category::new(
            Box::leak(crate::t!("settings-appearance-category-blocks").into_boxed_str()),
            block_settings_widgets,
        ));

        let font_settings = FontSettings::as_ref(ctx);
        let mut text_settings_widgets: Vec<Box<dyn SettingsWidget<View = Self>>> = vec![
            Box::new(TerminalFontWidget::default()),
            Box::new(AIFontWidget::default()),
            Box::new(UIFontWidget::default()),
            Box::new(NotebookFontSizeWidget::default()),
        ];
        if font_settings
            .use_thin_strokes
            .is_supported_on_current_platform()
        {
            text_settings_widgets.push(Box::new(ThinStrokesWidget::default()));
        }
        if font_settings
            .enforce_minimum_contrast
            .is_supported_on_current_platform()
        {
            text_settings_widgets.push(Box::new(MinimumContrastWidget::default()));
        }
        let ligature_settings = LigatureSettings::as_ref(ctx);
        if FeatureFlag::Ligatures.is_enabled()
            && ligature_settings
                .ligature_rendering_enabled
                .is_supported_on_current_platform()
        {
            text_settings_widgets.push(Box::new(LigaturesWidget::default()));
        }

        categories.push(Category::new(
            Box::leak(crate::t!("settings-appearance-category-text").into_boxed_str()),
            text_settings_widgets,
        ));

        categories.push(Category::new(
            Box::leak(crate::t!("settings-appearance-category-cursor").into_boxed_str()),
            vec![
                Box::new(CursorTypeWidget::default()),
                Box::new(BlinkingCursorWidget::default()),
            ],
        ));

        let tab_settings = TabSettings::as_ref(ctx);
        let mut tab_settings_widgets: Vec<Box<dyn SettingsWidget<View = Self>>> =
            vec![Box::new(TabIndicatorWidget::default())];
        if !FeatureFlag::ZapNewSettingsModes.is_enabled() {
            tab_settings_widgets.push(Box::new(CodeReviewButtonWidget::default()));
        }
        if FeatureFlag::FullScreenZenMode.is_enabled()
            && tab_settings
                .workspace_decoration_visibility
                .is_supported_on_current_platform()
        {
            tab_settings_widgets.push(Box::new(ZenModeWidget::default()));
        }
        if FeatureFlag::TabCloseButtonOnLeft.is_enabled() {
            tab_settings_widgets.push(Box::new(TabCloseButtonPositionWidget::default()));
        }
        tab_settings_widgets.push(Box::new(PreserveActiveTabColorWidget::default()));

        if FeatureFlag::VerticalTabs.is_enabled() {
            tab_settings_widgets.push(Box::new(VerticalTabsWidget::default()));
            tab_settings_widgets.push(Box::new(
                ShowVerticalTabPanelInRestoredWindowsWidget::default(),
            ));
            tab_settings_widgets.push(Box::new(ShowTitleBarSearchBarWidget::default()));
            tab_settings_widgets.push(Box::new(
                UseLatestUserPromptAsConversationTitleInTabNamesWidget::default(),
            ));
            if FeatureFlag::ConfigurableToolbar.is_enabled() {
                tab_settings_widgets.push(Box::new(EditToolbarWidget));
            }
        }

        if FeatureFlag::DirectoryTabColors.is_enabled() {
            let add_picker = ctx.add_typed_action_view(DirectoryColorAddPicker::new);
            ctx.subscribe_to_view(&add_picker, |me, _, event, ctx| {
                me.handle_directory_color_add_picker_event(event, ctx);
            });
            tab_settings_widgets.push(Box::new(DirectoryTabColorsWidget { add_picker }));
        }

        categories.push(Category::new(
            Box::leak(crate::t!("settings-appearance-category-tabs").into_boxed_str()),
            tab_settings_widgets,
        ));

        categories.push(Category::new(
            Box::leak(crate::t!("settings-appearance-category-fullscreen-apps").into_boxed_str()),
            vec![Box::new(AltScreenPaddingWidget::default())],
        ));

        PageType::new_categorized(categories, None)
    }

    fn get_context_chip_renderers(app: &AppContext) -> Vec<ContextChipRenderer> {
        let appearance = Appearance::as_ref(app);
        let prompt = Prompt::as_ref(app);
        prompt
            .chip_kinds()
            .into_iter()
            .filter_map(|kind| {
                ContextChipRenderer::default_from_kind(kind, ChipAvailability::Enabled, appearance)
            })
            .collect()
    }

    pub(super) fn get_ps1_info(&self) -> Option<&(BlockGrid, SizeInfo)> {
        self.ps1_grid_info.as_ref()
    }

    fn parse_new_window_size(user_input: String) -> Option<u16> {
        user_input.parse::<u16>().ok().filter(|parsed| {
            (MIN_NEW_WINDOW_ROWS_OR_COLS..=MAX_NEW_WINDOW_ROWS_OR_COLS).contains(parsed)
        })
    }
}

fn render_group(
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

/// Returns the visible directory tab colors from the persisted setting.
fn build_directory_delete_buttons(
    ctx: &mut ViewContext<AppearanceSettingsPageView>,
) -> Vec<ViewHandle<ActionButton>> {
    directory_tab_colors(ctx)
        .into_iter()
        .map(|(dir_path, _)| {
            let delete_path = PathBuf::from(&dir_path);
            ctx.add_typed_action_view(move |_| {
                ActionButton::new("", NakedTheme)
                    .with_icon(Icon::X)
                    .with_size(ButtonSize::XSmall)
                    .on_click(move |ctx| {
                        ctx.dispatch_typed_action(
                            AppearancePageAction::RemoveDefaultDirectoryTabColor {
                                path: delete_path.clone(),
                            },
                        );
                    })
            })
        })
        .collect()
}

fn add_directory_tab_color_path(path: PathBuf, ctx: &mut ViewContext<AppearanceSettingsPageView>) {
    TabSettings::handle(ctx).update(ctx, |settings, ctx| {
        let current = settings.directory_tab_colors.value();
        let canonical = path.canonicalize().unwrap_or_else(|_| path.clone());
        let key = canonical.to_string_lossy().to_string();
        let dominated_by_existing = current
            .0
            .get(&key)
            .is_some_and(|c| *c != DirectoryTabColor::Suppressed);
        if !dominated_by_existing {
            let new_value = current.with_color(&path, DirectoryTabColor::Unassigned);
            let _ = settings.directory_tab_colors.set_value(new_value, ctx);
        }
    });
}

fn open_directory_tab_color_folder_picker(ctx: &mut ViewContext<AppearanceSettingsPageView>) {
    let file_picker_config = FilePickerConfiguration::new().folders_only();
    ctx.open_file_picker(
        move |result, ctx| {
            if let Ok(paths) = result {
                if let Some(directory_path) = paths.first() {
                    add_directory_tab_color_path(PathBuf::from(directory_path), ctx);
                }
            }
        },
        file_picker_config,
    );
}

fn directory_tab_colors(app: &AppContext) -> Vec<(String, DirectoryTabColor)> {
    let configured = &TabSettings::as_ref(app).directory_tab_colors.value().0;
    let mut sorted: Vec<_> = configured
        .iter()
        .filter(|(_, color)| !matches!(color, DirectoryTabColor::Suppressed))
        .map(|(path, color)| (path.clone(), *color))
        .collect();
    sorted.sort_by(|(a, _), (b, _)| a.cmp(b));
    sorted
}

impl SettingsPageMeta for AppearanceSettingsPageView {
    fn section() -> SettingsSection {
        SettingsSection::Appearance
    }

    fn should_render(&self, _ctx: &AppContext) -> bool {
        true
    }

    fn on_page_selected(&mut self, _: bool, ctx: &mut ViewContext<Self>) {
        ctx.notify();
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

impl From<ViewHandle<AppearanceSettingsPageView>> for SettingsPageViewHandle {
    fn from(view_handle: ViewHandle<AppearanceSettingsPageView>) -> Self {
        SettingsPageViewHandle::Appearance(view_handle)
    }
}
