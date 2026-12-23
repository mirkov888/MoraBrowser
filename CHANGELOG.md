# Changelog

## Unreleased — Phase 1 renderer integration

- Added a Linux X11 child webview using Tauri/Wry and the system WebKitGTK renderer.
- Added Rust URL normalization and HTTP/HTTPS-only navigation validation.
- Added DuckDuckGo search handling for plain-text queries.
- Connected back, forward, reload, and home controls.
- Added page-load and document-title events.
- Denied popup and browser permission requests until explicit browser UI exists.
- CI and interactive X11 verification are pending.

## 0.1.0 — Initial scaffold

- Added Tauri 2 + Rust desktop application shell.
- Added a minimal dark start page with purple accent.
- Added Rust application information bridge.
- Added Debian 12 build documentation and GitHub Actions checks.
- Added the initial Tauri application icon.
