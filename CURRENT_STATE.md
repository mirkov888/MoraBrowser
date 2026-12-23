# Current Project State

> Update after each meaningful development session. Keep claims tied to code and verified checks.

## Snapshot

- Project: Mora Browser
- Repository: https://github.com/mirkov888/MoraBrowser
- Branch: main
- Phase: Phase 0 — application foundation
- Implementation: Initial Tauri 2 + Rust shell and static start-page UI committed.
- Latest verified build: Not yet run.
- Latest verified tests: Not yet run.
- Latest CI: Run #2 was observed as pending; no job result is available yet.

## Implemented in source

- Tauri 2 configuration and Rust application entry point.
- Rust app_info command exposed to the local UI.
- Minimal dark start-page shell with purple accent.
- Address/search form explicitly reports that rendering is not connected and does not send entered text.
- GitHub Actions workflow for rustfmt, cargo check, cargo build, Clippy, and cargo test.
- Debian 12 build guide.

## Not implemented

- Website rendering and real navigation.
- Working tabs, bookmarks, history, downloads, private windows.
- Cookie controls, tracker/ad blocking, DoH, or tab suspension.
- Installer/package artifacts.

## Checks and limitations

- Source files and workflow were committed to main.
- No local compiler/build/test execution was performed during this repository editing session.
- GitHub Actions run #2 was pending when last inspected; no successful result is claimed.
- Cargo.lock is not yet committed. CI currently resolves dependencies without --locked; commit a lockfile before treating builds as reproducible.

## Next task

Generate and commit src-tauri/Cargo.lock, inspect GitHub Actions results, and fix any dependency/configuration failures. Once the scaffold is green, begin actual Linux WebKitGTK renderer integration with a security review of navigation and external schemes.

## Session log

### Initial application scaffold
- Added Tauri 2 / Rust app shell, UI assets, CI workflow, and Debian 12 build guide.
- Added an explicit desktop build step to CI.
- No successful build or test is claimed.
