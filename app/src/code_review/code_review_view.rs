mod comments;
mod diff_loading;
mod find_and_scroll;
mod git_operations;
mod render;
mod render_file;

use std::{
    collections::{HashMap, HashSet},
    mem,
    ops::Range,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
};

use crate::{
    code::editor::comment_editor::DEFAULT_COMMENT_MAX_WIDTH,
    code_review::diff_state::InvalidationSource,
    coding_panel_enablement_state::CodingPanelEnablementState,
};

use crate::{
    code::editor::view::CodeEditorRenderOptions,
    code::editor::{CommentEditor, CommentEditorEvent, EditorCommentsModel, EditorReviewComment},
    code_review::comments::ReviewCommentBatch,
};
use crate::{
    code::{
        editor::{
            view::{CodeEditorEvent, CodeEditorView},
            GutterHoverTarget,
        },
        editor_management::CodeEditorStatus,
        local_code_editor::{
            render_unsaved_circle_with_tooltip, LocalCodeEditorEvent, LocalCodeEditorView,
        },
        view::PendingSaveIntent,
    },
    code_review::{
        comments::AttachedReviewCommentTarget,
        diff_state::{
            DiffHunk, DiffLineType, DiffMode, DiffState, DiffStateModel, DiffStateModelEvent,
            DiffStats, FileDiff, FileDiffAndContent, FileStatusInfo, GitDiffWithBaseContent,
            GitFileStatus, InvalidationBehavior,
        },
        editor_state::CodeReviewEditorState,
        hidden_lines::calculate_hidden_lines,
        telemetry_event::{CodeReviewTelemetryEvent, PaneStateChange},
    },
};

use crate::{
    code::editor::line::EditorLineLocation,
    ui_components::dialog::{dialog_styles, Dialog},
};
use crate::{
    code::global_buffer_model::GlobalBufferModel, code_review::comments::ReviewCommentBatchEvent,
};
use crate::{
    menu::{Event as MenuEvent, Menu, MenuItem, MenuItemFields},
    pane_group::{
        focus_state::{PaneFocusHandle, PaneGroupFocusEvent},
        PaneId,
    },
    quit_warning::UnsavedStateSummary,
    terminal::input::MenuPositioning,
    terminal::view::{TerminalAction, TerminalView},
    util::bindings::{custom_tag_to_keystroke, CustomAction},
    view_components::action_button::{
        ActionButton, ActionButtonTheme, AdjoinedSide, ButtonSize, DangerPrimaryTheme,
        KeystrokeSource, NakedTheme, PaneHeaderTheme, SecondaryTheme,
    },
    workspace::{ToastStack, Workspace, WorkspaceAction},
};

use crate::code_review::find_model::CodeReviewFindModel;
#[cfg(feature = "local_fs")]
use crate::server::telemetry::CodePanelsFileOpenEntrypoint;
#[cfg(feature = "local_fs")]
use crate::util::file::external_editor::EditorSettings;
#[cfg(feature = "local_fs")]
use crate::util::openable_file_type::resolve_file_target_with_editor_choice;
#[cfg(feature = "local_fs")]
use crate::util::openable_file_type::FileTarget;
use crate::view_components::find::{Event as FindViewEvent, Find, FindEvent, FindWithinBlockState};
#[cfg(feature = "local_fs")]
use num_traits::SaturatingSub;
use string_offset::CharOffset;

use indexmap::IndexMap;
use itertools::Itertools;
use pathfinder_geometry::rect::RectF;
use pathfinder_geometry::vector::{vec2f, Vector2F};
use rand::{distributions::Alphanumeric, Rng};
use warp_core::{
    channel::{Channel, ChannelState},
    features::FeatureFlag,
    safe_error, safe_info,
    sync_queue::SyncQueue,
    ui::theme::color::internal_colors,
};
use warpui::{
    clipboard::ClipboardContent,
    elements::{
        new_scrollable::{
            NewScrollable, NewScrollableElement, ScrollableAppearance, SingleAxisConfig,
        },
        resizable_state_handle, Align, Border, ChildAnchor, ChildView, ClippedScrollStateHandle,
        ConstrainedBox, Container, CornerRadius, CrossAxisAlignment, DispatchEventResult,
        DragBarSide, Element, Empty, EventHandler, Flex, List, ListState, MainAxisAlignment,
        MouseStateHandle, OffsetPositioning, ParentAnchor, ParentElement, ParentOffsetBounds,
        Percentage, PositionedElementAnchor, PositionedElementOffsetBounds, Radius, Rect,
        Resizable, ResizableStateHandle, ScrollOffset, ScrollStateHandle, ScrollbarWidth, Stack,
        Text, DEFAULT_UI_LINE_HEIGHT_RATIO,
    },
    keymap::Keystroke,
    ui_components::{
        button::{ButtonVariant, TextAndIcon, TextAndIconAlignment},
        components::{Coords, UiComponentStyles},
    },
    units::Pixels,
    AppContext, Entity, SingletonEntity, TypedActionView, View, ViewContext, ViewHandle, WindowId,
};
use warpui::{
    elements::{Clipped, MainAxisSize, Shrinkable},
    text_layout::{default_compute_baseline_position, ClipConfig},
};
use warpui::{
    elements::{Hoverable, SavePosition},
    platform::Cursor,
    ui_components::components::UiComponent,
};
use warpui::{
    fonts::{Properties, Weight},
    r#async::SpawnedFutureHandle,
    ModelHandle, WeakViewHandle,
};

use crate::ui_components::{
    blended_colors::{neutral_2, neutral_3},
    buttons::icon_button_with_color,
    icons::Icon,
};
use crate::view_components::action_button::TooltipAlignment;
#[cfg(feature = "local_fs")]
use crate::TelemetryEvent;
use crate::{
    appearance::Appearance,
    code::editor::{add_color, remove_color},
    code_review::diff_selector::{DiffSelector, DiffSelectorEvent, DiffTarget},
    editor::InteractionState,
    pane_group::pane::{view, BackingView, PaneEvent},
    send_telemetry_from_ctx,
    themes::theme::WarpTheme,
};

use vec1::Vec1;

use super::{
    code_review_header::CodeReviewHeader,
    comment_list_view::{CommentListEvent, CommentListView},
    comments::{attach_pending_imported_comments, AttachedReviewComment, CommentOrigin},
    diff_size_limits::DiffSize,
    file_invalidation_queue::FileInvalidationTask,
    git_dialog::{GitDialog, GitDialogEvent, GitDialogKind},
    GlobalCodeReviewEvent, GlobalCodeReviewModel,
};
use crate::code::ShowCommentEditorProvider;
use crate::code_review::comments::CommentId;
use crate::ui_components::render_file_search_row::{render_file_search_row, FileSearchRowOptions};
use warp_editor::model::CoreEditorModel;
#[cfg(not(target_family = "wasm"))]
use warp_editor::render::model::AutoScrollMode;
use warp_editor::{
    content::buffer::{AutoScrollBehavior, InitialBufferState, SelectionOffsets},
    render::{element::VerticalExpansionBehavior, model::LineCount},
};
use warp_util::{
    content_version::ContentVersion,
    file::{FileLoadError, FileSaveError},
    path::LineAndColumnArg,
};

pub struct CodeReviewHeaderFields {
    pub is_in_split_pane: bool,
    pub diff_state_model: ModelHandle<DiffStateModel>,
    pub maximize_button: ViewHandle<ActionButton>,
    pub diff_selector: ViewHandle<DiffSelector>,
    pub header_menu: ViewHandle<Menu<CodeReviewAction>>,
    pub header_menu_open: bool,
    pub header_dropdown_button: ViewHandle<ActionButton>,
    pub has_header_menu_items: bool,
    pub file_nav_button: Option<ViewHandle<ActionButton>>,
    pub primary_git_action_mode: PrimaryGitActionMode,
    pub git_primary_action_button: ViewHandle<ActionButton>,
    pub git_operations_chevron: ViewHandle<ActionButton>,
    pub git_operations_menu: ViewHandle<Menu<CodeReviewAction>>,
    pub git_operations_menu_open: bool,
}

/// Renders a file navigation button (sidebar toggle) that can be reused across views.
pub fn render_file_navigation_button<F>(
    appearance: &Appearance,
    is_sidebar_expanded: bool,
    mouse_state: MouseStateHandle,
    on_click: F,
) -> Box<dyn Element>
where
    F: Fn(&mut warpui::EventContext<'_>) + 'static,
{
    let ui_builder = appearance.ui_builder().clone();
    let icon_color = appearance
        .theme()
        .sub_text_color(appearance.theme().background());
    let button = icon_button_with_color(
        appearance,
        if is_sidebar_expanded {
            Icon::LeftSidebarClose
        } else {
            Icon::LeftSidebarOpen
        },
        false,
        mouse_state,
        icon_color,
    )
    .with_tooltip(move || {
        ui_builder
            .tool_tip(if is_sidebar_expanded {
                "Hide file navigation".to_owned()
            } else {
                "Show file navigation".to_owned()
            })
            .build()
            .finish()
    })
    .with_tooltip_position(warpui::ui_components::button::ButtonTooltipPosition::BelowLeft)
    .build()
    .on_click(move |ctx: &mut warpui::EventContext<'_>, _, _| {
        on_click(ctx);
    });

    Container::new(
        ConstrainedBox::new(button.finish())
            .with_height(24.)
            .with_width(24.)
            .finish(),
    )
    .with_margin_right(4.)
    .finish()
}

/// Determines which primary git action the code review header should present.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PrimaryGitActionMode {
    /// There are uncommitted changes. Primary = Commit, dropdown shows
    /// Commit / Push-or-Publish / Create PR with per-item disabled states.
    Commit,
    /// Branch has an upstream and unpushed local commits. Primary = Push,
    /// dropdown shows Commit (greyed) / Push / Create PR.
    Push,
    /// Nothing to commit or push, and no existing PR. Primary = Create PR, chevron hidden.
    CreatePr,
    /// Nothing to commit or push, and a PR exists for this branch. Primary = PR #N, chevron hidden.
    ViewPr,
    /// No upstream tracking branch, but local commits exist. Primary = Publish, chevron hidden.
    Publish,
}

