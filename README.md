# NIVORA

[![Made with Slint](https://raw.githubusercontent.com/slint-ui/slint/v1.19.1/logo/MadeWithSlint-logo-whitebg.png)](https://slint.dev/)

A lightweight, privacy-focused Windows browser built with Rust and Slint, with **Servo as its approved rendering engine**.

NIVORA is not a Chromium-based browser. Chromium, CEF, WebView2 and WebKit are not approved rendering backends. The current repository still contains legacy WebKit/CEF experiments from earlier architecture iterations; they are migration work to be retired, not product fallbacks. **Servo embedding is not yet complete**, and the application must not be described as a working Servo browser until the Windows proof of concept passes.

## Product direction

- Rust-first native Windows application.
- Servo for HTML, CSS, JavaScript and page rendering.
- Slint for native browser chrome.
- SQLite for persistent browser data.
- An independently implemented WebExtensions compatibility layer as a later milestone. Chrome extensions do not run automatically on Servo.
- No fake feature implementations or unsupported compatibility claims.

## Existing workspace

- `nivora-app` — executable and lifecycle.
- `nivora-ui` — Slint interface and current native window integration.
- `nivora-engine` — engine-neutral browser backend/view facade.
- `nivora-webkit-sys` — legacy WebKit bridge; scheduled for retirement after Servo migration.
- `nivora-cef-sys` — legacy CEF bootstrap experiment; not an approved engine.
- `nivora-storage` — SQLite history primitives.
- `nivora-tabs` — in-memory tab model.

## Current status

The existing Slint shell includes Dark/Light tokens, compact tab/navigation chrome, multiple tabs, keyboard shortcuts, tab reordering, and SQLite history primitives. These are existing source-level capabilities; native renderer behavior must be validated on Windows.

The current application still directly constructs the legacy WebKit engine. An isolated Servo host scaffold now exists at [`tools/servo-poc`](tools/servo-poc/README.md), pinned to Servo revision `538d76323bd54c85d90cc06b73cae9e23709d013` and Rust `1.99.1`. It follows Servo's upstream Winit minimal embedder pattern, forwards native pointer/keyboard/IME events, and is deliberately outside the main workspace. A dedicated [Windows x64 Servo POC workflow](.github/workflows/servo-poc-windows.yml) now builds this target; its first run must complete before compilation can be considered verified.

See the [Servo embedding feasibility audit](docs/servo-embedding-audit.md) and [roadmap](docs/roadmap.md).

## Development requirements

Use the isolated POC's pinned Rust toolchain and Windows MSVC environment for Servo experiments. Servo's Windows build also requires its documented native dependencies and resource packaging. Do not use the old WebKit SDK or CEF SDK as a substitute for Servo.

Until the Servo adapter exists, the existing workspace may still be useful for UI/domain work, but a successful legacy build is not evidence that the approved browser engine works.

## Validation policy

- Run formatting, workspace checks and unit tests for every change.
- Add a real Windows x64 Servo build and runtime test before marking engine integration complete.
- Test actual navigation, input, resize/DPI, frame presentation and shutdown.
- Record limitations explicitly.
- Never claim Chrome extension compatibility based only on package installation; the extension runtime, APIs, background lifecycle, content scripts, permissions and UI require independent implementation and tests.

## License

NIVORA source is MIT-licensed. Servo and all other third-party dependencies retain their own licenses and notices. Review and include all required third-party notices before redistribution.
