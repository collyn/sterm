# AGENTS.md

> Navigation notes for AI agents working in this repository: architecture, crate map, `app/` modules and the engineering rules to follow before changing code.
>
> STerm is a trimmed fork of Warp. Removed (no longer in the tree): built-in AI chat/agent, input classifier, Warp Drive, Workflows, env var collections, cloud notebooks, Voltron, Vim mode, shared sessions, tab/launch configs, MCP, onboarding, welcome tips, changelog, voice, `genai`, `computer_use`, CLI SDK. Their database tables are dropped by migration `2026-12-14-000000_drop_ai_cloud_ssh_tables`. The resource center is only the keyboard shortcuts panel.
>
> **Giao diện kiểu VS Code (Dark Modern mặc định):** màu theo bề mặt trong `SurfaceColors` (`crates/warp_core/src/ui/theme/mod.rs`, accessor ở `theme/color.rs`); theme `dark_modern`/`light_modern` ở `app/src/themes/default_themes.rs`; font mặc định theo nền tảng ở `app/src/settings/font_stack.rs`; tab ngang mặc định, mỗi file là một tab (`open_code`, `preview_tab_index`, `tab_titles` trong `app/src/tab.rs`); activity bar `app/src/workspace/view/activity_bar.rs`, status bar `.../status_bar.rs`, breadcrumb `app/src/code/breadcrumbs.rs`. Spec/plan: `docs/superpowers/specs|plans/2026-12-14-vscode-like-ui*`.

---

## 1. Overview

A Rust terminal and lightweight code editor built on an in-house UI framework (WarpUI). The layout follows VS Code: file tree, file tabs, code editor and a terminal panel.

| Directory | Purpose |
|---|---|
| `app/` | Main crate (`warp`, binary `sterm`): views, wiring, persistence, platform glue |
| `crates/` | Library crates |
| `command-signatures-v2/`, `crates/command-signatures-v2` | Command signature data for completions |
| `script/` | Bootstrap, build, bundle and presubmit scripts |
| `resources/` | Linux packaging files |
| `vendor/cosmic-text` | Patched text shaping (OpenType features) |
| `website/` | Project website |
| `docs/superpowers/` | Specs, plans and test baselines |

Cargo workspace with `resolver = "2"`. `default-members` is a subset; `serve-wasm` and `integration` are not in it. `Cargo.lock` is not tracked.

Licenses: `crates/warpui` and `crates/warpui_core` are MIT, everything else AGPL-3.0-only.

---

## 2. Layers

```
app/                        views, wiring, platform glue
  ↑
feature crates              warp_completer, languages, repo_metadata, remote_server, ai
  ↑
framework crates            warpui, warpui_core, warpui_extras, editor, ui_components, sum_tree, syntax_tree
  ↑
infrastructure crates       warp_core, warp_util, command, http_client, websocket, ipc, persistence, virtual_fs, watcher
```

Do not add dependencies that point upwards.

- **Entity-Handle:** `App` owns all views and models; views refer to each other through `ViewHandle<T>`.
- **Element / Action:** declarative element tree plus actions.
- **Platforms:** macOS, Windows, Linux and WASM, separated with `#[cfg(...)]`. Only Linux is built and tested in this fork.
- **Feature flags:** prefer runtime flags (`crates/warp_core/src/features.rs`) over `#[cfg]`.

---

## 3. Crates

| Group | Crates |
|---|---|
| UI | `warpui_core`, `warpui`, `warpui_extras`, `ui_components` |
| Editor and text | `editor` (package `warp_editor`), `sum_tree`, `syntax_tree` (Tree-sitter), `markdown_parser`, `languages`, `string-offset` |
| Terminal | `warp_terminal` (PTY, ANSI/VT, grid), `warp_completer` (also built with `--features v2`), `command-signatures-v2` |
| Files | `repo_metadata` (file tree, ignore rules, watching), `warp_files`, `watcher`, `virtual_fs` (package `virtual-fs`), `warp_ripgrep`, `fuzzy_match` |
| Network and IPC | `http_client`, `http_server`, `websocket`, `ipc`, `remote_server` (SSH remote), `serve-wasm` |
| Storage and settings | `persistence` (Diesel + SQLite), `settings`, `settings_value`, `settings_value_derive`, `asset_cache`, `asset_macro`, `managed_secrets` |
| Platform | `command` (process spawning), `app-installation-detection`, `isolation_platform`, `prevent_sleep`, `warp_js` |
| Shared | `warp_core` (platform basics, feature flags), `warp_features`, `warp_util`, `warp_logging`, `simple_logger`, `channel_versions`, `handlebars`, `warp_cli`, `warp_web_event_bus`, `ai` (diff validation and review comments only) |
| Tests | `integration` |