const DEFAULT_FILE_SIDEBAR_WIDTH: f32 = 250.;
const FILE_SIDEBAR_MIN_WIDTH: f32 = 150.;
const FILE_SIDEBAR_MAX_WIDTH: f32 = 800.;
/// This is a best guess effort at getting the height of the file header.
/// If the file header is changed, we should update this value.
const FILE_HEADER_HEIGHT: f32 = 41.;
/// The gap between editors in the viewported list.
const EDITOR_GAP: f32 = 12.;
const FILE_SIDEBAR_PANE_WIDTH_PERCENTAGE: f32 = 0.25;
/// Vertical gap between the right panel header row and the code review content below it
/// (sub-header in loaded state, loading text in loading state).
pub(super) const CONTENT_TOP_MARGIN: f32 = 4.;
/// Horizontal margins for the code review content area. The right panel header
/// uses these same values so its edges align with the content below.
pub(crate) const CONTENT_LEFT_MARGIN: f32 = 16.;
pub(crate) const CONTENT_RIGHT_MARGIN: f32 = 4.;
const CODE_REVIEW_EDITOR_LINE_HEIGHT_RATIO: f32 = 1.4;
/// Extra scroll buffer (in pixels) added when scrolling to a line that has a comment editor below it.
const COMMENT_EDITOR_SCROLL_BUFFER: f32 = 200.0;

#[cfg(not(target_family = "wasm"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
enum InitButtons {
    OpenRepository,
    None,
}

pub fn get_discard_button_disabled_tooltip(git_operation_blocked: bool) -> String {
    if git_operation_blocked {
        "Cannot discard changes while a git operation (merge, rebase, etc.) is in progress"
            .to_string()
    } else {
        "No changes to discard".to_string()
    }
}

/// Returns true if the file status changed between Deleted and non-Deleted states,
/// which requires rebuilding the editor state because we can't use global buffer
/// for files that don't exist on the file system.
#[cfg(not(target_family = "wasm"))]
fn file_status_changed_deleted_state(
    current_status: &GitFileStatus,
    new_status: &GitFileStatus,
) -> bool {
    matches!(current_status, GitFileStatus::Deleted) != matches!(new_status, GitFileStatus::Deleted)
}

#[cfg(target_family = "wasm")]
fn file_status_changed_deleted_state(
    _current_status: &GitFileStatus,
    _new_status: &GitFileStatus,
) -> bool {
    false
}

#[derive(Clone, Debug, PartialEq)]
pub enum CodeReviewAction {
    OpenInNewTab {
        path: PathBuf,
        line_and_column: Option<LineAndColumnArg>,
    },
    ToggleFileExpanded(PathBuf),
    OpenHeaderMenu,
    SetDiffMode(DiffMode),
    ToggleFileSidebar,
    FileSelected(usize),
    ToggleMaximize,
    SaveAllUnsavedFiles,
    SaveAllFiles {
        paths: Vec<PathBuf>,
    },
    RefreshGitState,
    UndoRevert,
    Close,
    EmitPaneEvent(PaneEvent),
    ShowDiscardConfirmDialog(Option<PathBuf>),
    ConfirmDiscardFile,
    CancelDiscardFile,
    ToggleStashChanges,
    ToggleFileSelection(PathBuf),
    CopyFilePath(PathBuf),
    OpenCommentComposerFromHeader,
    ShowFindBar,
    FocusView,
    OpenRepository,
    OpenCommitDialog,
    ToggleGitOperationsMenu,
    OpenPushDialog,
    OpenCreatePrDialog,
    ViewPr(String),
    PublishBranch,
}

pub struct FileState {
    pub file_diff: FileDiff,
    pub editor_state: Option<CodeReviewEditorState>,
    pub is_expanded: bool,
    sidebar_mouse_state: MouseStateHandle,
    header_mouse_state: MouseStateHandle,
    chevron_button: ViewHandle<ActionButton>,
    open_in_tab_button: ViewHandle<ActionButton>,
    discard_button: ViewHandle<ActionButton>,
    copy_path_button: ViewHandle<ActionButton>,
}

pub(crate) struct LoadedState {
    pub(crate) file_states: IndexMap<PathBuf, FileState>,
    pub(crate) total_additions: usize,
    pub(crate) total_deletions: usize,
    pub(crate) files_changed: usize,
}

impl LoadedState {
    pub(crate) fn to_diff_stats(&self) -> DiffStats {
        DiffStats {
            files_changed: self.files_changed,
            total_additions: self.total_additions,
            total_deletions: self.total_deletions,
        }
    }

    /// Returns a list of pairs of code editor views and the absolute paths of their underlying files.
    fn editor_absolute_file_paths(
        &self,
        repo_path: &Path,
    ) -> Vec<(ViewHandle<LocalCodeEditorView>, PathBuf)> {
        self.file_states
            .values()
            .filter_map(|file_state| {
                let editor = file_state.editor_state.as_ref()?.editor().clone();
                let file_path = repo_path.join(&file_state.file_diff.file_path);
                Some((editor, file_path))
            })
            .collect()
    }
}

/// State of the code review view
enum CodeReviewViewState {
    None,
    Loaded(LoadedState),
    Error(String),
    NoRepoFound,
}

struct UiStateHandles {
    sidebar_scroll_state: ClippedScrollStateHandle,
    sidebar_resizable_state: ResizableStateHandle,
    retry_button_mouse_state: MouseStateHandle,
}

impl Default for UiStateHandles {
    fn default() -> Self {
        Self {
            sidebar_scroll_state: Default::default(),
            sidebar_resizable_state: resizable_state_handle(DEFAULT_FILE_SIDEBAR_WIDTH),
            retry_button_mouse_state: Default::default(),
        }
    }
}

struct PendingFileUpdate {
    repo_path: PathBuf,
    pending_file_edits: HashSet<PathBuf>,
}

impl PendingFileUpdate {
    fn update_with_file_invalidation(
        &mut self,
        repo_path: PathBuf,
        invalidated_files: Vec<PathBuf>,
    ) {
        if self.repo_path != repo_path {
            self.repo_path = repo_path;
            self.pending_file_edits = HashSet::from_iter(invalidated_files);
        } else {
            self.pending_file_edits.extend(invalidated_files);
        }
    }
}

#[cfg_attr(target_family = "wasm", allow(dead_code))]
struct GitSessionState {
    enablement: CodingPanelEnablementState,
}

