# Current Project State

> Update after each meaningful development session. Keep claims tied to code and verified checks.

## Snapshot

- Project: Mora Browser
- Repository: https://github.com/mirkov888/MoraBrowser
- Branch: main
- Phase: Phase 1 — first Linux web renderer integration
- Implementation: Tauri 2 + Rust shell, local start page, and a separate child webview for website content.
- Target for this milestone: Debian 12 + XFCE on X11.
- Build/test status for this commit: pending GitHub Actions; do not mark as verified until the run completes.
- Cargo.lock: not yet committed; dependency resolution is not yet locked.

## Implemented in source

- Tauri 2 application shell and Rust app_info command.
- Linux child webview using Tauri/Wry's system WebKitGTK renderer.
- Browser chrome remains in the trusted local UI; website content is rendered in a separate child webview.
- HTTP/HTTPS navigation with HTTPS default for bare hostnames.
- DuckDuckGo search for input containing whitespace.
- Rust URL validation rejects unsupported schemes, missing hosts, and embedded credentials.
- Navigation callback rechecks HTTP/HTTPS top-level navigation.
- Back, forward, reload, and start-page controls.
- Page-load and document-title events are sent to the local UI.
- New-window requests are denied; browser permission requests are denied pending a permission UI.
- Unit tests cover URL normalization, search conversion, and rejected schemes/credentials.

## Platform and security limitations

- Tauri child webviews are an unstable API. On Linux, child webviews are currently supported on X11 only; Wayland is not supported by this embedding approach.
- The current milestone is not a cross-platform browser implementation.
- Remote-page IPC isolation must be verified with a runtime security test before release. Do not add remote-origin capabilities.
- Downloads, popup-to-tab routing, certificate error UX, bookmarks, history, private sessions, cookie/site-data controls, tracker blocking, and DoH are not implemented.
- No claim of complete fingerprinting protection or anonymity.
- CI compilation does not prove interactive GUI behavior; manual X11 testing is still required.

## Next tasks

1. Confirm CI passes and commit Cargo.lock using a real Rust build environment.
2. Launch on Debian 12 + XFCE/X11 and test navigation, back/forward/reload, resizing, redirects, and blocked schemes.
3. Verify remote pages cannot invoke privileged Tauri commands or access local app APIs.
4. Implement a deliberate popup/download policy and certificate-error UX.
5. Design a Wayland-compatible renderer architecture before claiming Wayland support.

## Session log — Phase 1 renderer integration

- Added a Linux child webview and Rust navigation commands.
- Added URL validation and basic navigation controls.
- Added load/title events and deny-by-default popup/permission behavior.
- CI and manual GUI/security verification are pending.
