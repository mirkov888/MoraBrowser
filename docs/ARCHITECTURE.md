# Architecture

## Current scaffold

~~~text
Mora Browser
├── Tauri 2 desktop shell
├── Rust application core
│   └── app_info command
└── Local UI assets
    ├── HTML
    ├── CSS
    └── JavaScript
~~~

The current start page is a local UI only. It does not render websites or navigate to entered addresses.

## Planned browsing architecture

The initial Linux renderer proposal is system WebKitGTK hosted in the desktop application. WebKitGTK renders web content; Rust owns application state, navigation policy, permissions, persistence, download coordination, and narrowly scoped commands.

A separate web-content surface must be isolated from privileged browser chrome. Do not expose arbitrary filesystem or shell access to websites. Validate all navigation targets and explicitly handle external schemes, popups, downloads, and permission requests.

## Security requirements

- Treat all website content as untrusted.
- Keep Tauri capabilities and IPC commands minimal and explicit.
- Never expose arbitrary shell execution to website content.
- Restrict filesystem access to app-owned storage and user-selected paths.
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
- Prefer system components only when packaging, security-update, and compatibility trade-offs are documented.

## Engine research

Servo remains an experimental research option. Before adopting it, verify current embedding APIs, platform support, web compatibility, security maintenance, accessibility, and packaging. Maintain a working fallback until a replacement is proven.
