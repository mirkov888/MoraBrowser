# Mora Browser — AI Project Context

This file is the durable handoff document for any AI continuing this project. Keep it factual and update it as decisions evolve.

## Product
- Name: Mora Browser
- Repository: https://github.com/mirkov888/MoraBrowser
- Owner: mirkov888
- Purpose: modern, minimal, privacy-focused desktop browser with a Rust application core.
- Initial target: Debian 12 Bookworm + XFCE, Linux x86_64.
- User communication preference: Indonesian; concise, direct explanations and practical commands.

## Product direction
Dark minimal interface, restrained purple accent, clean spacing and typography, responsive behavior, privacy by default, and resource-conscious design.

Planned feature areas: tabs, navigation, address/search, bookmarks, history, downloads, private sessions, tracker/ad filtering, cookie controls, configurable DoH, and resource-aware tab lifecycle. These are goals until implemented and tested.

## Current stack
- Rust application core.
- Tauri 2 desktop shell.
- Lightweight HTML/CSS/JavaScript start-page assets.
- Planned Linux website renderer: system WebKitGTK.
- Cargo and GitHub Actions.

Important: Tauri's Linux WebView uses WebKitGTK for web rendering. Rust is the application/core language, not the website rendering engine. Servo is only a future research track until its current embedding maturity and compatibility are proven.

## Current implementation truth
- Tauri 2 config, Rust entry point, app_info command, and starter unit test exist.
- UI is a static start page. The address/search field intentionally does not send input or navigate.
- No website renderer, real tabs, bookmarks, history, downloads, privacy filtering, DoH, or release package exists.
- CI workflow is configured but has not yet been verified by a completed Actions run.
- Cargo.lock is not yet committed; generate and commit it for reproducible dependency resolution.

## Durable decisions and constraints
- No telemetry, analytics, account login, cloud sync, or data collection without explicit approval.
- Never commit secrets, cookies, browsing history, downloads, tokens, or personal data.
- Never modify or delete the user's Brave profile, cache, or data during cleanup or migration advice.
- Never force-push, rewrite history, delete branches, or change repo settings without approval.
- Do not claim features, compatibility, security, privacy, performance, or test results without evidence.
- Keep Tauri capabilities and IPC narrow; treat website content as untrusted.
- Private browsing must not be described as anonymity.

## Mandatory continuation steps
1. Read AGENTS.md, CURRENT_STATE.md, ROADMAP.md, this file, and docs/ARCHITECTURE.md.
2. Inspect latest main commit, source tree, and Actions runs.
3. Continue the Next task in CURRENT_STATE.md unless user gives a different instruction.
4. Update CURRENT_STATE.md, ROADMAP.md, CHANGELOG.md, and architecture/context docs at each meaningful milestone.
