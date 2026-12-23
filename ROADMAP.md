# Mora Browser Roadmap

Status meanings: **Planned** = not implemented; **In progress** = actively being built; **Implemented** = code exists; **Verified** = relevant checks and manual behavior have been tested. Do not mark an item Verified based only on source code existing.

## Phase 0 — Repository foundation
- [x] Define product direction and initial target.
- [x] Establish AI handoff and contribution instructions.
- [ ] Add minimal Rust/Tauri 2 application scaffold.
- [ ] Add Debian 12 build/setup guide.
- [ ] Add GitHub Actions CI.
- [ ] Verify clean build on Linux.

## Phase 1 — Minimal browser shell
- [ ] Launchable desktop application.
- [ ] Address/search bar with safe URL handling.
- [ ] Back, forward, reload, stop, home.
- [ ] Single web view and basic navigation.
- [ ] Loading and navigation error states.
- [ ] Keyboard shortcuts and accessible controls.

## Phase 2 — Multi-tab browsing
- [ ] Create/close/switch tabs.
- [ ] Tab titles and loading indicators.
- [ ] Restore previous session (opt-in).
- [ ] Basic popup and external-link policy.

## Phase 3 — Local browser features
- [ ] Bookmarks.
- [ ] Browsing history with clear controls.
- [ ] Download manager with destination and confirmation behavior.
- [ ] Private window/session with clear persistence boundaries.

## Phase 4 — Privacy controls
- [ ] Per-site permissions and cookie controls.
- [ ] Tracker/ad filtering with documented filter sources.
- [ ] Filter update mechanism and integrity checks.
- [ ] DNS-over-HTTPS configuration.
- [ ] Clear site data controls.
- [ ] Security review of navigation, downloads, permissions, and Tauri IPC.

## Phase 5 — Performance and polish
- [ ] Resource-aware tab suspension (only where safe and supported).
- [ ] Startup and memory profiling with reproducible methodology.
- [ ] Minimal dark UI and purple accent.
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
- [ ] Evaluate current Servo embedding maturity and API stability.
- [ ] Compare web compatibility, security updates, maintenance, packaging, and performance.
- [ ] Prototype only in a separate branch; do not destabilize the primary browser.
- [ ] Decide based on measured results, not the assumption that a Rust engine is automatically lighter or safer.

## Release policy

A roadmap checkbox is not proof of completion. Link implementation commits, tests, and CI evidence in the relevant section when marking work implemented or verified.