#[derive(Clone, Debug)]
pub enum CodeReviewViewEvent {
    Pane(PaneEvent),
    FileEdited {
        path: PathBuf,
    },
    FileSaved {
        path: PathBuf,
    },
    FileLoadError {
        path: PathBuf,
        error: Rc<FileLoadError>,
    },
    FileSaveError {
        path: PathBuf,
        error: Rc<FileSaveError>,
    },
    #[cfg(feature = "local_fs")]
    OpenFileWithTarget {
        path: PathBuf,
        target: FileTarget,
        line_col: Option<LineAndColumnArg>,
    },
    ReviewSubmitted,
    /// Request to open a file in a new tab (e.g. goto-definition).
    OpenFileInNewTab {
        path: PathBuf,
        line_and_column: Option<LineAndColumnArg>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub enum DiscardOperationType {
    AllUncommittedChanges,
    FileUncommittedChanges,
    AllChangesAgainstBranch(Option<String>),
    FileChangesAgainstBranch(Option<String>),
}

impl DiscardOperationType {
    pub fn title(&self) -> String {
        match self {
            DiscardOperationType::AllUncommittedChanges => {
                crate::t!("code-review-discard-uncommitted-changes-title")
            }
            DiscardOperationType::FileUncommittedChanges => {
                crate::t!("code-review-discard-file-uncommitted-changes-title")
            }
            DiscardOperationType::AllChangesAgainstBranch(_) => {
                crate::t!("code-review-discard-all-changes-title")
            }
            DiscardOperationType::FileChangesAgainstBranch(_) => {
                crate::t!("code-review-discard-file-changes-title")
            }
        }
    }

    pub fn description(&self) -> Option<String> {
        match self {
            DiscardOperationType::AllUncommittedChanges => Some(crate::t!(
                "code-review-discard-uncommitted-changes-description"
            )),
            DiscardOperationType::FileUncommittedChanges => Some(crate::t!(
                "code-review-discard-file-uncommitted-changes-description"
            )),
            DiscardOperationType::AllChangesAgainstBranch(None) => {
                Some(crate::t!("code-review-discard-all-changes-description"))
            }
            DiscardOperationType::FileChangesAgainstBranch(None) => Some(crate::t!(
                "code-review-discard-file-main-branch-description"
            )),
            DiscardOperationType::AllChangesAgainstBranch(Some(_)) => {
                Some(crate::t!("code-review-discard-all-changes-description"))
            }
            DiscardOperationType::FileChangesAgainstBranch(Some(branch)) => Some(crate::t!(
                "code-review-discard-file-branch-description",
                branch = branch
            )),
        }
    }

    fn is_uncommitted_changes(&self) -> bool {
        matches!(
            self,
            DiscardOperationType::AllUncommittedChanges
                | DiscardOperationType::FileUncommittedChanges
        )
    }
}

pub struct DiscardDialogState {
    show_discard_confirm_dialog: bool,
    discard_file_paths: Vec<PathBuf>,
    selected_files: HashMap<PathBuf, bool>,
    file_checkbox_mouse_states: HashMap<PathBuf, MouseStateHandle>,
    discard_confirm_button: ViewHandle<ActionButton>,
    discard_cancel_button: ViewHandle<ActionButton>,
    stash_changes_enabled: bool,
    stash_changes_checkbox_mouse_state: MouseStateHandle,
    operation_type: DiscardOperationType,
    file_list_scroll_state: ClippedScrollStateHandle,
}

#[cfg_attr(target_family = "wasm", allow(dead_code))]
struct PendingPreciseScroll {
    editor_index: usize,
    /// Starting character offset of the target range to scroll to.
    start_offset: CharOffset,
    /// Ending character offset of the target range to scroll to.
    end_offset: CharOffset,
    /// Extra scroll buffer (in pixels) to scroll past the target line.
    buffer: f32,
}

/// Tracks state for in-flight file invalidation tasks and full-reload coordination.
struct FileInvalidationState {
    /// Whether a full invalidation (`invalidate_all`) is in-flight.
    /// When true, new `invalidate_files` requests are deferred to `pending_file_updates`.
    invalidate_all_pending: bool,
    /// Merge base commit for the current diff mode, computed eagerly during
    /// full invalidation.
    merge_base: Option<String>,
    /// Handle for the in-flight merge base computation spawned during full
    /// invalidation. Aborted when a new full invalidation starts.
    merge_base_handle: Option<SpawnedFutureHandle>,
    /// Queue for per-file invalidation tasks.
    queue: SyncQueue<FileInvalidationTask>,
}

impl FileInvalidationState {
    fn new(queue: SyncQueue<FileInvalidationTask>) -> Self {
        Self {
            invalidate_all_pending: false,
            merge_base: None,
            merge_base_handle: None,
            queue,
        }
    }

    /// Aborts all in-flight file invalidation tasks, cancels queued
    /// tasks, and clears the merge base.
    fn cancel_all(&mut self) {
        self.queue.cancel_all();
        self.merge_base = None;
        if let Some(handle) = self.merge_base_handle.take() {
            handle.abort();
        }
    }
}

/// Per-repository state container.
struct RepositoryState {
    repo_path: PathBuf,
    state: CodeReviewViewState,
    available_branches: Vec<(String, bool)>, // (branch_name, is_main_branch)

    /// Whether a file has been explicitly expanded (true) or collapsed (false).
    file_expanded: HashMap<PathBuf, bool>,
    // TODO: Remove pending file invalidations — pause the queue instead.
    /// Files that have been invalidated but not yet processed when diff is still loading.
    pending_file_updates: Option<PendingFileUpdate>,
    /// State for tracking in-flight file invalidation tasks.
    file_invalidation: FileInvalidationState,
}

impl RepositoryState {
    fn new(repo_path: PathBuf, queue: SyncQueue<FileInvalidationTask>) -> Self {
        Self {
            repo_path,
            state: CodeReviewViewState::None,
            available_branches: Vec::new(),
            file_expanded: HashMap::new(),
            pending_file_updates: None,
            file_invalidation: FileInvalidationState::new(queue),
        }
    }

    /// If the current state is Loaded, replace it with None and return the LoadedState.
    /// Otherwise leave the state unchanged and return None.
    fn pop_loaded_state(&mut self) -> Option<LoadedState> {
        if !matches!(self.state, CodeReviewViewState::Loaded(_)) {
            return None;
        }

        let CodeReviewViewState::Loaded(loaded_state) =
            mem::replace(&mut self.state, CodeReviewViewState::None)
        else {
            unreachable!("state was verified as Loaded");
        };

        Some(loaded_state)
    }

    fn should_auto_expand_file(&self, file: &FileDiff) -> bool {
        if let Some(manually_expanded) = self.file_expanded.get(&file.file_path) {
            return *manually_expanded;
        }

        if file.is_binary {
            return false;
        }

        if file.size != DiffSize::Normal {
            return false;
        }

        !file.is_autogenerated
    }
}

struct RelocateCommentsResult {
    comments: Vec<AttachedReviewComment>,
    fallback_count: usize,
}

/// State shared among the entire code review view.
pub struct CodeReviewView {
    active_repo: Option<RepositoryState>,

    focus_handle: Option<PaneFocusHandle>,
    maximize_button: ViewHandle<ActionButton>,
    header_dropdown_button: ViewHandle<ActionButton>,
    file_nav_button: ViewHandle<ActionButton>,
    git_primary_action_button: ViewHandle<ActionButton>,
    git_operations_chevron: ViewHandle<ActionButton>,
    git_operations_menu: ViewHandle<Menu<CodeReviewAction>>,
    git_operations_menu_open: bool,
    file_sidebar_expanded: bool,
    /// The file sidebar state from before a code review panel is maximized.
    file_sidebar_expanded_before_maximize: Option<bool>,
    scroll_state: ScrollStateHandle,
    viewported_list_state: ListState<RelocatableScrollContext>,

    window_id: WindowId,

    undo_action_button: ViewHandle<ActionButton>,
    last_revert: Option<(ViewHandle<CodeEditorView>, ContentVersion)>,
    containing_pane_id: Option<PaneId>,
    // Header-specific dropdown menu ("Add diff set as context" / "Add comment")
    header_menu: ViewHandle<Menu<CodeReviewAction>>,
    header_menu_open: bool,
    view_position_id: String,
    /// Position ID of the code review list within this view.
    code_review_list_position_id: String,
    /// Position ID of the header (used for anchoring overlays like the comment composer).
    header_position_id: String,
    discard_dialog_state: DiscardDialogState,

    find_model: ModelHandle<CodeReviewFindModel>,
    find_bar: ViewHandle<Find<CodeReviewFindModel>>,
    comment_list_view: ViewHandle<crate::code_review::comment_list_view::CommentListView>,
    /// Optional overlay composer for creating a new review-level comment.
    comment_composer: Option<ViewHandle<CommentEditor>>,

    /// Precise position to auto-scroll to once editor layout completes
    pending_precise_scroll: Option<PendingPreciseScroll>,
    /// Comment to scroll to once the view finishes loading.
    pending_jump_to_comment: Option<CommentId>,

    active_comment_model: Option<ModelHandle<ReviewCommentBatch>>,

    #[cfg(not(target_family = "wasm"))]
    open_repository_button: ViewHandle<ActionButton>,

    ui_state_handles: UiStateHandles,
    diff_state_model: ModelHandle<DiffStateModel>,
    diff_selector: ViewHandle<DiffSelector>,
    header: CodeReviewHeader,
    terminal_view: Option<WeakViewHandle<TerminalView>>,
    position_id_prefix: String,
    /// Whether the view is currently open (subscribed to diff state model).
    is_open: bool,
    /// Tab config skill footer for code review (when editing tab config TOML).
    /// Active git-operation dialog overlay (commit / push / publish), if open.
    git_dialog: Option<ViewHandle<GitDialog>>,
}

impl CodeReviewView {
    pub fn repo_path(&self) -> Option<&PathBuf> {
        self.active_repo.as_ref().map(|repo| &repo.repo_path)
    }

    pub fn update_current_repo(&mut self, repo_path: Option<PathBuf>, ctx: &mut ViewContext<Self>) {
        safe_info!(
            safe: ("Code Review: update_current_repo called. Branches cleared."),
            full: ("Code Review: update_current_repo called with repo_path: {:?}", repo_path)
        );
        // Take the queue from the old state (after cancelling pending work) so
        // we can reuse it in the new RepositoryState instead of dropping and
        // recreating it.
        let reused_queue = self.active_repo.take().map(|mut repo| {
            repo.file_invalidation.cancel_all();
            repo.file_invalidation.queue
        });
        let created_new_queue = reused_queue.is_none();
        self.active_repo = repo_path.map(|p| {
            let queue =
                reused_queue.unwrap_or_else(|| SyncQueue::new_streaming(ctx.background_executor()));
            RepositoryState::new(p, queue)
        });
        if created_new_queue {
            self.start_streaming_listener(ctx);
        }
    }

    /// Called when the code review view is opened/attached to a pane group.
    /// Subscribes to the diff state model and triggers diff loading.
    pub fn on_open(&mut self, repo_path: Option<PathBuf>, ctx: &mut ViewContext<Self>) {
        if self.is_open {
            return;
        }
        self.is_open = true;

        self.update_current_repo(repo_path, ctx);
        ctx.subscribe_to_model(&self.diff_state_model, Self::handle_diff_state_model_event);
        self.load_diffs_for_active_repo(false, ctx);
        if self.repo_path().is_some() {
            self.fetch_branches_and_setup_dropdown(ctx);
        }
        ctx.notify();

        self.diff_state_model.update(ctx, |model, ctx| {
            model.set_code_review_metadata_refresh_enabled(true, ctx);
        });
    }

    /// Called when the code review view is closed/detached.
    /// Unsubscribes from the diff state model.
    pub fn on_close(&mut self, ctx: &mut ViewContext<Self>) {
        self.is_open = false;

        ctx.unsubscribe_to_model(&self.diff_state_model);

        self.diff_state_model.update(ctx, |model, ctx| {
            model.set_code_review_metadata_refresh_enabled(false, ctx);
        });

        if let Some(repo) = self.active_repo.as_mut() {
            repo.file_invalidation.cancel_all();
        }
    }

    /// Creates a new `ListState` with scroll preservation and sets up debounced
    /// scroll tracking. Used during construction and full invalidation.
    fn create_list_state(ctx: &mut ViewContext<Self>) -> ListState<RelocatableScrollContext> {
        let view_handle: WeakViewHandle<Self> = ctx.handle();
        let render_handle = view_handle.clone();
        #[cfg(not(target_family = "wasm"))]
        let adjustment_handle = view_handle;

        let (list_state, scroll_rx) = ListState::new_with_scroll_preservation(
            move |index, scroll_offset, app| {
                let view_handle = render_handle
                    .upgrade(app)
                    .expect("CodeReviewView dropped during render");
                view_handle
                    .as_ref(app)
                    .render_diff_at_index(index, scroll_offset, app)
            },
            #[cfg(not(target_family = "wasm"))]
            move |index, captured_context, app| {
                Self::adjust_scroll_offset(&adjustment_handle, index, captured_context, app)
            },
            #[cfg(target_family = "wasm")]
            move |_index, _captured_context, _app| None,
        );

        Self::setup_scroll_tracking(scroll_rx, ctx);
        list_state
    }

    pub fn new(
        repo_path: Option<PathBuf>,
        diff_state_model: ModelHandle<DiffStateModel>,
        comment_batch_model: Option<ModelHandle<ReviewCommentBatch>>,
        terminal_view: Option<WeakViewHandle<TerminalView>>,
        ctx: &mut ViewContext<Self>,
    ) -> Self {
        // TODO(asweet): Migrate subscription and event handling of diff_state_model to RepositoryState

        let diff_selector = ctx.add_typed_action_view(DiffSelector::new);
        ctx.subscribe_to_view(&diff_selector, |me, _, event, ctx| {
            me.handle_diff_selector_event(event, ctx);
        });

        let random_str = rand::thread_rng()
            .sample_iter(&Alphanumeric)
            .take(8)
            .map(char::from)
            .collect();

        let maximize_button = ctx.add_typed_action_view(move |_| {
            // Since the view isn't part of a pane group yet, default to not-maximized. The button will be updated
            //when focus state changes.
            let (icon, tooltip_text) = (Icon::Maximize, crate::t_static!("common-maximize"));

            ActionButton::new("", NakedTheme)
                .with_icon(icon)
                .with_tooltip(tooltip_text)
                .with_tooltip_positioning_provider(Arc::new(MenuPositioning::BelowInputBox))
                .on_click(|ctx| ctx.dispatch_typed_action(CodeReviewAction::ToggleMaximize))
        });

        let header_dropdown_button = ctx.add_typed_action_view(|_ctx| {
            let theme: Arc<dyn ActionButtonTheme> =
                if FeatureFlag::GitOperationsInCodeReview.is_enabled() {
                    Arc::new(NakedTheme)
                } else {
                    Arc::new(PaneHeaderTheme)
                };
            ActionButton::new_with_boxed_theme("", theme)
                .with_icon(Icon::DotsVertical)
                .on_click(|ctx| ctx.dispatch_typed_action(CodeReviewAction::OpenHeaderMenu))
        });

        let file_nav_button = ctx.add_typed_action_view(|_ctx| {
            ActionButton::new("", NakedTheme)
                .with_icon(Icon::FileCopy)
                .with_tooltip(crate::t!("code-review-tooltip-show-file-navigation"))
                .on_click(|ctx| ctx.dispatch_typed_action(CodeReviewAction::ToggleFileSidebar))
        });

        let git_primary_action_button = ctx.add_typed_action_view(|_ctx| {
            ActionButton::new(crate::t!("common-commit"), SecondaryTheme)
                .with_size(ButtonSize::Small)
                .with_icon(Icon::GitCommit)
                .with_adjoined_side(AdjoinedSide::Right)
                .on_click(|ctx| ctx.dispatch_typed_action(CodeReviewAction::OpenCommitDialog))
        });

        let git_operations_chevron = ctx.add_typed_action_view(|_ctx| {
            ActionButton::new("", SecondaryTheme)
                .with_size(ButtonSize::Small)
                .with_icon(Icon::ChevronDown)
                .with_adjoined_side(AdjoinedSide::Left)
                .on_click(|ctx| {
                    ctx.dispatch_typed_action(CodeReviewAction::ToggleGitOperationsMenu)
                })
        });

        let git_operations_menu = ctx.add_typed_action_view(|_| {
            Menu::new()
                .prevent_interaction_with_other_elements()
                .with_drop_shadow()
                .with_width(140.)
        });
        ctx.subscribe_to_view(&git_operations_menu, |me, _, event, ctx| match event {
            MenuEvent::ItemSelected | MenuEvent::Close { .. } => {
                me.git_operations_menu_open = false;
                me.git_operations_chevron.update(ctx, |button, ctx| {
                    button.set_active(false, ctx);
                });
                ctx.notify();
            }
            MenuEvent::ItemHovered => {}
        });

        let list_state = Self::create_list_state(ctx);

        let window_id = ctx.window_id();
        let view_id = ctx.view_id();

        let undo_action_button = ctx.add_typed_action_view(move |ctx| {
            let keybinding = custom_tag_to_keystroke(CustomAction::Undo.into());
            let mut action_button = ActionButton::new(crate::t!("common-undo"), NakedTheme)
                .with_size(ButtonSize::Small)
                .on_click(move |ctx| {
                    ctx.dispatch_typed_action(WorkspaceAction::UndoRevertInCodeReviewPane {
                        window_id,
                        view_id,
                    })
                });

            if let Some(keybinding) = keybinding {
                action_button =
                    action_button.with_keybinding(KeystrokeSource::Fixed(keybinding), ctx);
            }
            action_button
        });

        let discard_confirm_button = ctx.add_typed_action_view(|_ctx| {
            ActionButton::new(crate::t!("code-review-discard-changes"), DangerPrimaryTheme)
                .on_click(|ctx| ctx.dispatch_typed_action(CodeReviewAction::ConfirmDiscardFile))
        });

        let discard_cancel_button = ctx.add_typed_action_view(|_ctx| {
            ActionButton::new(crate::t!("common-cancel"), NakedTheme).on_click(|ctx| {
                ctx.dispatch_typed_action(CodeReviewAction::CancelDiscardFile);
            })
        });

        ctx.subscribe_to_model(&GlobalCodeReviewModel::handle(ctx), |me, _, event, ctx| {
            let GlobalCodeReviewEvent::DiffReverted { window_id, view_id } = event;
            if ctx.window_id() == *window_id && ctx.view_id() == *view_id {
                me.maybe_undo_revert(ctx);
            }
        });
        // The diff selector re-reads Appearance on render, so theme / font
        // changes are picked up automatically.

        // Header dropdown menu
        let header_menu = ctx.add_typed_action_view(|_| {
            Menu::new()
                .prevent_interaction_with_other_elements()
                .with_drop_shadow()
        });
        ctx.subscribe_to_view(&header_menu, move |me, _, event, ctx| match event {
            MenuEvent::ItemSelected | MenuEvent::Close { .. } => {
                me.header_menu_open = false;
                me.update_header_dropdown_active_state(ctx);
                ctx.notify();
            }
            MenuEvent::ItemHovered => {
                // No-op for now.
            }
        });

        let discard_dialog_state = DiscardDialogState {
            show_discard_confirm_dialog: false,
            discard_file_paths: Vec::new(),
            selected_files: HashMap::new(),
            file_checkbox_mouse_states: HashMap::new(),
            discard_confirm_button,
            discard_cancel_button,
            stash_changes_enabled: false,
            stash_changes_checkbox_mouse_state: MouseStateHandle::default(),
            operation_type: DiscardOperationType::AllUncommittedChanges,
            file_list_scroll_state: ClippedScrollStateHandle::default(),
        };

        let self_handle = ctx.handle();
        let find_model = ctx.add_model(|ctx| CodeReviewFindModel::new(self_handle.clone(), ctx));
        let find_bar = ctx.add_typed_action_view(|ctx| {
            let mut view = Find::new(find_model.clone(), ctx);
            view.display_find_within_block = FindWithinBlockState::Hidden;
            view
        });
        ctx.subscribe_to_view(&find_bar, move |me, view_handle, event, ctx| {
            me.handle_find_event(view_handle, event, ctx);
        });
        ctx.subscribe_to_model(&find_model, |me, _, event, ctx| {
            me.handle_find_model_event(event, ctx);
        });

        let comment_list_view = ctx
            .add_typed_action_view(|ctx| CommentListView::new(repo_path.clone(), self_handle, ctx));
        ctx.subscribe_to_view(&comment_list_view, |me, _, event, ctx| {
            me.handle_comment_list_event(event, ctx);
        });

        let ui_state_handles = UiStateHandles::default();
        let header = CodeReviewHeader::new();

        #[cfg(not(target_family = "wasm"))]
        let open_repository_button = ctx.add_typed_action_view(|_ctx| {
            ActionButton::new(crate::t!("code-review-open-repository"), NakedTheme)
                .with_size(ButtonSize::Small)
                .with_tooltip(crate::t!("code-review-open-repository-tooltip"))
                .with_tooltip_alignment(TooltipAlignment::Center)
                .on_click(|ctx| ctx.dispatch_typed_action(CodeReviewAction::OpenRepository))
        });

        let has_repo = repo_path.is_some();
        let active_repo = repo_path.map(|repo_path| {
            RepositoryState::new(
                repo_path.clone(),
                SyncQueue::new_streaming(ctx.background_executor()),
            )
        });

        let mut view = Self {
            active_repo,
            ui_state_handles,
            diff_state_model,
            focus_handle: None,
            diff_selector,
            maximize_button,
            header_dropdown_button,
            file_nav_button,
            git_primary_action_button,
            git_operations_chevron,
            git_operations_menu,
            git_operations_menu_open: false,
            file_sidebar_expanded: false,
            file_sidebar_expanded_before_maximize: None,
            position_id_prefix: random_str,
            viewported_list_state: list_state,
            scroll_state: ScrollStateHandle::default(),
            terminal_view,
            window_id: ctx.window_id(),
            undo_action_button,
            last_revert: None,
            containing_pane_id: None,
            header_menu,
            header_menu_open: false,
            view_position_id: format!("code_review_view_{}", ctx.view_id()),
            code_review_list_position_id: format!("code_review_view_list_{}", ctx.view_id()),
            header_position_id: format!("code_review_view_header_{}", ctx.view_id()),
            discard_dialog_state,
            header,
            find_model,
            find_bar,
            comment_list_view,
            comment_composer: None,
            pending_precise_scroll: None,
            pending_jump_to_comment: None,
            active_comment_model: None,
            #[cfg(not(target_family = "wasm"))]
            open_repository_button,
            is_open: false,
            git_dialog: None,
        };
        view.set_active_repo_comment_model(comment_batch_model, ctx);
        if has_repo {
            view.start_streaming_listener(ctx);
            view.fetch_branches_and_setup_dropdown(ctx);
            view.invalidate_all(None, ctx);
        }

        view
    }

    pub fn set_terminal_view(&mut self, terminal_view: WeakViewHandle<TerminalView>) {
        self.terminal_view = Some(terminal_view);
    }

    fn handle_focus_state_event(
        &mut self,
        event: &PaneGroupFocusEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        if self
            .focus_handle
            .as_ref()
            .is_some_and(|handle| handle.is_affected(event))
        {
            self.update_maximize_button(ctx);
        }
    }

    fn update_maximize_button(&mut self, ctx: &mut ViewContext<Self>) {
        let Some(focus_handle) = &self.focus_handle else {
            return;
        };

        let is_maximized = focus_handle.is_maximized(ctx);
        let (icon, tooltip) = if is_maximized {
            (Icon::Minimize, crate::t_static!("common-restore"))
        } else {
            (Icon::Maximize, crate::t_static!("common-maximize"))
        };

        self.maximize_button.update(ctx, |button, ctx| {
            button.set_icon(Some(icon), ctx);
            button.set_tooltip(Some(tooltip), ctx);
        });
    }

    fn update_file_nav_button_tooltip(&self, ctx: &mut ViewContext<Self>) {
        let tooltip = if self.file_sidebar_expanded {
            "Hide file navigation"
        } else {
            "Show file navigation"
        };
        self.file_nav_button.update(ctx, |button, ctx| {
            button.set_tooltip(Some(tooltip), ctx);
        });
    }

    fn open_file_sidebar(&mut self, ctx: &mut ViewContext<Self>) {
        self.file_sidebar_expanded = true;
        if let Some(containing_pane_id) = self.containing_pane_id {
            if let Some(pane_width) = ctx
                .element_position_by_id(containing_pane_id.position_id())
                .map(|rect| rect.width())
            {
                if let Ok(mut state) = self.ui_state_handles.sidebar_resizable_state.lock() {
                    state.set_size(pane_width * FILE_SIDEBAR_PANE_WIDTH_PERCENTAGE);
                }
            }
        }
    }

    /// Handles file sidebar state transitions when the maximize state changes.
    /// On maximize: saves the current sidebar state and opens the sidebar.
    /// On minimize: restores the sidebar to its pre-maximize state.
    pub fn handle_maximization_toggle(&mut self, is_maximized: bool, ctx: &mut ViewContext<Self>) {
        if is_maximized && self.file_sidebar_expanded_before_maximize.is_none() {
            // Transitioning to maximized: save current sidebar state and open it
            self.file_sidebar_expanded_before_maximize = Some(self.file_sidebar_expanded);
            if !self.file_sidebar_expanded {
                self.open_file_sidebar(ctx);
                self.update_file_nav_button_tooltip(ctx);
                ctx.notify();
            }
        } else if !is_maximized {
            if let Some(was_expanded) = self.file_sidebar_expanded_before_maximize.take() {
                // Transitioning to minimized: restore saved sidebar state
                if self.file_sidebar_expanded != was_expanded {
                    self.file_sidebar_expanded = was_expanded;
                    self.update_file_nav_button_tooltip(ctx);
                    ctx.notify();
                }
            }
        }
    }

    fn update_header_dropdown_active_state(&mut self, ctx: &mut ViewContext<Self>) {
        let is_active = self.header_menu_open || self.comment_composer.is_some();
        self.header_dropdown_button.update(ctx, |button, ctx| {
            button.set_active(is_active, ctx);
        });
    }

    fn should_auto_expand_file(&self, file: &FileDiff) -> bool {
        self.active_repo
            .as_ref()
            .map(|repo| repo.should_auto_expand_file(file))
            .unwrap_or(false)
    }

    pub fn editor_lens_for_location(
        &self,
        path: &Path,
        line: Range<EditorLineLocation>,
        ctx: &AppContext,
    ) -> Option<Box<dyn Element>> {
        let editor = self.editor_for_path(path, ctx)?;
        Some(
            editor
                .as_ref(ctx)
                .editor()
                .as_ref(ctx)
                .lens_for_line_range(line, ctx),
        )
    }

    /// Get the terminal view for the current repo. Returns None if no repo or no terminal.
    pub fn terminal_view(&self, app: &AppContext) -> Option<ViewHandle<TerminalView>> {
        self.terminal_view.as_ref().and_then(|tv| tv.upgrade(app))
    }

    /// Get the state of the current repo. Returns None if no repo.
    fn state(&self) -> &CodeReviewViewState {
        if let Some(repo) = self.active_repo.as_ref() {
            &repo.state
        } else {
            &CodeReviewViewState::NoRepoFound
        }
    }

    /// Get mutable state of the current repo. Returns None if no repo.
    fn state_mut(&mut self) -> Option<&mut CodeReviewViewState> {
        Some(&mut self.active_repo.as_mut()?.state)
    }

    #[cfg(not(target_family = "wasm"))]
    fn session_env(&self, app: &AppContext) -> Option<GitSessionState> {
        let terminal_view = self.terminal_view.as_ref()?.upgrade(app)?;
        terminal_view.read(app, |terminal, ctx| {
            let session = terminal
                .active_block_session_id()
                .and_then(|id| terminal.sessions_model().as_ref(ctx).get(id));
            let is_local = terminal.active_session_is_local(ctx);
            let is_remote = matches!(is_local, Some(false));
            let is_wsl = session.as_ref().map(|s| s.is_wsl()).unwrap_or(false);

            let enablement = if is_remote {
                CodingPanelEnablementState::RemoteSession {
                    has_remote_server: false,
                }
            } else if is_wsl {
                CodingPanelEnablementState::UnsupportedSession
            } else {
                CodingPanelEnablementState::Enabled
            };

            Some(GitSessionState { enablement })
        })
    }

    fn handle_local_code_editor_events(
        &mut self,
        editor: ViewHandle<LocalCodeEditorView>,
        event: &LocalCodeEditorEvent,
        full_file_path: &Path,
        diff_file_path: &Path,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            LocalCodeEditorEvent::FileSaved => {
                send_telemetry_from_ctx!(CodeReviewTelemetryEvent::FileSaved, ctx);

                ctx.emit(CodeReviewViewEvent::FileSaved {
                    path: full_file_path.to_path_buf(),
                });
            }
            LocalCodeEditorEvent::FailedToSave { error } => {
                ctx.emit(CodeReviewViewEvent::FileSaveError {
                    path: full_file_path.to_path_buf(),
                    error: error.clone(),
                });
            }
            LocalCodeEditorEvent::DelayedRenderingFlushed => {
                // Mark the editor as loaded so we can render it.
                // This is only relevant for global buffer mode.
                self.mark_editor_loaded_for_file(diff_file_path, ctx);
                ctx.notify();
            }
            LocalCodeEditorEvent::FailedToLoad { error } => {
                // Also mark as loaded on failure so we don't wait forever.
                self.mark_editor_loaded_for_file(diff_file_path, ctx);
                ctx.emit(CodeReviewViewEvent::FileLoadError {
                    path: full_file_path.to_path_buf(),
                    error: error.clone(),
                });
                ctx.notify();
            }
            LocalCodeEditorEvent::DiscardUnsavedChanges { path: _path } => {
                #[cfg(feature = "local_fs")]
                GlobalBufferModel::handle(ctx).update(ctx, |global_buffer, ctx| {
                    global_buffer.discard_unsaved_changes(_path, ctx);
                });
            }
            LocalCodeEditorEvent::CommentSaved { comment } => {
                let Some(file_path) = editor.as_ref(ctx).file_path() else {
                    log::error!(
                        "Attempted to attach code review comment to a LocalCodeEditorView without a file path"
                    );
                    return;
                };
                let comment_with_file_context = AttachedReviewComment::from_editor_review_comment(
                    comment.clone(),
                    file_path.to_path_buf(),
                );
                self.update_review_comment(comment_with_file_context, ctx);
                ctx.notify();
            }
            LocalCodeEditorEvent::DeleteComment { id } => {
                self.delete_comment_by_id(*id, ctx);
            }
            LocalCodeEditorEvent::RequestOpenComment(comment_id) => {
                let Some(existing_comment) = self.get_comment_by_id(*comment_id, ctx) else {
                    log::warn!("Tried to reopen non-existent comment with ID {comment_id:?}");
                    return;
                };
                match &existing_comment.target {
                    AttachedReviewCommentTarget::Line { line, .. } => {
                        let comment_text = &existing_comment.content;
                        let origin = &existing_comment.origin;
                        editor.update(ctx, |local_code_editor, ctx| {
                            local_code_editor.editor().update(ctx, |code_editor, ctx| {
                                code_editor.open_existing_comment(
                                    comment_id,
                                    line,
                                    comment_text,
                                    origin,
                                    ctx,
                                );
                            });
                        });
                    }
                    AttachedReviewCommentTarget::File { .. }
                    | AttachedReviewCommentTarget::General => {
                        log::error!("Tried to reopen a non-line review comment.");
                    }
                }
            }
            LocalCodeEditorEvent::DiffStatusUpdated => {}
            LocalCodeEditorEvent::ViewportUpdated => {}
            LocalCodeEditorEvent::LayoutInvalidated => {
                if let CodeReviewViewState::Loaded(state) = self.state() {
                    if let Some(index) = state
                        .file_states
                        .iter()
                        .position(|f| f.1.file_diff.file_path == *diff_file_path)
                    {
                        self.viewported_list_state
                            .invalidate_height_for_index(index);
                        ctx.notify();
                    }
                }
            }
            _ => (),
        }
    }

    fn revert_hunk_toast_id(&self, ctx: &mut ViewContext<Self>) -> String {
        format!("diff_removed_{}", ctx.view_id())
    }

    fn create_file_status_info(&self, path: PathBuf) -> FileStatusInfo {
        let status = match self.state() {
            CodeReviewViewState::Loaded(loaded_state) => loaded_state
                .file_states
                .get(&path)
                .map(|fs| fs.file_diff.status.clone())
                .unwrap_or(GitFileStatus::Modified),
            _ => GitFileStatus::Modified,
        };
        FileStatusInfo { path, status }
    }

    fn handle_code_editor_event(
        &mut self,
        file_path: PathBuf,
        editor: ViewHandle<CodeEditorView>,
        event: &CodeEditorEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            CodeEditorEvent::DiffReverted => {
                // Show toast notification that diff was removed.
                let version = editor.as_ref(ctx).version(ctx);
                self.last_revert = Some((editor, version));

                let toast_id = self.revert_hunk_toast_id(ctx);
                crate::workspace::ToastStack::handle(ctx).update(ctx, |toast_stack, ctx| {
                    let toast = crate::view_components::DismissibleToast::default(
                        "Diff removed".to_string(),
                    )
                    .with_object_id(toast_id)
                    .with_action_button(self.undo_action_button.clone());
                    toast_stack.add_ephemeral_toast(toast, self.window_id, ctx);
                });

                // Focus the view in case the focus was in a different pane before clicking the revert button.
                // Otherwise, the undo and save actions will not work.
                ctx.focus_self();
            }
            CodeEditorEvent::HiddenSectionExpanded => {
                if let CodeReviewViewState::Loaded(LoadedState { file_states, .. }) = self.state() {
                    if let Some(index) = file_states.get_index_of(&file_path) {
                        self.viewported_list_state
                            .invalidate_height_for_index(index);
                        ctx.notify();
                    }
                }
            }
            CodeEditorEvent::Focused => {
                ctx.emit(CodeReviewViewEvent::Pane(PaneEvent::FocusSelf));
            }
            CodeEditorEvent::ContentChanged { origin, .. } => {
                if origin.from_user() {
                    ctx.emit(CodeReviewViewEvent::FileEdited { path: file_path });

                    if let Some((view_handle, content_version)) = self.last_revert.take() {
                        let same_content_version =
                            content_version == editor.as_ref(ctx).version(ctx);

                        // If the revert was for a different editor or the content version is the same, keep the revert.
                        if view_handle.id() != editor.id() || same_content_version {
                            self.last_revert = Some((view_handle, content_version));
                        } else {
                            self.last_revert = None;
                            self.dismiss_revert_toast(ctx);
                        }
                    }

                    if self.find_model.as_ref(ctx).is_find_bar_open()
                        && FeatureFlag::CodeReviewFind.is_enabled()
                    {
                        self.find_model.update(ctx, |model, model_ctx| {
                            model.run_search(self.editor_handles(), model_ctx);
                        });
                    }
                }
            }
            _ => {}
        }
    }

