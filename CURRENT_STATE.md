# Current Project State

> Update after each meaningful development session. Keep claims tied to code and verified checks.

## Snapshot

- Project: Mora Browser
- Repository: https://github.com/mirkov888/MoraBrowser
- Branch: main
- Phase: Phase 0 — application foundation
- Implementation: Initial Tauri 2 + Rust shell, static start page, and required default Tauri PNG icon are present.
- Latest verified build: Not yet successful; the most recent CI run failed at cargo check before build.
- Latest verified tests: Not run by CI because the check step failed.
- Latest CI before this commit: Run #4 failed because src-tauri/icons/icon.png was missing.

## Implemented in source

- Tauri 2 configuration and Rust application entry point.
- Rust app_info command exposed to the local UI.
- Minimal dark start-page shell with purple accent.
- Address/search form explicitly reports that rendering is not connected and does not send entered text.
- GitHub Actions workflow for rustfmt, cargo check, cargo build, Clippy, and cargo test.
- Debian 12 build guide.
- A 256×256 PNG application icon at src-tauri/icons/icon.png, satisfying Tauri's default generate_context! icon path.

## Not implemented

- Website rendering and real navigation.
- Working tabs, bookmarks, history, downloads, private windows.
- Cookie controls, tracker/ad blocking, DoH, or tab suspension.
- Installer/package artifacts.

## Checks and limitations

- The previous CI Run #4 failed during cargo check because Tauri could not open src-tauri/icons/icon.png. This commit adds that missing file; the fix remains pending a new CI run.
- No successful build or test is claimed until the new CI run completes.
- No local compiler/build/test execution was performed during this repository editing session.
- Cargo.lock is not yet committed. CI currently resolves dependencies without --locked; commit a lockfile before treating builds as reproducible.
- The icon is a simple initial Mora Browser mark and can be refined during UI polish.

## Next task

Inspect the CI run triggered by this commit. If the scaffold passes, generate and commit src-tauri/Cargo.lock, then begin actual Linux WebKitGTK renderer integration with a security review of navigation and external schemes.

## Session log

### CI icon-path fix
- Added src-tauri/icons/icon.png at the default path expected by tauri::generate_context!().
- Updated the project state, roadmap, and changelog to record the exact failure and pending verification.
- CI verification is pending; no passing result is claimed.
