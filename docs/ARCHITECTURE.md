# Architecture (Initial Proposal)

This document describes the intended initial architecture, not a claim that the components already exist.

## High-level design

```text
Mora Browser Desktop
├── UI layer
│   ├── Window chrome (tabs, toolbar, menus, settings)
│   └── Tauri frontend assets
├── Rust application core
│   ├── Application state and commands
│   ├── Navigation policy and permission mediation
│   ├── Bookmarks / history / downloads services
│   ├── Privacy filter and settings services
│   └── Persistence boundary
├── Tauri 2 bridge
└── Linux system WebView
    └── WebKitGTK renders websites
```

## Component boundaries

### Rust core
Owns privileged application behavior, validation, filesystem access, persistence, download coordination, and narrowly scoped UI commands. Keep command inputs validated and avoid exposing arbitrary filesystem or shell access to web content.

### UI
Owns presentation and user interaction. Keep the visual language minimal and responsive. The UI must not be treated as a security boundary.

### Web rendering
The initial Linux renderer is the host's WebKitGTK WebView through Tauri. It is separate from the Rust application core. WebKitGTK version and behavior vary by distribution updates; document tested versions.

### Persistence
Use a dedicated application data directory and least-privilege file access. SQLite is the proposed store for bookmarks/history/settings if it is justified. Never import or modify another browser's profile automatically.

## Security requirements

- Treat all website content as untrusted.
- Keep Tauri capabilities and IPC commands minimal and explicit.
- Never expose arbitrary shell execution to website content.
- Validate and normalize navigation targets; handle external schemes deliberately.
- Restrict filesystem access to explicit user-selected paths and app-owned storage.
- Require clear user intent for downloads and permission grants.
- Separate private-session data from persistent profile storage.
- Provide reliable controls to clear history, cookies, cache, and site data where supported.
- Keep dependencies patched and review security advisories.
- Do not promise complete fingerprinting protection or anonymity.

## Performance requirements

- Measure startup, idle memory, and multi-tab behavior before claiming improvements.
- Avoid expensive work on the UI thread.
- Defer nonessential tab initialization where supported.
- Make memory-saving behavior reversible and avoid discarding unsaved user work.
- Prefer native/system components where they reduce packaging overhead, while documenting system dependency requirements.

## Future engine evaluation

Servo is a potential research direction, not a committed replacement. Before adopting it, verify current embedding APIs, platform support, web compatibility, security maintenance, accessibility, and packaging. Maintain a working fallback until a replacement is proven.