    fn maybe_undo_revert(&mut self, ctx: &mut ViewContext<Self>) {
        if let Some((editor, _)) = self.last_revert.take() {
            editor.update(ctx, |editor, ctx| {
                editor.undo(ctx);
            });

            self.dismiss_revert_toast(ctx);
        }
    }

    fn dismiss_revert_toast(&mut self, ctx: &mut ViewContext<Self>) {
        let window_id = ctx.window_id();
        let revert_hunk_toast_id = self.revert_hunk_toast_id(ctx);

        ToastStack::handle(ctx).update(ctx, |toast_stack, ctx| {
            toast_stack.remove_toast_by_identifier(revert_hunk_toast_id, window_id, ctx);
        });
    }

    pub fn has_unsaved_changes(&self, ctx: &AppContext) -> bool {
        !self.get_unsaved_file_paths(ctx).is_empty()
    }

    fn save_files(&mut self, paths: &[PathBuf], ctx: &mut ViewContext<Self>) {
        for path in paths {
            self.save_file(path, ctx);
        }
    }

    fn save_file(&mut self, path: &PathBuf, ctx: &mut ViewContext<CodeReviewView>) {
        if let CodeReviewViewState::Loaded(state) = self.state() {
            if let Some(file_state) = state.file_states.get(path) {
                if let Some(editor) = file_state.editor_state.as_ref().map(|state| state.editor()) {
                    if let Err(err) =
                        editor.update(ctx, |local_editor, ctx| local_editor.save_local(ctx))
                    {
                        safe_error!(
                            safe: ("Failed to save file: {err}"),
                            full: ("Failed to save file {}: {err:?}", path.display())
                        );
                    }
                }
            }
        }
    }

