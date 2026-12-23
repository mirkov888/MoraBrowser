# Mora Browser Roadmap

Status meanings: Planned = not implemented; In progress = actively being built; Implemented = code exists; Verified = relevant checks and manual behavior have been tested.

## Phase 0 — Repository and application foundation
- [x] Define product direction and initial target.
- [x] Establish AI handoff and contribution instructions.
- [x] Add minimal Tauri 2 + Rust application scaffold.
- [x] Add lightweight desktop start-page UI.
- [x] Add Debian 12 build/setup guide.
- [x] Add GitHub Actions checks for formatting, compile, Clippy, and tests.
- [x] Add the default Tauri application icon at src-tauri/icons/icon.png.
- [ ] Generate and commit Cargo.lock.
- [x] CI build and tests passed after the icon-path fix.
- [ ] Verify desktop launch on Debian 12 + XFCE.

## Phase 1 — Actual browsing
- [x] Add a Linux child webview backed by Tauri/Wry and system WebKitGTK (X11 target).
- [x] Implement HTTP/HTTPS URL normalization and validation.
- [x] Implement basic back, forward, reload, and start-page controls.
- [x] Add page-load and title events.
- [x] Deny popup requests and browser permission requests by default.
- [ ] Verify new implementation in GitHub CI.
- [ ] Manual X11 test of navigation, redirects, resize, and error behavior.
- [ ] Runtime test proving remote pages cannot invoke privileged app commands.
- [ ] Design a Wayland-compatible embedding strategy.

## Phase 2 — Multi-tab browsing
- [ ] Create, close, and switch real tabs.
- [ ] Tab titles and loading indicators.
- [ ] Session restore (opt-in).
- [ ] Popup routing and per-tab lifecycle.

## Phase 3 — Local browser features
- [ ] Bookmarks.
- [ ] Browsing history with clear controls.
- [ ] Download manager with destination and confirmation behavior.
- [ ] Private window/session with explicit persistence boundaries.

## Phase 4 — Privacy controls
- [ ] Per-site permissions and cookie controls.
- [ ] Tracker/ad filtering with documented filter sources.
- [ ] Filter update mechanism and integrity checks.
- [ ] DNS-over-HTTPS configuration.
- [ ] Clear site data controls.
- [ ] Security review of navigation, downloads, permissions, and IPC.

## Phase 5 — Performance and polish
- [ ] Resource-aware tab lifecycle where safe and supported.
- [ ] Reproducible startup, idle memory, and multi-tab profiling.
- [ ] Minimal dark UI and purple accent refinement.
- [ ] Reduced-motion and accessibility options.
- [ ] Settings and diagnostics.

## Phase 6 — Release readiness
- [ ] Dependency/license audit.
- [ ] Security and privacy review.
- [ ] Automated tests and CI green.
- [ ] Debian package/AppImage distribution strategy.
- [ ] Versioning, release notes, checksums, and update policy.
- [ ] Manual compatibility testing against common websites.

## Research track — Alternative rendering engines
- [ ] Evaluate current Servo embedding maturity, APIs, compatibility, security maintenance, and packaging.
- [ ] Prototype only in an isolated branch.
- [ ] Decide based on measured results, not the assumption that a Rust engine is automatically lighter or safer.

## Release policy

A roadmap checkbox is not proof of completion. Mark items Verified only with linked CI evidence and/or reproducible manual test results.
