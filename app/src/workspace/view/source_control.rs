//! VS Code style Source Control view: a commit box with staged and unstaged changes, and a
//! commit graph underneath.

use std::path::{Path, PathBuf};

use pathfinder_color::ColorU;
use warp_core::ui::appearance::Appearance;
use warp_core::ui::Icon;
use warpui::{
    elements::{
        Align, AnchorPair, Border, ChildView, ClippedScrollStateHandle, ClippedScrollable,
        ConstrainedBox, Container, CornerRadius, CrossAxisAlignment, Element, Empty,
        Fill as ElementFill, Flex, Hoverable, MainAxisAlignment, MainAxisSize, MouseStateHandle,
        OffsetPositioning, OffsetType, ParentElement, PositionedElementOffsetBounds,
        PositioningAxis, Radius, Rect, SavePosition, ScrollbarWidth, Shrinkable, Stack, Text,
        XAxisAnchor, YAxisAnchor,
    },
    platform::Cursor,
    text_layout::ClipConfig,
    AppContext, Entity, SingletonEntity, TypedActionView, View, ViewContext, ViewHandle,
};

use crate::editor::{
    EditorOptions, EditorView, Event as EditorEvent, PropagateAndNoOpNavigationKeys, TextOptions,
};
use crate::util::git::run_git_command;

/// A repository's own config can name programs git runs on `status` (`core.fsmonitor`), so
/// read-only calls switch that off: opening an untrusted checkout must not run its code.
async fn run_safe_git(root: &Path, args: &[&str]) -> anyhow::Result<String> {
    // File names reach git as pathspecs: take them literally so a file called `:(glob)*` cannot
    // widen a restore or clean to other files.
    let mut full = vec!["--literal-pathspecs", "-c", "core.fsmonitor=false"];
    full.extend_from_slice(args);
    run_git_command(root, &full).await
}

const ROW_HEIGHT: f32 = 22.;
const TOOLTIP_WIDTH: f32 = 440.;
const PANEL_POSITION_ID: &str = "source-control-panel";
const LANE_WIDTH: f32 = 12.;
const MAX_GRAPH_COMMITS: usize = 100;
const LANE_COLORS: [(u8, u8, u8); 6] = [
    (0x00, 0x78, 0xd4),
    (0xb1, 0x80, 0xd7),
    (0x73, 0xc9, 0x91),
    (0xe2, 0xc0, 0x8d),
    (0xf1, 0x4c, 0x4c),
    (0x4e, 0xc9, 0xb0),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Staged,
    Changes,
}

/// One changed file as reported by `git status --porcelain=v1`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedFile {
    pub path: String,
    pub index: char,
    pub worktree: char,
}

impl ChangedFile {
    fn is_staged(&self) -> bool {
        !matches!(self.index, ' ' | '?' | '!')
    }

    fn is_unstaged(&self) -> bool {
        self.worktree != ' ' || self.index == '?'
    }

    /// Letter shown on the right of a row, as in VS Code (`M`, `A`, `D`, `U`, ...).
    fn letter(&self, group: Group) -> char {
        let code = match group {
            Group::Staged => self.index,
            Group::Changes => {
                if self.index == '?' {
                    return 'U';
                }
                self.worktree
            }
        };
        code
    }
}