    /// Captures the current cursor position and selections from the editor
    fn capture_cursor_position(editor: &CodeEditorView, app: &AppContext) -> Vec<SelectionOffsets> {
        editor
            .model
            .as_ref(app)
            .selections(app)
            .mapped(|selection| SelectionOffsets {
                head: selection.head,
                tail: selection.tail,
            })
            .into_vec()
    }

    /// Restores cursor position and selections to the editor
    fn restore_cursor_position(
        editor: &CodeEditorView,
        selections: Vec<SelectionOffsets>,
        ctx: &mut warpui::ViewContext<CodeEditorView>,
    ) {
        if let Ok(selections_vec1) = Vec1::try_from_vec(selections) {
            editor.model.update(ctx, |model, ctx| {
                model.set_selections(
                    selections_vec1,
                    AutoScrollBehavior::None, // Don't auto-scroll when restoring position
                    ctx,
                );
            });
        }
    }

    fn get_unsaved_file_paths(&self, app: &AppContext) -> Vec<PathBuf> {
        let mut unsaved_paths = Vec::new();
        if let CodeReviewViewState::Loaded(state) = self.state() {
            for file_state in state.file_states.values() {
                if let Some(model) = &file_state.editor_state {
                    if model.has_unsaved_changes(app) {
                        unsaved_paths.push(file_state.file_diff.file_path.clone());
                    }
                }
            }
        }
        unsaved_paths
    }
    pub fn set_pane_id(&mut self, pane_id: PaneId) {
        self.containing_pane_id = Some(pane_id);
    }

