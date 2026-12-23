# Mora Browser

A privacy-focused, performance-conscious desktop browser project built with a Rust application core.

> **Project status:** planning / repository bootstrap. No browser implementation or release is claimed yet.

## Vision

Mora Browser aims to provide a clean, modern, minimal desktop browsing experience with strong privacy controls and efficient resource use. The initial target is **Debian 12 (Bookworm) with XFCE on Linux**.

## Planned technology

- **Application/backend:** Rust
- **Desktop shell:** Tauri 2
- **Initial Linux web rendering:** system WebKitGTK WebView
- **Local settings and metadata:** SQLite (when persistence is implemented)
- **Build and CI:** Cargo and GitHub Actions

### Important engine decision

The first implementation is planned to use WebKitGTK through Tauri. This means the browser UI and application logic can be developed in Rust, but web page rendering is provided by the system WebKit engine; Mora Browser is **not** initially a browser engine written entirely in Rust. A Servo-based engine can be evaluated later, but must not be presented as production-ready without compatibility and stability testing.

## Planned capabilities

- Tabs, address/search bar, navigation controls, bookmarks and history
- Downloads and private browsing
- Tracker/ad blocking and cookie controls
- DoH configuration and privacy settings
- Resource-conscious tab lifecycle and optional memory-saving features
- Dark, minimal interface with a restrained purple accent
- Accessible keyboard navigation and configurable preferences

Features are roadmap items until implemented and tested. See [ROADMAP.md](ROADMAP.md).

## Start here (especially for AI coding agents)

1. Read [AGENTS.md](AGENTS.md).
2. Read [AI_CONTEXT.md](AI_CONTEXT.md).
3. Read [CURRENT_STATE.md](CURRENT_STATE.md).
4. Read [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).
5. Check the latest commits and CI status before making changes.

## Development status

The repository is currently documentation-first. The next step is to create the minimal Tauri 2 + Rust application scaffold, confirm Debian 12 build dependencies, and add CI before implementing browser features.

## Project rules

- Do not claim a feature works until it has been built and tested.
- Prefer small, reviewable commits and keep documentation in sync.
- Do not silently remove existing functionality.
- Never commit secrets, browsing data, cookies, tokens, or personal profiles.
- Do not make destructive repository changes without explicit approval.