/// Parses `git status --porcelain=v1 -z`.
pub fn parse_status(output: &str) -> Vec<ChangedFile> {
    let mut files = Vec::new();
    let mut fields = output.split('\0');
    while let Some(field) = fields.next() {
        let mut chars = field.chars();
        let (Some(index), Some(worktree), Some(' ')) = (chars.next(), chars.next(), chars.next())
        else {
            continue;
        };
        // A rename or copy is followed by one more field holding the original path.
        if matches!(index, 'R' | 'C') || matches!(worktree, 'R' | 'C') {
            fields.next();
        }
        files.push(ChangedFile {
            path: chars.collect(),
            index,
            worktree,
        });
    }
    files
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphCommit {
    pub hash: String,
    pub parents: Vec<String>,
    pub author: String,
    /// Relative time, such as `7 hours ago`.
    pub when: String,
    pub refs: Vec<String>,
    pub subject: String,
    /// Absolute author date, such as `2026-12-15 at 18:26` (numeric so it ignores the locale).
    pub date: String,
    pub body: String,
    pub stat: Option<CommitStat>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommitStat {
    pub files: usize,
    pub insertions: usize,
    pub deletions: usize,
}

/// Arguments that make `git log` print what [`parse_log`] reads.
const LOG_FORMAT_ARGS: [&str; 5] = [
    "--no-ext-diff",
    "--no-textconv",
    "--pretty=format:%x1e%H%x1f%P%x1f%an%x1f%ar%x1f%D%x1f%s%x1f%ad%x1f%b%x1f",
    "--date=format:%Y-%m-%d at %H:%M",
    "--shortstat",
];

/// Reads the number in front of `word` in a `--shortstat` line.
fn stat_number(line: &str, word: &str) -> usize {
    line.split(',')
        .find(|part| part.contains(word))
        .and_then(|part| part.split_whitespace().next())
        .and_then(|number| number.parse().ok())
        .unwrap_or(0)
}

fn parse_stat(text: &str) -> Option<CommitStat> {
    let line = text.lines().find(|line| line.contains("changed"))?;
    Some(CommitStat {
        files: stat_number(line, "file"),
        insertions: stat_number(line, "insertion"),
        deletions: stat_number(line, "deletion"),
    })
}

/// Parses the output of `git log` run with [`LOG_FORMAT_ARGS`].
pub fn parse_log(output: &str) -> Vec<GraphCommit> {
    output
        .split('\x1e')
        .filter_map(|record| {
            let mut fields = record.trim_start_matches('\n').split('\x1f');
            let hash = fields.next()?.to_string();
            if hash.is_empty() {
                return None;
            }
            let parents = fields
                .next()?
                .split_whitespace()
                .map(str::to_string)
                .collect();
            let author = fields.next()?.to_string();
            let when = fields.next()?.to_string();
            let refs = fields
                .next()?
                .split(", ")
                .filter(|name| !name.is_empty())
                .map(str::to_string)
                .collect();
            let subject = fields.next()?.to_string();
            let date = fields.next()?.to_string();
            let body = fields.next()?.trim().to_string();
            let stat = fields.next().and_then(parse_stat);
            Some(GraphCommit {
                hash,
                parents,
                author,
                when,
                refs,
                subject,
                date,
                body,
                stat,
            })
        })
        .collect()
}

/// Parses `git rev-list --left-right --count @{upstream}...HEAD` into (behind, ahead).
pub fn parse_ahead_behind(output: &str) -> Option<(usize, usize)> {
    let mut numbers = output.split_whitespace().map(|n| n.parse::<usize>());
    match (numbers.next(), numbers.next()) {
        (Some(Ok(behind)), Some(Ok(ahead))) => Some((behind, ahead)),
        _ => None,
    }
}

/// Parses `git diff-tree --name-status` lines such as `M\tpath` or `R100\told\tnew`.
pub fn parse_name_status(output: &str) -> Vec<(char, String)> {
    let mut files: Vec<(char, String)> = output
        .lines()
        .filter_map(|line| {
            let mut fields = line.split('\t');
            let status = fields.next()?.chars().next()?;
            let path = fields.last()?.to_string();
            Some((status, path))
        })
        .collect();
    files.sort_by(|a, b| a.1.cmp(&b.1));
    files
}

/// What to draw for one commit row of the graph. Lane `i` has a line above the dot when
/// `above[i]`, and below it when `below[i]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphRow {
    pub lane: usize,
    pub above: Vec<bool>,
    pub below: Vec<bool>,
}

/// Assigns commits (newest first) to lanes, the way `git log --graph` does.
pub fn layout_graph(commits: &[GraphCommit]) -> Vec<GraphRow> {
    // Each lane holds the hash of the commit it is waiting for.
    let mut lanes: Vec<Option<String>> = Vec::new();
    let mut rows = Vec::with_capacity(commits.len());
    for commit in commits {
        let above: Vec<bool> = lanes.iter().map(Option::is_some).collect();
        let lane = match lanes
            .iter()
            .position(|waiting| waiting.as_deref() == Some(commit.hash.as_str()))
        {
            Some(lane) => lane,
            None => match lanes.iter().position(Option::is_none) {
                Some(free) => free,
                None => {
                    lanes.push(None);
                    lanes.len() - 1
                }
            },
        };
        // Other lanes waiting for this same commit end here.
        for waiting in lanes.iter_mut() {
            if waiting.as_deref() == Some(commit.hash.as_str()) {
                *waiting = None;
            }
        }
        let mut parents = commit.parents.iter();
        lanes[lane] = parents.next().cloned();
        for parent in parents {
            if lanes.iter().any(|waiting| waiting.as_ref() == Some(parent)) {
                continue;
            }
            match lanes.iter().position(Option::is_none) {
                Some(free) => lanes[free] = Some(parent.clone()),
                None => lanes.push(Some(parent.clone())),
            }
        }
        while lanes.last().is_some_and(Option::is_none) {
            lanes.pop();
        }
        let below: Vec<bool> = lanes.iter().map(Option::is_some).collect();
        let mut above = above;
        above.resize(above.len().max(lane + 1), false);
        rows.push(GraphRow { lane, above, below });
    }
    rows
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceControlAction {
    Refresh,
    /// Opens the file as a diff against HEAD and loads its history.
    Compare(String),
    /// Opens the selected file as a diff against its content at a past commit.
    CompareWithRevision(String),
    ToggleTimeline,
    HoverCommit {
        hash: String,
        hovered: bool,
    },
    /// Expands or collapses the list of files a graph commit changed.
    ToggleCommit(String),
    /// Opens a file of the expanded commit as a diff against its content in that commit.
    CompareCommitFile {
        hash: String,
        path: String,
    },
    Stage(String),
    Unstage(String),
    StageAll,
    UnstageAll,
    ToggleGroup(Group),
    ToggleGraph,
    Commit,
    /// First click arms the discard, a second click on the same file runs it.
    Discard(String),
    Push,
    Pull,
    ToggleBranchMenu,
    Checkout(String),
}

pub enum SourceControlEvent {
    /// Open the file as a diff against `base` (empty for a file git does not know yet).
    OpenDiff { path: PathBuf, base: String },
}

#[derive(Default)]
struct RowHandles {
    row: MouseStateHandle,
    button: MouseStateHandle,
    discard: MouseStateHandle,
}

#[derive(Default)]
struct GroupHandles {
    header: MouseStateHandle,
    button: MouseStateHandle,
}

pub struct SourceControlView {
    /// Directory of the active tab; git only runs once the user has this view open.
    directory: Option<PathBuf>,
    is_active: bool,
    repo_root: Option<PathBuf>,
    branch: Option<String>,
    files: Vec<ChangedFile>,
    commits: Vec<GraphCommit>,
    graph: Vec<GraphRow>,
    message_editor: ViewHandle<EditorView>,
    branch_editor: ViewHandle<EditorView>,
    staged_open: bool,
    changes_open: bool,
    graph_open: bool,
    /// File whose history is listed in the timeline, relative to the repository root.
    selected: Option<String>,
    timeline: Vec<GraphCommit>,
    timeline_open: bool,
    timeline_rows: Vec<MouseStateHandle>,
    timeline_header: MouseStateHandle,
    timeline_scroll: ClippedScrollStateHandle,
    staged_rows: Vec<RowHandles>,
    change_rows: Vec<RowHandles>,
    staged_group: GroupHandles,
    changes_group: GroupHandles,
    graph_header: MouseStateHandle,
    graph_rows: Vec<MouseStateHandle>,
    /// Commit under the pointer, whose tooltip is showing.
    hovered_commit: Option<String>,
    /// Branches (local and remote) that contain a commit, filled in the first time it is hovered.
    branches_of: std::collections::HashMap<String, Vec<String>>,
    /// Commit whose changed files are listed under its row in the graph.
    expanded: Option<String>,
    expanded_files: Vec<(char, String)>,
    expanded_rows: Vec<MouseStateHandle>,
    commit_button: MouseStateHandle,
    refresh_button: MouseStateHandle,
    push_button: MouseStateHandle,
    pull_button: MouseStateHandle,
    branch_button: MouseStateHandle,
    /// File whose discard waits for a second click.
    confirm_discard: Option<String>,
    /// Commits behind and ahead of the upstream branch, when there is one.
    ahead_behind: Option<(usize, usize)>,
    branch_menu_open: bool,
    local_branches: Vec<String>,
    branch_rows: Vec<MouseStateHandle>,
    changes_scroll: ClippedScrollStateHandle,
    graph_scroll: ClippedScrollStateHandle,
    last_error: Option<String>,
}

impl Entity for SourceControlView {
    type Event = SourceControlEvent;
}

impl SourceControlView {
    pub fn new(ctx: &mut ViewContext<Self>) -> Self {
        let message_editor = ctx.add_typed_action_view(|ctx| {
            let appearance = Appearance::as_ref(ctx);
            let options = EditorOptions {
                text: TextOptions {
                    font_size_override: Some(appearance.ui_font_size()),
                    font_family_override: Some(appearance.ui_font_family()),
                    ..Default::default()
                },
                soft_wrap: true,
                autogrow: true,
                propagate_and_no_op_vertical_navigation_keys:
                    PropagateAndNoOpNavigationKeys::Always,
                single_line: false,
                ..Default::default()
            };
            EditorView::new(options, ctx)
        });
        message_editor.update(ctx, |editor, ctx| {
            editor.set_placeholder_text(crate::t!("source-control-message-placeholder"), ctx);
        });
        ctx.subscribe_to_view(&message_editor, |_, _, event, ctx| {
            if matches!(event, EditorEvent::Edited(_)) {
                ctx.notify();
            }
        });
        let branch_editor = ctx.add_typed_action_view(|ctx| {
            let appearance = Appearance::as_ref(ctx);
            let options = EditorOptions {
                text: TextOptions {
                    font_size_override: Some(appearance.ui_font_size()),
                    font_family_override: Some(appearance.ui_font_family()),
                    ..Default::default()
                },
                single_line: true,
                ..Default::default()
            };
            EditorView::new(options, ctx)
        });
        branch_editor.update(ctx, |editor, ctx| {
            editor.set_placeholder_text(crate::t!("source-control-new-branch-placeholder"), ctx);
        });
        ctx.subscribe_to_view(&branch_editor, |me, editor, event, ctx| match event {
            EditorEvent::Enter => {
                let name = editor.as_ref(ctx).buffer_text(ctx).trim().to_string();
                // A leading dash would be read by git as an option.
                if name.is_empty() || name.starts_with('-') || name.contains(char::is_whitespace) {
                    return;
                }
                editor.update(ctx, |editor, ctx| editor.clear_buffer(ctx));
                me.branch_menu_open = false;
                me.run_and_refresh(vec!["checkout".into(), "-b".into(), name], ctx);
            }
            EditorEvent::Escape => {
                me.branch_menu_open = false;
                ctx.notify();
            }
            _ => {}
        });
        Self {
            directory: None,
            branch_editor,
            is_active: false,
            repo_root: None,
            branch: None,
            files: Vec::new(),
            commits: Vec::new(),
            graph: Vec::new(),
            message_editor,
            staged_open: true,
            changes_open: true,
            graph_open: true,
            selected: None,
            timeline: Vec::new(),
            timeline_open: true,
            timeline_rows: Vec::new(),
            timeline_header: Default::default(),
            timeline_scroll: Default::default(),
            staged_rows: Vec::new(),
            change_rows: Vec::new(),
            staged_group: Default::default(),
            changes_group: Default::default(),
            graph_header: Default::default(),
            graph_rows: Vec::new(),
            hovered_commit: None,
            branches_of: Default::default(),
            expanded: None,
            expanded_files: Vec::new(),
            expanded_rows: Vec::new(),
            commit_button: Default::default(),
            refresh_button: Default::default(),
            push_button: Default::default(),
            pull_button: Default::default(),
            branch_button: Default::default(),
            confirm_discard: None,
            ahead_behind: None,
            branch_menu_open: false,
            local_branches: Vec::new(),
            branch_rows: Vec::new(),
            changes_scroll: Default::default(),
            graph_scroll: Default::default(),
            last_error: None,
        }
    }

    /// Points the view at the directory the active tab works in.
    pub fn set_working_directory(
        &mut self,
        directory: Option<PathBuf>,
        ctx: &mut ViewContext<Self>,
    ) {
        // A file tab has no terminal directory, and the same directory needs no reload. Keep what
        // is shown, otherwise opening a file from Changes blanks and redraws the panel.
        if directory.is_none() || directory == self.directory {
            return;
        }
        self.directory = directory;
        self.clear(ctx);
        if self.is_active {
            self.resolve_repository(ctx);
        }
    }

    /// Called when the user switches to or away from this view.
    pub fn set_active(&mut self, is_active: bool, ctx: &mut ViewContext<Self>) {
        self.is_active = is_active;
        if is_active {
            self.resolve_repository(ctx);
        }
    }

    fn resolve_repository(&mut self, ctx: &mut ViewContext<Self>) {
        let Some(directory) = self.directory.clone() else {
            return;
        };
        ctx.spawn(
            async move {
                let top = run_safe_git(&directory, &["rev-parse", "--show-toplevel"]).await?;
                Ok::<_, anyhow::Error>(PathBuf::from(top.trim()))
            },
            |me, result, ctx| match result {
                Ok(root) => {
                    if me.repo_root.as_deref() != Some(root.as_path()) {
                        me.repo_root = Some(root);
                    }
                    me.refresh(ctx);
                }
                Err(_) => me.clear(ctx),
            },
        );
    }

    fn clear(&mut self, ctx: &mut ViewContext<Self>) {
        self.repo_root = None;
        self.branch = None;
        self.files.clear();
        self.commits.clear();
        self.graph.clear();
        self.staged_rows.clear();
        self.change_rows.clear();
        self.selected = None;
        self.timeline.clear();
        self.timeline_rows.clear();
        ctx.notify();
    }

    /// Opens `path` as a diff against `revision` (`HEAD`, or a commit hash).
    fn compare(&mut self, path: String, revision: String, ctx: &mut ViewContext<Self>) {
        let Some(root) = self.repo_root.clone() else {
            return;
        };
        let spec = format!("{revision}:{path}");
        let full_path = root.join(&path);
        ctx.spawn(
            async move {
                run_safe_git(&root, &["show", &spec])
                    .await
                    .unwrap_or_default()
            },
            move |_, base, ctx| {
                ctx.emit(SourceControlEvent::OpenDiff {
                    path: full_path,
                    base,
                });
            },
        );
    }

    fn load_local_branches(&mut self, ctx: &mut ViewContext<Self>) {
        let Some(root) = self.repo_root.clone() else {
            return;
        };
        ctx.spawn(
            async move {
                run_safe_git(&root, &["branch", "--format=%(refname:short)"])
                    .await
                    .unwrap_or_default()
            },
            |me, output, ctx| {
                me.local_branches = output
                    .lines()
                    .map(str::trim)
                    .filter(|name| !name.is_empty() && !name.starts_with('('))
                    .map(str::to_string)
                    .collect();
                me.branch_rows = me
                    .local_branches
                    .iter()
                    .map(|_| Default::default())
                    .collect();
                ctx.notify();
            },
        );
    }

    /// Lists the branches that contain `hash`, once per commit.
    fn load_branches(&mut self, hash: String, ctx: &mut ViewContext<Self>) {
        let Some(root) = self.repo_root.clone() else {
            return;
        };
        if self.branches_of.contains_key(&hash) {
            return;
        }
        let wanted = hash.clone();
        ctx.spawn(
            async move {
                run_safe_git(
                    &root,
                    &[
                        "branch",
                        "-a",
                        "--contains",
                        &hash,
                        "--format=%(refname:short)",
                    ],
                )
                .await
                .unwrap_or_default()
            },
            move |me, output, ctx| {
                let branches = output
                    .lines()
                    .map(str::trim)
                    .filter(|name| {
                        !name.is_empty()
                            && !name.ends_with("/HEAD")
                            && !name.starts_with("(HEAD")
                            && *name != "origin"
                    })
                    .map(str::to_string)
                    .collect();
                me.branches_of.insert(wanted, branches);
                ctx.notify();
            },
        );
    }

    fn expand_commit(&mut self, hash: String, ctx: &mut ViewContext<Self>) {
        let Some(root) = self.repo_root.clone() else {
            return;
        };
        self.expanded = Some(hash.clone());
        self.expanded_files.clear();
        self.expanded_rows.clear();
        ctx.notify();
        let wanted = hash.clone();
        ctx.spawn(
            async move {
                run_safe_git(
                    &root,
                    &[
                        "diff-tree",
                        "--root",
                        "--no-commit-id",
                        "--name-status",
                        "-r",
                        "-M",
                        &hash,
                    ],
                )
                .await
                .unwrap_or_default()
            },
            move |me, output, ctx| {
                // The user may have expanded another commit while this one loaded.
                if me.expanded.as_deref() != Some(wanted.as_str()) {
                    return;
                }
                me.expanded_files = parse_name_status(&output);
                me.expanded_rows = me
                    .expanded_files
                    .iter()
                    .map(|_| Default::default())
                    .collect();
                ctx.notify();
            },
        );
    }

    fn load_timeline(&mut self, path: String, ctx: &mut ViewContext<Self>) {
        let Some(root) = self.repo_root.clone() else {
            return;
        };
        self.selected = Some(path.clone());
        ctx.spawn(
            async move {
                run_safe_git(
                    &root,
                    &[
                        &["log", "--follow", "-n", "50"][..],
                        &LOG_FORMAT_ARGS[..],
                        &["--", path.as_str()][..],
                    ]
                    .concat(),
                )
                .await
            },
            |me, result, ctx| {
                me.timeline = result.map(|output| parse_log(&output)).unwrap_or_default();
                me.timeline_rows = me.timeline.iter().map(|_| Default::default()).collect();
                ctx.notify();
            },
        );
    }

    /// Re-reads status and history from git.
    pub fn refresh(&mut self, ctx: &mut ViewContext<Self>) {
        let Some(root) = self.repo_root.clone() else {
            return;
        };
        ctx.spawn(
            async move {
                let status =
                    run_safe_git(&root, &["status", "--porcelain=v1", "-z", "-uall"]).await;
                let branch = run_safe_git(&root, &["branch", "--show-current"]).await;
                let limit = MAX_GRAPH_COMMITS.to_string();
                let log = run_safe_git(
                    &root,
                    &[
                        &["log", "--all", "--date-order", "-n"][..],
                        &[limit.as_str()][..],
                        &LOG_FORMAT_ARGS[..],
                    ]
                    .concat(),
                )
                .await;
                let counts = run_safe_git(
                    &root,
                    &["rev-list", "--left-right", "--count", "@{upstream}...HEAD"],
                )
                .await
                .ok();
                (status, branch, log, counts)
            },
            |me, (status, branch, log, counts), ctx| {
                me.last_error = None;
                me.confirm_discard = None;
                me.ahead_behind = counts.as_deref().and_then(parse_ahead_behind);
                match status {
                    Ok(output) => me.files = parse_status(&output),
                    Err(err) => me.last_error = Some(err.to_string()),
                }
                me.branch = branch.ok().map(|name| name.trim().to_string());
                me.commits = log.map(|output| parse_log(&output)).unwrap_or_default();
                me.graph = layout_graph(&me.commits);
                me.graph_rows = me.commits.iter().map(|_| Default::default()).collect();
                me.staged_rows = me
                    .files
                    .iter()
                    .filter(|file| file.is_staged())
                    .map(|_| RowHandles::default())
                    .collect();
                me.change_rows = me
                    .files
                    .iter()
                    .filter(|file| file.is_unstaged())
                    .map(|_| RowHandles::default())
                    .collect();
                ctx.notify();
            },
        );
    }

    /// Runs a git command that changes the repository, then refreshes.
    fn run_and_refresh(&mut self, args: Vec<String>, ctx: &mut ViewContext<Self>) {
        let Some(root) = self.repo_root.clone() else {
            return;
        };
        ctx.spawn(
            async move {
                let args: Vec<&str> = args.iter().map(String::as_str).collect();
                run_safe_git(&root, &args).await
            },
            |me, result, ctx| {
                if let Err(err) = result {
                    me.last_error = Some(err.to_string());
                }
                me.refresh(ctx);
            },
        );
    }

    fn staged(&self) -> Vec<&ChangedFile> {
        self.files.iter().filter(|file| file.is_staged()).collect()
    }

    fn unstaged(&self) -> Vec<&ChangedFile> {
        self.files
            .iter()
            .filter(|file| file.is_unstaged())
            .collect()
    }

    fn letter_color(letter: char) -> ColorU {
        match letter {
            'A' | 'U' | '?' => ColorU::new(0x73, 0xc9, 0x91, 255),
            'D' => ColorU::new(0xc7, 0x4e, 0x39, 255),
            'R' | 'C' => ColorU::new(0x73, 0xc9, 0x91, 255),
            'M' | 'T' => ColorU::new(0xe2, 0xc0, 0x8d, 255),
            _ => ColorU::new(0xcc, 0xcc, 0xcc, 255),
        }
    }

    fn text(content: impl Into<String>, color: ColorU, app: &AppContext) -> Box<dyn Element> {
        let appearance = Appearance::as_ref(app);
        Text::new_inline(
            content.into(),
            appearance.ui_font_family(),
            appearance.ui_font_size(),
        )
        .with_color(color)
        .with_clip(ClipConfig::ellipsis())
        .finish()
    }

    fn small_icon_button(
        icon: Icon,
        action: SourceControlAction,
        mouse_state: MouseStateHandle,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let color = Appearance::as_ref(app).theme().foreground().into_solid();
        Hoverable::new(mouse_state, move |state| {
            let mut container = Container::new(
                ConstrainedBox::new(icon.to_warpui_icon(color.into()).finish())
                    .with_width(14.)
                    .with_height(14.)
                    .finish(),
            )
            .with_uniform_padding(2.)
            .with_corner_radius(CornerRadius::with_all(Radius::Pixels(3.)));
            if state.is_hovered() {
                container = container.with_background(ColorU::new(255, 255, 255, 30));
            }
            container.finish()
        })
        .on_click(move |ctx, _, _| ctx.dispatch_typed_action(action.clone()))
        .with_cursor(Cursor::PointingHand)
        .finish()
    }

    fn render_group_header(
        &self,
        title: String,
        count: usize,
        open: bool,
        group: Group,
        handles: &GroupHandles,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let theme = Appearance::as_ref(app).theme();
        let color = theme.foreground().into_solid();
        let chevron = if open {
            Icon::ChevronDown
        } else {
            Icon::ChevronRight
        };
        let (button_icon, button_action) = match group {
            Group::Staged => (Icon::Minus, SourceControlAction::UnstageAll),
            Group::Changes => (Icon::Plus, SourceControlAction::StageAll),
        };
        let button =
            Self::small_icon_button(button_icon, button_action, handles.button.clone(), app);
        Hoverable::new(handles.header.clone(), move |state| {
            let mut row = Flex::row()
                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .with_main_axis_size(MainAxisSize::Max)
                .with_child(
                    Flex::row()
                        .with_cross_axis_alignment(CrossAxisAlignment::Center)
                        .with_spacing(4.)
                        .with_main_axis_size(MainAxisSize::Min)
                        .with_child(
                            ConstrainedBox::new(chevron.to_warpui_icon(color.into()).finish())
                                .with_width(14.)
                                .with_height(14.)
                                .finish(),
                        )
                        .with_child(Self::text(title.clone(), color, app))
                        .with_child(Self::text(
                            count.to_string(),
                            ColorU::new(0x99, 0x99, 0x99, 255),
                            app,
                        ))
                        .finish(),
                );
            if state.is_hovered() {
                row.add_child(button);
            }
            ConstrainedBox::new(
                Container::new(row.finish())
                    .with_horizontal_padding(6.)
                    .finish(),
            )
            .with_height(ROW_HEIGHT)
            .finish()
        })
        .on_click(move |ctx, _, _| {
            ctx.dispatch_typed_action(SourceControlAction::ToggleGroup(group));
        })
        .with_cursor(Cursor::PointingHand)
        .finish()
    }

    fn render_file_row(
        file: &ChangedFile,
        group: Group,
        handles: &RowHandles,
        confirming: bool,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let theme = Appearance::as_ref(app).theme();
        let name_color = theme.foreground().into_solid();
        let dim = ColorU::new(0x99, 0x99, 0x99, 255);
        let path = Path::new(&file.path);
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| file.path.clone());
        let directory = path
            .parent()
            .map(|dir| dir.to_string_lossy().into_owned())
            .unwrap_or_default();
        let letter = file.letter(group);
        let (button_icon, button_action) = match group {
            Group::Staged => (Icon::Minus, SourceControlAction::Unstage(file.path.clone())),
            Group::Changes => (Icon::Plus, SourceControlAction::Stage(file.path.clone())),
        };
        let button =
            Self::small_icon_button(button_icon, button_action, handles.button.clone(), app);
        let discard = (group == Group::Changes).then(|| {
            let action = SourceControlAction::Discard(file.path.clone());
            if confirming {
                Hoverable::new(handles.discard.clone(), |_| {
                    Container::new(Self::text(
                        "Discard?",
                        ColorU::new(0xf1, 0x4c, 0x4c, 255),
                        app,
                    ))
                    .with_horizontal_padding(2.)
                    .finish()
                })
                .on_click(move |ctx, _, _| ctx.dispatch_typed_action(action.clone()))
                .with_cursor(Cursor::PointingHand)
                .finish()
            } else {
                Self::small_icon_button(Icon::Trash, action, handles.discard.clone(), app)
            }
        });
        let open_action = SourceControlAction::Compare(file.path.clone());
        let file_path = file.path.clone();
        let mut discard = discard;
        Hoverable::new(handles.row.clone(), move |state| {
            let appearance = Appearance::as_ref(app);
            // Same icons as the file explorer.
            let icon = crate::code::icon_from_file_path(&file_path, appearance)
                .unwrap_or_else(|| Icon::File.to_warpui_icon(name_color.into()).finish());
            let mut label = Flex::row()
                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                .with_spacing(6.)
                .with_main_axis_size(MainAxisSize::Min)
                .with_child(
                    ConstrainedBox::new(icon)
                        .with_width(16.)
                        .with_height(16.)
                        .finish(),
                )
                .with_child(Self::text(name.clone(), name_color, app));
            if !directory.is_empty() {
                label.add_child(Self::text(directory.clone(), dim, app));
            }
            let mut right = Flex::row()
                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                .with_spacing(4.)
                .with_main_axis_size(MainAxisSize::Min);
            if state.is_hovered() || confirming {
                if let Some(discard) = discard.take() {
                    right.add_child(discard);
                }
            }
            if state.is_hovered() {
                right.add_child(button);
            }
            right.add_child(Self::text(
                letter.to_string(),
                Self::letter_color(letter),
                app,
            ));
            let row = Flex::row()
                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .with_main_axis_size(MainAxisSize::Max)
                .with_child(Shrinkable::new(1., label.finish()).finish())
                .with_child(right.finish())
                .finish();
            let mut container = Container::new(row).with_horizontal_padding(18.);
            if state.is_hovered() {
                container = container.with_background(ColorU::new(255, 255, 255, 18));
            }
            ConstrainedBox::new(container.finish())
                .with_height(ROW_HEIGHT)
                .finish()
        })
        .on_click(move |ctx, _, _| ctx.dispatch_typed_action(open_action.clone()))
        .with_cursor(Cursor::PointingHand)
        .finish()
    }

    fn render_commit_box(&self, app: &AppContext) -> Box<dyn Element> {
        let appearance = Appearance::as_ref(app);
        let theme = appearance.theme();
        let has_message = !self
            .message_editor
            .as_ref(app)
            .buffer_text(app)
            .trim()
            .is_empty();
        let can_commit = has_message && !self.staged().is_empty();
        let input = Container::new(ChildView::new(&self.message_editor).finish())
            .with_uniform_padding(6.)
            .with_border(Border::all(1.).with_border_color(theme.outline().into_solid()))
            .with_corner_radius(CornerRadius::with_all(Radius::Pixels(2.)))
            .finish();
        let label = Self::text(
            crate::t!("source-control-commit"),
            ColorU::new(255, 255, 255, if can_commit { 255 } else { 140 }),
            app,
        );
        // VS Code's `button.background`, whatever accent the theme has.
        let accent = ColorU::new(0x00, 0x78, 0xd4, 255);
        let button = Hoverable::new(self.commit_button.clone(), move |state| {
            let background = if !can_commit {
                ColorU::new(accent.r, accent.g, accent.b, 90)
            } else if state.is_hovered() {
                ColorU::new(0x02, 0x6e, 0xc1, 255)
            } else {
                accent
            };
            Container::new(Align::new(label).finish())
                .with_vertical_padding(5.)
                .with_background(background)
                .with_corner_radius(CornerRadius::with_all(Radius::Pixels(2.)))
                .finish()
        })
        .on_click(move |ctx, _, _| {
            if can_commit {
                ctx.dispatch_typed_action(SourceControlAction::Commit);
            }
        })
        .with_cursor(if can_commit {
            Cursor::PointingHand
        } else {
            Cursor::Arrow
        })
        .finish();
        Container::new(
            Flex::column()
                .with_spacing(6.)
                .with_child(input)
                .with_child(button)
                .finish(),
        )
        .with_uniform_padding(8.)
        .finish()
    }

    fn render_changes(&self, app: &AppContext) -> Box<dyn Element> {
        let staged = self.staged();
        let unstaged = self.unstaged();
        let mut column = Flex::column()
            .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_child(self.render_commit_box(app));
        if let Some(error) = &self.last_error {
            column.add_child(
                Container::new(Self::text(
                    error.clone(),
                    ColorU::new(0xf1, 0x4c, 0x4c, 255),
                    app,
                ))
                .with_horizontal_padding(8.)
                .finish(),
            );
        }
        if !staged.is_empty() {
            column.add_child(self.render_group_header(
                crate::t!("source-control-staged-changes"),
                staged.len(),
                self.staged_open,
                Group::Staged,
                &self.staged_group,
                app,
            ));
            if self.staged_open {
                for (file, handles) in staged.iter().zip(&self.staged_rows) {
                    column.add_child(Self::render_file_row(
                        file,
                        Group::Staged,
                        handles,
                        false,
                        app,
                    ));
                }
            }
        }
        if !unstaged.is_empty() {
            column.add_child(self.render_group_header(
                crate::t!("source-control-changes"),
                unstaged.len(),
                self.changes_open,
                Group::Changes,
                &self.changes_group,
                app,
            ));
            if self.changes_open {
                for (file, handles) in unstaged.iter().zip(&self.change_rows) {
                    column.add_child(Self::render_file_row(
                        file,
                        Group::Changes,
                        handles,
                        self.confirm_discard.as_deref() == Some(file.path.as_str()),
                        app,
                    ));
                }
            }
        }
        let theme = Appearance::as_ref(app).theme();
        ClippedScrollable::vertical(
            self.changes_scroll.clone(),
            column.finish(),
            ScrollbarWidth::Custom(4.),
            theme.nonactive_ui_detail().into(),
            theme.active_ui_detail().into(),
            ElementFill::None,
        )
        .with_overlayed_scrollbar()
        .finish()
    }

    fn lane_color(lane: usize) -> ColorU {
        let (r, g, b) = LANE_COLORS[lane % LANE_COLORS.len()];
        ColorU::new(r, g, b, 255)
    }

    /// The lane gutter of one commit row: vertical segments plus the commit's dot.
    fn render_lane_gutter(row: &GraphRow) -> Box<dyn Element> {
        let lane_count = row.above.len().max(row.below.len()).max(row.lane + 1);
        let segment = |color: ColorU, height: f32| -> Box<dyn Element> {
            ConstrainedBox::new(Rect::new().with_background_color(color).finish())
                .with_width(2.)
                .with_height(height)
                .finish()
        };
        let spacer = |height: f32| -> Box<dyn Element> {
            ConstrainedBox::new(Empty::new().finish())
                .with_width(2.)
                .with_height(height)
                .finish()
        };
        let mut lanes = Flex::row().with_main_axis_size(MainAxisSize::Min);
        for lane in 0..lane_count {
            let above = row.above.get(lane).copied().unwrap_or(false);
            let below = row.below.get(lane).copied().unwrap_or(false);
            let color = Self::lane_color(lane);
            let cell: Box<dyn Element> = if lane == row.lane {
                let dot = ConstrainedBox::new(
                    Container::new(Empty::new().finish())
                        .with_background(color)
                        .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.)))
                        .finish(),
                )
                .with_width(8.)
                .with_height(8.)
                .finish();
                Flex::column()
                    .with_cross_axis_alignment(CrossAxisAlignment::Center)
                    .with_main_axis_size(MainAxisSize::Min)
                    .with_child(if above {
                        segment(color, 7.)
                    } else {
                        spacer(7.)
                    })
                    .with_child(dot)
                    .with_child(if below {
                        segment(color, 7.)
                    } else {
                        spacer(7.)
                    })
                    .finish()
            } else if above || below {
                Flex::column()
                    .with_cross_axis_alignment(CrossAxisAlignment::Center)
                    .with_child(segment(color, ROW_HEIGHT))
                    .finish()
            } else {
                spacer(ROW_HEIGHT)
            };
            lanes.add_child(
                ConstrainedBox::new(Align::new(cell).finish())
                    .with_width(LANE_WIDTH)
                    .with_height(ROW_HEIGHT)
                    .finish(),
            );
        }
        lanes.finish()
    }

    fn render_ref_badge(name: &str, color: ColorU, app: &AppContext) -> Box<dyn Element> {
        let display = name.trim_start_matches("HEAD -> ").to_string();
        Container::new(Self::text(display, ColorU::new(255, 255, 255, 255), app))
            .with_horizontal_padding(6.)
            .with_background(color)
            .with_corner_radius(CornerRadius::with_all(Radius::Pixels(8.)))
            .finish()
    }

    /// Local branches are blue, remote branches and tags purple, as in VS Code's graph.
    fn ref_color(name: &str) -> ColorU {
        if name.contains('/') || name.starts_with("tag: ") {
            ColorU::new(0xb1, 0x80, 0xd7, 255)
        } else {
            ColorU::new(0x00, 0x78, 0xd4, 255)
        }
    }

    /// Wrapping paragraph for the tooltip.
    fn paragraph(content: String, color: ColorU, app: &AppContext) -> Box<dyn Element> {
        let appearance = Appearance::as_ref(app);
        Text::new(
            content,
            appearance.ui_font_family(),
            appearance.ui_font_size(),
        )
        .with_color(color)
        .finish()
    }

    fn tooltip_separator() -> Box<dyn Element> {
        ConstrainedBox::new(
            Rect::new()
                .with_background_color(ColorU::new(255, 255, 255, 36))
                .finish(),
        )
        .with_height(1.)
        .finish()
    }

    /// Badges laid out in rows, since there is no wrapping row element.
    fn render_badge_rows(names: &[String], app: &AppContext) -> Box<dyn Element> {
        const ROW_BUDGET: usize = 34;
        let mut rows = Flex::column()
            .with_cross_axis_alignment(CrossAxisAlignment::Start)
            .with_spacing(4.);
        let mut row = Flex::row()
            .with_spacing(6.)
            .with_main_axis_size(MainAxisSize::Min);
        let mut used = 0;
        for name in names {
            let width = name.chars().count() + 2;
            if used > 0 && used + width > ROW_BUDGET {
                rows.add_child(row.finish());
                row = Flex::row()
                    .with_spacing(6.)
                    .with_main_axis_size(MainAxisSize::Min);
                used = 0;
            }
            row.add_child(Self::render_ref_badge(name, Self::ref_color(name), app));
            used += width;
        }
        rows.add_child(row.finish());
        rows.finish()
    }

    /// The popup shown while hovering a commit: author, date, message, stats, and the branches
    /// that contain it.
    fn render_commit_tooltip(&self, commit: &GraphCommit, app: &AppContext) -> Box<dyn Element> {
        let text_color = ColorU::new(0xcc, 0xcc, 0xcc, 255);
        let dim = ColorU::new(0x99, 0x99, 0x99, 255);
        let blue = ColorU::new(0x4d, 0xaa, 0xfc, 255);
        let icon = |icon: Icon| -> Box<dyn Element> {
            ConstrainedBox::new(icon.to_warpui_icon(dim.into()).finish())
                .with_width(12.)
                .with_height(12.)
                .finish()
        };
        let mut column = Flex::column()
            .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_spacing(8.)
            .with_child(
                Flex::row()
                    .with_cross_axis_alignment(CrossAxisAlignment::Center)
                    .with_spacing(5.)
                    .with_main_axis_size(MainAxisSize::Min)
                    .with_child(icon(Icon::User))
                    .with_child(Self::text(commit.author.clone(), blue, app))
                    .with_child(icon(Icon::Clock))
                    .with_child(Self::text(
                        format!("{} ({})", commit.when, commit.date),
                        dim,
                        app,
                    ))
                    .finish(),
            )
            .with_child(Self::paragraph(commit.subject.clone(), text_color, app));
        let body: Vec<&str> = commit
            .body
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect();
        if !body.is_empty() {
            let mut lines = Flex::column()
                .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
                .with_spacing(3.);
            for line in body {
                lines.add_child(Self::paragraph(line.to_string(), dim, app));
            }
            column.add_child(lines.finish());
        }
        if let Some(stat) = commit.stat {
            column.add_child(Self::tooltip_separator());
            column.add_child(
                Flex::row()
                    .with_main_axis_size(MainAxisSize::Min)
                    .with_child(Self::text(
                        format!("{} files changed, ", stat.files),
                        dim,
                        app,
                    ))
                    .with_child(Self::text(
                        format!("{} insertions(+), ", stat.insertions),
                        ColorU::new(0x73, 0xc9, 0x91, 255),
                        app,
                    ))
                    .with_child(Self::text(
                        format!("{} deletions(-)", stat.deletions),
                        ColorU::new(0xf1, 0x4c, 0x4c, 255),
                        app,
                    ))
                    .finish(),
            );
        }
        column.add_child(Self::tooltip_separator());
        // Branches that contain the commit; fall back to the refs pointing at it while loading.
        let branches: Vec<String> = match self.branches_of.get(&commit.hash) {
            Some(branches) => branches.clone(),
            None => commit
                .refs
                .iter()
                .map(|name| name.trim_start_matches("HEAD -> ").to_string())
                .collect(),
        };
        let heading = if self.branches_of.contains_key(&commit.hash) {
            crate::t!("source-control-in-branches")
        } else {
            crate::t!("source-control-loading-branches")
        };
        column.add_child(Self::text(heading, dim, app));
        if !branches.is_empty() {
            column.add_child(Self::render_badge_rows(&branches, app));
        }
        column.add_child(Self::text(
            commit.hash.chars().take(7).collect::<String>(),
            blue,
            app,
        ));
        ConstrainedBox::new(
            Container::new(column.finish())
                .with_uniform_padding(12.)
                .with_background(ColorU::new(0x25, 0x25, 0x26, 255))
                .with_border(Border::all(1.).with_border_color(ColorU::new(0x45, 0x45, 0x45, 255)))
                .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.)))
                .finish(),
        )
        .with_width(TOOLTIP_WIDTH)
        .finish()
    }

    fn render_graph_row(
        &self,
        index: usize,
        commit: &GraphCommit,
        row: &GraphRow,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let theme = Appearance::as_ref(app).theme();
        let dim = ColorU::new(0x99, 0x99, 0x99, 255);
        let is_expanded = self.expanded.as_deref() == Some(commit.hash.as_str());
        let mut label = Flex::row()
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_spacing(6.)
            .with_main_axis_size(MainAxisSize::Min)
            .with_child(Self::text(
                commit.subject.clone(),
                theme.foreground().into_solid(),
                app,
            ));
        label.add_child(Self::text(commit.author.clone(), dim, app));
        for name in commit.refs.iter().take(3) {
            label.add_child(Self::render_ref_badge(name, Self::ref_color(name), app));
        }
        let content = ConstrainedBox::new(
            Flex::row()
                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                .with_child(
                    Container::new(Self::render_lane_gutter(row))
                        .with_horizontal_padding(6.)
                        .finish(),
                )
                .with_child(Shrinkable::new(1., label.finish()).finish())
                .finish(),
        )
        .with_height(ROW_HEIGHT)
        .finish();

        let position_id = Self::commit_position_id(&commit.hash);
        let action = SourceControlAction::ToggleCommit(commit.hash.clone());
        let hash = commit.hash.clone();
        let is_hovered_commit = self.hovered_commit.as_deref() == Some(commit.hash.as_str());
        let handle = self.graph_rows.get(index).cloned().unwrap_or_default();
        let mut content = Some(content);
        Hoverable::new(handle, move |state| {
            let mut container =
                Container::new(content.take().unwrap_or_else(|| Empty::new().finish()));
            if is_expanded || is_hovered_commit || state.is_hovered() {
                container = container.with_background(ColorU::new(255, 255, 255, 18));
            }
            SavePosition::new(container.finish(), &position_id).finish()
        })
        .with_hover_in_delay(std::time::Duration::from_millis(300))
        .on_hover(move |hovered, ctx, _, _| {
            ctx.dispatch_typed_action(SourceControlAction::HoverCommit {
                hash: hash.clone(),
                hovered,
            });
        })
        .on_click(move |ctx, _, _| ctx.dispatch_typed_action(action.clone()))
        .with_cursor(Cursor::PointingHand)
        .finish()
    }

    fn commit_position_id(hash: &str) -> String {
        format!("source-control-commit-{hash}")
    }

    /// The files an expanded commit changed, grouped under their folders.
    fn render_commit_files(&self, hash: &str, lane: usize, app: &AppContext) -> Box<dyn Element> {
        let theme = Appearance::as_ref(app).theme();
        let name_color = theme.foreground().into_solid();
        let dim = ColorU::new(0x99, 0x99, 0x99, 255);
        let lane_color = Self::lane_color(lane);
        let mut column = Flex::column().with_cross_axis_alignment(CrossAxisAlignment::Stretch);
        let mut last_directory = String::new();
        for ((status, path), handle) in self.expanded_files.iter().zip(&self.expanded_rows) {
            let file_path = Path::new(path);
            let directory = file_path
                .parent()
                .map(|dir| dir.to_string_lossy().into_owned())
                .unwrap_or_default();
            if directory != last_directory && !directory.is_empty() {
                column.add_child(
                    ConstrainedBox::new(
                        Container::new(
                            Flex::row()
                                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                                .with_spacing(4.)
                                .with_child(
                                    ConstrainedBox::new(
                                        Icon::Folder.to_warpui_icon(dim.into()).finish(),
                                    )
                                    .with_width(14.)
                                    .with_height(14.)
                                    .finish(),
                                )
                                .with_child(Self::text(directory.clone(), name_color, app))
                                .finish(),
                        )
                        .with_padding_left(24.)
                        .finish(),
                    )
                    .with_height(ROW_HEIGHT)
                    .finish(),
                );
            }
            last_directory = directory;
            let name = file_path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| path.clone());
            let status = *status;
            let path_for_icon = path.clone();
            let action = SourceControlAction::CompareCommitFile {
                hash: hash.to_string(),
                path: path.clone(),
            };
            column.add_child(
                Hoverable::new(handle.clone(), move |state| {
                    let appearance = Appearance::as_ref(app);
                    let icon = crate::code::icon_from_file_path(&path_for_icon, appearance)
                        .unwrap_or_else(|| Icon::File.to_warpui_icon(name_color.into()).finish());
                    let row = Flex::row()
                        .with_cross_axis_alignment(CrossAxisAlignment::Center)
                        .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
                        .with_main_axis_size(MainAxisSize::Max)
                        .with_child(
                            Flex::row()
                                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                                .with_spacing(6.)
                                .with_main_axis_size(MainAxisSize::Min)
                                .with_child(
                                    ConstrainedBox::new(icon)
                                        .with_width(16.)
                                        .with_height(16.)
                                        .finish(),
                                )
                                .with_child(Self::text(name.clone(), name_color, app))
                                .finish(),
                        )
                        .with_child(Self::text(
                            status.to_string(),
                            Self::letter_color(status),
                            app,
                        ))
                        .finish();
                    let mut container = Container::new(row)
                        .with_padding_left(40.)
                        .with_padding_right(12.);
                    if state.is_hovered() {
                        container = container.with_background(ColorU::new(255, 255, 255, 18));
                    }
                    ConstrainedBox::new(container.finish())
                        .with_height(ROW_HEIGHT)
                        .finish()
                })
                .on_click(move |ctx, _, _| ctx.dispatch_typed_action(action.clone()))
                .with_cursor(Cursor::PointingHand)
                .finish(),
            );
        }
        // A bar in the commit's lane colour marks the files as belonging to it.
        Container::new(column.finish())
            .with_border(Border::left(2.).with_border_color(lane_color))
            .finish()
    }

    fn render_graph(&self, app: &AppContext) -> Box<dyn Element> {
        let theme = Appearance::as_ref(app).theme();
        let color = theme.foreground().into_solid();
        let chevron = if self.graph_open {
            Icon::ChevronDown
        } else {
            Icon::ChevronRight
        };
        let header = Hoverable::new(self.graph_header.clone(), move |_| {
            ConstrainedBox::new(
                Container::new(
                    Flex::row()
                        .with_cross_axis_alignment(CrossAxisAlignment::Center)
                        .with_spacing(4.)
                        .with_child(
                            ConstrainedBox::new(chevron.to_warpui_icon(color.into()).finish())
                                .with_width(14.)
                                .with_height(14.)
                                .finish(),
                        )
                        .with_child(Self::text(crate::t!("source-control-graph"), color, app))
                        .finish(),
                )
                .with_horizontal_padding(6.)
                .finish(),
            )
            .with_height(ROW_HEIGHT)
            .finish()
        })
        .on_click(|ctx, _, _| ctx.dispatch_typed_action(SourceControlAction::ToggleGraph))
        .with_cursor(Cursor::PointingHand)
        .finish();

        let mut column = Flex::column()
            .with_main_axis_size(MainAxisSize::Max)
            .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_child(header);
        if self.graph_open {
            let mut rows = Flex::column().with_cross_axis_alignment(CrossAxisAlignment::Stretch);
            for (index, (commit, row)) in self.commits.iter().zip(&self.graph).enumerate() {
                rows.add_child(self.render_graph_row(index, commit, row, app));
                if self.expanded.as_deref() == Some(commit.hash.as_str()) {
                    rows.add_child(self.render_commit_files(&commit.hash, row.lane, app));
                }
            }
            column.add_child(
                Shrinkable::new(
                    1.,
                    ClippedScrollable::vertical(
                        self.graph_scroll.clone(),
                        rows.finish(),
                        ScrollbarWidth::Custom(4.),
                        theme.nonactive_ui_detail().into(),
                        theme.active_ui_detail().into(),
                        ElementFill::None,
                    )
                    .with_overlayed_scrollbar()
                    .finish(),
                )
                .finish(),
            );
        }
        column.finish()
    }

    fn render_title(app: &AppContext) -> Box<dyn Element> {
        ConstrainedBox::new(
            Container::new(Self::text(
                crate::t!("source-control-title"),
                ColorU::new(0xcc, 0xcc, 0xcc, 255),
                app,
            ))
            .with_horizontal_padding(12.)
            .finish(),
        )
        .with_height(ROW_HEIGHT + 6.)
        .finish()
    }

    fn render_timeline(&self, app: &AppContext) -> Box<dyn Element> {
        let theme = Appearance::as_ref(app).theme();
        let color = theme.foreground().into_solid();
        let dim = ColorU::new(0x99, 0x99, 0x99, 255);
        let chevron = if self.timeline_open {
            Icon::ChevronDown
        } else {
            Icon::ChevronRight
        };
        let name = self
            .selected
            .as_deref()
            .and_then(|path| Path::new(path).file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let title = format!("{} · {name}", crate::t!("source-control-timeline"));
        let header = Hoverable::new(self.timeline_header.clone(), move |_| {
            ConstrainedBox::new(
                Container::new(
                    Flex::row()
                        .with_cross_axis_alignment(CrossAxisAlignment::Center)
                        .with_spacing(4.)
                        .with_child(
                            ConstrainedBox::new(chevron.to_warpui_icon(color.into()).finish())
                                .with_width(14.)
                                .with_height(14.)
                                .finish(),
                        )
                        .with_child(Self::text(title.clone(), color, app))
                        .finish(),
                )
                .with_horizontal_padding(6.)
                .finish(),
            )
            .with_height(ROW_HEIGHT)
            .finish()
        })
        .on_click(|ctx, _, _| ctx.dispatch_typed_action(SourceControlAction::ToggleTimeline))
        .with_cursor(Cursor::PointingHand)
        .finish();
        let mut column = Flex::column()
            .with_main_axis_size(MainAxisSize::Max)
            .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_child(header);
        if self.timeline_open {
            let mut rows = Flex::column().with_cross_axis_alignment(CrossAxisAlignment::Stretch);
            for (commit, handle) in self.timeline.iter().zip(&self.timeline_rows) {
                let action = SourceControlAction::CompareWithRevision(commit.hash.clone());
                let subject = commit.subject.clone();
                let detail = format!("{} · {}", commit.author, commit.when);
                rows.add_child(
                    Hoverable::new(handle.clone(), move |state| {
                        let mut container = Container::new(
                            Flex::row()
                                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                                .with_spacing(8.)
                                .with_main_axis_size(MainAxisSize::Max)
                                .with_child(
                                    Shrinkable::new(1., Self::text(subject.clone(), color, app))
                                        .finish(),
                                )
                                .with_child(Self::text(detail.clone(), dim, app))
                                .finish(),
                        )
                        .with_horizontal_padding(18.);
                        if state.is_hovered() {
                            container = container.with_background(ColorU::new(255, 255, 255, 18));
                        }
                        ConstrainedBox::new(container.finish())
                            .with_height(ROW_HEIGHT)
                            .finish()
                    })
                    .on_click(move |ctx, _, _| ctx.dispatch_typed_action(action.clone()))
                    .with_cursor(Cursor::PointingHand)
                    .finish(),
                );
            }
            column.add_child(
                Shrinkable::new(
                    1.,
                    ClippedScrollable::vertical(
                        self.timeline_scroll.clone(),
                        rows.finish(),
                        ScrollbarWidth::Custom(4.),
                        theme.nonactive_ui_detail().into(),
                        theme.active_ui_detail().into(),
                        ElementFill::None,
                    )
                    .with_overlayed_scrollbar()
                    .finish(),
                )
                .finish(),
            );
        }
        column.finish()
    }

    fn render_branch_row(&self, app: &AppContext) -> Box<dyn Element> {
        let theme = Appearance::as_ref(app).theme();
        let dim = ColorU::new(0x99, 0x99, 0x99, 255);
        let branch = self.branch.clone().filter(|name| !name.is_empty());
        let title = branch.unwrap_or_else(|| crate::t!("source-control-detached"));
        let foreground = theme.foreground();
        let name = Hoverable::new(self.branch_button.clone(), move |state| {
            let mut container = Container::new(
                Flex::row()
                    .with_cross_axis_alignment(CrossAxisAlignment::Center)
                    .with_spacing(4.)
                    .with_main_axis_size(MainAxisSize::Min)
                    .with_child(
                        ConstrainedBox::new(Icon::GitBranch.to_warpui_icon(foreground).finish())
                            .with_width(14.)
                            .with_height(14.)
                            .finish(),
                    )
                    .with_child(Self::text(title.clone(), foreground.into_solid(), app))
                    .finish(),
            )
            .with_horizontal_padding(2.)
            .with_corner_radius(CornerRadius::with_all(Radius::Pixels(3.)));
            if state.is_hovered() {
                container = container.with_background(ColorU::new(255, 255, 255, 30));
            }
            container.finish()
        })
        .on_click(|ctx, _, _| ctx.dispatch_typed_action(SourceControlAction::ToggleBranchMenu))
        .with_cursor(Cursor::PointingHand)
        .finish();
        let mut actions = Flex::row()
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_spacing(2.)
            .with_main_axis_size(MainAxisSize::Min);
        if let Some((behind, ahead)) = self.ahead_behind {
            actions.add_child(Self::text(
                format!("{behind}\u{2193} {ahead}\u{2191}"),
                dim,
                app,
            ));
            actions.add_child(Self::small_icon_button(
                Icon::ArrowDown,
                SourceControlAction::Pull,
                self.pull_button.clone(),
                app,
            ));
            actions.add_child(Self::small_icon_button(
                Icon::ArrowUp,
                SourceControlAction::Push,
                self.push_button.clone(),
                app,
            ));
        }
        actions.add_child(Self::small_icon_button(
            Icon::Refresh,
            SourceControlAction::Refresh,
            self.refresh_button.clone(),
            app,
        ));
        ConstrainedBox::new(
            Container::new(
                Flex::row()
                    .with_cross_axis_alignment(CrossAxisAlignment::Center)
                    .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
                    .with_main_axis_size(MainAxisSize::Max)
                    .with_child(name)
                    .with_child(actions.finish())
                    .finish(),
            )
            .with_horizontal_padding(8.)
            .finish(),
        )
        .with_height(ROW_HEIGHT + 4.)
        .finish()
    }

    /// Local branches to switch to, shown under the branch row.
    fn render_branch_menu(&self, app: &AppContext) -> Box<dyn Element> {
        let theme = Appearance::as_ref(app).theme();
        let name_color = theme.foreground().into_solid();
        let mut column = Flex::column().with_cross_axis_alignment(CrossAxisAlignment::Stretch);
        column.add_child(
            Container::new(ChildView::new(&self.branch_editor).finish())
                .with_horizontal_padding(22.)
                .with_vertical_padding(2.)
                .finish(),
        );
        for (name, handle) in self.local_branches.iter().zip(&self.branch_rows) {
            let current = self.branch.as_deref() == Some(name.as_str());
            let action = SourceControlAction::Checkout(name.clone());
            let label = name.clone();
            column.add_child(
                Hoverable::new(handle.clone(), move |state| {
                    let mut container = Container::new(Self::text(
                        if current {
                            format!("\u{2713} {label}")
                        } else {
                            label.clone()
                        },
                        name_color,
                        app,
                    ))
                    .with_horizontal_padding(22.);
                    if state.is_hovered() {
                        container = container.with_background(ColorU::new(255, 255, 255, 18));
                    }
                    ConstrainedBox::new(container.finish())
                        .with_height(ROW_HEIGHT)
                        .finish()
                })
                .on_click(move |ctx, _, _| ctx.dispatch_typed_action(action.clone()))
                .with_cursor(Cursor::PointingHand)
                .finish(),
            );
        }
        Container::new(column.finish())
            .with_background(ColorU::new(0x25, 0x25, 0x26, 255))
            .finish()
    }
}

