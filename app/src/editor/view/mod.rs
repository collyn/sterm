mod autosuggestion;
mod cursor_movement;
mod editing;
mod element;
mod figma_utils;
mod model;
mod movement;
mod selection;
mod snapshot;

/// The editor interfaces that we publicly expose to consumers.
/// This should be a very limited set; if you need to add something here,
/// you should carefully consider if it leaks the internal details of the editor.
pub use {
    element::{EditorDecoratorElements, EditorElement, TextColors},
    model::{
        Chars, CrdtOperation, DisplayPoint, EditOrigin, EditorSnapshot, InteractionState,
        LocalDrawableSelectionData, PeerSelectionData, RemoteDrawableSelectionData, ReplicaId,
        SelectAction, TextRun, TextStyleOperation,
    },
};

use self::model::{LocalSelections, Selection, UpdateBufferOption};
use super::soft_wrap::{ClampDirection, DisplayPointAndClampDirection};
use super::Point;
use element::CommandXRayMouseStateHandle;
use itertools::{Either, Itertools};
use model::{
    Anchor, Bias, DisplayMap, DrawableSelection, LocalPendingSelection, LocalSelection,
    MarkedTextState, MovementResult, SelectionMode, SubwordBoundaries, ToBufferOffset,
    ToCharOffset, ToDisplayPoint, ToPoint,
};
use model::{EditorModel, EditorModelEvent, Edits};
use pathfinder_color::ColorU;
use settings::Setting as _;
use snapshot::{EditorHeightShrinkDelay, ViewSnapshot};
use vec1::{vec1, Vec1};
use warp_util::{path::ShellFamily, user_input::UserInput};
use warpui::ui_components::components::UiComponentStyles;
use warpui::ViewHandle;

use crate::appearance::Appearance;
use crate::channel::{Channel, ChannelState};
use crate::editor::accept_autosuggestion_keybinding_view::AcceptAutosuggestionKeybinding;
use crate::editor::autosuggestion_ignore_view::{AutosuggestionIgnore, AutosuggestionIgnoreEvent};
use crate::settings_view::flags;

use crate::editor::RangeExt;
use crate::features::FeatureFlag;
use crate::settings::{AppEditorSettings, CursorBlink};
use crate::settings::{AppEditorSettingsChangedEvent, CursorDisplayType, SelectionSettings};
use crate::terminal::grid_size_util::grid_cell_dimensions;
use crate::terminal::model::block::BlockId;
use crate::themes::theme::Fill;
use crate::ui_components::avatar::{Avatar, AvatarContent};
use crate::util::bindings::{cmd_or_ctrl_shift, keybinding_name_to_keystroke, CustomAction};
use crate::util::clipboard::clipboard_content_with_escaped_paths;
use crate::util::color::{ContrastingColor, MinimumAllowedContrast};
use crate::util::image::MAX_IMAGE_COUNT_FOR_QUERY;
use crate::util::merge_ranges;
use anyhow::Result;
use core::f32;
use warp_core::semantic_selection::SemanticSelection;

use num_traits::SaturatingSub;
use parking_lot::Mutex;
use pathfinder_geometry::vector::Vector2F;

use std::collections::HashMap;
use std::{borrow::Cow, rc::Rc};
use std::{
    cmp::{self, Ordering},
    fmt,
    ops::Range,
    sync::Arc,
    time::Duration,
};
use string_offset::{ByteOffset, CharOffset};
use warp_completer::completer::Description;
use warp_editor::editor::NavigationKey;
use warpui::actions::StandardAction;
use warpui::clipboard::ClipboardContent;
use warpui::elements::{CornerRadius, Hoverable, DEFAULT_UI_LINE_HEIGHT_RATIO};
use warpui::elements::{MouseStateHandle, Radius};
use warpui::fonts::{FamilyId, Properties, Weight};
use warpui::keymap::PerPlatformKeystroke;
use warpui::platform::{Cursor, OperatingSystem};
use warpui::r#async::Timer;
use warpui::text::word_boundaries::WordBoundariesPolicy;
use warpui::text::TextBuffer;
use warpui::text_layout::TextStyle;
use warpui::windowing::WindowManager;
use warpui::{
    accessibility::{AccessibilityContent, ActionAccessibilityContent, WarpA11yRole},
    fonts::Cache as FontCache,
    keymap::{EditableBinding, FixedBinding},
    AppContext, Element, Entity, ModelAsRef, ModelHandle, View, ViewContext, WindowId,
};
use warpui::{windowing, BlurContext, EntityId, FocusContext};
use warpui::{CursorInfo, ModelContext, SingletonEntity, TypedActionView};

const CURSOR_BLINK_INTERVAL: Duration = Duration::from_millis(500);
const DEFAULT_TAB_SIZE: usize = 4;

pub const ACCEPT_AUTOSUGGESTION_KEYBINDING_NAME: &str = "editor_view:insert_autosuggestion";
pub const MAX_IMAGES_PER_CONVERSATION: usize = 200;

#[derive(Clone, Copy)]
pub enum AutosuggestionLocation {
    EndOfBuffer,
    Inline(usize),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AutosuggestionType {
    Command {
        was_intelligent_autosuggestion: bool,
    },
    AgentModeQuery {
        context_block_ids: Vec<BlockId>,
        was_intelligent_autosuggestion: bool,
    },
}

impl fmt::Display for AutosuggestionLocation {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AutosuggestionLocation::EndOfBuffer => write!(f, "EndOfBuffer"),
            AutosuggestionLocation::Inline(_) => write!(f, "Inline"),
        }
    }
}

pub const SELECT_UP_ACTION_NAME: &str = "editor_view:select_up";
pub const SELECT_DOWN_ACTION_NAME: &str = "editor_view:select_down";

