# Contributing to STerm

STerm is a lightweight, local-first terminal forked from [Zap](https://github.com/zerx-lab/zap) (itself based on [Warp](https://github.com/warpdotdev/warp)). It is evolving independently. The upstream issue labels, spec flow and Oz review automation do not apply here.

## Scope

STerm keeps the terminal and the tools around it, and drops what is not needed (built-in AI chat and agent, voice, SSH manager, Warp Drive, Notebook, and so on). Before proposing a feature, read:

- [`docs/roadmap.md`](docs/roadmap.md) for direction.
- [`docs/superpowers/specs/`](docs/superpowers/specs/) for what is kept and what is cut.

Changes that add back a removed feature, or that raise memory use or build cost, need a clear reason in the issue or PR.

## Development setup

```bash
./script/bootstrap   # platform-specific setup
cargo run            # build and run STerm
```

`Cargo.lock` is gitignored. Create it with:

```bash
CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback cargo generate-lockfile
```

The `app` crate is one large compile unit. For quick checks use `CARGO_PROFILE_DEV_DEBUG=0 cargo check -j 8 -p warp --all-targets`, and skip `crates/onboarding/examples`.

## Making a change

1. Branch from `master`, for example `fix/parser-crash` or `chore/remove-x`.
2. Before editing or removing code, follow [`.agents/skills/sterm-safe-change/SKILL.md`](.agents/skills/sterm-safe-change/SKILL.md): run `codegraph impact` on every symbol you touch, change one thing at a time, and delete the tests of a removed feature together with its code.
3. Keep each commit to one thing, and make sure each one compiles, so any commit can be reverted alone. Say *what* and *why* in the message.
4. Run the regression suite and compare with the recorded baseline in [`docs/superpowers/baselines/`](docs/superpowers/baselines/). No newly failing test is allowed:

   ```bash
   .agents/skills/sterm-safe-change/run-tests.sh <output-dir>
   ```

5. Before opening a PR, run `./script/presubmit` (fmt, clippy, tests). Failures that already exist in the baseline are not yours to fix in the same PR.

## Testing

- Bug fixes include a regression test that would have caught the bug.
- Non-trivial logic gets unit tests, in a `${file}_tests.rs` next to the code.
- User-facing flows get an end-to-end test under [`crates/integration/`](crates/integration/) when they can be exercised that way.
- Tests of a feature you keep must pass. Do not loosen or `#[ignore]` them to get green.

## Code style

- `cargo fmt` and `cargo clippy --workspace --all-targets --all-features --tests -- -D warnings` must pass.
- Prefer imports over path qualifiers, inline format args (`println!("{x}")`), and exhaustive `match` over `_` wildcards.
- Name the context parameter `ctx` and put it last. Remove unused parameters instead of prefixing them with `_`.
- Be careful with `TerminalModel::lock()`: do not lock when a caller up the stack may already hold it.
- The full rules are in [`AGENTS.md`](AGENTS.md), section 5.

## Pull requests

- Keep a PR to one logical change. Use the [pull request template](.github/pull_request_template.md).
- Changes that users can see need a screenshot or a short video.
- Do not push unless you mean to publish.

## Using a coding agent

Any coding agent works. [`AGENTS.md`](AGENTS.md) holds the rules and a code map, and `CLAUDE.md` imports it. Skills live under [`.agents/skills/`](.agents/skills/). Agents must follow the same rules as people, including the commit rules in `AGENTS.md` section 5.9.

## Code of Conduct

This project adopts the [Contributor Covenant](https://www.contributor-covenant.org/) (v2.1). See [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md).

## Reporting security issues

See [`SECURITY.md`](SECURITY.md). Do not open public issues for security vulnerabilities.

## Getting help

Open a [GitHub issue](https://github.com/VoidThrum/sterm/issues).