    pub fn file_sidebar_expanded(&self) -> bool {
        self.file_sidebar_expanded
    }

    pub fn has_file_states(&self) -> bool {
        if let CodeReviewViewState::Loaded(loaded_state) = self.state() {
            !loaded_state.file_states.is_empty()
        } else {
            false
        }
    }

    pub fn open_file_in_tab(
        &self,
        path: &Path,
        line_and_column: Option<LineAndColumnArg>,
        ctx: &mut ViewContext<Self>,
    ) {
        let Some(repo_path) = self.repo_path() else {
            return;
        };
        let full_path = repo_path.join(path);
        ctx.emit(CodeReviewViewEvent::OpenFileInNewTab {
            path: full_path,
            line_and_column,
        });
    }

    #[cfg(not(feature = "local_fs"))]
    fn open_code_review_file(
        &self,
        _full_path: PathBuf,
        _line_and_column: Option<LineAndColumnArg>,
        _ctx: &mut ViewContext<Self>,
    ) {
    }

    #[cfg(feature = "local_fs")]
    fn open_code_review_file(
        &self,
        full_path: PathBuf,
        line_and_column: Option<LineAndColumnArg>,
        ctx: &mut ViewContext<Self>,
    ) {
        let settings = EditorSettings::as_ref(ctx);
        let target = resolve_file_target_with_editor_choice(
            &full_path,
            *settings.open_code_panels_file_editor,
            *settings.prefer_markdown_viewer,
            *settings.open_file_layout,
            None,
        );

        send_telemetry_from_ctx!(
            TelemetryEvent::CodePanelsFileOpened {
                entrypoint: CodePanelsFileOpenEntrypoint::CodeReview,
                target: target.clone(),
            },
            ctx
        );

        ctx.emit(CodeReviewViewEvent::OpenFileWithTarget {
            path: full_path,
            target,
            line_col: line_and_column,
        });
    }

    pub(super) fn editor_for_path(
        &self,
        path: &Path,
        ctx: &AppContext,
    ) -> Option<ViewHandle<LocalCodeEditorView>> {
        match self.state() {
            CodeReviewViewState::Loaded(loaded) => loaded
                .file_states
                .values()
                .filter_map(|file| file.editor_state.as_ref())
                .find_map(|state| {
                    let editor_path = state.editor.as_ref(ctx).file_path();
                    if editor_path == Some(path) {
                        Some(state.editor.clone())
                    } else {
                        None
                    }
                }),
            _ => None,
        }
    }

    pub(super) fn editor_handles(
        &self,
    ) -> Box<dyn Iterator<Item = ViewHandle<LocalCodeEditorView>> + '_> {
        match self.state() {
            CodeReviewViewState::Loaded(loaded) => Box::new(
                loaded
                    .file_states
                    .values()
                    .filter(|file| file.is_expanded)
                    .filter_map(|file| file.editor_state.as_ref())
                    .map(|state| state.editor.clone()),
            ),
            _ => Box::new(std::iter::empty()),
        }
    }
}

/// Returns the line number of the first line in the file affected by the diff.
fn file_line_for_open(file_diff: &FileDiff) -> Option<usize> {
    file_diff.hunks.first().and_then(|hunk| {
        let mut last_context_line_number = None;
        for line in &hunk.lines {
            match line.line_type {
                // If the hunk has additions, open the file at the start of the addition.
                DiffLineType::Add => return line.new_line_number,
                // If the hunk is only a deletion, open the file where the deleted lines would have been,
                // which we know from the previous context lines.
                DiffLineType::Delete => {
                    return last_context_line_number
                        .map(|context_line: usize| context_line.saturating_add(1));
                }
                DiffLineType::Context => {
                    last_context_line_number = line.new_line_number;
                }
                DiffLineType::HunkHeader => {}
            }
        }
        None
    })
}

impl Entity for CodeReviewView {
    type Event = CodeReviewViewEvent;
}

