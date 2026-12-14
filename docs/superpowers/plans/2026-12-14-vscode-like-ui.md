# VS Code-like UI Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** STerm looks and behaves like VS Code: one tab strip for terminals and files, activity bar, status bar, breadcrumbs, VS Code colors and fonts.

**Architecture:** Keep tab = `PaneGroup`. Add optional per-surface color tokens to `WarpTheme` and two bundled themes (Dark Modern, Light Modern). Re-route file opening to `NewTab` with open-or-focus across all tabs and a single preview tab. Add two new workspace views (activity bar, status bar) and a breadcrumbs row inside file tabs.

**Tech Stack:** Rust, WarpUI (`warpui`, `warp_core::ui::theme`), Diesel (session restore, unchanged), `cargo nextest`.

**Spec:** `docs/superpowers/specs/2026-12-14-vscode-like-ui-design.md`

## Global Constraints

- Icon files: keep the current icon set. No codicon.
- Fonts: reference system fonts by name only; never bundle Consolas, Segoe UI, SF or Menlo. A font the user chose in Settings is never overwritten.
- Sizes (px): activity bar 48, tab bar 35, status bar 22, breadcrumbs 22, sidebar default 300, UI font 13, editor and terminal font 14.
- Out of scope: minimap, multi-column editor groups, title bar and menu bar redraw, `pane_group` architecture, session-restore format.
- Keep every feature in the "keep" list (`AGENTS.md`, `docs/superpowers/specs/`).
- New UI strings go into `app/i18n/{en,zh-CN,ja}/warp.ftl` (use `t!`/`fl!`; keys are checked at compile time).
- Repo rules: run `codegraph sync` then `codegraph impact <symbol>` before editing a symbol; one small compiling commit per step; no AI attribution lines in commits; do not push; `-j 4`; unused parameters are deleted, not `_`-prefixed; no `_` wildcard in `match`.
- Regression gate after each phase: `.agents/skills/sterm-safe-change/run-tests.sh <dir>` and `comm -13` against `docs/superpowers/baselines/2026-12-08-*.failed` must print nothing.

## Review Focus

- Restore after quit: a preview tab, a file tab with unsaved changes, and a Markdown file tab must reopen without duplicate tabs or a lost terminal.
- Same file opened from the file tree, from a terminal link and from code review lands on one tab.
- Two files with the same name in different folders get distinguishable tab titles.
- Closing the last tab, closing a preview tab, and closing a dirty tab (confirmation) behave as before.
- A user theme `.yaml` without the new tokens renders exactly as before.
- A machine without Consolas, Menlo or Droid Sans Mono falls back without crashing or a blank font.

---

## Phase 1: Colors and fonts

### Task 1: Per-surface color tokens in `WarpTheme`

**Files:**
- Modify: `crates/warp_core/src/ui/theme/mod.rs` (struct `WarpTheme`, `WarpTheme::new`)
- Modify: `crates/warp_core/src/ui/theme/color.rs` (accessors next to `surface_1/2/3`)
- Test: `crates/warp_core/src/ui/theme/theme_tests.rs`

**Interfaces:**
- Produces: `pub struct SurfaceColors { pub activity_bar: Option<ColorU>, pub side_bar: Option<ColorU>, pub tab_bar: Option<ColorU>, pub tab_active: Option<ColorU>, pub tab_inactive: Option<ColorU>, pub editor: Option<ColorU>, pub status_bar: Option<ColorU>, pub status_bar_foreground: Option<ColorU>, pub border: Option<ColorU>, pub focus_border: Option<ColorU>, pub badge: Option<ColorU> }` with `#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]` and every field `#[serde(default, with = "hex_color_opt")]` (add `hex_color_opt` beside the existing `hex_color`).
- Produces: `WarpTheme` field `#[serde(default)] surfaces: SurfaceColors` and `pub fn surfaces(&self) -> &SurfaceColors`.
- Produces on the theme accessor type in `color.rs` (the one with `surface_1()`): `activity_bar() -> Fill`, `side_bar() -> Fill`, `tab_bar() -> Fill`, `tab_active() -> Fill`, `tab_inactive() -> Fill`, `editor_background() -> Fill`, `status_bar() -> Fill`, `status_bar_foreground() -> ColorU`, `border() -> ColorU`, `focus_border() -> ColorU`. Each returns the token when set, otherwise today's derived value (`surface_1()` for side bar, `surface_2()` for tab bar and activity bar, `background()` for editor, `accent()` for focus border, existing outline color for border).

