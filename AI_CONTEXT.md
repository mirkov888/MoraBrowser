# Mora Browser — AI Project Context

This file is the durable handoff document for any AI continuing this project. Keep it factual and update it as decisions evolve.

## 1. Product identity

- **Name:** Mora Browser
- **Repository:** https://github.com/mirkov888/MoraBrowser
- **Owner:** mirkov888
- **Purpose:** a modern, minimal, privacy-focused desktop browser with a Rust application core.
- **Initial platform:** Debian 12 Bookworm + XFCE, x86_64 unless later expanded.
- **User's preferred communication:** Indonesian; concise, direct explanations and practical commands are preferred.

## 2. Product direction

The desired experience is modern, minimal, responsive, and resource-conscious. Visual direction: dark interface, subtle purple accent, clean spacing, clear typography, and restrained animation rather than heavy visual effects.

Planned feature areas:
- Core browsing: tabs, navigation, address/search, bookmarks, history, downloads, session restore.
- Privacy: tracker/ad filtering, cookie controls, private windows, configurable DNS-over-HTTPS.
- Performance: lazy tab initialization, optional sleeping tabs, resource-aware behavior.
- Customization: dark theme and accent preferences.
- Reliability: safe updates, tests, CI, and clear diagnostics.

These are goals, not completed functionality. Refer to ROADMAP.md and CURRENT_STATE.md for verified status.

## 3. Technology and engine strategy

Initial proposed stack:
- Rust for application logic and native integration.
- Tauri 2 for desktop application shell.
- WebKitGTK system WebView for Linux web-page rendering.
- SQLite for durable local metadata/settings if needed.
- Cargo for builds; GitHub Actions for CI.

**Critical technical distinction:** Tauri does not provide a browser engine. On Linux, its WebView uses WebKitGTK installed on the host. This is a practical route to a working first version, but web compatibility and engine versions depend on the host. A fully Rust-based rendering engine is not the initial plan. Servo may be investigated as a future experiment only after checking current maturity, APIs, embedding support, and compatibility.

Do not switch to Chromium/CEF, Gecko, Servo, or another engine without documenting the reasons, licensing, binary size, security-update path, and compatibility impact.

## 4. Target environment

Known initial development target:
- Debian 12 Bookworm
- XFCE desktop
- Linux x86_64
- User values lightweight software and privacy.
- Do not touch or delete the user's Brave browser profile, cache, or data when suggesting cleanup or migration steps.

Do not assume other device details or installed dependencies. Verify them before giving commands.

## 5. Product principles

1. Privacy by default; no undisclosed telemetry.
2. Minimal UI and low overhead.
3. Secure handling of untrusted web content.
4. Clear user control over permissions, cookies, downloads, and site data.
5. No misleading claims about anonymity, fingerprint resistance, or security.
6. Cross-AI continuity through repository documentation.
7. User approval before destructive or externally visible changes.

## 6. User decisions and open questions

Confirmed:
- A new dedicated repository named MoraBrowser was created by the user.
- The user wants repository notes that let ChatGPT or a different AI continue without re-asking established context.
- Rust is the requested primary programming language.

Still open; do not silently decide:
- Final product name/branding beyond Mora Browser.
- Whether initial UI should use Tauri's web frontend or a native Rust GUI.
- Whether the first release should target Linux only or include Windows/macOS.
- Search provider and default search behavior.
- Bookmark/history import policy.
- Extension support (not assumed).
- Sync/account features (not assumed; require explicit approval).
- Exact ad/tracker filter sources and update policy.
- Whether and how Servo should be evaluated.

## 7. AI handoff checklist

When starting a new session or switching AI:
1. Open the repository's latest default branch.
2. Read AGENTS.md, CURRENT_STATE.md, ROADMAP.md, this file, and docs/ARCHITECTURE.md.
3. Inspect the latest commit and all current source files.
4. Check GitHub Actions status.
5. Verify which roadmap items are implemented in code and tests.
6. Continue from the **Next task** in CURRENT_STATE.md unless the user gives a different instruction.
7. At the end, update the handoff documents with verified facts.

## 8. Current implementation truth

At repository bootstrap, only project documentation is being established. No runnable browser, web renderer integration, ad blocker, tab manager, or release artifact should be claimed until committed and tested.
