# Changelog

Notable changes to STerm. History before the fork is in [Zap](https://github.com/zerx-lab/zap).

## [Unreleased]

## [1.0.12] - 2026-12-22

- **VS Code-like UI**: Dark Modern (default) and Light Modern themes, activity bar, status bar, breadcrumbs, horizontal tabs with one file per tab, a terminal panel under file tabs, and Material-style folder icons.
- **File editor**: minimap, git change marks in the gutter, find and replace with Ctrl+F / Ctrl+H, VS Code line commands, occurrence highlighting, new syntax colors, font ligatures and OpenType features.
- **Source Control view**: stage, commit, discard, push/pull, branch switching and creation, a commit graph and file history.
- **Directory watching**: generated directories are skipped and the watch scope is limited.
- **Lighter build and memory**: removed the built-in AI chat and agents, MCP, Warp Drive, workflows, cloud notebooks, environment variable collections, session sharing, Vim mode, tab and launch configs, and onboarding; the SSH manager, SFTP and cloud sync; the ONNX and fasttext input classifiers (27 MB of models); voice input; WebSocket proxy tunnelling; the Pixel Agents panel; and the AI conversation list panel. Upgrading drops the local database tables of these features.
- **Packaging**: the Windows installer is now `STermSetup.exe` and is branded STerm; the macOS app uses the STerm icon; in-app updates on macOS and Linux look for the right release files. Updating from 1.0.11 on macOS or Linux has to be done by hand once.
- **Tests**: repaired stale tests and added a regression safety net (`.agents/skills/sterm-safe-change/run-tests.sh`, baselines under `docs/superpowers/baselines/`).