- [ ] **Step 1: Write failing tests** in `theme_tests.rs`: (a) a yaml without `surfaces` deserializes and `activity_bar()` equals `surface_2()`; (b) a yaml with `surfaces: { activity_bar: '#333333' }` returns `ColorU::new(0x33,0x33,0x33,0xff)` from `activity_bar()` and leaves `side_bar()` equal to `surface_1()`.
- [ ] **Step 2: Run** `cargo nextest run -j 4 -p warp_core theme` — expect FAIL (no `surfaces`).
- [ ] **Step 3: Implement** the struct, field, accessors above.
- [ ] **Step 4: Run** the same command — expect PASS; also `cargo check -j 4 --workspace --all-targets --exclude command-signatures-v2 --message-format short`.
- [ ] **Step 5: Commit** `feat: optional per-surface color tokens in WarpTheme`.

### Task 2: Dark Modern and Light Modern themes

**Files:**
- Create: `themes/dark_modern.yaml`, `themes/light_modern.yaml` (same format as `themes/one_dark.yaml`, plus `surfaces:`)
- Modify: `app/src/themes/theme.rs` (`ThemeKind`: add `DarkModern`, `LightModern`; make `DarkModern` the `#[default]`, remove `#[default]` from `Dark`), `app/src/themes/default_themes.rs` (constructors), and the places `ThemeKind` is matched (compile errors list them)
- Test: `app/src/themes/theme_test.rs`

**Interfaces:**
- Consumes: Task 1 `SurfaceColors`.
- Produces: `ThemeKind::DarkModern`, `ThemeKind::LightModern`; `ThemeKind::default() == ThemeKind::DarkModern`.

Values come from the official VS Code "Dark Modern" / "Light Modern" themes (MIT, `microsoft/vscode` `extensions/theme-defaults/themes/dark_modern.json`, `light_modern.json`). The implementer reads those two files and copies: editor background, side bar, activity bar, tab colors, status bar, border, focus border, foreground, and the terminal ANSI palette (`terminal.ansi*`). Do not guess hex values.

- [ ] **Step 1: Write failing test**: `ThemeKind::default()` is `DarkModern`; building `DarkModern` yields `surfaces().activity_bar == Some(<value from dark_modern.json activityBar.background>)`.
- [ ] **Step 2: Run** `cargo nextest run -j 4 -p warp themes` — FAIL.
- [ ] **Step 3: Implement** the two themes and enum variants; add the display names to the theme chooser the way existing kinds are listed.
- [ ] **Step 4: Run** tests + workspace check — PASS. Users with an explicit saved theme keep it (the saved value deserializes to its own variant).
- [ ] **Step 5: Commit** `feat: add Dark Modern and Light Modern themes, Dark Modern default`.

### Task 3: Use the tokens in the existing surfaces

**Files:**
- Modify: `app/src/tab.rs` (tab backgrounds: `TabStyles::default`, active/inactive), `app/src/workspace/view/left_panel.rs` (panel background), `app/src/workspace/view.rs` (`render`, `render_tab_bar`), `app/src/terminal/view.rs` terminal background if it does not already use `background()`.

**Interfaces:** Consumes Task 1 accessors.

- [ ] **Step 1:** `codegraph impact` for `TabStyles` and `LeftPanelView`; list kept features touched.
- [ ] **Step 2:** Replace derived colors with `theme.tab_bar()`, `tab_active()`, `tab_inactive()`, `side_bar()`, `border()`, `focus_border()`. A 1 px `border()` line between activity bar, sidebar, and editor area, and under the tab bar.
- [ ] **Step 3:** Run workspace check and unit tests (`cargo nextest run -j 4 -p warp`); with a theme lacking tokens, snapshot-free tests must be unchanged.
- [ ] **Step 4:** Run the app with `DISPLAY=:0 target/debug/sterm`, screenshot, compare to VS Code Dark Modern at the same window size; fix mismatches.
- [ ] **Step 5: Commit** `feat: apply per-surface theme tokens to tab bar and sidebar`.

### Task 4: VS Code default fonts

