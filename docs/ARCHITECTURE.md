# Architecture

## Current implementation

~~~text
Mora Browser
├── Tauri 2 desktop shell (trusted local UI)
├── Rust application core
│   ├── URL normalization and validation
│   ├── Navigation commands
│   └── Renderer lifecycle commands
├── Linux web-content child webview (WebKitGTK via Tauri/Wry)
│   └── Untrusted HTTP(S) website content
└── Local UI assets
    ├── HTML
    ├── CSS
    └── JavaScript
~~~

On Linux, the website surface is a separate Tauri child webview. It is created below the browser chrome and hidden until a URL is submitted. Tauri/Wry uses the system WebKitGTK runtime on Linux; Rust is the application and policy layer, not the HTML rendering engine.

**Platform limitation:** Tauri's child-webview API is marked unstable and Linux child webviews are currently supported on X11, not Wayland. The first implementation therefore targets Debian 12 + XFCE/X11. Wayland support needs a different embedding strategy and must not be assumed.

## Navigation policy

- Bare hostnames are normalized to HTTPS.
- Text containing whitespace is submitted to DuckDuckGo as a search query.
- Only HTTP and HTTPS URLs with a host are accepted.
- Embedded URL credentials are rejected.
- The webview navigation callback rechecks every top-level navigation and blocks non-HTTP(S) schemes.
- New-window requests are denied for now; popup-to-tab routing is not implemented.
- Browser permission requests are denied by default until per-site permission UI exists.
- Back, forward, reload, and return-to-start-page are exposed through Rust commands.

## Security boundary and remaining review

Website content is untrusted. The child webview is a distinct webview label and receives no explicit remote capabilities in this repository. Do not add remote-origin IPC capabilities or expose filesystem, shell, or privileged browser commands to website origins. Tauri/Wry's internal IPC behavior for remote pages must be verified with a runtime security test before release; the navigation callback alone is not a complete security boundary.

Downloads, popup routing, certificate-error UX, cookie controls, site-data clearing, private sessions, and per-site permission prompts are not implemented. Do not claim complete fingerprinting protection or anonymity.

## Performance requirements

Measure startup, idle memory, and multi-tab behavior before claiming improvements. Avoid expensive work on the UI thread and do not discard unsaved user work.

## Engine research

Servo remains an experimental research option. Evaluate embedding maturity, compatibility, security maintenance, accessibility, and packaging before adoption.