impl View for CodeReviewView {
    fn render(&self, ctx: &AppContext) -> Box<dyn Element> {
        let appearance = Appearance::as_ref(ctx);

        if self.active_repo.is_none() {
            return self.render_no_repo_for_env(ctx, appearance);
        }

        let is_in_split_pane = self
            .focus_handle
            .as_ref()
            .map(|h| h.split_pane_state(ctx).is_in_split_pane())
            .unwrap_or(false);

        let main_content = match self.state() {
            CodeReviewViewState::None => CodeReviewView::render_loading_state(appearance),
            CodeReviewViewState::Loaded(loaded_state) => {
                // For global buffer mode, show loading state until all editors have loaded
                // their buffer content. This prevents a brief flash of empty editors.
                if !self.all_editors_loaded() {
                    CodeReviewView::render_loading_state(appearance)
                } else {
                    self.render_loaded_state(loaded_state, appearance, is_in_split_pane, ctx)
                }
            }
            CodeReviewViewState::Error(err) => self.render_error_state(err, appearance),
            CodeReviewViewState::NoRepoFound => self.render_no_repo_for_env(ctx, appearance),
        };

        let content_with_handler = EventHandler::new(Container::new(main_content).finish())
            .on_left_mouse_down(|ctx, _, _| {
                ctx.dispatch_typed_action(CodeReviewAction::FocusView);
                DispatchEventResult::StopPropagation
            })
            .finish();

        let mut stack = Stack::new()
            .with_child(content_with_handler)
            .with_constrain_absolute_children();

        // Pane-level comment composer overlay, anchored to the header position.
        if let Some(composer) = &self.comment_composer {
            let editor = ChildView::new(composer).finish();
            let styled_composer = Container::new(
                ConstrainedBox::new(editor)
                    .with_max_width(DEFAULT_COMMENT_MAX_WIDTH)
                    .with_max_height(260.)
                    .finish(),
            )
            .with_margin_left(32.)
            .with_margin_right(32.)
            .finish();

            stack.add_positioned_child(
                styled_composer,
                OffsetPositioning::offset_from_save_position_element(
                    self.header_position_id.as_str(),
                    vec2f(0., -40.),
                    PositionedElementOffsetBounds::ParentByPosition,
                    PositionedElementAnchor::BottomRight,
                    ChildAnchor::TopRight,
                ),
            );
        }

        // Header dropdown menu is rendered inline with the header button in CodeReviewHeader

        if self.find_model.as_ref(ctx).is_find_bar_open() {
            stack.add_child(ChildView::new(&self.find_bar).finish());
        }

        let show_modal =
            self.discard_dialog_state.show_discard_confirm_dialog || self.git_dialog.is_some();

        if show_modal {
            let mut dialog_stack = Stack::new()
                .with_child(SavePosition::new(stack.finish(), &self.view_position_id).finish());

            if self.discard_dialog_state.show_discard_confirm_dialog {
                dialog_stack.add_positioned_overlay_child(
                    self.render_discard_confirm_dialog(ctx),
                    OffsetPositioning::offset_from_parent(
                        vec2f(0., 0.),
                        ParentOffsetBounds::WindowByPosition,
                        ParentAnchor::Center,
                        ChildAnchor::Center,
                    ),
                );
            } else if let Some(git_dialog) = &self.git_dialog {
                dialog_stack.add_positioned_overlay_child(
                    ChildView::new(git_dialog).finish(),
                    OffsetPositioning::offset_from_parent(
                        vec2f(0., 0.),
                        ParentOffsetBounds::WindowByPosition,
                        ParentAnchor::Center,
                        ChildAnchor::Center,
                    ),
                );
            }

            dialog_stack.finish()
        } else {
            SavePosition::new(stack.finish(), &self.view_position_id).finish()
        }
    }

    fn ui_name() -> &'static str {
        "CodeReviewView"
    }
}

impl TypedActionView for CodeReviewView {
    type Action = CodeReviewAction;

    fn handle_action(&mut self, action: &CodeReviewAction, ctx: &mut ViewContext<Self>) {
        match action {
            CodeReviewAction::OpenInNewTab {
                path,
                line_and_column,
            } => {
                let Some(repo_path) = self.repo_path() else {
                    return;
                };
                let full_path = repo_path.join(path);
                self.open_code_review_file(full_path, *line_and_column, ctx);
            }
            CodeReviewAction::ToggleFileExpanded(path) => {
                let (file_index, now_expanded, chevron_button) = {
                    let Some(repo) = self.active_repo.as_mut() else {
                        return;
                    };

                    if let CodeReviewViewState::Loaded(state) = &mut repo.state {
                        if let Some(index) = state.file_states.get_index_of(path) {
                            let file = &mut state.file_states[index];
                            file.is_expanded = !file.is_expanded;
                            let now_expanded = file.is_expanded;
                            repo.file_expanded
                                .insert(file.file_diff.file_path.clone(), now_expanded);
                            (index, now_expanded, file.chevron_button.clone())
                        } else {
                            return;
                        }
                    } else {
                        return;
                    }
                };

                // Update the chevron button icon based on expanded state
                chevron_button.update(ctx, |button, ctx| {
                    let icon = if now_expanded {
                        Icon::ChevronDown
                    } else {
                        Icon::ChevronRight
                    };
                    button.set_icon(Some(icon), ctx);
                });

                self.viewported_list_state
                    .invalidate_height_for_index(file_index);
                // If the file gets collapsed and had a sticky header, then we scroll to make the header in view.
                if !now_expanded && self.viewported_list_state.is_scrolled_to_item(file_index) {
                    self.viewported_list_state.scroll_to(file_index);
                }

                if self.find_model.as_ref(ctx).is_find_bar_open()
                    && FeatureFlag::CodeReviewFind.is_enabled()
                {
                    self.find_model.update(ctx, |model, model_ctx| {
                        model.run_search(self.editor_handles(), model_ctx);
                    });
                }

                ctx.notify();
            }
            CodeReviewAction::SetDiffMode(mode) => {
                self.apply_diff_mode(mode.clone(), ctx);
            }
            CodeReviewAction::ToggleFileSidebar => {
                if self.file_sidebar_expanded {
                    self.file_sidebar_expanded = false;
                    // If the sidebar is closed while maximized, update the saved
                    // pre-maximize state so we don't reopen it on minimize.
                    if self.file_sidebar_expanded_before_maximize.is_some() {
                        self.file_sidebar_expanded_before_maximize = Some(false);
                    }
                } else {
                    self.open_file_sidebar(ctx);
                }
                self.update_file_nav_button_tooltip(ctx);
                ctx.notify();
            }
            CodeReviewAction::FileSelected(file_index) => {
                // Early-return when repo/state/file is missing to avoid calling
                // invalidate_height_for_index or scroll_to with an invalid index.
                let was_expanded = {
                    let Some(repo) = self.active_repo.as_mut() else {
                        return;
                    };
                    let CodeReviewViewState::Loaded(state) = &mut repo.state else {
                        return;
                    };
                    let Some((_, file)) = state.file_states.get_index_mut(*file_index) else {
                        return;
                    };
                    let was_expanded = file.is_expanded;
                    file.is_expanded = true;
                    was_expanded
                };

                self.viewported_list_state
                    .invalidate_height_for_index(*file_index);

                if !was_expanded
                    && self.find_model.as_ref(ctx).is_find_bar_open()
                    && FeatureFlag::CodeReviewFind.is_enabled()
                {
                    self.find_model.update(ctx, |model, model_ctx| {
                        model.run_search(self.editor_handles(), model_ctx);
                    });
                }

                ctx.notify();

                self.viewported_list_state.scroll_to(*file_index);
                ctx.notify();
            }
            CodeReviewAction::ToggleMaximize => {
                // Determine if we're minimizing or maximizing
                let is_currently_maximized = self
                    .focus_handle
                    .as_ref()
                    .is_some_and(|h| h.is_maximized(ctx));

                let state_change = if is_currently_maximized {
                    PaneStateChange::Minimized
                } else {
                    PaneStateChange::Maximized
                };

                send_telemetry_from_ctx!(
                    CodeReviewTelemetryEvent::PaneStateChanged { state_change },
                    ctx
                );

                ctx.emit(CodeReviewViewEvent::Pane(PaneEvent::ToggleMaximized));
            }
            CodeReviewAction::SaveAllFiles { paths } => {
                self.save_files(paths, ctx);
            }
            CodeReviewAction::SaveAllUnsavedFiles => {
                let unsaved_files = self.get_unsaved_file_paths(ctx);
                self.save_files(unsaved_files.as_slice(), ctx);
            }
            CodeReviewAction::RefreshGitState => {
                self.load_diffs_for_active_repo(false, ctx);
            }
            CodeReviewAction::UndoRevert => {
                self.maybe_undo_revert(ctx);
            }
            CodeReviewAction::Close => {
                ctx.emit(CodeReviewViewEvent::Pane(PaneEvent::Close));
            }
            CodeReviewAction::OpenHeaderMenu => {
                // Header dropdown: build items and toggle the menu open/closed.
                let items = self.header_menu_items(ctx);
                if items.is_empty() {
                    return;
                }

                if self.header_menu_open {
                    // Close the menu by clearing items.
                    self.header_menu.update(ctx, |menu, ctx| {
                        menu.set_items(Vec::new(), ctx);
                        ctx.notify();
                    });
                    self.header_menu_open = false;
                } else {
                    self.header_menu.update(ctx, move |menu, ctx| {
                        menu.set_items(items, ctx);
                        ctx.notify();
                    });
                    self.header_menu_open = true;
                }
                self.update_header_dropdown_active_state(ctx);
                ctx.notify();
            }
            CodeReviewAction::OpenCommentComposerFromHeader => {
                // Show the review comment composer overlay if it's not already open.
                let existing_comment = self.get_existing_diffset_comment(ctx);
                self.open_review_comment_composer(existing_comment, ctx);
            }
            CodeReviewAction::EmitPaneEvent(event) => {
                ctx.emit(CodeReviewViewEvent::Pane(event.clone()));
            }
            CodeReviewAction::ShowDiscardConfirmDialog(file_path) => {
                self.discard_dialog_state.show_discard_confirm_dialog = true;

                let current_diff_mode = self.diff_state_model.as_ref(ctx).diff_mode();

                if let Some(path) = file_path {
                    // Single file remove
                    self.discard_dialog_state.discard_file_paths = vec![path.clone()];
                    self.discard_dialog_state.operation_type = match current_diff_mode {
                        DiffMode::Head => DiscardOperationType::FileUncommittedChanges,
                        DiffMode::MainBranch => {
                            DiscardOperationType::FileChangesAgainstBranch(None)
                        }
                        DiffMode::OtherBranch(branch) => {
                            DiscardOperationType::FileChangesAgainstBranch(Some(branch))
                        }
                    };
                } else {
                    // All files remove
                    self.discard_dialog_state.operation_type = match current_diff_mode {
                        DiffMode::Head => DiscardOperationType::AllUncommittedChanges,
                        DiffMode::MainBranch => DiscardOperationType::AllChangesAgainstBranch(None),
                        DiffMode::OtherBranch(branch) => {
                            DiscardOperationType::AllChangesAgainstBranch(Some(branch))
                        }
                    };

                    // Collect all file paths from loaded state
                    if let CodeReviewViewState::Loaded(loaded) = self.state() {
                        self.discard_dialog_state.discard_file_paths =
                            loaded.file_states.keys().cloned().collect();

                        // Initialize all files as selected  by default
                        self.discard_dialog_state.selected_files.clear();
                        self.discard_dialog_state.file_checkbox_mouse_states.clear();
                        for file_path in &self.discard_dialog_state.discard_file_paths {
                            self.discard_dialog_state
                                .selected_files
                                .insert(file_path.clone(), true);
                            self.discard_dialog_state
                                .file_checkbox_mouse_states
                                .insert(file_path.clone(), MouseStateHandle::default());
                        }
                    }
                }
                ctx.notify();
            }
            CodeReviewAction::ConfirmDiscardFile => {
                let is_discard_all = matches!(
                    self.discard_dialog_state.operation_type,
                    DiscardOperationType::AllUncommittedChanges
                        | DiscardOperationType::AllChangesAgainstBranch(_)
                );

                if is_discard_all {
                    // Get list of selected files
                    let selected_files: Vec<PathBuf> = self
                        .discard_dialog_state
                        .discard_file_paths
                        .iter()
                        .filter(|path| {
                            *self
                                .discard_dialog_state
                                .selected_files
                                .get(*path)
                                .unwrap_or(&false)
                        })
                        .cloned()
                        .collect();

                    if !selected_files.is_empty() {
                        self.discard_multiple_files(
                            selected_files,
                            self.discard_dialog_state.stash_changes_enabled,
                            ctx,
                        );
                    }
                } else {
                    let file_path = self.discard_dialog_state.discard_file_paths[0].clone();
                    self.discard_file(
                        &file_path,
                        self.discard_dialog_state.stash_changes_enabled,
                        ctx,
                    );
                }
                self.discard_dialog_state.show_discard_confirm_dialog = false;
                self.discard_dialog_state.discard_file_paths.clear();
                self.discard_dialog_state.selected_files.clear();
                self.discard_dialog_state.file_checkbox_mouse_states.clear();
                self.discard_dialog_state.stash_changes_enabled = false;
                ctx.notify();
            }
            CodeReviewAction::CancelDiscardFile => {
                self.discard_dialog_state.show_discard_confirm_dialog = false;
                self.discard_dialog_state.discard_file_paths.clear();
                ctx.notify();
            }
            CodeReviewAction::ToggleStashChanges => {
                self.discard_dialog_state.stash_changes_enabled =
                    !self.discard_dialog_state.stash_changes_enabled;
                ctx.notify();
            }
            CodeReviewAction::ToggleFileSelection(ref file_path) => {
                if let Some(selected) = self.discard_dialog_state.selected_files.get_mut(file_path)
                {
                    *selected = !*selected;
                    ctx.notify();
                }
            }
            CodeReviewAction::CopyFilePath(path) => {
                if let Some(repo_path) = self.repo_path() {
                    let absolute_path = repo_path.join(path);
                    if let Some(path_str) = absolute_path.to_str() {
                        ctx.clipboard()
                            .write(ClipboardContent::plain_text(path_str.to_string()));
                    }
                }
            }
            CodeReviewAction::ShowFindBar => self.show_find_bar(ctx),
            CodeReviewAction::FocusView => {
                ctx.focus_self();
            }
            CodeReviewAction::OpenRepository => {
                if let Some(terminal_view) = self.terminal_view(ctx) {
                    terminal_view.update(ctx, |terminal, ctx| {
                        terminal.handle_action(&TerminalAction::PickRepoToOpen, ctx);
                    });
                }
            }

            CodeReviewAction::OpenCommitDialog => {
                self.open_git_dialog(GitDialogKind::Commit, ctx);
            }
            CodeReviewAction::PublishBranch => {
                self.open_git_dialog(GitDialogKind::Push { publish: true }, ctx);
            }
            CodeReviewAction::OpenPushDialog => {
                self.open_git_dialog(GitDialogKind::Push { publish: false }, ctx);
            }
            CodeReviewAction::OpenCreatePrDialog => {
                self.open_git_dialog(GitDialogKind::CreatePr, ctx);
            }
            CodeReviewAction::ViewPr(url) => {
                ctx.open_url(url);
            }
            CodeReviewAction::ToggleGitOperationsMenu => {
                let items = self.git_operations_menu_items(ctx);
                if items.is_empty() {
                    return;
                }

                if self.git_operations_menu_open {
                    self.git_operations_menu_open = false;
                } else {
                    self.git_operations_menu.update(ctx, move |menu, ctx| {
                        menu.set_items(items, ctx);
                        ctx.notify();
                    });
                    self.git_operations_menu_open = true;
                }
                self.git_operations_chevron.update(ctx, |button, ctx| {
                    button.set_active(self.git_operations_menu_open, ctx);
                });
                ctx.notify();
            }
        }
    }
}