impl View for SourceControlView {
    fn ui_name() -> &'static str {
        "SourceControlView"
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        if self.repo_root.is_none() {
            return Container::new(Self::text(
                crate::t!("source-control-no-repository"),
                ColorU::new(0x99, 0x99, 0x99, 255),
                app,
            ))
            .with_uniform_padding(12.)
            .finish();
        }
        let mut column = Flex::column()
            .with_main_axis_size(MainAxisSize::Max)
            .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_child(Self::render_title(app))
            .with_child(self.render_branch_row(app));
        if self.branch_menu_open {
            column.add_child(self.render_branch_menu(app));
        }
        column.add_child(Shrinkable::new(1., self.render_changes(app)).finish());
        column.add_child(Shrinkable::new(1., self.render_graph(app)).finish());
        if self.selected.is_some() {
            column.add_child(Shrinkable::new(1., self.render_timeline(app)).finish());
        }
        let panel = column.finish();
        let Some(commit) = self
            .hovered_commit
            .as_ref()
            .and_then(|hash| self.commits.iter().find(|commit| &commit.hash == hash))
        else {
            return panel;
        };
        // Drawn here rather than inside the scrolling list so the list cannot clip it or
        // re-trigger hover.
        // Rows can be wider than the visible panel, so x follows the panel edge and only y
        // follows the hovered row.
        let mut stack =
            Stack::new().with_child(SavePosition::new(panel, PANEL_POSITION_ID).finish());
        stack.add_positioned_overlay_child(
            self.render_commit_tooltip(commit, app),
            OffsetPositioning::from_axes(
                PositioningAxis::relative_to_stack_child(
                    PANEL_POSITION_ID,
                    PositionedElementOffsetBounds::WindowByPosition,
                    OffsetType::Pixel(8.),
                    AnchorPair::new(XAxisAnchor::Right, XAxisAnchor::Left),
                ),
                PositioningAxis::relative_to_stack_child(
                    Self::commit_position_id(&commit.hash),
                    PositionedElementOffsetBounds::WindowByPosition,
                    OffsetType::Pixel(0.),
                    AnchorPair::new(YAxisAnchor::Top, YAxisAnchor::Top),
                ),
            ),
        );
        stack.finish()
    }
}

