# Remove the AI core (outside-in)

**Goal:** delete `app/src/ai` (~150k lines), `app/src/ai_assistant`, and the AI-only parts of `crates/ai`, without breaking the kept features.

**Why outside-in:** leaf peeling is finished. `agent_sdk` and `agent_events` are gone. Every remaining subtree (`byop_compaction`, `predict`, `loading`, `mcp`, `agent_providers`, `execution_profiles`, `facts`, `ambient_agents`) is referenced only by `blocklist`, `agent` or `agent_providers`, which are the core itself. About 200 files outside `ai/` call into it, so we cut those call sites first, making the core dead code, and then delete the core.

**Rules for every step:** `codegraph sync`, `codegraph impact`/`callers` per symbol, compile (`cargo check --all-targets`), `regress.sh`, one commit.

## Kept features that touch `crate::ai` (check these every step)

- `terminal/input/inline_history` (up-arrow history) — 3 files reference `crate::ai`.
- `terminal/input` completion/suggestion menu, `inline_menu` (shared widget).
- Context chips (`context_chips`), command search, command palette, warpify.
- `blocklist` also holds terminal block rendering helpers; separate them before deleting.

## Steps

1. `terminal/view/ambient_agent`, `terminal/view/use_agent_footer`, `terminal/view/shared_session` (shared session is on the cut list anyway).
2. `terminal/input` AI surfaces: `slash_commands`, `models`, `profiles`, `plans`, `conversations`, `skills`, `rewind`, `user_query`, `message_bar`. Keep `inline_history` and `inline_menu`.
3. Workspace, pane group, notifications, command palette, settings pages that mention AI.
4. `blocklist`: split the non-AI block helpers that the terminal still needs, then delete the AI parts.
5. Delete `agent`, `agent_providers`, `mcp`, `execution_profiles`, `facts`, `ambient_agents`, `byop_*`, `predict`, `skills`, `artifacts`, `loading`, then `ai_assistant` and `crates/ai`.
6. Feature flags, settings keys, telemetry events, i18n strings and migrations that only the AI used.

Stop and ask the user if a step would remove behaviour of a kept feature.
