# Mora Browser

A privacy-focused, performance-conscious desktop browser project with a Rust application core.

> **Current status:** early application scaffold. The Tauri desktop shell and starter UI are in place; a website renderer and real browsing are not implemented yet.

## Vision

A clean, modern, minimal desktop browsing experience with strong privacy controls and efficient resource use. The initial development target is **Debian 12 (Bookworm) with XFCE on Linux**.

## Technology

- Application/backend: Rust
- Desktop shell: Tauri 2
- Initial Linux WebView plan: system WebKitGTK
- Frontend: lightweight HTML, CSS, and JavaScript assets
- Build and CI: Cargo and GitHub Actions

**Engine distinction:** Rust powers the application core, but the planned Linux WebView is WebKitGTK. Mora Browser is not currently a browser engine written entirely in Rust. Servo remains a research option, not an assumed production-ready renderer.

## Current scaffold

- Tauri 2 application configuration and Rust entry point.
- Minimal dark desktop start page with a restrained purple accent.
- Rust app-info command bridge and starter unit test.
- GitHub Actions workflow for formatting, compile checks, Clippy, and tests.
- Debian 12 dependency and build instructions.

The address bar is currently a UI placeholder. It does not navigate or transmit search text. Tabs, history, bookmarks, downloads, ad/tracker filtering, and private sessions are not implemented.

## Build

See docs/BUILD_DEBIAN12.md for Debian 12 setup and run instructions.

~~~bash
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
~~~

## Project continuity

AI agents and contributors must read AGENTS.md, AI_CONTEXT.md, CURRENT_STATE.md, ROADMAP.md, and docs/ARCHITECTURE.md before making changes.

## Principles

- No undisclosed telemetry or analytics.
- No account or cloud sync without explicit approval.
- Treat all website content as untrusted.
- Do not claim privacy, anonymity, performance, or security properties without evidence.
- Never import or modify another browser's profile automatically.