impl TypedActionView for SourceControlView {
    type Action = SourceControlAction;

    fn handle_action(&mut self, action: &SourceControlAction, ctx: &mut ViewContext<Self>) {
        match action {
            SourceControlAction::Refresh => self.refresh(ctx),
            SourceControlAction::Compare(path) => {
                self.compare(path.clone(), "HEAD".into(), ctx);
                self.load_timeline(path.clone(), ctx);
            }
            SourceControlAction::CompareWithRevision(hash) => {
                if let Some(path) = self.selected.clone() {
                    self.compare(path, hash.clone(), ctx);
                }
            }
            SourceControlAction::HoverCommit { hash, hovered } => {
                if *hovered {
                    self.hovered_commit = Some(hash.clone());
                    self.load_branches(hash.clone(), ctx);
                } else if self.hovered_commit.as_deref() == Some(hash.as_str()) {
                    self.hovered_commit = None;
                }
                ctx.notify();
            }
            SourceControlAction::ToggleCommit(hash) => {
                if self.expanded.as_deref() == Some(hash.as_str()) {
                    self.expanded = None;
                    self.expanded_files.clear();
                    ctx.notify();
                } else {
                    self.expand_commit(hash.clone(), ctx);
                }
            }
            SourceControlAction::CompareCommitFile { hash, path } => {
                // Against the commit's parent, so the diff shows what the commit changed.
                self.compare(path.clone(), format!("{hash}^"), ctx);
            }
            SourceControlAction::ToggleTimeline => {
                self.timeline_open = !self.timeline_open;
                ctx.notify();
            }
            SourceControlAction::Stage(path) => {
                self.run_and_refresh(vec!["add".into(), "--".into(), path.clone()], ctx);
            }
            SourceControlAction::Unstage(path) => {
                self.run_and_refresh(
                    vec![
                        "restore".into(),
                        "--staged".into(),
                        "--".into(),
                        path.clone(),
                    ],
                    ctx,
                );
            }
            SourceControlAction::StageAll => {
                self.run_and_refresh(vec!["add".into(), "-A".into()], ctx);
            }
            SourceControlAction::UnstageAll => {
                self.run_and_refresh(vec!["reset".into(), "-q".into()], ctx);
            }
            SourceControlAction::ToggleGroup(Group::Staged) => {
                self.staged_open = !self.staged_open;
                ctx.notify();
            }
            SourceControlAction::ToggleGroup(Group::Changes) => {
                self.changes_open = !self.changes_open;
                ctx.notify();
            }
            SourceControlAction::ToggleGraph => {
                self.graph_open = !self.graph_open;
                ctx.notify();
            }
            SourceControlAction::Discard(path) => {
                if self.confirm_discard.as_deref() != Some(path.as_str()) {
                    self.confirm_discard = Some(path.clone());
                    ctx.notify();
                    return;
                }
                self.confirm_discard = None;
                let untracked = self
                    .files
                    .iter()
                    .any(|file| file.path == *path && file.worktree == '?');
                let args = if untracked {
                    vec!["clean".into(), "-f".into(), "--".into(), path.clone()]
                } else {
                    vec!["restore".into(), "--".into(), path.clone()]
                };
                self.run_and_refresh(args, ctx);
            }
            SourceControlAction::Push => {
                self.run_and_refresh(vec!["push".into()], ctx);
            }
            SourceControlAction::Pull => {
                self.run_and_refresh(vec!["pull".into(), "--ff-only".into()], ctx);
            }
            SourceControlAction::ToggleBranchMenu => {
                self.branch_menu_open = !self.branch_menu_open;
                if self.branch_menu_open {
                    self.load_local_branches(ctx);
                }
                ctx.notify();
            }
            SourceControlAction::Checkout(name) => {
                self.branch_menu_open = false;
                self.run_and_refresh(vec!["checkout".into(), name.clone()], ctx);
            }
            SourceControlAction::Commit => {
                let message = self.message_editor.as_ref(ctx).buffer_text(ctx);
                let message = message.trim().to_string();
                if message.is_empty() {
                    return;
                }
                self.message_editor
                    .update(ctx, |editor, ctx| editor.clear_buffer(ctx));
                self.run_and_refresh(vec!["commit".into(), "-m".into(), message], ctx);
            }
        }
    }
}

#[cfg(test)]
#[path = "source_control_tests.rs"]
mod tests;