**Files:**
- Modify: `app/src/settings/font.rs` (defaults of `MonospaceFontName`, `MonospaceFontSize`, `UiFontName`, `UiFontSize`), `app/src/appearance.rs` (`load_default_monospace_font_family`, `load_default_ui_font_family`)
- Create: `app/src/appearance/font_stack.rs` with `pub fn monospace_candidates(os: Os) -> &'static [&'static str]` and `pub fn ui_candidates(os: Os) -> &'static [&'static str]` (`Os` = `Mac | Windows | Linux`)
- Test: `app/src/appearance/font_stack_tests.rs`

**Interfaces:**
- Produces: `monospace_candidates(Os::Mac) == ["Menlo", "Monaco", "Courier New", "monospace"]`, `Windows == ["Consolas", "Courier New", "monospace"]`, `Linux == ["Droid Sans Mono", "monospace"]`; `ui_candidates(Os::Mac) == ["-apple-system", "SF Pro Text", "Helvetica Neue"]`, `Windows == ["Segoe UI"]`, `Linux == ["system-ui", "Ubuntu", "Droid Sans", "sans-serif"]`.
- Default sizes: monospace 14, UI 13.

- [ ] **Step 1: Write failing tests** for the candidate lists above and for a pure `pick_first_available(candidates, is_installed) -> Option<&str>` returning the first installed name.
- [ ] **Step 2:** Run `cargo nextest run -j 4 -p warp font_stack` — FAIL.
- [ ] **Step 3: Implement.** In the two `load_default_*` functions, try `pick_first_available` against system fonts via `get_or_load_font_family`; fall back to the bundled Hack and Roboto exactly as today. Only apply when the saved setting is still the default value (the setting types already distinguish default from user-set; keep that distinction).
- [ ] **Step 4:** Run tests, workspace check, and launch the app on Linux; screenshot the terminal and file tab.
- [ ] **Step 5: Commit** `feat: VS Code default font stacks with bundled fallback`.

- [ ] **Phase 1 gate:** run the regression script, compare with baselines, commit nothing if clean.

---

## Phase 2: Unified tab bar

### Task 5: Files open as tabs by default, open-or-focus across all tabs

**Files:**
- Modify: `app/src/workspace/view.rs` (`open_code` at ~4009, `open_file_notebook` at ~3925, `open_file_with_target` at ~3100), `app/src/settings/editor.rs` or wherever the default `EditorLayout` is chosen (found by `grep -rn "EditorLayout::SplitPane" app/src`), `app/src/code/manager.rs` (`CodeManager::get_locator_for_location_in_tab`)
- Test: `app/src/workspace/view_test.rs` (or a new `workspace/open_file_tests.rs` with `#[path]`)

**Interfaces:**
- Produces: `fn find_open_file_tab(&self, location: &BufferLocation, ctx: &AppContext) -> Option<(usize, PaneId)>` on `Workspace`, scanning every tab's pane group using `CodeManager::get_locator_for_location_in_tab(pane_group.id(), location)`; plus the same for Markdown `FilePane` paths.
- Changes: default layout for opens from the file tree, terminal links and code review is `EditorLayout::NewTab`.

- [ ] **Step 1: Write failing test**: open `a.rs` twice from different active tabs; `tab_count()` grows by 1 and `active_tab_index` is the existing tab on the second call.
- [ ] **Step 2:** Run it — FAIL.
- [ ] **Step 3:** In `open_code`, before building a pane, call `find_open_file_tab`; on hit, `activate_tab(idx)`, focus the pane, jump to `line_col`, return. Change the default `EditorLayout`. Keep `SplitPane` selectable in Settings.
- [ ] **Step 4:** Run `cargo nextest run -j 4 -p warp workspace` — PASS.
- [ ] **Step 5: Commit** `feat: open files as tabs and focus an existing tab for the same file`.

### Task 6: One preview tab