---

## 4. `app/src/` modules

| Area | Modules |
|---|---|
| Entry and global state | `bin/` (`sterm`, `generate_settings_schema`), `lib.rs`, `app_state.rs`, `root_view.rs`, `i18n.rs` (strings in `app/i18n/`) |
| Workspace layout | `workspace/` (activity bar, status bar, tabs), `pane_group/`, `tab.rs`, `menu.rs`, `modal.rs` |
| Terminal | `terminal/` (largest tree), `default_terminal/`, `completer/`, `context_chips/`, `prompt/`, `suggestions/` |
| Editor and code | `editor/` (input editor), `code/` (file editor, file tree, breadcrumbs, minimap), `code_review/` (source control and diffs), `notebooks/` (rendered Markdown; keep `notebooks/file`) |
| Search | `search/` (command palette, files, history) |
| Settings and look | `settings/`, `settings_view/`, `themes/`, `appearance.rs`, `user_config/` |
| Persistence | `persistence/` (migrations live in `crates/persistence/migrations/`) |
| Remote and system | `remote_server/`, `server/` (telemetry and shared types), `auth/`, `workspaces/`, `uri/`, `platform/`, `system/`, `autoupdate/`, `crash_reporting/` |
| Tests | `integration_testing/`, `test_util/` |

`app/src/ai/` only holds small helpers the terminal still uses (API errors, block context, control code parsing, loading indicator).

---

## 5. 工程纪律(给 Agent 的强约束)

> Luật chung cho mọi agent (Claude, Codex, Gemini...). `CLAUDE.md` nạp file này bằng `@AGENTS.md`; quy trình chi tiết khi sửa code nằm ở `.agents/skills/sterm-safe-change/SKILL.md`. Sửa luật ở một nơi thì sửa luôn các nơi còn lại.

### 5.1 必读约定
- **注释/回复一律使用 tiếng Việt**(用户规则)。
- Đọc và tìm code: dùng CodeGraph trước (`codegraph explore "<SymbolA SymbolB>"`, `codegraph impact <symbol>`) khi repo có `.codegraph/`. Chỉ grep thêm cho thứ CodeGraph không index: macro, feature flag, `Cargo.toml`, `.ftl`, docs.
- **Bắt buộc**: trước khi sửa hoặc xoá bất kỳ symbol/file/module nào, chạy `codegraph sync` rồi `codegraph impact <symbol>` (và `codegraph callers <symbol>`) cho từng symbol bị đụng tới. Ghi lại tính năng giữ nào nằm trong vùng ảnh hưởng. Không chạy impact thì không sửa. Chi tiết: skill `sterm-safe-change`.
- Trước khi commit: compile được (`cargo check --all-targets` cho package đã sửa) và không có test mới fail so với mốc. Commit chỉ sửa docs thì không cần chạy.
- Trước khi mở hoặc cập nhật PR: chạy `./script/presubmit`.
- 改动需精准:**每一行修改都能溯源到用户请求**,不要顺手"改进"无关代码、注释、格式。
- 简洁优先:不要为单点使用引入抽象、配置、错误处理、多余特性。
- 多解释方案、暴露不确定性,而不是默默替用户做选择。
- worktree路径：.worktrees/<worktree_name>/

### 5.2 Rust 风格
- 闭包参数不要写多余类型注解。
- 顶部统一 `use`,不要写一长串路径限定;`#[cfg]` 分支内例外。
- 上下文参数命名为 `ctx` 且放在最后;若同时有闭包参数,闭包放最后。
- 未使用参数**直接删除**而不是加 `_` 前缀,同步更新调用点。
- `println!` / `format!` 等宏使用内联格式参数(`"{x}"` 而不是 `"{}", x`)以满足 `uninlined_format_args`。
- `match` 语句**禁止使用 `_` 通配**(除非确实需要),保持穷尽匹配。
- 不要因为不相关的修改去删/改既有注释。

### 5.3 终端模型锁(高优先级!)
- 调用 `TerminalModel::lock()` 极易死锁(macOS 上表现为 UI 卡死/沙滩球)。
- 新增 `model.lock()` 前必须确认调用栈中没有上层已经持锁;尽量把已锁定的引用沿调用栈往下传,而不是再次加锁。
- 持锁范围最小化,持锁时不要调用可能再次加锁的函数。

