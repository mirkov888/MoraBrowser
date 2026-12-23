# Current Project State

> Update this file at the end of every meaningful development session. Keep it short, factual, and actionable.

## Snapshot

- **Project:** Mora Browser
- **Repository:** https://github.com/mirkov888/MoraBrowser
- **Default branch observed at bootstrap:** `main`
- **Current phase:** Phase 0 — repository and project definition
- **Implementation status:** Documentation bootstrap; application scaffold not yet verified/implemented.
- **Latest verified build:** None
- **Latest verified tests:** None
- **Latest verified CI:** Not checked / no result recorded

## Established decisions

- Rust is the primary application/backend language.
- Initial Linux target is Debian 12 Bookworm with XFCE.
- Proposed first desktop shell is Tauri 2.
- Proposed Linux WebView engine is system WebKitGTK.
- The initial rendering engine is not written in Rust; Servo is only a possible future research direction.
- Project must maintain AI handoff documentation for continuity across assistants.

## Current blockers / risks

- Confirm repository is otherwise empty before adding the application scaffold.
- Confirm Tauri 2 and WebKitGTK dependencies and build instructions for Debian 12.
- Choose and document the frontend/UI approach.
- No feature has been implemented or tested yet.

## Next task

Create a minimal Tauri 2 + Rust application scaffold, add reproducible Debian 12 setup/build instructions, and configure GitHub Actions for formatting, linting, tests, and a Linux build where feasible.

## Session log

### Repository bootstrap
- Repository link supplied by user: https://github.com/mirkov888/MoraBrowser
- Repository search confirmed a public repository named `mirkov888/MoraBrowser`, default branch `main`, size 0 at the time checked.
- Project documentation bootstrap is being added.
- No build or test result is claimed.