pub fn init(ctx: &mut AppContext) {
    use warpui::keymap::macros::*;

    ctx.register_fixed_bindings(vec![
        // Below are default bindings that are similar to the behavior in all other text editors.
        // Those are not exposed to change, however, there may be editable bindings with different
        // bindings/triggers defined (so users can still adjust).
        FixedBinding::new(
            "escape",
            EditorAction::Escape,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "backspace",
            EditorAction::Backspace,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "enter",
            EditorAction::Enter,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new_per_platform(
            PerPlatformKeystroke {
                mac: "cmd-enter",
                linux_and_windows: "ctrl-shift-enter",
            },
            EditorAction::CmdEnter,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "numpadenter",
            EditorAction::Enter,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "delete",
            EditorAction::Delete,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "shift-enter",
            EditorAction::ShiftEnter,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::custom(
            CustomAction::Copy,
            EditorAction::Copy,
            crate::t!("keybinding-desc-editor-copy"),
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::custom(
            CustomAction::Cut,
            EditorAction::Cut,
            crate::t!("keybinding-desc-editor-cut"),
            id!("EditorView") & !id!("IMEOpen"),
        ),
        // Bindings for paste require the StandardAction and CustomAction binding to work on all platforms.
        FixedBinding::custom(
            CustomAction::Paste,
            EditorAction::Paste,
            crate::t!("keybinding-desc-editor-paste"),
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::standard(
            StandardAction::Paste,
            EditorAction::Paste,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        #[cfg(windows)]
        FixedBinding::custom(
            CustomAction::WindowsPaste,
            EditorAction::Paste,
            crate::t!("keybinding-desc-editor-paste"),
            id!("EditorView") & !id!("IMEOpen"),
        ),
        #[cfg(not(any(target_os = "macos", windows)))]
        FixedBinding::new(
            "ctrl-c",
            EditorAction::Copy,
            id!("EditorView") & id!(VSCODE_CLIPBOARD_KEYS_FLAG) & !id!("IMEOpen"),
        ),
        #[cfg(not(any(target_os = "macos", windows)))]
        FixedBinding::new(
            "ctrl-v",
            EditorAction::Paste,
            id!("EditorView") & id!(VSCODE_CLIPBOARD_KEYS_FLAG) & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "ctrl-y",
            EditorAction::Yank,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "shift-tab",
            EditorAction::ShiftTab,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "tab",
            EditorAction::Tab,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new("up", EditorAction::Up, id!("EditorView") & !id!("IMEOpen")),
        FixedBinding::new(
            "down",
            EditorAction::Down,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "left",
            EditorAction::Left,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "right",
            EditorAction::Right,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "home",
            EditorAction::Home,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "end",
            EditorAction::End,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "shift-up",
            EditorAction::SelectUp,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "shift-down",
            EditorAction::SelectDown,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "shift-left",
            EditorAction::SelectLeft,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "shift-right",
            EditorAction::SelectRight,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new_per_platform(
            PerPlatformKeystroke {
                mac: "shift-alt-left",
                linux_and_windows: "shift-ctrl-left",
            },
            EditorAction::SelectLeftByWord,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "shift-meta-left",
            EditorAction::SelectLeftByWord,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new_per_platform(
            PerPlatformKeystroke {
                mac: "shift-alt-right",
                linux_and_windows: "shift-ctrl-right",
            },
            EditorAction::SelectRightByWord,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "shift-meta-right",
            EditorAction::SelectRightByWord,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "shift-home",
            EditorAction::SelectToLineStart,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "shift-end",
            EditorAction::SelectToLineEnd,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "pageup",
            EditorAction::PageUp,
            id!("EditorView")
                & !id!("IMEOpen")
                & !id!(flags::TERMINAL_INPUT_PAGE_KEYS_HANDLED_BY_INPUT),
        ),
        FixedBinding::new(
            "pagedown",
            EditorAction::PageDown,
            id!("EditorView")
                & !id!("IMEOpen")
                & !id!(flags::TERMINAL_INPUT_PAGE_KEYS_HANDLED_BY_INPUT),
        ),
        // Some editable bindings currently have more than 1 action.
        // Below's the list of those.
        // TODO better way of exposing multiple keybindings to the user
        FixedBinding::new(
            "shift-backspace",
            EditorAction::Backspace,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "ctrl-enter",
            EditorAction::CtrlEnter,
            id!("EditorView")
                & !id!("IMEOpen")
                & !id!(flags::CTRL_ENTER_ACCEPTS_PROMPT_SUGGESTION)
                & !(id!(flags::AGENT_VIEW_ENABLED) & id!(flags::CTRL_ENTER_ENTERS_AGENT_VIEW)),
        ),
        FixedBinding::new(
            "alt-enter",
            EditorAction::AltEnter,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::custom(
            CustomAction::Undo,
            EditorAction::Undo,
            crate::t!("keybinding-desc-editor-undo"),
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::custom(
            CustomAction::Redo,
            EditorAction::Redo,
            crate::t!("keybinding-desc-editor-redo"),
            id!("EditorView") & !id!("IMEOpen"),
        ),
        // This might seem like a no-op since `ctrl-right` changes desktops on Mac by default.
        // However, many Mac users coming from fish shell have asked for this binding.
        // They've already disabled the desktop change shortcut, and are expecting that this
        // binding also works in Zap. We should not break their workflow.
        FixedBinding::new(
            "ctrl-right",
            EditorAction::MoveForwardOneWord,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "meta-f",
            EditorAction::MoveForwardOneWord,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "meta-right",
            EditorAction::MoveForwardOneWord,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "meta-b",
            EditorAction::MoveBackwardOneWord,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "meta-left",
            EditorAction::MoveBackwardOneWord,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "meta-backspace",
            EditorAction::CutWordLeft,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "meta-d",
            EditorAction::CutWordRight,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "meta-shift-{",
            EditorAction::MoveToParagraphStart,
            id!("EditorView") & !id!("IMEOpen"),
        ),
        FixedBinding::new(
            "meta-shift-}",
            EditorAction::MoveToParagraphEnd,
            id!("EditorView") & !id!("IMEOpen"),
        ),
    ]);

    // Register mac-only `FixedBinding`s.
    if OperatingSystem::get().is_mac() {
        ctx.register_fixed_bindings([
            // A native character palette isn't supported on all platforms. The `ctrl-cmd-space`
            // binding is unique to Mac.
            FixedBinding::new(
                "ctrl-cmd-space",
                EditorAction::ShowCharacterPalette,
                id!("EditorView") & !id!("IMEOpen"),
            ),
        ]);
    }

    // Register Linux-specific `FixedBinding`s.
    if OperatingSystem::get().is_linux() {
        // The Emacs banner banner binding is registered as a `FixedBinding` so
        // that it doesn't get displayed under Settings --> Keyboard Shortcuts.
        ctx.register_fixed_bindings([FixedBinding::new(
            "ctrl-e",
            EditorAction::EmacsBinding,
            id!("EditorView") & !id!("IMEOpen"),
        )]);
    }

    if ChannelState::channel() == Channel::Integration {
        ctx.register_fixed_bindings([
            // Hack: Add explicit bindings for the tests, since the tests' injected
            // keypresses won't trigger Mac menu items. Unfortunately we can't use
            // cfg[test] because we are a separate process!
            FixedBinding::new(
                "cmdorctrl-z",
                EditorAction::Undo,
                id!("EditorView") & !id!("IMEOpen"),
            ),
            FixedBinding::new(
                "shift-cmdorctrl-Z",
                EditorAction::Redo,
                id!("EditorView") & !id!("IMEOpen"),
            ),
            FixedBinding::new(
                "ctrl-shift-up",
                EditorAction::AddCursorAbove,
                id!("EditorView") & !id!("IMEOpen"),
            ),
            FixedBinding::new(
                cmd_or_ctrl_shift("a"),
                EditorAction::SelectAll,
                id!("EditorView") & !id!("IMEOpen"),
            ),
            FixedBinding::new(
                "ctrl-g",
                EditorAction::AddNextOccurrence,
                id!("EditorView") & !id!("IMEOpen"),
            ),
        ]);
    }

    ctx.register_editable_bindings([
        // Selections
        EditableBinding::new(
            "editor_view:select_left_by_word",
            crate::t!("keybinding-desc-editor-select-left-by-word"),
            EditorAction::SelectLeftByWord,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_key_binding("shift-meta-B"),
        EditableBinding::new(
            "editor_view:select_right_by_word",
            crate::t!("keybinding-desc-editor-select-right-by-word"),
            EditorAction::SelectRightByWord,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_key_binding("shift-meta-F"),
        EditableBinding::new(
            "editor_view:select_left",
            crate::t!("keybinding-desc-editor-select-left"),
            EditorAction::SelectLeft,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        // Make this mac only so it is symmetric with the emacs keybinding for `SelectRight`,
        // which is Mac-only because it would otherwise conflict with the find bar.
        .with_mac_key_binding("shift-ctrl-B"),
        // Mac only to prevent conflicts with the opening the find bar.
        // NOTE "shift-right" exists a cross-platform keybinding for this action.
        EditableBinding::new(
            "editor_view:select_right",
            crate::t!("keybinding-desc-editor-select-right"),
            EditorAction::SelectRight,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_mac_key_binding("shift-ctrl-F"),
        EditableBinding::new(
            SELECT_UP_ACTION_NAME,
            crate::t!("keybinding-desc-editor-select-up"),
            EditorAction::SelectUp,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        // Set this to Mac only since otherwise it could conflict with opening the command
        // palette. NOTE `shift-up` still exists as a cross platform keybinding for this action.
        .with_mac_key_binding("shift-ctrl-P"),
        EditableBinding::new(
            SELECT_DOWN_ACTION_NAME,
            crate::t!("keybinding-desc-editor-select-down"),
            EditorAction::SelectDown,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_mac_key_binding("shift-ctrl-N"),
        EditableBinding::new(
            "editor_view:select_all",
            crate::t!("keybinding-desc-editor-select-all"),
            EditorAction::SelectAll,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_custom_action(CustomAction::SelectAll),
        EditableBinding::new(
            "editor:select_to_line_start",
            crate::t!("keybinding-desc-editor-select-to-line-start"),
            EditorAction::SelectToLineStart,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_mac_key_binding("shift-ctrl-A"),
        EditableBinding::new(
            "editor:select_to_line_end",
            crate::t!("keybinding-desc-editor-select-to-line-end"),
            EditorAction::SelectToLineEnd,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_mac_key_binding("shift-ctrl-E"),
        EditableBinding::new(
            "editor_view:clear_and_copy_lines",
            crate::t!("keybinding-desc-editor-clear-and-copy-lines"),
            EditorAction::ClearAndCopyLines,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_key_binding("ctrl-u"),
        EditableBinding::new(
            "editor_view:add_next_occurrence",
            crate::t!("keybinding-desc-editor-add-next-occurrence"),
            EditorAction::AddNextOccurrence,
        )
        .with_custom_action(CustomAction::AddNextOccurrence)
        .with_context_predicate(
            id!("EditorView") & !id!("IMEOpen") & !id!(flags::CLI_AGENT_RICH_INPUT_OPEN),
        ),
        // `shift-end` is registered on all platforms for this action.
        EditableBinding::new(
            "editor_view:select_to_line_end",
            crate::t!("keybinding-desc-editor-select-to-line-end-cap"),
            EditorAction::SelectToLineEnd,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_mac_key_binding("cmd-shift-right"),
        // `end` is registered on all platforms for this action.
        EditableBinding::new(
            "editor_view:select_to_line_start",
            crate::t!("keybinding-desc-editor-select-to-line-start-cap"),
            EditorAction::SelectToLineStart,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_mac_key_binding("cmd-shift-left"),
        // Navigation
        EditableBinding::new(
            "editor_view:up",
            crate::t!("keybinding-desc-editor-up"),
            EditorAction::Up,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_key_binding("ctrl-p"),
        EditableBinding::new(
            "editor_view:down",
            crate::t!("keybinding-desc-editor-down"),
            EditorAction::Down,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_key_binding("ctrl-n"),
        EditableBinding::new(
            "editor_view:left",
            crate::t!("keybinding-desc-editor-left"),
            EditorAction::Left,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_key_binding("ctrl-b"),
        EditableBinding::new(
            "editor_view:right",
            crate::t!("keybinding-desc-editor-right"),
            EditorAction::Right,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_key_binding("ctrl-f"),
        EditableBinding::new(
            "editor_view:move_to_line_start",
            crate::t!("keybinding-desc-editor-move-to-line-start"),
            EditorAction::MoveToLineStart,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        // Mac only so it doesn't conflict with "SelectAll" on Linux / Windows.
        // VSCode does not have a default binding for this on non-Mac.
        .with_mac_key_binding("ctrl-a"),
        EditableBinding::new(
            "editor_view:move_to_line_end",
            crate::t!("keybinding-desc-editor-move-to-line-end"),
            EditorAction::MoveToLineEnd,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        // Make this Mac-only so it is symmetric with ctrl-a for `MoveToLineStart`, which is Mac
        // only because it would otherwise conflict with `SelectAll`. VSCode does not have a default
        // binding for this on non-Mac.
        .with_mac_key_binding("ctrl-e"),
        // Match the behavior of both VSCode and Intellij by using `cmd-left/right` on Mac and
        // `home/end` on Windows and Linux. See https://www.jetbrains.com/help/idea/reference-keymap-win-default.html#caret_navigation.
        EditableBinding::new(
            "editor_view:home",
            crate::t!("keybinding-desc-editor-home"),
            EditorAction::Home,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_mac_key_binding("cmd-left")
        .with_linux_or_windows_key_binding("home"),
        EditableBinding::new(
            "editor_view:end",
            crate::t!("keybinding-desc-editor-end"),
            EditorAction::End,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_mac_key_binding("cmd-right")
        .with_linux_or_windows_key_binding("end"),
        EditableBinding::new(
            "editor_view:cmd_down",
            crate::t!("keybinding-desc-editor-cmd-down"),
            EditorAction::CmdDown,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        // Match the behavior of VSCode, see https://code.visualstudio.com/docs/getstarted/keybindings#_basic-editing.
        .with_mac_key_binding("cmd-down")
        .with_linux_or_windows_key_binding("ctrl-end"),
        EditableBinding::new(
            "editor_view:cmd_up",
            crate::t!("keybinding-desc-editor-cmd-up"),
            EditorAction::CmdUp,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        // Match the behavior of VSCode, see https://code.visualstudio.com/docs/getstarted/keybindings#_basic-editing.
        .with_mac_key_binding("cmd-up")
        .with_linux_or_windows_key_binding("ctrl-home"),
        EditableBinding::new(
            "editor_view:move_to_and_select_buffer_start",
            crate::t!("keybinding-desc-editor-move-to-and-select-buffer-start"),
            EditorAction::MoveToAndSelectBufferStart,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_mac_key_binding("cmd-shift-up")
        .with_linux_or_windows_key_binding("ctrl-shift-home"),
        EditableBinding::new(
            "editor_view:move_to_and_select_buffer_end",
            crate::t!("keybinding-desc-editor-move-to-and-select-buffer-end"),
            EditorAction::MoveToAndSelectBufferEnd,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_mac_key_binding("cmd-shift-down")
        .with_linux_or_windows_key_binding("ctrl-shift-end"),
        EditableBinding::new(
            "editor_view:move_forward_one_word",
            crate::t!("keybinding-desc-editor-move-forward-one-word"),
            EditorAction::MoveForwardOneWord,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_key_binding("meta-f"),
        EditableBinding::new(
            "editor_view:move_backward_one_word",
            crate::t!("keybinding-desc-editor-move-backward-one-word"),
            EditorAction::MoveBackwardOneWord,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_key_binding("meta-b"),
        EditableBinding::new(
            "editor_view:move_to_paragraph_start",
            crate::t!("keybinding-desc-editor-move-to-paragraph-start"),
            EditorAction::MoveToParagraphStart,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_key_binding("meta-a"),
        EditableBinding::new(
            "editor_view:move_to_paragraph_end",
            crate::t!("keybinding-desc-editor-move-to-paragraph-end"),
            EditorAction::MoveToParagraphEnd,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_key_binding("meta-e"),
        EditableBinding::new(
            "editor_view:move_to_buffer_start",
            crate::t!("keybinding-desc-editor-move-to-buffer-start"),
            EditorAction::MoveToBufferStart,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_key_binding("meta-shift-<"),
        EditableBinding::new(
            "editor_view:move_to_buffer_end",
            crate::t!("keybinding-desc-editor-move-to-buffer-end"),
            EditorAction::MoveToBufferEnd,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_key_binding("meta-shift->"),
        // Buffer modifications
        EditableBinding::new(
            "editor_view:backspace",
            crate::t!("keybinding-desc-editor-backspace"),
            EditorAction::Backspace,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_key_binding("ctrl-h"),
        EditableBinding::new(
            "editor_view:cut_word_left",
            crate::t!("keybinding-desc-editor-cut-word-left"),
            EditorAction::CutWordLeft,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_key_binding("ctrl-w"),
        EditableBinding::new(
            "editor:delete_word_left",
            crate::t!("keybinding-desc-editor-delete-word-left"),
            EditorAction::DeleteWordLeft,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_mac_key_binding("alt-backspace")
        .with_linux_or_windows_key_binding("ctrl-backspace"),
        EditableBinding::new(
            "editor_view:cut_word_right",
            crate::t!("keybinding-desc-editor-cut-word-right"),
            EditorAction::CutWordRight,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_key_binding("alt-d"),
        EditableBinding::new(
            "editor_view:delete",
            crate::t!("keybinding-desc-editor-delete"),
            EditorAction::Delete,
        )
        .with_context_predicate(id!("EditorView") & !id!("EditorView_SingleCursorBufferEnd"))
        .with_key_binding("ctrl-d"),
        EditableBinding::new(
            "editor:delete_word_right",
            crate::t!("keybinding-desc-editor-delete-word-right"),
            EditorAction::DeleteWordRight,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_mac_key_binding("alt-delete")
        .with_linux_or_windows_key_binding("ctrl-delete"),
        EditableBinding::new(
            "editor_view:clear_lines",
            crate::t!("keybinding-desc-editor-clear-lines"),
            EditorAction::ClearAndCopyLines,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        // Mac only because otherwise this would conflict with the keybinding to clear all blocks.
        // NOTE ctrl-u exists as a default binding for this action that works across all platforms.
        .with_mac_key_binding("cmd-shift-K"),
        EditableBinding::new(
            "editor_view:cut_all_right",
            crate::t!("keybinding-desc-editor-cut-all-right"),
            EditorAction::CutAllRight,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_key_binding("ctrl-k"),
        EditableBinding::new(
            "editor_view:delete_all_right",
            crate::t!("keybinding-desc-editor-delete-all-right"),
            EditorAction::DeleteAllRight,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        // VSCode only binds a default binding on Mac, see https://github.com/microsoft/vscode/blob/ceda6cc4856841f1550a60327a3eaf3a1d0c306a/src/vs/editor/contrib/linesOperations/browser/linesOperations.ts#L657.
        .with_mac_key_binding("cmd-delete"),
        EditableBinding::new(
            "editor_view:delete_all_left",
            crate::t!("keybinding-desc-editor-delete-all-left"),
            EditorAction::DeleteAllLeft,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        // Intellij uses `ctrl-Y` to delete a line on Windows/Linux whereas VSCode uses
        // `ctrl-shift-k`. We use the former because `ctrl-shift-k` would interfere with the binding
        // to clear all blocks within the blocklist.
        .with_mac_key_binding("cmd-backspace")
        .with_linux_or_windows_key_binding("ctrl-y"),
        EditableBinding::new(
            "editor_view:insert_newline",
            crate::t!("keybinding-desc-editor-insert-newline"),
            EditorAction::Newline,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_key_binding("ctrl-j"),
        // Folds
        EditableBinding::new(
            "editor_view:fold",
            crate::t!("keybinding-desc-editor-fold"),
            EditorAction::Fold,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_key_binding("alt-cmdorctrl-["),
        EditableBinding::new(
            "editor_view:unfold",
            crate::t!("keybinding-desc-editor-unfold"),
            EditorAction::Unfold,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_key_binding("alt-cmdorctrl-]"),
        EditableBinding::new(
            "editor_view:fold_selected_ranges",
            crate::t!("keybinding-desc-editor-fold-selected-ranges"),
            EditorAction::FoldSelectedRanges,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_key_binding("alt-cmdorctrl-f"),
        EditableBinding::new(
            "editor:insert_last_word_previous_command",
            crate::t!("keybinding-desc-editor-insert-last-word-prev-cmd"),
            EditorAction::InsertLastWordPrevCommand,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_key_binding("meta-."),
        EditableBinding::new(
            "editor_view:move_backward_one_word",
            crate::t!("keybinding-desc-editor-move-backward-one-word-cap"),
            EditorAction::MoveBackwardOneWord,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_mac_key_binding("alt-left")
        .with_linux_or_windows_key_binding("ctrl-left"),
        EditableBinding::new(
            "editor_view:move_forward_one_word",
            crate::t!("keybinding-desc-editor-move-forward-one-word-cap"),
            EditorAction::MoveForwardOneWord,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_mac_key_binding("alt-right")
        .with_linux_or_windows_key_binding("ctrl-right"),
        EditableBinding::new(
            "editor_view:move_backward_one_subword",
            crate::t!("keybinding-desc-editor-move-backward-one-subword"),
            EditorAction::MoveBackwardOneSubword,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        // Only assign a default keybinding for subword navigation on Mac, this is also what VSCode
        // does: https://github.com/microsoft/vscode/blob/e08f57208f087abed82852b24b5f4937357a95c1/src/vs/editor/contrib/wordPartOperations/browser/wordPartOperations.ts#L85.
        .with_mac_key_binding("ctrl-alt-left"),
        EditableBinding::new(
            "editor_view:move_forward_one_subword",
            crate::t!("keybinding-desc-editor-move-forward-one-subword"),
            EditorAction::MoveForwardOneSubword,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        // Only assign a default keybinding for subword navigation on Mac, this is also what VSCode
        // does: https://github.com/microsoft/vscode/blob/e08f57208f087abed82852b24b5f4937357a95c1/src/vs/editor/contrib/wordPartOperations/browser/wordPartOperations.ts#L85.
        .with_mac_key_binding("ctrl-alt-right"),
        EditableBinding::new(
            "editor_view:select_left_by_subword",
            crate::t!("keybinding-desc-editor-select-left-by-subword"),
            EditorAction::SelectLeftBySubword,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        // Only assign a default keybinding for subword navigation on Mac, this is also what VSCode
        // does: https://github.com/microsoft/vscode/blob/e08f57208f087abed82852b24b5f4937357a95c1/src/vs/editor/contrib/wordPartOperations/browser/wordPartOperations.ts#L85.
        .with_mac_key_binding("ctrl-alt-shift-left"),
        EditableBinding::new(
            "editor_view:select_right_by_subword",
            crate::t!("keybinding-desc-editor-select-right-by-subword"),
            EditorAction::SelectRightBySubword,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        // Only assign a default keybinding for subword navigation on Mac, this is also what VSCode
        // does: https://github.com/microsoft/vscode/blob/e08f57208f087abed82852b24b5f4937357a95c1/src/vs/editor/contrib/wordPartOperations/browser/wordPartOperations.ts#L85.
        .with_mac_key_binding("ctrl-alt-shift-right"),
        EditableBinding::new(
            ACCEPT_AUTOSUGGESTION_KEYBINDING_NAME,
            crate::t!("keybinding-desc-editor-accept-autosuggestion"),
            EditorAction::InsertAutosuggestion,
        )
        .with_context_predicate(
            id!("EditorView")
                & !id!("IMEOpen")
                & id!(flags::AUTOSUGGESTIONS_ENABLED_FLAG)
                & id!("Has_Autosuggestion"),
        ),
    ]);

    ctx.register_editable_bindings([
        // With Agent Mode, cmdorctrl-i toggles AI input mode (same as GH Copilot) -- so
        // reassign command x ray to something else.
        EditableBinding::new(
            "editor_view:inspect_command",
            crate::t!("keybinding-desc-editor-inspect-command"),
            EditorAction::InspectCommand,
        )
        .with_enabled(|| FeatureFlag::AgentMode.is_enabled())
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen")),
        EditableBinding::new(
            "editor_view:inspect_command",
            crate::t!("keybinding-desc-editor-inspect-command"),
            EditorAction::InspectCommand,
        )
        .with_enabled(|| !FeatureFlag::AgentMode.is_enabled())
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_key_binding("cmdorctrl-i"),
    ]);

    ctx.register_editable_bindings([EditableBinding::new(
        "editor_view:clear_buffer",
        crate::t!("keybinding-desc-editor-clear-buffer"),
        EditorAction::CtrlC,
    )
    .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
    .with_custom_action(CustomAction::ClearEditor)]);

    ctx.register_editable_bindings([
        EditableBinding::new(
            "editor_view:add_cursor_above",
            crate::t!("keybinding-desc-editor-add-cursor-above"),
            EditorAction::AddCursorAbove,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_custom_action(CustomAction::AddCursorAbove),
        EditableBinding::new(
            "editor_view:add_cursor_below",
            crate::t!("keybinding-desc-editor-add-cursor-below"),
            EditorAction::AddCursorBelow,
        )
        .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
        .with_custom_action(CustomAction::AddCursorBelow),
    ]);

    ctx.register_editable_bindings([EditableBinding::new(
        "editor_view:insert_nonexpanding_space",
        crate::t!("keybinding-desc-editor-insert-nonexpanding-space"),
        EditorAction::InsertNonExpandingSpace,
    )
    .with_context_predicate(id!("EditorView") & !id!("IMEOpen"))
    .with_key_binding("alt-space")]);
}

/// Actions that can be performed on an [`EditorView`].
#[derive(Debug)]
pub enum EditorAction {
    Scroll(Vector2F),
    Select(SelectAction),
    UserInsert(UserInput<String>),
    DragAndDropFiles(Vec<UserInput<String>>),
    SetMarkedText {
        marked_text: UserInput<String>,
        selected_range: Range<usize>,
    },
    ClearMarkedText,
    ImeCommit(UserInput<String>),
    Tab,
    ShiftTab,
    Copy,
    Cut,
    Paste,
    MiddleClickPaste,
    Yank,
    Newline,
    CtrlEnter,
    ShiftEnter,
    AltEnter,
    Enter,
    CutWordLeft,
    CutWordRight,
    DeleteWordLeft,
    DeleteWordRight,
    CutAllRight,
    CutAllLeft,
    DeleteAllRight,
    DeleteAllLeft,
    Delete,
    Backspace,
    Escape,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
    CmdUp,
    CmdDown,
    ClearLines,
    ClearAndCopyLines,
    CtrlC,
    MoveToLineStart,
    MoveToParagraphStart,
    MoveToBufferStart,
    SelectToLineStart,
    MoveToLineEnd,
    MoveToParagraphEnd,
    MoveToBufferEnd,
    SelectToLineEnd,
    MoveToAndSelectBufferStart,
    MoveToAndSelectBufferEnd,
    MoveForwardOneWord,
    MoveBackwardOneWord,
    MoveForwardOneSubword,
    MoveBackwardOneSubword,
    SelectUp,
    SelectDown,
    SelectLeft,
    SelectRight,
    SelectWord(DisplayPoint),
    SelectLine(DisplayPoint),
    SelectAll,
    SelectRightByWord,
    SelectLeftByWord,
    SelectRightBySubword,
    SelectLeftBySubword,
    AddNextOccurrence,
    Fold,
    Unfold,
    FoldSelectedRanges,
    Undo,
    Redo,
    Focus,
    UnhandledModifierKey(Arc<String>),
    ClearParentSelections,
    AddCursorAbove,
    AddCursorBelow,
    CmdEnter,
    InspectCommand,
    /// Requests to try to show the command x-ray overlay when the mouse
    /// is at the given display point.  The x-ray will only actually be shown
    /// if the underlying command is parseable and there is a token under the
    /// displat point that we have a description for.
    TryToShowXRay(DisplayPoint),
    HideXRay,
    InsertLastWordPrevCommand,
    InsertNonExpandingSpace,
    ShowCharacterPalette,
    InsertAutosuggestion,
    EmacsBinding,
}

impl EditorAction {
    fn should_report_active_cursor_position_updated(&self) -> bool {
        !matches!(
            self,
            EditorAction::Scroll(_)
                | EditorAction::Copy
                | EditorAction::UnhandledModifierKey(_)
                | EditorAction::ShowCharacterPalette
                | EditorAction::TryToShowXRay(_)
                | EditorAction::HideXRay
                | EditorAction::Select(_)
        )
    }

    fn is_new_selection(&self) -> bool {
        matches!(
            self,
            EditorAction::Select(
                SelectAction::Update { .. } | SelectAction::Extend { .. } | SelectAction::End,
            ) | EditorAction::SelectToLineStart
                | EditorAction::SelectToLineEnd
                | EditorAction::SelectUp
                | EditorAction::SelectDown
                | EditorAction::SelectLeft
                | EditorAction::SelectRight
                | EditorAction::SelectWord(_)
                | EditorAction::SelectLine(_)
                | EditorAction::SelectAll
                | EditorAction::SelectRightByWord
                | EditorAction::SelectLeftByWord
                | EditorAction::SelectRightBySubword
                | EditorAction::SelectLeftBySubword
        )
    }
}

/// Configuration for `insert_internal`
/// Whether we want the inserted text to be placed in a selection.
pub enum SelectionInsertion {
    Yes,
    No,
}

#[derive(Debug)]
enum CutDirection {
    Right,
    Left,
}

/// This type is used specifically used to add a cursor above or below.
/// For that reason, when we move the cursor above or below the behavior is
/// different from normal cursor movement in that moving above in the top row
/// will return None instead of the first column and similarly moving below
/// in the bottom row will return None instead of the max point.
enum NewCursorDirection {
    Up,
    Down,
}

struct NewCursorUpOrDownResult {
    point_and_clamp_direction: DisplayPointAndClampDirection,
    goal_column: u32,
}

impl From<MovementResult> for NewCursorUpOrDownResult {
    fn from(result: MovementResult) -> Self {
        NewCursorUpOrDownResult {
            point_and_clamp_direction: result.point_and_clamp_direction,
            goal_column: result.goal_column,
        }
    }
}

impl NewCursorDirection {
    fn move_cursor(
        &self,
        map: &DisplayMap,
        point: DisplayPoint,
        goal_column: Option<u32>,
        clamp_direction: ClampDirection,
    ) -> Option<NewCursorUpOrDownResult> {
        match self {
            NewCursorDirection::Up => match map.up(point, goal_column, clamp_direction) {
                Ok(result) => {
                    if result.is_same_row {
                        None
                    } else {
                        Some(result.into())
                    }
                }
                Err(err) => {
                    log::error!("Error calling map#up {err:?}");
                    None
                }
            },
            NewCursorDirection::Down => match map.down(point, goal_column, clamp_direction) {
                Ok(result) => {
                    if result.is_same_row {
                        None
                    } else {
                        Some(result.into())
                    }
                }
                Err(err) => {
                    log::error!("Error calling map#down {err:?}");
                    None
                }
            },
        }
    }
}

/// Actions that can be performed on a plain text editor view.
#[derive(PartialEq, Eq, PartialOrd, Clone, Copy)]
pub enum PlainTextEditorViewAction {
    InsertChar,
    CursorChanged,
    Yank,
    CutWordLeft,
    ClearBuffer,
    DeleteWordLeft,
    DeleteWordRight,
    CutWordRight,
    Tab,
    Indent,
    Unindent,
    /// The user accepted a completion suggestion; either the full suggestion or a common prefix
    /// amongst all given suggestions.
    AcceptCompletionSuggestion,
    InsertSelectedText,
    SystemInsert,
    Space,
    NonExpandingSpace,
    NewLine,
    Backspace,
    Delete,
    AutoSuggestion,
    CutAll,
    DeleteAll,
    ClearAndCopyLines,
    ClearLines,
    ReplaceBuffer,
    Paste,
    ExpandAlias,
    CycleCompletionSuggestion,
    UpdateMarkedText,
}

impl PlainTextEditorViewAction {
    fn from_inserted_str(c: &str) -> Self {
        if c == " " {
            Self::Space
        } else {
            // TODO: we should probably rename this to "insert text" based on
            // how it's used.
            Self::InsertChar
        }
    }
}

#[derive(Clone, Debug)]
pub enum ValidInputType {
    All,
    /// Attempts to parse input as a `u16`.
    PositiveInteger,
    NoSpaces,
}

/// Possible action that could be triggered by enter (including modified enter).
#[derive(Clone)]
pub enum EnterAction {
    /// Emit the event to the parent level.
    Emit,
    /// Insert a new line for this enter action.
    InsertNewLineIfMultiLine,
}

/// Settings for different enter keystrokes.
#[derive(Clone)]
pub struct EnterSettings {
    pub shift_enter: EnterAction,
    pub enter: EnterAction,
    pub alt_enter: EnterAction,
    pub ctrl_enter: EnterAction,
}

impl Default for EnterSettings {
    fn default() -> Self {
        Self {
            shift_enter: EnterAction::InsertNewLineIfMultiLine,
            enter: EnterAction::Emit,
            alt_enter: EnterAction::InsertNewLineIfMultiLine,
            ctrl_enter: EnterAction::InsertNewLineIfMultiLine,
        }
    }
}

#[derive(Clone, Copy)]
pub enum PropagateAndNoOpNavigationKeys {
    Always,
    /// Propagate the up and down arrow keys only when the cursor is at the boundary --
    /// so we will emit EditorEvent::Navigate(Up) when the cursor is at the first row and
    /// emit EditorEvent::Navigate(Down) when the cursor is at the last row.
    AtBoundary,
    Never,
}

#[derive(Clone, Copy, Default)]
pub enum PropagateHorizontalNavigationKeys {
    /// Always propagate horizontal navigation keys to parent
    Always,
    /// Only propagate when cursor is at buffer boundaries (start for left, end for right)
    AtBoundary,
    /// Never propagate - always handle within editor
    #[default]
    Never,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PropagateAndNoOpEscapeKey {
    /// Let this view's parent handle `esc` first and manually trigger this view's
    /// handlers if necessary. This means the parent will handle an `esc` keypress
    /// before this view exits vim mode. (Example: closing completions in the Input.)
    PropagateFirst,
    /// This view gets precedence for handling `esc`, which means it will exit Vim mode
    /// before the parent gets to handle an `esc` keypress.
    /// (Example: exiting Vim mode before closing a modal.)
    HandleFirst,
}

/// Options for how the editor displays text.
///
/// Each is an `Option` - if `None`, the editor will use the theme default. If a text option is set,
/// the parent view is responsible for keeping it in sync with appearance changes (if applicable).
#[derive(Default, Clone)]
pub struct TextOptions {
    /// If font size is None, we use the settings monospace font size, otherwise we use the given one.
    pub font_size_override: Option<f32>,
    /// Font family to use when rendering the editor. If `None`, the monospace font is used.
    pub font_family_override: Option<FamilyId>,
    /// Default font properties for editor text.
    pub font_properties_override: Option<Properties>,
    /// Colors to use when rendering editor text. If `None`, the theme's text colors are used.
    pub text_colors_override: Option<TextColors>,
}

impl TextOptions {
    /// Create `TextOptions` that use the UI font size. All other overrides have their default values.
    pub fn ui_font_size(appearance: &Appearance) -> Self {
        Self {
            font_size_override: Some(appearance.ui_font_size()),
            font_properties_override: Some(Properties::default()),
            ..Default::default()
        }
    }

    /// Create `TextOptions` to use the UI font family at the given size. All other overrides
    /// have their default value.
    pub fn ui_text(size: Option<f32>, appearance: &Appearance) -> Self {
        Self {
            font_size_override: size,
            font_family_override: Some(appearance.ui_font_family()),
            font_properties_override: Some(Properties::default()),
            ..Default::default()
        }
    }
}

/// Colors to use when rendering cursors and selections in the editor.
#[derive(Clone, Copy)]
pub struct CursorColors {
    /// The color to use for the cursor.
    pub cursor: Fill,
    /// The color to use as the background of selections.
    pub selection: Fill,
}

/// Type alias for the function that returns the Editor Decorator Elements. The first `String` parameter is for the editor buffer contents.
type RenderDecoratorElementsFn = Box<dyn Fn(&AppContext) -> EditorDecoratorElements>;

/// Type alias for a closure that allows parent views to add flags to the EditorView's keymap context.
/// The closure takes the context by mutable reference and can insert additional flags.
/// Cờ keymap: ô nhập này dùng ctrl-c / ctrl-v như VS Code.
pub const VSCODE_CLIPBOARD_KEYS_FLAG: &str = "VsCodeClipboardKeys";

pub type KeymapContextModifierFn = Box<dyn Fn(&mut warpui::keymap::Context, &AppContext)>;

/// Enum to choose between different methods of computing the baseline offset for text.
#[derive(Clone, Debug)]
pub enum BaselinePositionComputationMethod {
    /// Calculated "grid-style", where we use solely font metrics (ascent, descent, etc.) to
    /// compute the baseline offset.
    Grid,
    /// The default computation method, which is calculated "line-style", where we use the standard baseline offset
    /// computation for a Line (ultimately uses TOP_BOTTOM_RATIO).
    Default,
}

/// Similar to [`ImageContext`], but contains un-processed and un-resized image data.
#[derive(Clone)]
pub struct AttachedImage {
    pub data: Vec<u8>,
    pub mime_type: String,
    pub file_name: String,
}

impl fmt::Debug for AttachedImage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // We log dispatching typed actions (with `AttachedImage` as an argument) and we don't want
        // to log any UGC in prod.
        f.debug_struct("AttachedImage")
            .field("data", &"REDACTED_B64_IMAGE_DATA_UGC")
            .field("mime_type", &self.mime_type)
            .field("file_name", &"REDACTED_FILE_NAME_UGC")
            .finish()
    }
}

/// Interface for picking different options for the editor's behavior.
pub struct EditorOptions {
    pub text: TextOptions,
    pub cursor_colors_fn: CursorColorsFn,
    pub enter_settings: EnterSettings,
    pub propagate_and_no_op_vertical_navigation_keys: PropagateAndNoOpNavigationKeys,
    pub propagate_horizontal_navigation_keys: PropagateHorizontalNavigationKeys,
    pub propagate_and_no_op_escape_key: PropagateAndNoOpEscapeKey,
    pub autogrow: bool,
    pub single_line: bool,
    pub use_settings_line_height_ratio: bool,
    pub autocomplete_symbols: bool,
    pub soft_wrap: bool,
    pub placeholder_soft_wrap: bool,
    /// Closures that should return a top section, left notch and right notch elements, if we want to paint them
    /// (above, top-left and top-right of EditorElement).
    pub render_decorator_elements: Option<RenderDecoratorElementsFn>,
    pub select_all_on_focus: bool,
    pub clear_selections_on_blur: bool,
    pub max_buffer_len: Option<usize>,
    pub valid_input_type: ValidInputType,
    /// Whether to use a Grid-style baseline position computation (using font metrics), or the standard
    /// baseline position computation for a Line (which uses TOP_BOTTOM_RATIO).
    pub baseline_position_computation_method: BaselinePositionComputationMethod,
    pub middle_click_paste: bool,
    /// If true, the user's [`CursorDisplayType`] will be respected.
    pub allow_user_cursor_preference: bool,
    pub convert_newline_to_space: bool,
    /// If true, this editor will delegate handling of paste events to its parent instead of
    /// inserting clipboard contents directly.
    pub delegate_paste_handling: bool,
    /// Optional hook that transforms each dropped path before it's escaped and inserted into
    /// the buffer. Invoked for non-image paths only; image paths are forwarded via
    /// [`Event::DroppedImageFiles`] unchanged so the host can still read them from the
    /// filesystem.
    pub drag_drop_path_transformer: Option<PathTransformerFn>,
    /// If true, this is treated as a password field:
    /// * Text is rendered as dots instead of the actual characters
    /// * Copying is disabled (but paste still works)
    pub is_password: bool,
    /// Optional closure that allows parent views to add flags to the EditorView's keymap context.
    /// This is called during `keymap_context()` and can insert additional flags into the context.
    pub keymap_context_modifier: Option<KeymapContextModifierFn>,
}

impl Default for EditorOptions {
    fn default() -> Self {
        Self {
            text: Default::default(),
            enter_settings: Default::default(),
            cursor_colors_fn: Box::new(default_cursor_colors),
            propagate_and_no_op_vertical_navigation_keys: PropagateAndNoOpNavigationKeys::Never,
            propagate_horizontal_navigation_keys: PropagateHorizontalNavigationKeys::Never,
            propagate_and_no_op_escape_key: PropagateAndNoOpEscapeKey::HandleFirst,
            autogrow: false,
            single_line: false,
            use_settings_line_height_ratio: false,
            autocomplete_symbols: false,
            soft_wrap: false,
            placeholder_soft_wrap: false,
            render_decorator_elements: None,
            select_all_on_focus: false,
            clear_selections_on_blur: false,
            max_buffer_len: None,
            valid_input_type: ValidInputType::All,
            baseline_position_computation_method: BaselinePositionComputationMethod::Default,
            middle_click_paste: true,
            allow_user_cursor_preference: false,
            convert_newline_to_space: false,
            delegate_paste_handling: false,
            drag_drop_path_transformer: None,
            is_password: false,
            keymap_context_modifier: None,
        }
    }
}

impl From<SingleLineEditorOptions> for EditorOptions {
    fn from(options: SingleLineEditorOptions) -> Self {
        Self {
            text: options.text,
            enter_settings: options.enter_settings,
            cursor_colors_fn: Box::new(default_cursor_colors),
            propagate_and_no_op_vertical_navigation_keys: options
                .propagate_and_no_op_vertical_navigation_keys,
            propagate_horizontal_navigation_keys: options.propagate_horizontal_navigation_keys,
            propagate_and_no_op_escape_key: options.propagate_and_no_op_escape_key,
            autogrow: false,
            single_line: true,
            use_settings_line_height_ratio: options.use_settings_line_height_ratio,
            autocomplete_symbols: options.autocomplete_symbols,
            soft_wrap: options.soft_wrap,
            placeholder_soft_wrap: options.placeholder_soft_wrap,
            render_decorator_elements: None,
            select_all_on_focus: options.select_all_on_focus,
            clear_selections_on_blur: options.clear_selections_on_blur,
            max_buffer_len: options.max_buffer_len,
            valid_input_type: options.valid_input_type,
            baseline_position_computation_method: options.baseline_position_computation_method,
            middle_click_paste: options.middle_click_paste,
            allow_user_cursor_preference: options.allow_user_cursor_preference,
            convert_newline_to_space: options.convert_newline_to_space,
            delegate_paste_handling: false,
            drag_drop_path_transformer: None,
            is_password: options.is_password,
            keymap_context_modifier: options.vscode_clipboard_keys.then(|| {
                Box::new(|context: &mut warpui::keymap::Context, _app: &AppContext| {
                    context.set.insert(VSCODE_CLIPBOARD_KEYS_FLAG);
                }) as KeymapContextModifierFn
            }),
        }
    }
}

/// Interface for picking different options for the editor's behavior.
///
/// There are some fields that are not applicable to single-line editors which
/// are absent from this struct and have the behavior turned off in the `From`
/// implementation that convert a `SingleLineEditorOptions` to an `EditorOptions`.
#[derive(Clone)]
pub struct SingleLineEditorOptions {
    pub text: TextOptions,
    pub enter_settings: EnterSettings,
    pub propagate_and_no_op_vertical_navigation_keys: PropagateAndNoOpNavigationKeys,
    pub propagate_horizontal_navigation_keys: PropagateHorizontalNavigationKeys,
    pub propagate_and_no_op_escape_key: PropagateAndNoOpEscapeKey,
    pub use_settings_line_height_ratio: bool,
    pub autocomplete_symbols: bool,
    pub soft_wrap: bool,
    pub placeholder_soft_wrap: bool,
    pub select_all_on_focus: bool,
    pub clear_selections_on_blur: bool,
    pub max_buffer_len: Option<usize>,
    pub valid_input_type: ValidInputType,
    /// Whether to use a Grid-style baseline offset computation (using font metrics), or the standard
    /// baseline offset computation for a Line (which uses TOP_BOTTOM_RATIO).
    pub baseline_position_computation_method: BaselinePositionComputationMethod,
    pub middle_click_paste: bool,
    /// If true, the user's [`CursorDisplayType`] will be respected.
    pub allow_user_cursor_preference: bool,
    pub convert_newline_to_space: bool,
    pub is_password: bool,
    /// Bật ctrl-c / ctrl-v sao chép, dán trên Linux (như VS Code). Chỉ dùng cho ô nhập
    /// của giao diện kiểu editor, không dùng cho ô lệnh terminal.
    pub vscode_clipboard_keys: bool,
}

impl Default for SingleLineEditorOptions {
    fn default() -> Self {
        Self {
            text: Default::default(),
            enter_settings: Default::default(),
            propagate_and_no_op_vertical_navigation_keys: PropagateAndNoOpNavigationKeys::Never,
            propagate_horizontal_navigation_keys: PropagateHorizontalNavigationKeys::Never,
            propagate_and_no_op_escape_key: PropagateAndNoOpEscapeKey::HandleFirst,
            use_settings_line_height_ratio: false,
            autocomplete_symbols: false,
            soft_wrap: false,
            placeholder_soft_wrap: false,
            select_all_on_focus: false,
            clear_selections_on_blur: false,
            max_buffer_len: None,
            valid_input_type: ValidInputType::All,
            baseline_position_computation_method: BaselinePositionComputationMethod::Default,
            middle_click_paste: true,
            allow_user_cursor_preference: false,
            convert_newline_to_space: true,
            is_password: false,
            vscode_clipboard_keys: false,
        }
    }
}

pub type CursorColorsFn = Box<dyn Fn(&AppContext) -> CursorColors>;

pub type PathTransformerFn = Box<dyn Fn(&str) -> String>;

/// Returns theme-based cursor and selection colors.
pub fn default_cursor_colors(ctx: &AppContext) -> CursorColors {
    let theme = Appearance::as_ref(ctx).theme();
    CursorColors {
        cursor: theme
            .cursor()
            .on_background(theme.background(), MinimumAllowedContrast::Text),
        selection: theme.text_selection_color(),
    }
}

#[derive(Debug)]
pub enum ImageContextOptions {
    /// Attaching image context is enabled, possibly showing an image button if LLM supports vision.
    Enabled {
        unsupported_model: bool,
        is_processing_attached_images: bool,
        num_images_attached: usize,
        num_images_in_conversation: usize,
    },

    /// Attaching image context is disabled.
    Disabled,
}

impl ImageContextOptions {
    pub fn is_enabled(&self) -> bool {
        match self {
            ImageContextOptions::Enabled {
                unsupported_model,
                is_processing_attached_images,
                num_images_attached,
                num_images_in_conversation,
            } => {
                if *unsupported_model {
                    return false;
                }

                if *is_processing_attached_images {
                    return false;
                }

                if *num_images_attached >= MAX_IMAGE_COUNT_FOR_QUERY {
                    return false;
                }

                let total_images = *num_images_attached + *num_images_in_conversation;
                if total_images >= MAX_IMAGES_PER_CONVERSATION {
                    return false;
                }

                true
            }
            ImageContextOptions::Disabled => false,
        }
    }

    pub fn should_show_button(&self) -> bool {
        matches!(self, ImageContextOptions::Enabled { .. })
    }

    pub fn tooltip_text(&self) -> String {
        if let ImageContextOptions::Enabled {
            unsupported_model,
            is_processing_attached_images,
            num_images_attached,
            num_images_in_conversation,
        } = self
        {
            if *unsupported_model {
                return "Image attachment isn't supported by this model".into();
            }

            if *is_processing_attached_images {
                return "Loading...".into();
            }

            if *num_images_attached >= MAX_IMAGE_COUNT_FOR_QUERY {
                return format!(
                    "Image attachment is disabled — limit is {MAX_IMAGE_COUNT_FOR_QUERY} per query"
                );
            }

            let total_images = *num_images_attached + *num_images_in_conversation;
            if total_images >= MAX_IMAGES_PER_CONVERSATION {
                return format!(
                    "Image attachment is disabled — limit is {MAX_IMAGES_PER_CONVERSATION} per conversation"
                );
            }
        }

        "Attach images".into()
    }

    pub fn num_images_attached(&self) -> usize {
        match self {
            ImageContextOptions::Enabled {
                num_images_attached,
                ..
            } => *num_images_attached,
            _ => 0,
        }
    }

    pub fn num_images_in_conversation(&self) -> usize {
        match self {
            ImageContextOptions::Enabled {
                num_images_in_conversation,
                ..
            } => *num_images_in_conversation,
            _ => 0,
        }
    }

    pub fn is_unsupported_model(&self) -> bool {
        matches!(
            self,
            ImageContextOptions::Enabled {
                unsupported_model: true,
                ..
            }
        )
    }
}

pub struct EditorView {
    view_id: EntityId,
    editor_model: ModelHandle<EditorModel>,
    scroll_position: Arc<Mutex<Vector2F>>,
    autoscroll_requested: Arc<Mutex<bool>>,
    windowing_state_handle: ModelHandle<WindowManager>,

    text_options: TextOptions,
    use_settings_line_height_ratio: bool,
    focused: bool,
    get_cursor_colors_fn: CursorColorsFn,
    cursors_visible: bool,
    blink_epoch: usize,
    single_line: bool,
    /// A cache for text that is cut within the input using ctrl-k/u. This text is not copied to clipboard.
    internal_clipboard: String,
    /// Sets whether to propagate the vertical navigation keys (up/down) action to parent view.
    propagate_vertical_navigation_keys: PropagateAndNoOpNavigationKeys,
    /// Sets whether to propagate the horizontal navigation keys (left/right) action to parent view.
    propagate_horizontal_navigation_keys: PropagateHorizontalNavigationKeys,
    /// Sets whether to propagate the escape key action to the parent view.
    propagate_escape_key: PropagateAndNoOpEscapeKey,
    autogrow: bool,
    /// If true, defers to the user's settings for whether to autocomplete
    /// typed symbols.
    autocomplete_symbols_allowed: bool,
    /// A cached copy of autocomplete_symbols from Settings (to avoid performing
    /// a settings read on every typed character).
    autocomplete_symbols_setting: bool,
    /// A cached copy of cursor_display_type from Settings (to avoid performing
    /// a settings read on every typed character).
    /// If `None`, we do not wish to respect the user's cursor display preference.
    cursor_display_override: Option<CursorDisplayType>,
    window_id: WindowId,
    autosuggestion_state: Option<Arc<AutosuggestionState>>,

    /// The height of the editor at the last render.
    /// This is needed because autosuggestions soft wrap and can increase the height of the editor.
    /// When the user types, the autosuggestion is cleared and recomputed. We don't want the editor height
    /// to jitter during the small amount of time there is no autosuggestion while it's being computed.
    editor_height_shrink_delay: Arc<Mutex<EditorHeightShrinkDelay>>,

    /// Map from prefix to placeholder text.
    /// Empty string prefix "" is the default placeholder (shown when buffer is empty).
    placeholder_texts: Arc<HashMap<String, String>>,
    hover_handle: MouseStateHandle,
    command_x_ray_mouse_handle: CommandXRayMouseStateHandle,
    command_x_ray_state: Option<Arc<Description>>,
    enter_settings: EnterSettings,
    soft_wrap: bool,
    placeholder_soft_wrap: bool,
    /// What the starting text of the view was. Helpful for determining if the editor is
    /// "dirty", i.e., a user has changed the contents from what is persisted elsewhere.
    base_buffer_text: String,

    /// Optionally, we render left/right decorator elements, using the given closure.
    render_decorator_elements: Option<RenderDecoratorElementsFn>,

    /// Indicates whether or not we want to select the entire editor contents when we focus the editor view.
    select_all_on_focus: bool,
    /// Indicates whether or not we want to clear selections in the editor on blur.
    clear_selections_on_blur: bool,

    /// A map from position ID to buffer point.
    /// Each entry in this map corresponds to a buffer position that will be cached
    /// via the position cache. The cached position will be the top-left of the bounding
    /// box for the corresponding point.
    ///
    /// See [`Self::cache_buffer_point`] for more details.
    // TODO: consider wrapping this in a reference-counted variable
    // if we end up using this API more. Currently, we clone this map
    // for every render, which is inefficient.
    cached_buffer_points: HashMap<Cow<'static, str>, Point>,

    /// Whether to use a Grid-style baseline position computation (using font metrics), or the standard
    /// baseline position computation for a Line (which uses TOP_BOTTOM_RATIO).
    pub baseline_position_computation_method: BaselinePositionComputationMethod,

    /// Whether or not this editor supports middle-click-paste.
    /// This can be configured via [`EditorOptions::middle_click_paste`].
    ///
    /// The main use-case for configuring this is to set it to `false`
    /// to avoid a double-paste bug if the [`EditorView`] has a parent
    /// that already handles middle-click-paste.
    middle_click_paste: bool,

    /// If true, newlines will be converts to space on paste.
    /// This is useful for maintaining the single-line constraint
    convert_newline_to_space: bool,

    /// Shell-specific behavior for this editor, e.g. how to escape special characters in paths.
    shell_family: Option<ShellFamily>,

    accept_autosuggestion_keybinding_view: ViewHandle<AcceptAutosuggestionKeybinding>,
    autosuggestion_ignore_view: ViewHandle<AutosuggestionIgnore>,
    show_autosuggestion_keybinding_hint: bool,
    show_autosuggestion_ignore_button: bool,

    /// Whether this editor should delegate handling of paste events to its parent.
    delegate_paste_handling: bool,

    /// Optional hook that transforms each dropped path before it is escaped and inserted into
    /// the buffer. See [`EditorOptions::drag_drop_path_transformer`].
    drag_drop_path_transformer: Option<PathTransformerFn>,

    is_password: bool,

    /// Optional closure that allows parent views to add flags to this editor's keymap context.
    keymap_context_modifier: Option<KeymapContextModifierFn>,
}

pub(super) struct ScrollState {
    pub scroll_position: Arc<Mutex<Vector2F>>,
    pub autoscroll_requested: Arc<Mutex<bool>>,
}

impl ScrollState {
    pub(super) fn scroll_position(&self) -> Vector2F {
        *self.scroll_position.lock()
    }
}

impl From<&EditorView> for ScrollState {
    fn from(view: &EditorView) -> Self {
        ScrollState {
            scroll_position: view.scroll_position.clone(),
            autoscroll_requested: view.autoscroll_requested.clone(),
        }
    }
}

pub struct AutosuggestionState {
    /// Snapshot of the buffer at the time the autosuggestions was set.
    pub buffer_snapshot: String,

    /// The text that was set as the autosuggestion.
    pub original_autosuggestion_text: String,

    /// The current autosuggestion within the editor. This differs from the original autosuggestion
    /// text if the user starts typing a character that matches the autosuggestion.
    pub current_autosuggestion_text: Option<String>,

    /// Optionally, the autosuggestion might exist somewhere besides the very end of the Editor. This
    /// is the case for Notebooks, which support inlined autosuggestions. The location refers to a logical row
    /// number in the editor where the autosuggestion should be rendered. By default, this should be
    /// the end of the buffer.
    pub location: AutosuggestionLocation,

    /// Type of autosuggestion - whether it's a command or AI prompt.
    /// Note we cannot use `type` since that's a reserved Rust keyword.
    pub autosuggestion_type: AutosuggestionType,
}

impl AutosuggestionState {
    pub fn is_active(&self) -> bool {
        self.current_autosuggestion_text
            .as_ref()
            .is_some_and(|text| !text.is_empty())
    }
}

impl EditorView {
    fn snapshot(&self, ctx: &AppContext) -> ViewSnapshot {
        let font_cache = ctx.font_cache();
        let appearance = Appearance::as_ref(ctx);
        ViewSnapshot {
            view_id: self.view_id,
            is_focused: self.is_focused(),
            editor_model: self.editor_model.clone(),

            can_select: self.can_select(ctx),

            font_size: self.font_size(appearance),
            font_family: self.font_family(appearance),
            placeholder_font_family: self.placeholder_font_family(appearance),
            font_properties: self.font_properties(appearance),
            line_height: self.line_height(font_cache, appearance),
            line_height_ratio: self.line_height_ratio(appearance),
            em_width: self.em_width(font_cache, appearance),

            autogrow: self.autogrow,
            is_empty: self.is_empty(ctx),

            placeholder_texts: self.placeholder_texts.clone(),

            autosuggestion_state: self.autosuggestion_state.clone(),
            command_xray: self.get_command_x_ray(),

            cached_buffer_points: self.cached_buffer_points.clone(),

            baseline_position_computation_method: self.baseline_position_computation_method.clone(),

            editor_height_shrink_delay: self.editor_height_shrink_delay.clone(),
        }
    }

    pub fn set_shell_family(&mut self, shell_family: ShellFamily) {
        self.shell_family = Some(shell_family);
    }

    pub fn shell_family(&self) -> Option<ShellFamily> {
        self.shell_family
    }

    pub fn set_drag_drop_path_transformer(&mut self, transformer: Option<PathTransformerFn>) {
        self.drag_drop_path_transformer = transformer;
    }

    /// Creates a single-line [`EditorView`] with an empty buffer
    /// and with behaviour specified by `options`.
    pub fn single_line(options: SingleLineEditorOptions, ctx: &mut ViewContext<Self>) -> Self {
        let options: EditorOptions = options.into();
        Self::new(options, ctx)
    }

    /// Creates an [`EditorView`] with an empty buffer
    /// and with behaviour specified by `options`.
    pub fn new(options: EditorOptions, ctx: &mut ViewContext<Self>) -> Self {
        Self::new_internal("", options, ctx)
    }

    /// Creates an [`EditorView`] with the initial text
    /// equal to `base_text` and with behaviour specified by `options`.
    #[cfg(test)]
    pub fn new_with_base_text(
        base_text: impl Into<String>,
        options: EditorOptions,
        ctx: &mut ViewContext<Self>,
    ) -> Self {
        Self::new_internal(base_text, options, ctx)
    }

    fn new_internal(
        base_text: impl Into<String>,
        options: EditorOptions,
        ctx: &mut ViewContext<Self>,
    ) -> Self {
        let base_text = base_text.into();
        let windowing_state_handle = WindowManager::handle(ctx);
        ctx.subscribe_to_model(
            &windowing_state_handle,
            |editor, _handle, evt, ctx| match evt {
                windowing::StateEvent::ValueChanged { current, previous } => {
                    editor.handle_windowing_state_event((current, previous), ctx);
                }
            },
        );

        let editor_model = ctx.add_model(|ctx| {
            EditorModel::new(
                base_text.clone(),
                DEFAULT_TAB_SIZE,
                options.max_buffer_len,
                options.valid_input_type,
                ctx,
            )
        });
        ctx.subscribe_to_model(&editor_model, Self::handle_model_event);

        let editor_settings_handle = &AppEditorSettings::handle(ctx);
        ctx.subscribe_to_model(
            editor_settings_handle,
            Self::handle_app_editor_settings_update,
        );

        let accept_autosuggestion_keybinding_view =
            ctx.add_typed_action_view(AcceptAutosuggestionKeybinding::new);
        let autosuggestion_ignore_view = ctx.add_typed_action_view(|_| AutosuggestionIgnore::new());
        let cursor_display_override = if options.allow_user_cursor_preference {
            Some(*editor_settings_handle.as_ref(ctx).cursor_display_type)
        } else {
            None
        };

        ctx.subscribe_to_view(
            &autosuggestion_ignore_view,
            |_me, _, event, ctx| match event {
                AutosuggestionIgnoreEvent::IgnoreAutosuggestion { suggestion } => {
                    ctx.emit(Event::IgnoreAutosuggestion {
                        suggestion: suggestion.clone(),
                    });
                }
            },
        );

        Self {
            view_id: ctx.view_id(),
            editor_model,
            scroll_position: Arc::new(Mutex::new(Vector2F::zero())),
            autoscroll_requested: Arc::new(Mutex::new(false)),
            text_options: options.text,
            use_settings_line_height_ratio: options.use_settings_line_height_ratio,
            windowing_state_handle,
            focused: false,
            cursors_visible: false,
            blink_epoch: 0,
            single_line: options.single_line,
            internal_clipboard: "".to_string(),
            propagate_vertical_navigation_keys: options
                .propagate_and_no_op_vertical_navigation_keys,
            propagate_horizontal_navigation_keys: options.propagate_horizontal_navigation_keys,
            propagate_escape_key: options.propagate_and_no_op_escape_key,
            autogrow: options.autogrow,
            window_id: ctx.window_id(),
            autocomplete_symbols_allowed: options.autocomplete_symbols,
            autocomplete_symbols_setting: *editor_settings_handle.as_ref(ctx).autocomplete_symbols,
            cursor_display_override,
            autosuggestion_state: None,
            editor_height_shrink_delay: Arc::new(Mutex::new(EditorHeightShrinkDelay {
                editor_height_before_shrink: 0.,
                editor_height_shrink_start: None,
            })),
            placeholder_texts: Arc::new(HashMap::new()),
            hover_handle: Default::default(),
            command_x_ray_mouse_handle: Default::default(),
            command_x_ray_state: None,
            enter_settings: options.enter_settings,
            soft_wrap: options.soft_wrap,
            placeholder_soft_wrap: options.placeholder_soft_wrap,
            base_buffer_text: base_text,
            render_decorator_elements: options.render_decorator_elements,
            select_all_on_focus: options.select_all_on_focus,
            clear_selections_on_blur: options.clear_selections_on_blur,
            get_cursor_colors_fn: options.cursor_colors_fn,
            cached_buffer_points: Default::default(),
            baseline_position_computation_method: options.baseline_position_computation_method,
            middle_click_paste: options.middle_click_paste,
            shell_family: None,
            accept_autosuggestion_keybinding_view,
            autosuggestion_ignore_view,
            show_autosuggestion_keybinding_hint: *editor_settings_handle
                .as_ref(ctx)
                .autosuggestion_keybinding_hint,
            show_autosuggestion_ignore_button: *editor_settings_handle
                .as_ref(ctx)
                .show_autosuggestion_ignore_button,
            convert_newline_to_space: options.convert_newline_to_space,
            delegate_paste_handling: options.delegate_paste_handling,
            drag_drop_path_transformer: options.drag_drop_path_transformer,
            is_password: options.is_password,
            keymap_context_modifier: options.keymap_context_modifier,
        }
    }

    /// The replica ID of the collaborative buffer.
    pub fn replica_id<C: ModelAsRef>(&self, ctx: &C) -> ReplicaId {
        self.editor_model.as_ref(ctx).replica_id(ctx)
    }

    /// Forces the collaborative buffer to be recreated.
    /// If a replica ID is provided, the buffer will be initialized with that replica ID.
    /// Otherwise, the new buffer will have the same replica ID as before.
    pub fn reinitialize_buffer(
        &mut self,
        replica_id: Option<ReplicaId>,
        ctx: &mut ViewContext<Self>,
    ) {
        self.editor_model.update(ctx, |model, ctx| {
            model.recreate_buffer(replica_id, ctx);
        });
        ctx.emit(Event::BufferReinitialized);
    }

    pub fn register_remote_peer(
        &mut self,
        replica_id: ReplicaId,
        selection_data: PeerSelectionData,
        ctx: &mut ViewContext<Self>,
    ) {
        self.model().update(ctx, |model, ctx| {
            model.register_remote_peer(replica_id, selection_data, ctx);
        });

        ctx.notify();
    }

    pub fn unregister_all_remote_peers(&mut self, ctx: &mut ViewContext<Self>) {
        self.model().update(ctx, |model, ctx| {
            model.unregister_all_remote_peers(ctx);
        });

        ctx.notify();
    }

    pub fn unregister_remote_peer(&mut self, replica_id: &ReplicaId, ctx: &mut ViewContext<Self>) {
        self.model().update(ctx, |model, ctx| {
            model.unregister_remote_peer(replica_id, ctx);
        });

        ctx.notify();
    }

    /// Applies incoming edits from peers to the underlying buffer.
    pub fn apply_remote_operations(
        &mut self,
        operations: Vec<CrdtOperation>,
        ctx: &mut ViewContext<Self>,
    ) {
        self.editor_model.update(ctx, |model, ctx| {
            model.apply_remote_operations(operations, ctx);
        });
    }

    /// Sets the font family to use when rendering editor text to `font_family_id`.
    pub fn set_font_family(&mut self, font_family_id: FamilyId, ctx: &mut ViewContext<Self>) {
        self.text_options.font_family_override = Some(font_family_id);
        ctx.notify();
    }

    pub fn set_font_size(&mut self, new_font_size: f32, ctx: &mut ViewContext<Self>) {
        self.text_options.font_size_override = Some(new_font_size);
        ctx.notify();
    }

    pub fn set_text_colors(&mut self, text_colors: TextColors, ctx: &mut ViewContext<Self>) {
        self.text_options.text_colors_override = Some(text_colors);
        ctx.notify();
    }

    fn handle_windowing_state_event(
        &mut self,
        (current, previous): (&windowing::State, &windowing::State),
        ctx: &mut ViewContext<Self>,
    ) {
        let prev_cursor_active = self.focused && previous.active_window == Some(ctx.window_id());
        let curr_cursor_active = self.focused && current.active_window == Some(ctx.window_id());

        // Check if the windowing state update caused the state of our cursor to change
        match (prev_cursor_active, curr_cursor_active) {
            (false, true) => {
                // The windowing state update caused the cursor to go from inactive to active
                // Immediately show the cursor and update the blink timer
                self.reset_cursor_blink_timer(ctx);
            }
            (true, false) => {
                // The windowing state update caused the cursor to go from active to inactive
                // Notify the UI framework so that it is hidden on the next render
                ctx.notify();
            }
            _ => {
                // Otherwise, there was no change, so we don't need to call notify
            }
        }
    }

    /// Caches the given point via the position cache.
    /// The position will be cached with the ID `editor_{editor_id}:{position_id}`.
    /// See [`position_id_for_cached_point`].
    ///
    /// Note that the position is cached indefinitely. The caller is responsible for
    /// insuring that the point is valid before relying on the position.
    /// If the point is no longer valid, the cached position will be a foobar value.
    pub fn cache_buffer_point(
        &mut self,
        point: Point,
        position_id: impl Into<Cow<'static, str>>,
        ctx: &mut ViewContext<Self>,
    ) {
        self.cached_buffer_points.insert(position_id.into(), point);

        // Force a re-render so that the position is cached via the editor element.
        ctx.notify();
    }

    #[cfg(test)]
    pub fn get_cached_buffer_point(
        &self,
        position_id: impl Into<Cow<'static, str>>,
    ) -> Option<Point> {
        self.cached_buffer_points.get(&position_id.into()).cloned()
    }

    fn handle_app_editor_settings_update(
        &mut self,
        _: ModelHandle<AppEditorSettings>,
        evt: &AppEditorSettingsChangedEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        // Ensure our cached copy of these settings are up-to-date.
        match evt {
            AppEditorSettingsChangedEvent::CursorDisplayState { .. } => {
                if self.cursor_display_override.is_some() {
                    self.cursor_display_override =
                        Some(*AppEditorSettings::as_ref(ctx).cursor_display_type);
                }
            }
            AppEditorSettingsChangedEvent::AutocompleteSymbols { .. } => {
                self.autocomplete_symbols_setting =
                    *AppEditorSettings::as_ref(ctx).autocomplete_symbols;
            }
            AppEditorSettingsChangedEvent::AutosuggestionKeybindingHint { .. } => {
                self.show_autosuggestion_keybinding_hint =
                    *AppEditorSettings::as_ref(ctx).autosuggestion_keybinding_hint;
            }
            AppEditorSettingsChangedEvent::ShowAutosuggestionIgnoreButton { .. } => {
                self.show_autosuggestion_ignore_button =
                    *AppEditorSettings::as_ref(ctx).show_autosuggestion_ignore_button;
            }
            _ => {}
        }
    }

    /// Returns the buffer point for the corresponding offset.
    pub fn point_for_offset(&self, offset: impl ToCharOffset, ctx: &AppContext) -> Result<Point> {
        let buffer = self.editor_model.as_ref(ctx).buffer(ctx);
        let char_offset = offset.to_char_offset(buffer)?;
        buffer.to_point(char_offset)
    }

    pub fn is_single_line(&self) -> bool {
        self.single_line
    }

    pub fn is_focused(&self) -> bool {
        self.focused
    }

    pub fn set_autogrow(&mut self, autogrow: bool) {
        self.autogrow = autogrow;
    }

    /// Clears the transient editor-height shrink-delay state.
    ///
    /// The shrink-delay is useful when height briefly drops during autosuggestion churn, but
    /// certain mode transitions (for example entering Agent View from multiline PS1/classic input)
    /// intentionally remove decorator content in one step. In that case, carrying over the
    /// previous baseline for even one frame causes visible layout jitter.
    pub fn reset_height_shrink_delay(&mut self, ctx: &mut ViewContext<Self>) {
        let mut editor_height_shrink_delay = self.editor_height_shrink_delay.lock();
        editor_height_shrink_delay.editor_height_before_shrink = 0.;
        editor_height_shrink_delay.editor_height_shrink_start = None;
        ctx.notify();
    }

    pub fn can_edit<C: ModelAsRef>(&self, ctx: &C) -> bool {
        self.model().as_ref(ctx).can_edit()
    }

    pub fn interaction_state<C: ModelAsRef>(&self, ctx: &C) -> InteractionState {
        self.editor_model.as_ref(ctx).interaction_state()
    }

    pub fn set_interaction_state(
        &mut self,
        interaction_state: InteractionState,
        ctx: &mut ViewContext<Self>,
    ) {
        self.editor_model.update(ctx, |model, _| {
            model.set_interaction_state(interaction_state);
        });
        ctx.notify();
    }

    pub fn set_autocomplete_symbols_allowed(&mut self, enable: bool) {
        self.autocomplete_symbols_allowed = enable;
    }

    /// This should not be exposed as a public function.
    /// If you (as a consumer) need access to the model, you
    /// should interface through the [`EditorView`]`.
    fn model(&self) -> &ModelHandle<EditorModel> {
        &self.editor_model
    }

    #[cfg(test)]
    pub fn displayed_text(&self, ctx: &AppContext) -> String {
        self.editor_model.as_ref(ctx).displayed_text(ctx)
    }

    /// Returns whether or not the editor is empty.
    pub fn is_empty(&self, ctx: &AppContext) -> bool {
        self.editor_model.as_ref(ctx).buffer(ctx).is_empty()
    }

    // Returns the buffer characters count (similar to String::Chars::Count).
    pub fn buffer_size(&self, ctx: &AppContext) -> CharOffset {
        self.editor_model.as_ref(ctx).buffer(ctx).len()
    }

    /// Gets the last action in the editor model's undo stack.
    pub fn get_last_action<C: ModelAsRef>(&self, ctx: &C) -> Option<PlainTextEditorViewAction> {
        self.editor_model.as_ref(ctx).last_action(ctx)
    }

    fn scroll(&mut self, scroll_position: Vector2F, ctx: &mut ViewContext<Self>) {
        *self.scroll_position.lock() = Vector2F::new(scroll_position.x(), scroll_position.y());
        ctx.notify();
    }

    /// Returns whether or not the editor's current buffer text is equal to
    /// the base buffer text it was supplied with.
    pub fn is_dirty(&self, ctx: &AppContext) -> bool {
        !self.buffer_text(ctx).eq(&self.base_buffer_text)
    }

    /// Finds the start byte of the token under the given point (the offset at
    /// the start word boundary of the underlying token)
    pub fn start_byte_offset_at_point(
        &self,
        point: &DisplayPoint,
        ctx: &AppContext,
    ) -> Option<ByteOffset> {
        let model = self.model().as_ref(ctx);
        let buffer = model.buffer(ctx);
        let map = model.display_map(ctx);

        let position = point.to_buffer_point(map, Bias::Left, ctx).ok()?;
        let mut word_starts = buffer
            .word_starts_backward_from_offset_inclusive(position)
            .ok()?;
        word_starts
            .next()
            .and_then(|word_start| word_start.to_byte_offset(buffer).ok())
    }

    /// Clears editor buffer, but does not
    /// clear the undo/redo stack.
    pub fn handle_ctrl_c(&mut self, ctx: &mut ViewContext<Self>) {
        #[cfg(windows)]
        // On Windows, if there is selected text, users expect ctrl-c to copy.
        if !self.selected_text(ctx).is_empty() {
            self.copy(ctx);
            return;
        }

        if !self.can_edit(ctx) {
            return;
        }

        let cleared_buffer_len = self.buffer_size(ctx).as_usize();
        self.clear_buffer(ctx);

        ctx.emit(Event::CtrlC { cleared_buffer_len });
    }

    pub fn text_style_runs<'a>(
        &'a self,
        ctx: &'a AppContext,
    ) -> impl 'a + Iterator<Item = TextRun> {
        let model = self.editor_model.as_ref(ctx);
        model.buffer(ctx).text_style_runs()
    }

    pub fn update_buffer_styles<I, S>(
        &mut self,
        old_ranges: I,
        text_style_operation: TextStyleOperation,
        ctx: &mut ViewContext<Self>,
    ) where
        I: IntoIterator<Item = Range<S>>,
        S: ToCharOffset,
    {
        self.editor_model.update(ctx, |model, ctx| {
            model.update_buffer_styles(old_ranges, text_style_operation, ctx)
        });
    }

    pub fn fold(&mut self, ctx: &mut ViewContext<Self>) {
        self.editor_model.update(ctx, |model, ctx| {
            model.fold(ctx);
        });
        *self.autoscroll_requested.lock() = true;
    }

    pub fn unfold(&mut self, ctx: &mut ViewContext<Self>) {
        self.editor_model.update(ctx, |model, ctx| {
            model.unfold(ctx);
        });
        *self.autoscroll_requested.lock() = true;
    }

    pub fn line_len(&self, display_row: u32, ctx: &AppContext) -> Result<u32> {
        self.editor_model.as_ref(ctx).line_len(display_row, ctx)
    }

    pub fn max_point(&self, ctx: &AppContext) -> DisplayPoint {
        self.editor_model.as_ref(ctx).max_point(ctx)
    }

    /// Font size of this editor.
    pub fn font_size(&self, appearance: &Appearance) -> f32 {
        self.text_options
            .font_size_override
            .unwrap_or_else(|| appearance.monospace_font_size())
    }

    /// Font family of this editor.
    pub fn font_family(&self, appearance: &Appearance) -> FamilyId {
        if self.is_password {
            return appearance.password_font_family();
        }
        self.text_options
            .font_family_override
            .unwrap_or_else(|| appearance.monospace_font_family())
    }

    pub fn line_height_ratio(&self, appearance: &Appearance) -> f32 {
        if self.use_settings_line_height_ratio {
            return appearance.line_height_ratio();
        }
        DEFAULT_UI_LINE_HEIGHT_RATIO
    }

    fn font_properties(&self, appearance: &Appearance) -> Properties {
        self.text_options
            .font_properties_override
            .unwrap_or_else(|| Properties::default().weight(appearance.monospace_font_weight()))
    }

    fn text_colors(&self, appearance: &Appearance) -> TextColors {
        self.text_options
            .text_colors_override
            .clone()
            .unwrap_or_else(|| TextColors::from_appearance(appearance))
    }

    pub fn line_height(&self, font_cache: &FontCache, appearance: &Appearance) -> f32 {
        // Copy the font family ID so that it can be moved into the closure.
        let font_family = self.font_family(appearance);
        match self.baseline_position_computation_method {
            BaselinePositionComputationMethod::Grid => grid_cell_dimensions(
                font_cache,
                font_family,
                self.font_size(appearance),
                self.line_height_ratio(appearance),
            )
            .y(),
            BaselinePositionComputationMethod::Default => font_cache.line_height(
                self.font_size(appearance),
                self.line_height_ratio(appearance),
            ),
        }
    }

    pub fn em_width(&self, font_cache: &FontCache, appearance: &Appearance) -> f32 {
        font_cache.em_width(self.font_family(appearance), self.font_size(appearance))
    }

    fn next_blink_epoch(&mut self) -> usize {
        self.blink_epoch += 1;
        self.blink_epoch
    }

    /// Returns a snapshot of the editor.
    pub fn snapshot_model(&self, ctx: &AppContext) -> EditorSnapshot {
        self.editor_model.as_ref(ctx).as_snapshot(ctx)
    }

    fn blink_cursors(&mut self, epoch: usize, ctx: &mut ViewContext<Self>) {
        let cursor_blink = &AppEditorSettings::as_ref(ctx).cursor_blink;
        if epoch == self.blink_epoch
            && self.focused_in_active_window(ctx)
            && (
                // Allow this method to recurse on itself (and continue blinking)
                // if blinking is enabled. Otherwise, it can only recurse if
                // cursors_visible is false, then it may recurse just 1 more time
                // to make the cursor visible again and remain that way. We need
                // to allow that in case blinking gets disabled while
                // cursors_visible is false
                cursor_blink.value() == &CursorBlink::Enabled || !self.cursors_visible
            )
        {
            self.cursors_visible = !self.cursors_visible;
            ctx.notify();

            let epoch = self.next_blink_epoch();
            let _ = ctx.spawn(
                async move {
                    Timer::after(CURSOR_BLINK_INTERVAL).await;
                    epoch
                },
                Self::blink_cursors,
            );
        }
    }

    fn focused_in_active_window(&self, ctx: &AppContext) -> bool {
        let active = self
            .windowing_state_handle
            .as_ref(ctx)
            .state()
            .active_window;
        Some(self.window_id) == active && self.focused
    }

    fn should_draw_cursors(&self, ctx: &AppContext) -> bool {
        self.cursors_visible && self.focused_in_active_window(ctx) && self.can_edit(ctx)
    }

    fn handle_model_event(
        &mut self,
        _: ModelHandle<EditorModel>,
        event: &EditorModelEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            EditorModelEvent::Edited { edit_origin } => {
                // Update the autosuggestion state after an edit.
                self.update_autosuggestion_state(ctx);
                self.accept_autosuggestion_keybinding_view
                    .update(ctx, |view, ctx| view.close_menu(ctx));
                ctx.emit(Event::Edited(*edit_origin))
            }
            EditorModelEvent::BufferReplaced => ctx.emit(Event::BufferReplaced),
            EditorModelEvent::SelectionsChanged => {
                ctx.emit(Event::SelectionChanged);
            }
            EditorModelEvent::ShellCut(text) => {
                self.internal_clipboard.clone_from(text);
                self.internal_clipboard.shrink_to_fit();
            }
            EditorModelEvent::UpdatePeers { operations } => {
                ctx.emit(Event::UpdatePeers {
                    operations: operations.clone(),
                });
                // This event is sent in conjunction with the main event reflecting
                // the change (e.g. `Edited`) so no need to do anything else here.
                return;
            }
            // In these cases, we just need to re-render, which is handled
            // by the invalidation below.
            EditorModelEvent::DisplayMapUpdated | EditorModelEvent::StylesUpdated => {}
        }

        // The editor model can change even when we aren't focused, so we only want to reset the
        // blink timer when we are active
        if self.focused_in_active_window(ctx) {
            self.reset_cursor_blink_timer(ctx);
        }
        *self.autoscroll_requested.lock() = true;
        ctx.notify();
    }

    fn drag_and_drop_files(&mut self, paths: &[UserInput<String>], ctx: &mut ViewContext<Self>) {
        // Image paths are forwarded to the parent unchanged so the host can still read them
        // from the filesystem (the path transformer, if any, only applies to text insertion).
        let paths_as_strings: Vec<String> = paths.iter().map(|path| path.to_string()).collect();
        let image_filepaths =
            warpui::clipboard_utils::get_image_filepaths_from_paths(&paths_as_strings);

        // If we have image file paths, emit event for parent to handle terminal-specific processing
        let num_image_files = image_filepaths.len();
        if num_image_files > 0 {
            ctx.emit(Event::DroppedImageFiles(image_filepaths));

            // If dropped only image file paths, we are done
            if num_image_files == paths.len() {
                return; // Return early, don't insert file paths as text
            }
        }

        let transformed_paths: Vec<String> = match &self.drag_drop_path_transformer {
            Some(transformer) => paths_as_strings.iter().map(|p| transformer(p)).collect(),
            None => paths_as_strings,
        };

        let input =
            warpui::clipboard_utils::escaped_paths_str(&transformed_paths, self.shell_family);

        self.user_insert(&input, ctx);
    }
}

/// Try to convert display point to an anchor. If it is not possible, clamp to anchoring at end of buffer.
fn display_point_to_anchor_clamped(
    editor_model: &EditorModel,
    position: DisplayPoint,
    bias: Bias,
    ctx: &AppContext,
) -> Anchor {
    match editor_model
        .display_map(ctx)
        .anchor_before(position, bias, ctx)
    {
        Ok(anchor) => anchor,
        Err(e) => {
            log::warn!("Should be able to get anchor {e}");
            Anchor::End
        }
    }
}

fn move_single_word(text: &str) -> CharOffset {
    text.word_ends_from_offset_exclusive(CharOffset::zero())
        .ok()
        .and_then(|mut iter| iter.next())
        // Note that we're using a plain-old str as the [`TextBuffer`] so
        // there is only one row (even if the str contains newlines).
        .map(|point| CharOffset::from(point.column as usize))
        .unwrap_or(CharOffset::zero())
}

/// The anchor for showing command x-ray information
#[derive(Debug)]
pub enum CommandXRayAnchor {
    /// Show x-ray info based on the cursor positon
    Cursor,

    /// Show x-ray info based on a hover at the given display point
    Hover(DisplayPoint),
}

#[derive(Debug)]
pub enum Event {
    Activate,
    Edited(EditOrigin),
    Blurred,
    Focused,
    SelectionChanged,
    AutosuggestionAccepted {
        insertion_length: usize,
        buffer_char_length: usize,
        autosuggestion_type: AutosuggestionType,
    },
    Navigate(NavigationKey),
    Enter,
    ShiftEnter,
    AltEnter,
    CtrlEnter,
    /// Attempt to remove text when there is a single cursor placed at the beginning of the editor
    /// buffer.
    BackspaceAtBeginningOfBuffer,
    BackspaceOnEmptyBuffer,
    CtrlC {
        cleared_buffer_len: usize,
    },
    BufferReplaced,
    BufferReinitialized,
    CmdUpOnFirstRow,
    Copy,
    Escape,
    UnhandledModifierKeyOnEditor(Arc<String>),
    ClearParentSelections,
    CmdEnter,
    /// Requests to try to show the command x-ray overlay when the mouse
    /// is at the given display point.  The x-ray will only actually be shown
    /// if the underlying command is parseable and there is a token under the
    /// display point that we have a description for.
    TryToShowXRay(CommandXRayAnchor),
    HideXRay,
    InsertLastWordPrevCommand,
    /// Signifies that something has been pasted into the view
    Paste,
    MiddleClickPaste,
    /// Emitted when the 'delete all left' keybinding is triggered (cmd-delete on mac, ctrl-y on
    /// linux).
    DeleteAllLeft,
    /// Notify the user that they're using a MacOS-style binding that conflicts with a non-MacOS-style binding.
    EmacsBindingUsed,
    UpdatePeers {
        operations: Rc<Vec<CrdtOperation>>,
    },
    /// Request parent to process image file paths from drag-and-drop
    DroppedImageFiles(Vec<String>),
    IgnoreAutosuggestion {
        suggestion: String,
    },
}

impl Entity for EditorView {
    type Event = Event;
}

impl TypedActionView for EditorView {
    type Action = EditorAction;

    fn action_accessibility_contents(
        &mut self,
        action: &EditorAction,
        ctx: &mut ViewContext<Self>,
    ) -> ActionAccessibilityContent {
        match action {
            EditorAction::UserInsert(text) => ActionAccessibilityContent::Custom(
                AccessibilityContent::new_without_help(text.to_string(), WarpA11yRole::UserAction),
            ),
            EditorAction::SelectLeft
            | EditorAction::SelectToLineEnd
            | EditorAction::SelectLine(_)
            | EditorAction::SelectLeftByWord
            | EditorAction::SelectLeftBySubword
            | EditorAction::SelectToLineStart
            | EditorAction::Select(_)
            | EditorAction::SelectUp
            | EditorAction::SelectAll
            | EditorAction::SelectDown
            | EditorAction::SelectWord(_)
            | EditorAction::SelectRight
            | EditorAction::SelectRightByWord
            | EditorAction::SelectRightBySubword
            | EditorAction::MoveToLineStart
            | EditorAction::MoveToParagraphStart
            | EditorAction::MoveToBufferStart
            | EditorAction::MoveToLineEnd
            | EditorAction::MoveToParagraphEnd
            | EditorAction::MoveToBufferEnd
            | EditorAction::Left
            | EditorAction::Right
            | EditorAction::Home
            | EditorAction::End
            | EditorAction::MoveForwardOneWord
            | EditorAction::MoveBackwardOneWord
            | EditorAction::MoveForwardOneSubword
            | EditorAction::MoveBackwardOneSubword
            | EditorAction::Delete
            | EditorAction::Backspace => ActionAccessibilityContent::Empty,
            EditorAction::Paste => {
                ActionAccessibilityContent::Custom(AccessibilityContent::new_without_help(
                    format!("Pasting: {}", self.clipboard_content(ctx)),
                    WarpA11yRole::UserAction,
                ))
            }
            _ => ActionAccessibilityContent::from_debug(),
        }
    }

    fn handle_action(&mut self, action: &EditorAction, ctx: &mut ViewContext<Self>) {
        use EditorAction::*;
        match action {
            Scroll(position) => self.scroll(*position, ctx),
            Select(action) => self.select(action, ctx),
            UserInsert(text) => self.user_insert(text.as_ref(), ctx),
            Tab => self.tab(ctx),
            ShiftTab => self.shift_tab(ctx),
            Copy => self.copy(ctx),
            Cut => self.cut(ctx),
            Paste => self.paste(ctx),
            MiddleClickPaste => self.middle_click_paste(ctx),
            Yank => self.yank(ctx),
            Newline => self.newline(ctx),
            ShiftEnter => self.shift_enter(ctx),
            CtrlEnter => self.ctrl_enter(ctx),
            AltEnter => self.alt_enter(ctx),
            Enter => self.enter(ctx),
            CutWordLeft => self.cut_word_left(ctx),
            CutWordRight => self.cut_word_right(ctx),
            DeleteWordLeft => self.delete_word_left(ctx),
            DeleteWordRight => self.delete_word_right(ctx),
            CutAllLeft => self.delete_all(CutDirection::Left, true /* cut */, ctx),
            CutAllRight => self.delete_all(CutDirection::Right, true /* cut */, ctx),
            DeleteAllLeft => {
                self.delete_all(CutDirection::Left, false /* cut */, ctx);
                ctx.emit(Event::DeleteAllLeft);
            }
            DeleteAllRight => self.delete_all(CutDirection::Right, false /* cut */, ctx),
            Delete => self.delete(ctx),
            Backspace => self.backspace(ctx),
            Escape => self.escape(ctx),
            Up => self.up(ctx),
            Down => self.down(ctx),
            Left => self.move_left(/* stop at line start */ false, ctx),
            Right => self.right(ctx),
            Home => self.cursor_home(ctx),
            End => self.cursor_end(ctx),
            PageUp => self.page_up(ctx),
            PageDown => self.page_down(ctx),
            CmdUp => self.cmd_up(ctx),
            CmdDown => self.cursor_bottom(ctx),
            ClearLines => self.clear_lines(ctx),
            ClearAndCopyLines => self.clear_and_copy_lines(ctx),
            CtrlC => self.handle_ctrl_c(ctx),
            MoveToLineStart => self.move_to_line_start(ctx),
            MoveToParagraphStart => self.move_to_paragraph_start(ctx),
            MoveToBufferStart => self.move_to_buffer_start(ctx),
            SelectToLineStart => self.select_to_line_start(ctx),
            MoveToLineEnd => self.move_to_line_end(ctx),
            MoveToParagraphEnd => self.move_to_paragraph_end(ctx),
            MoveToBufferEnd => self.move_to_buffer_end(ctx),
            SelectToLineEnd => self.select_to_line_end(ctx),
            MoveToAndSelectBufferStart => self.move_and_select_to_buffer_start(ctx),
            MoveToAndSelectBufferEnd => self.move_and_select_to_buffer_end(ctx),
            MoveForwardOneWord => self.cursor_forward_one_word(false /* select */, ctx),
            MoveBackwardOneWord => self.cursor_backward_one_word(false /* select */, ctx),
            MoveForwardOneSubword => self.cursor_forward_one_subword(false /* select */, ctx),
            MoveBackwardOneSubword => {
                self.cursor_backward_one_subword(false /* select */, ctx)
            }
            SelectUp => self.select_up(ctx),
            SelectDown => self.select_down(ctx),
            SelectLeft => self.select_left(ctx),
            SelectRight => self.select_right(ctx),
            SelectWord(position) => self.select_word(position, ctx),
            SelectLine(position) => self.select_line(position, ctx),
            SelectAll => self.select_all(ctx),
            SelectRightByWord => self.cursor_forward_one_word(true /* select */, ctx),
            SelectLeftByWord => self.cursor_backward_one_word(true /* select */, ctx),
            SelectRightBySubword => self.cursor_forward_one_subword(true /* select */, ctx),
            SelectLeftBySubword => self.cursor_backward_one_subword(true /* select */, ctx),
            AddNextOccurrence => self.add_next_occurrence(ctx),
            Fold => self.fold(ctx),
            Unfold => self.unfold(ctx),
            FoldSelectedRanges => self.fold_selected_ranges(ctx),
            Undo => self.undo(ctx),
            Redo => self.redo(ctx),
            Focus => {
                ctx.emit(Event::Focused);
                ctx.focus_self();
            }
            UnhandledModifierKey(keystroke) => {
                if self.can_select(ctx) {
                    // This event helps us to keep track of what key bindings users
                    // try to use in the editor but are currently not available in Zap.
                    ctx.emit(Event::UnhandledModifierKeyOnEditor(keystroke.clone()))
                }
            }
            ClearParentSelections => {
                self.maybe_commit_incomplete_ime_text(ctx);
                if self.can_select(ctx) {
                    ctx.emit(Event::ClearParentSelections)
                }
            }
            CmdEnter => {
                if self.can_edit(ctx) {
                    ctx.emit(Event::CmdEnter)
                }
            }
            InspectCommand => {
                if self.command_x_ray_state.is_some() {
                    ctx.emit(Event::HideXRay);
                } else {
                    ctx.emit(Event::TryToShowXRay(CommandXRayAnchor::Cursor));
                }
            }
            TryToShowXRay(position) => {
                ctx.emit(Event::TryToShowXRay(CommandXRayAnchor::Hover(*position)))
            }
            HideXRay => ctx.emit(Event::HideXRay),
            AddCursorAbove => self.add_cursor(NewCursorDirection::Up, ctx),
            AddCursorBelow => self.add_cursor(NewCursorDirection::Down, ctx),
            InsertLastWordPrevCommand => {
                if self.can_edit(ctx) {
                    ctx.emit(Event::InsertLastWordPrevCommand)
                }
            }
            InsertNonExpandingSpace => self.add_non_expanding_space(ctx),
            ShowCharacterPalette => {
                if self.can_edit(ctx) {
                    ctx.open_character_palette();
                }
            }
            InsertAutosuggestion => self.insert_autosuggestion_from_action(ctx),
            EmacsBinding => ctx.emit(Event::EmacsBindingUsed),
            DragAndDropFiles(paths) => {
                self.drag_and_drop_files(paths, ctx);
            }
            ImeCommit(text) => self.ime_commit(text, ctx),
            SetMarkedText {
                marked_text,
                selected_range,
            } => self.set_marked_text(marked_text, selected_range, ctx),
            ClearMarkedText => self.clear_marked_text(ctx),
        }

        if self.is_focused() {
            if action.should_report_active_cursor_position_updated() {
                ctx.report_active_cursor_position_update();
            }
            if action.is_new_selection() {
                SelectionSettings::handle(ctx).update(ctx, |selection_settings, ctx| {
                    selection_settings.maybe_write_to_linux_selection_clipboard(
                        |ctx| ClipboardContent::plain_text(self.selected_text(ctx)),
                        ctx,
                    );
                });
            }
        }
    }
}

impl View for EditorView {
    fn ui_name() -> &'static str {
        "EditorView"
    }

    fn render(&self, ctx: &AppContext) -> Box<dyn Element> {
        let soft_wrap_state = self.model().as_ref(ctx).display_map(ctx).soft_wrap_state();

        let appearance = Appearance::as_ref(ctx);
        let text_colors = self.text_colors(appearance);

        let editor_decorator_elements = self
            .render_decorator_elements
            .as_ref()
            .map(|f| f(ctx))
            .unwrap_or_default();

        let view_snapshot = self.snapshot(ctx);
        let scroll_state = self.into();

        let (local_selection_data, remote_selections_data) = self.all_drawable_selections_data(
            view_snapshot.cursor_avatar_font_size(),
            view_snapshot.cursor_avatar_size(),
            ctx,
        );

        let editor_element = EditorElement::new(
            view_snapshot,
            scroll_state,
            self.command_x_ray_mouse_handle.clone(),
            self.soft_wrap,
            soft_wrap_state,
            self.placeholder_soft_wrap,
            text_colors,
            editor_decorator_elements,
            local_selection_data,
            remote_selections_data,
            self.cursor_display_override,
        )
        .with_input_editor_icons(
            &self.accept_autosuggestion_keybinding_view,
            &self.autosuggestion_ignore_view,
            self.show_autosuggestion_keybinding_hint,
            self.show_autosuggestion_ignore_button,
            false,
            ctx,
        );

        Hoverable::new(self.hover_handle.clone(), |_state| editor_element.finish())
            .with_cursor(Cursor::IBeam)
            .finish()
    }

    fn keymap_context(&self, ctx: &AppContext) -> warpui::keymap::Context {
        let mut context = Self::default_keymap_context();

        if self.single_cursor_at_buffer_end(ctx) {
            context.set.insert("EditorView_SingleCursorBufferEnd");
        }

        let editor_settings = AppEditorSettings::as_ref(ctx);
        if *editor_settings.enable_autosuggestions {
            context.set.insert(flags::AUTOSUGGESTIONS_ENABLED_FLAG);
        }

        if self.autosuggestion_state.is_some() {
            context.set.insert("Has_Autosuggestion");
        }

        // Allow parent views to add additional flags to the context
        if let Some(modifier) = &self.keymap_context_modifier {
            modifier(&mut context, ctx);
        }

        context
    }

    fn on_window_transferred(
        &mut self,
        _source_window_id: WindowId,
        target_window_id: WindowId,
        _ctx: &mut ViewContext<Self>,
    ) {
        self.window_id = target_window_id;
    }

    fn on_focus(&mut self, focus_ctx: &FocusContext, ctx: &mut ViewContext<Self>) {
        if focus_ctx.is_self_focused() {
            self.focused = true;
            self.blink_cursors(self.blink_epoch, ctx);
            if self.select_all_on_focus {
                self.select_all(ctx);
            }
            ctx.report_active_cursor_position_update();
            ctx.notify();
        }
    }

    fn on_blur(&mut self, blur_ctx: &BlurContext, ctx: &mut ViewContext<Self>) {
        if blur_ctx.is_self_blurred() {
            self.focused = false;
            self.cursors_visible = false;
            if self.clear_selections_on_blur {
                self.clear_selections(ctx);
            }

            self.maybe_commit_incomplete_ime_text(ctx);
            ctx.emit(Event::Blurred);
            ctx.notify();
        }
    }

    fn active_cursor_position(&self, ctx: &ViewContext<Self>) -> Option<CursorInfo> {
        let cursor_id = position_id_for_cursor(ctx.view_id());
        let appearance = Appearance::as_ref(ctx);
        let font_size = self.font_size(appearance);
        ctx.element_position_by_id(cursor_id)
            .map(|position| CursorInfo {
                position,
                font_size,
            })
    }
}

/// Returns the canonical position ID for a cached point in an editor.
pub fn position_id_for_cached_point(editor_view_id: EntityId, position_id: &str) -> String {
    format!("editor_{editor_view_id}:{position_id}")
}

/// Returns the canonical position ID for the cursor in an editor.
pub fn position_id_for_cursor(editor_view_id: EntityId) -> String {
    format!("editor:cursor_{editor_view_id}")
}

/// Returns the canonical position ID for the first cursor in an editor.
/// Necessary because the above `position_id_for_cursor` refers to the
/// last cursor position, when there are multiple.
pub fn position_id_for_first_cursor(editor_view_id: EntityId) -> String {
    format!("editor:first_cursor_{editor_view_id}")
}

#[cfg(test)]
#[path = "mod_test.rs"]
mod tests;