### 5.4 Feature Flag
- 新增:在 `crates/warp_core/src/features.rs` 的 `FeatureFlag` 枚举里加 variant;按需把它加入 `DOGFOOD_FLAGS` / `PREVIEW_FLAGS` / `RELEASE_FLAGS`。
- 使用:**优先**用运行时 `FeatureFlag::Xxx.is_enabled()`,而不是 `#[cfg(...)]`;只有当无 `cfg` 就无法编译(平台/可选依赖)时才用 `cfg`。
- 包裹整段产品功能,而非每个调用点都加;上线稳定后**清理 flag 与死分支**。
- UI 入口要与代码路径用同一个 flag。

### 5.5 数据库
- ORM:Diesel + SQLite。
- 新增/改 schema 必须走 migration:在 `crates/persistence/migrations/` 加新目录(`up.sql` / `down.sql`),不要手改 `app/src/persistence/schema.rs`(由 `diesel print-schema` 生成)。

### 5.6 测试
- Hồi quy: `.agents/skills/sterm-safe-change/run-tests.sh <thư-mục-kết-quả>`, rồi so với mốc trong `docs/superpowers/baselines/`.
- 单元测试放到 `${文件名}_tests.rs` 或 `mod_test.rs`,在原文件末尾用:

  ```rust
  #[cfg(test)]
  #[path = "filename_tests.rs"]
  mod tests;
  ```

- 集成测试用 `crates/integration` 的框架,样例在 `app/src/integration_testing/`。

### 5.7 跨进程命令
- 不要直接 `std::process::Command::new(...)`(尤其在 Windows 上会弹窗),统一走 `crates/command`。

### 5.8 子代理 / 多代理
- 大任务拆分为**写入域不重叠**的子任务并行下发;信息收集类任务可以并行。
- 简单任务直接做,不要过度拆分。
- Không tự dùng model Opus (chính hay subagent) trừ khi người dùng chỉ định.

### 5.9 Commit
- Commit liên tục trong lúc sửa, không dồn nhiều việc vào cuối.
- Mỗi commit một việc, tách hợp lý để dễ theo dõi và revert riêng từng phần. Mỗi commit phải compile được.
- Message nói rõ đã làm gì (`feat:`, `fix:`, `refactor:`, `test:`, `docs:`...).
- Không thêm dòng attribution của AI (`Co-Authored-By`, "Generated with ...", link phiên).
- Không push khi chưa được yêu cầu. Không commit thay đổi không phải của mình.

---

## 6. Where to start

| Task | Start here |
|---|---|
| Terminal grid, shell integration | `crates/warp_terminal/src/`, `app/src/terminal/` |
| Completions | `crates/warp_completer/` |
| Code editor, minimap, git gutter | `app/src/code/editor/` |
| File tree and folder icons | `app/src/code/file_tree/`, `app/src/code/material_folder_icons.rs` (generated by `script/sync_material_folder_icons.py`) |
| Theme colors | `crates/warp_core/src/ui/theme/`, `app/src/themes/` |
| New setting | `crates/settings`, UI in `app/src/settings_view/` |
| Feature flag | `crates/warp_core/src/features.rs` |
| Database change | `crates/persistence/migrations/` |
| Process spawning | `crates/command` |
| File search and watching | `crates/repo_metadata`, `crates/watcher`, `crates/warp_ripgrep` |

---

## 7. 修改前的检查清单

在动键盘改代码前,自问一次:

1. 这件事属于哪一层 / 哪个 crate / 哪个 `app/src/<子模块>`?改动是否会跨越层界?
2. 是否需要新增依赖?如已存在的 workspace 依赖能复用,优先复用 `Cargo.toml` `[workspace.dependencies]`。
3. 这是产品功能吗?是否需要 Feature Flag 包起来?
4. 涉及终端模型?当前调用栈是否已经持有 `TerminalModel` 锁?
5. 涉及子进程?是否走了 `crates/command`?
6. 涉及持久化?是否需要 migration?
7. 已经写了对应的 `${file}_tests.rs`?
8. Compile được và không có test mới fail so với mốc?
9. 改动的每一行能否一一对应到用户请求?顺手做的"小重构"是否应该回滚?

把上面 9 条都过一遍,再交付。