**Files:**
- Modify: `app/src/workspace/view.rs` (`open_code`, `add_tab_from_existing_pane` callers), `app/src/code/view.rs` (`new_preview`, `open_in_preview_or_promote`), `app/src/code/file_tree/view.rs` (single click calls open with `preview: true`, double click `false`), `app/src/tab.rs` (italic title when the tab's code pane `is_preview`)
- Test: workspace tests

**Interfaces:**
- Produces: `fn preview_tab_index(&self, ctx: &AppContext) -> Option<usize>` on `Workspace`.
- Behavior: opening with `preview: true` replaces the content of the existing preview tab (reuse `open_in_preview_or_promote_and_jump`) instead of adding a tab; editing the buffer, saving, or opening with `preview: false` promotes it (clears the flag). Never more than one preview tab per window.

- [ ] **Step 1: Write failing tests**: two preview opens → one tab; a preview open then edit → promoted, next preview open adds a second tab.
- [ ] **Step 2:** Run — FAIL.
- [ ] **Step 3:** Implement as above.
- [ ] **Step 4:** Run tests — PASS.
- [ ] **Step 5: Commit** `feat: single preview tab replaced by the next single-click open`.

### Task 7: Hide the inner file-tab bar for single-file tabs

**Files:**
- Modify: `app/src/code/view.rs` (render of the inner tab bar), settings read of `prefer_tabbed_editor_view`
- Test: `app/src/code/view_tests.rs` if present, otherwise a unit test on a pure `fn show_inner_tab_bar(open_files: usize, prefer_tabbed: bool) -> bool`

- [ ] **Step 1: Write failing test** for `show_inner_tab_bar`: `(1,false)=false`, `(2,false)=false`, `(1,true)=true`, `(3,true)=true`. When `prefer_tabbed_editor_view` is off, a tab holds one file, so the inner bar never shows.
- [ ] **Step 2:** Run — FAIL.
- [ ] **Step 3:** Implement `show_inner_tab_bar` and use it in the render. Spec call: when the setting is on, keep the old grouped behavior.
- [ ] **Step 4:** Run — PASS.
- [ ] **Step 5: Commit** `feat: hide inner file tab bar unless tabbed editor grouping is on`.

### Task 8: Tab look and behavior

**Files:**
- Modify: `app/src/tab.rs` (`render_tab_content`, `render_close_tab_button`, `render_indicator`, `TabStyles`), `app/src/workspace/view.rs` (`render_tab_bar`, `+` button)
- Create: `fn tab_titles(tabs: &[(String, PathBuf)]) -> Vec<String>` in `app/src/tab.rs` for disambiguation
- Test: `app/src/tab_tests.rs` (add `#[path]` module if absent)

**Interfaces:** `tab_titles` returns file names; when two share a name, append the parent folder: `lib.rs — app/src`, `lib.rs — crates/foo/src`.

- [ ] **Step 1: Write failing test** for `tab_titles` (unique names unchanged; duplicates get parent folder suffix).
- [ ] **Step 2:** Run — FAIL.
- [ ] **Step 3:** Implement titles; set tab height 35 px, 1 px right border, active tab top accent line (`focus_border()`), unsaved dot replacing the close button (existing indicator logic), close button on hover, terminal icon vs file icon from the existing icon set, `+` button for a new terminal.
- [ ] **Step 4:** Run tests, workspace check, screenshot compare with VS Code.
- [ ] **Step 5: Commit** `feat: VS Code style tab strip (titles, dirty dot, sizes)`.

- [ ] **Phase 2 gate:** regression script; manually verify the Review Focus items (restore, same file from three entry points, duplicate names, close behaviors).

---

## Phase 3: Activity bar, status bar, breadcrumbs

### Task 9: Activity bar

**Files:**
- Create: `app/src/workspace/view/activity_bar.rs` (`ActivityBarView`)
- Modify: `app/src/workspace/view.rs` (layout: left of `render_panels`; field `activity_bar: ViewHandle<ActivityBarView>`), `app/src/workspace/view/left_panel.rs` (remove the toolbelt button row), `app/src/workspace/tab_settings.rs` (setting `show_activity_bar`, default true), i18n tooltips
- Test: `app/src/workspace/view/activity_bar_tests.rs`

**Interfaces:**
- Produces: `pub enum ActivityBarAction { ProjectExplorer, GlobalSearch, CodeReview }`; `pub enum ActivityBarEvent { Dispatch(ActivityBarAction) }`; `pub fn next_left_panel_state(current: Option<ToolPanelView>, clicked: ToolPanelView) -> Option<ToolPanelView>` returning `None` when `clicked == current` (collapse) and `Some(clicked)` otherwise.
- Consumes: `LeftPanelAction`, `ToolPanelView` (left_panel.rs), `WorkspaceAction::ToggleLeftPanel`, code review toggle action in `right_panel.rs`.

- [ ] **Step 1: Write failing tests** for `next_left_panel_state` (all four combinations).
- [ ] **Step 2:** Run — FAIL.
- [ ] **Step 3:** Implement the view: 48 px column, three icon buttons (existing icons), active bar 2 px accent on the left edge, tooltips with keybinding hint via `toolbelt_tooltip_keybinding`. Wire clicks to the existing actions so the `workspace:left_panel_*` bindings keep working.
- [ ] **Step 4:** Run tests, check, screenshot compare.
- [ ] **Step 5: Commit** `feat: activity bar with explorer, search and code review`.

### Task 10: Status bar

**Files:**
- Create: `app/src/workspace/view/status_bar.rs` (`StatusBarView`), `status_bar_tests.rs`
- Modify: `app/src/workspace/view.rs` (bottom of the outer column in `render`), i18n

**Interfaces:**
- Produces: `pub struct StatusBarItems { pub left: Vec<StatusItem>, pub right: Vec<StatusItem> }`, `pub struct StatusItem { pub text: String, pub tooltip: Option<String> }`, and a pure `pub fn build_items(ctx: StatusContext) -> StatusBarItems` where `StatusContext { git_branch: Option<String>, git_changes: Option<usize>, cursor: Option<(usize, usize)>, encoding: Option<String>, eol: Option<Eol>, language: Option<String>, is_terminal: bool }`.
- Rule: terminal tabs show only branch and changes; file tabs add `Ln X, Col Y`, encoding, `LF`/`CRLF`, language. Missing data hides that item.

- [ ] **Step 1: Write failing tests** for `build_items` (terminal tab, file tab, missing data).
- [ ] **Step 2:** Run — FAIL.
- [ ] **Step 3:** Implement the view at 22 px with `status_bar()` background and `status_bar_foreground()` text; fill `StatusContext` from the existing context-chip git data and from the active `CodeView`.
- [ ] **Step 4:** Run tests, check, screenshot compare.
- [ ] **Step 5: Commit** `feat: status bar`.

### Task 11: Breadcrumbs

**Files:**
- Create: `app/src/code/breadcrumbs.rs`, `breadcrumbs_tests.rs`
- Modify: `app/src/code/view.rs` (row above the editor), `app/src/pane_group/pane/file_pane.rs` for Markdown tabs if it has its own header

**Interfaces:**
- Produces: `pub fn breadcrumb_segments(path: &Path, root: Option<&Path>) -> Vec<String>`: segments of `path` relative to `root` (the project root) when it is inside it, otherwise the last three components.

- [ ] **Step 1: Write failing tests**: `("/p/app/src/lib.rs", Some("/p"))` → `["app","src","lib.rs"]`; no root → last three components.
- [ ] **Step 2:** Run — FAIL.
- [ ] **Step 3:** Implement row (22 px, `›` separators, last segment emphasized); clicking a folder segment reveals it in the file tree.
- [ ] **Step 4:** Run, check, screenshot.
- [ ] **Step 5: Commit** `feat: breadcrumbs above file tabs`.

### Task 12: Pixel pass and final verification

- [ ] **Step 1:** Run the app at 1280x800, capture Dark Modern screenshots (terminal tab, file tab, Markdown tab, explorer open and collapsed). Compare with VS Code at the same size; list differences, fix in separate small commits (spacing, borders, hover states).
- [ ] **Step 2:** Add zh-CN and ja strings for every new key; `cargo check` proves keys exist.
- [ ] **Step 3:** Build `--release`, measure idle RSS with 1 window and compare with 285 MB; report numbers, do not claim lighter without them.
- [ ] **Step 4:** Full regression run, `comm -13` against baselines prints nothing.
- [ ] **Step 5:** Update `AGENTS.md` (new files, code map lines for activity bar and status bar) and the memory `sterm-lighten-scope.md`. Commit `docs: note VS Code-like UI`.

## Self-review

- Spec coverage: tab bar (T5-8), activity bar (T9), status bar (T10), breadcrumbs (T11), colors (T1-3), fonts (T4), sizes (T3, T8-11), Light and Dark Modern (T2), keep icons (Global Constraints), restore (Review Focus, Phase 2 gate).
- Open for the implementer by design (spec "left to builder"): the lookup of open file tabs, how `CodeView` hides the inner tab bar, layout placement of the activity bar, token names in the theme yaml.
- Type names are consistent across tasks: `SurfaceColors`, `ThemeKind::DarkModern`, `find_open_file_tab`, `preview_tab_index`, `tab_titles`, `next_left_panel_state`, `StatusContext`, `breadcrumb_segments`.