impl BackingView for CodeReviewView {
    type PaneHeaderOverflowMenuAction = CodeReviewAction;
    type CustomAction = ();
    type AssociatedData = ();

    fn handle_pane_header_overflow_menu_action(
        &mut self,
        action: &Self::PaneHeaderOverflowMenuAction,
        ctx: &mut ViewContext<Self>,
    ) {
        self.handle_action(action, ctx);
    }

    fn close(&mut self, ctx: &mut ViewContext<Self>) {
        let unsaved_file_paths = self.get_unsaved_file_paths(ctx);

        if !unsaved_file_paths.is_empty() && ChannelState::channel() != Channel::Integration {
            let file_names = unsaved_file_paths
                .iter()
                .filter_map(|path| {
                    path.file_name()
                        .and_then(|name| name.to_str())
                        .map(|s| s.to_string())
                })
                .collect::<Vec<_>>()
                .join(", ");
            let summary = UnsavedStateSummary::for_editor_tab(
                Some(file_names),
                vec![CodeEditorStatus::new(true)],
                ctx,
            );

            let handle_save_intent = |intent: PendingSaveIntent| {
                let handle = ctx.handle().clone();
                let paths_to_save = unsaved_file_paths.clone();
                move |ctx: &mut AppContext| {
                    if let Some(view) = handle.upgrade(ctx) {
                        view.update(ctx, |view, ctx| match intent {
                            PendingSaveIntent::Save => {
                                view.handle_action(
                                    &CodeReviewAction::SaveAllFiles {
                                        paths: paths_to_save,
                                    },
                                    ctx,
                                );
                                ctx.emit(CodeReviewViewEvent::Pane(PaneEvent::Close));
                            }
                            PendingSaveIntent::Discard => {
                                ctx.emit(CodeReviewViewEvent::Pane(PaneEvent::Close));
                            }
                            PendingSaveIntent::Cancel => {}
                        });
                    }
                }
            };

            let dialog = summary
                .dialog()
                .on_save_changes(handle_save_intent(PendingSaveIntent::Save))
                .on_discard_changes(handle_save_intent(PendingSaveIntent::Discard))
                .on_cancel(handle_save_intent(PendingSaveIntent::Cancel))
                .build();

            if cfg!(all(not(target_family = "wasm"), target_os = "macos")) {
                AppContext::show_native_platform_modal(ctx, dialog);
            } else if cfg!(all(
                not(target_family = "wasm"),
                any(
                    target_os = "linux",
                    target_os = "freebsd",
                    target_os = "windows"
                )
            )) {
                // Find the workspace to show the Zap-native modal
                if let Some(workspace) = ctx
                    .views_of_type::<Workspace>(ctx.window_id())
                    .and_then(|workspaces| workspaces.first().cloned())
                {
                    workspace.update(ctx, |view, ctx| {
                        view.show_native_modal(dialog, ctx);
                    });
                }
            }
        } else {
            ctx.emit(CodeReviewViewEvent::Pane(PaneEvent::Close));
        }
    }

    fn focus_contents(&mut self, ctx: &mut ViewContext<Self>) {
        // TODO: Focus the contents of the view.
        ctx.focus_self();
    }

    fn handle_custom_action(&mut self, _action: &Self::CustomAction, _ctx: &mut ViewContext<Self>) {
    }

    fn render_header_content(
        &self,
        _ctx: &view::HeaderRenderContext<'_>,
        _app: &AppContext,
    ) -> view::HeaderContent {
        view::HeaderContent::simple(crate::t!("code-review-header-reviewing-changes"))
    }

    fn set_focus_handle(&mut self, focus_handle: PaneFocusHandle, ctx: &mut ViewContext<Self>) {
        ctx.subscribe_to_model(
            focus_handle.focus_state_handle(),
            |code_review, _handle, event, ctx| {
                code_review.handle_focus_state_event(event, ctx);
            },
        );
        self.focus_handle = Some(focus_handle);
    }
}

#[derive(Debug)]
struct ShowCommentEditor {
    comment_list_save_position_id: String,
    window_id: WindowId,
}

impl ShowCommentEditorProvider for ShowCommentEditor {
    fn should_show_comment_editor(&self, editor_line_location: RectF, app: &AppContext) -> bool {
        let Some(comment_list_view_position) = app.element_position_by_id_at_last_frame(
            self.window_id,
            &self.comment_list_save_position_id,
        ) else {
            return false;
        };

        comment_list_view_position.contains_point(editor_line_location.upper_right())
            || comment_list_view_position.contains_point(editor_line_location.lower_left())
    }
}

#[path = "scroll_preservation.rs"]
mod scroll_preservation;
use scroll_preservation::RelocatableScrollContext;

#[cfg(feature = "integration_tests")]
#[path = "code_review_view_integration.rs"]
mod code_review_view_integration;

#[cfg(feature = "integration_tests")]
pub use code_review_view_integration::CodeReviewVisibleAnchorForTest;

#[cfg(test)]
#[path = "code_review_view_tests.rs"]
mod tests;
