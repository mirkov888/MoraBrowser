# Mora Browser — Copilot Instructions

Read `AGENTS.md`, `AI_CONTEXT.md`, `CURRENT_STATE.md`, `ROADMAP.md`, and `docs/ARCHITECTURE.md` before making substantial changes.

- Primary application language: Rust.
- Initial desktop shell: Tauri 2 (proposed).
- Initial Linux renderer: system WebKitGTK WebView; do not claim page rendering is Rust-native.
- Initial target: Debian 12 Bookworm + XFCE.
- Follow the privacy, security, performance, and documentation rules in AGENTS.md.
- Do not claim features, tests, builds, or benchmarks that have not been verified.
- Keep changes focused, test them, and update CURRENT_STATE.md, ROADMAP.md, and CHANGELOG.md as appropriate.
- Never add telemetry or cloud/account features without explicit approval.
