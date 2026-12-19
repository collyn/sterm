# Changelog

Notable changes to STerm. History before the fork is in [Zap](https://github.com/zerx-lab/zap).

## [Unreleased]

- **Lighter build and memory**: removed the SSH manager, SFTP and cloud sync; the ONNX and fasttext input classifiers (27 MB of models); voice input; WebSocket proxy tunnelling; the Pixel Agents panel; and the AI conversation list panel.
- **Tests**: repaired stale tests and added a regression safety net (`.agents/skills/sterm-safe-change/run-tests.sh`, baselines under `docs/superpowers/baselines/`).
