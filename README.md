<div align="center">

<img src="assets/sterm.png" alt="STerm" width="128" />

# STerm

A lightweight, local-first terminal with a VS Code-style UI and a built-in code editor.

<sub><i>Forked from <a href="https://github.com/collyn/sterm">collyn/sterm</a>, which descends from <a href="https://github.com/zerx-lab/zap">Zap</a> and <a href="https://github.com/warpdotdev/warp">Warp</a>.</i></sub>

</div>

STerm is a trimmed-down terminal. The cloud and AI features are removed, and the window is laid out like VS Code: terminal panel, file tree, file tabs and a code editor. Nothing needs an account or a network connection.

## Features

**VS Code-style UI**
- Dark Modern (default) and Light Modern themes, with a per-platform default font (Cascadia Code on Linux).
- Activity bar, status bar (cursor position, syntax error count), breadcrumbs and a Source Control panel.
- Horizontal tabs, one tab per file; the terminal is a panel below the editor.

**Code editor**
- Tree-sitter syntax highlighting, with a setting to fall back to plain VS Code colors.
- Font ligatures and OpenType features (`calt`, `ss01`, `zero`, `cv..`), with an on/off toggle.
- Find and replace (Ctrl+F / Ctrl+H), line commands, jump to matching bracket, double-click to highlight all occurrences of a word.
- Minimap with drag-to-scroll, git change marks and syntax error marks.
- Syntax errors are tinted red on the line and counted in the status bar.
- Git change bars next to the line numbers, compared with `HEAD`: green added, blue modified, red removed.
- File tree with per-name folder icons from [Material Icon Theme](https://github.com/material-extensions/vscode-material-icon-theme) (MIT).

**Terminal**
- Blocks, completions and shell integration from upstream Warp, running fully locally.

## Removed compared with upstream

Built-in AI chat and agents, input classifier, Warp Drive, Workflows, environment variable collections, cloud notebooks, Voltron, Vim mode, shared sessions, tab and launch configs, MCP, onboarding, welcome tips, changelog, voice input, computer use and the CLI SDK. The database tables of these features are dropped by a migration, so an existing settings database is upgraded on first start.

## Install

Download `sterm-linux-x86_64.tar.gz` from the [Releases](https://github.com/VoidThrum/sterm/releases) page, then:

```sh
tar xzf sterm-linux-x86_64.tar.gz
cd sterm-linux-x86_64
./sterm
```

Only Linux x86_64 is built and tested. Windows and macOS are untested.

## Build from source

```sh
./script/bootstrap
CARGO_PROFILE_DEV_DEBUG=0 cargo build --release -p warp --bin sterm -j 8
```

`Cargo.lock` is not tracked; create one with
`CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback cargo generate-lockfile`.

Regression tests: `.agents/skills/sterm-safe-change/run-tests.sh <result-dir>`, compared against the baselines in `docs/superpowers/baselines/`.

## Migrating from OpenWarp, Zap or Warp

See [docs/migrate-from-warp.md](docs/migrate-from-warp.md) to bring your settings across.

## License

`crates/warpui` and `crates/warpui_core` are MIT ([LICENSE-MIT](LICENSE-MIT)); everything else is AGPL-3.0-only ([LICENSE-AGPL](LICENSE-AGPL)).

## Acknowledgements

- [Warp](https://github.com/warpdotdev/warp) — the upstream terminal.
- [Zap](https://github.com/zerx-lab/zap) and [collyn/sterm](https://github.com/collyn/sterm) — the projects this fork descends from.
- [Material Icon Theme](https://github.com/material-extensions/vscode-material-icon-theme) — folder icons.
