# ANTIGRAVITY.md

Repository-specific instructions for future Antigravity sessions working in **YTM Hybrid**.

## Working Principles

- **Inspect before proposing changes.** Read the actual source code, Cargo manifests, and Git state before making architectural claims or recommendations.
- **Keep task scope narrow.** Only modify files required for the approved task. Preserve unrelated working behavior and avoid unrequested refactoring or cleanup.
- **Treat existing user changes as protected.** Never discard, reset, revert, or overwrite uncommitted changes without explicit user permission.
- **Do not commit or push autonomously.** Wait for explicit user approval before running `git add`, `git commit`, or `git push`.
- **Never stage unrelated or unreviewed files.** Always use explicit file paths instead of broad commands like `git add .` or `git add -A`.
- **Separate unrelated changes into separate commits.** For example, keep localization fixes (`assets/i18n/*/main.ftl` and matching key references) separate from audio/DSP changes (`crates/music/src/spatial.rs`).

## Validation & Reporting

- Run the relevant tests for every change (`cargo test -p <crate> --offline`, and `cargo test --workspace --offline --no-fail-fast` when warranted).
- Inspect `git status --short`, `git diff --stat`, and `git diff --check` before reporting completion.
- Clearly report:
  - Exact modified and untracked files.
  - Test results (passed, failed, ignored) without hiding failures.
  - Existing warnings (such as unrelated `dead_code` warnings in `crates/music/src/sink.rs` and `crates/music/src/stream.rs`) without fixing them out of scope.
  - Remaining risks or limitations.

## Repository-Specific Notes

- **Preserve `local_provider`:** It is actively used by `Session` and `Playback::open_paths` for local file ("Open With") playback.
- **Build tooling:** `opusic-sys` (via `rodio`'s `symphonia-libopus` feature) requires `cmake`. Do not remove Opus decoding to work around a missing toolchain dependency.
- **Localization rules:** Fluent keys must match `[a-zA-Z][a-zA-Z0-9_-]*` (no spaces or unintended underscores). `en-US` is the reference locale enforced by `crates/i18n/src/lib.rs`.
- **Spatial DSP:** Keep `ConcertHall` reverb delays and stereo decorrelation intact; maintain lock-free, allocation-free processing inside `crates/music/src/spatial.rs`.
- **Credentials:** Do not change credential storage paths in `crates/music/src/credentials.rs` without a migration/fallback path for existing sessions.

## Commit Workflow Example

Stage and commit each logical group explicitly:

```bash
# 1. Localization key fixes
git add \
  assets/i18n/cs/main.ftl \
  assets/i18n/de/main.ftl \
  assets/i18n/en-US/main.ftl \
  assets/i18n/es/main.ftl \
  assets/i18n/fr/main.ftl \
  assets/i18n/id/main.ftl \
  assets/i18n/it/main.ftl \
  assets/i18n/ja/main.ftl \
  assets/i18n/pl/main.ftl \
  assets/i18n/pt-BR/main.ftl \
  assets/i18n/ru/main.ftl \
  assets/i18n/sq/main.ftl \
  assets/i18n/tr/main.ftl \
  assets/i18n/uk/main.ftl \
  assets/i18n/zh-CN/main.ftl \
  crates/state/src/settings.rs \
  crates/views/src/screens/settings.rs
git commit -m "fix(i18n): correct invalid translation keys"

# 2. Spatial crossfade fix and tests
git add crates/music/src/spatial.rs
git commit -m "fix(music): implement smooth spatial mode crossfades"
```

## Recent Completed Work (Uncommitted)

- **i18n:** Removed unused invalid `get-YTM Hybrid` keys, renamed misprefixed `settings-spatial-audio-*` mode keys to `settings-spatial-mode-*`, fixed `zh-CN` `mode_detail` → `mode-detail`, and renamed `settings-discord-name-YTM Hybrid` → `settings-discord-name-ytm-hybrid` across all 15 locales and the 2 Rust call sites.
- **Spatial DSP:** Replaced the `frozen_old` interrupted-transition workaround with a six-mode `[f32; 6]` weighted crossfade, moved `surround_elevation` out of the `eval` closure into `need_wide_er`, added deterministic `ConcertHall` retirement on exact `0.0`, and expanded regression tests (including 440 Hz / 1 kHz sine waves across 44.1 / 48 / 96 kHz).
- **Latest baseline:** `cargo test --workspace --offline --no-fail-fast` passed (`330 passed, 0 failed, 4 ignored`).
