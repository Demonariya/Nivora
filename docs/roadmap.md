# Roadmap and implementation status

Status labels describe evidence in this repository, not intended work. This roadmap supersedes the previous WebKit/CEF engine-selection plan. The approved product engine is Servo only.

## Milestone 0 — existing repository baseline

- [x] Public GitHub repository and `main` branch.
- [x] Rust workspace and Slint native browser chrome.
- [x] Engine-neutral backend/view abstraction exists in `nivora-engine`.
- [x] SQLite history primitives and in-memory tab model exist.
- [x] Existing host Rust formatting/check/test CI exists.
- [x] Existing Windows Rust type-check job exists (does not prove native Servo compilation).
- [x] Repository audit completed and Servo embedding feasibility documented in `docs/servo-embedding-audit.md`.
- [ ] Remove stale WebKit/CEF production assumptions from architecture and CI after Servo adapter is validated.

## Milestone 1 — Servo feasibility and Windows proof of concept

- [x] Select and pin an exact Servo source revision for the isolated POC: `538d76323bd54c85d90cc06b73cae9e23709d013`.
- [x] Pin the isolated POC Rust toolchain to Servo's upstream `1.99.1`; the root workspace MSRV/toolchain is intentionally unchanged.
- [x] Add an isolated POC under `tools/servo-poc`, outside the main Cargo workspace.
- [x] Implement the upstream Winit event-loop wakeup pattern using Servo's `EventLoopWaker` (source present; compilation not yet verified).
- [x] Add a minimal `WebViewDelegate` and Servo/WebView construction path (source present; compilation not yet verified).
- [x] Use Servo's `WindowRenderingContext` and frame paint/present path (source present; runtime not yet verified).
- [x] Add initial URL argument, window resize forwarding and mouse-wheel forwarding (source present; runtime not yet verified).
- [x] Add pointer movement, viewport-leave and mouse-button forwarding (source present; runtime not yet verified).
- [x] Add common logical-key/physical-code, modifier, repeat and committed-IME forwarding (source present; runtime not yet verified).
- [x] Add Alt+Left/Right history navigation, Ctrl+R reload, focus forwarding and HiDPI scale updates (source present; runtime not yet verified).
- [ ] Install/verify the exact Windows MSVC, Windows SDK and Servo native/media dependencies.
- [ ] Build Servo for Windows x64 from the isolated POC.
- [ ] Run the POC and capture evidence of a local HTML page and a live HTTPS page rendering.
- [ ] Verify title/load notifications, navigation, reload and history traversal.
- [ ] Verify keyboard, pointer, click and committed-IME input on real pages; complete physical-key mapping and IME composition/preedit support.
- [ ] Verify resize, DPI, focus, visibility, GPU behavior and clean teardown.
- [ ] Integrate the rendering surface with the existing Slint chrome on Windows.
- [x] Add a native Windows x64 CI workflow for the actual POC (`.github/workflows/servo-poc-windows.yml`; execution result pending).

**Acceptance gate:** a Windows x64 prototype visibly renders and navigates real web content through Servo, with repeatable startup/shutdown and no WebKit, Chromium, CEF or WebView2 runtime. Source scaffolding does not satisfy this gate.

## Milestone 2 — native browser core

- [x] Existing tab model and Slint tab/navigation chrome (source-level).
- [x] Existing SQLite history primitives (source-level).
- [ ] Replace direct WebKitEngine construction with the Servo backend.
- [ ] Wire per-tab Servo WebView ownership and lifecycle.
- [ ] Persist sessions, bookmarks and preferences in SQLite.
- [ ] Implement downloads and permission prompts.
- [ ] Implement private browsing with isolated ephemeral profile/storage state.
- [ ] Implement website permission and cookie controls.
- [ ] Add crash recovery and safe shutdown.

## Milestone 3 — independent WebExtensions platform

- [ ] Define extension package validation and manifest parsing.
- [ ] Implement extension registry, lifecycle and permission model.
- [ ] Implement isolated extension JavaScript execution contexts.
- [ ] Implement background worker lifecycle appropriate to Manifest V3.
- [ ] Implement content scripts and isolated worlds.
- [ ] Implement extension messaging and storage.
- [ ] Add a strict Rust-to-JavaScript API bridge.
- [ ] Implement Chrome-compatible APIs incrementally with conformance tests.
- [ ] Add extension toolbar popup/options UI.
- [ ] Test Dark Reader, uBlock Origin, Bitwarden, Stylus, Tampermonkey, SponsorBlock and Return YouTube Dislike.
- [ ] Publish an evidence-based compatibility matrix; installation alone is not compatibility.

## Milestone 4 — privacy, performance and product hardening

- [ ] Tracker blocking and per-site privacy controls.
- [ ] Secure DNS and HTTPS upgrade policy.
- [ ] CPU/memory instrumentation and reproducible benchmarks.
- [ ] Cold/warm startup and 5/10/20-tab benchmarks.
- [ ] GPU and media playback validation.
- [ ] Installer, updater and signed release pipeline.
- [ ] Accessibility, DPI and Windows visual QA.
- [ ] Security and dependency audits.

## Migration policy

- Servo is the only approved rendering engine.
- Do not introduce Chromium, CEF, WebView2, WebKit or another engine as a fallback.
- Preserve reusable Slint UI, tab model, storage and engine-neutral contracts.
- Do not delete the old native bridge until the Servo prototype has passed its Windows acceptance gate; after that, retire the legacy code rather than keeping it as a selectable runtime.
- Keep engine-specific types out of browser-domain and UI contracts.
- Never mark a gate complete without executing its validation.

**Current milestone:** Milestone 1 — isolated Servo Windows proof of concept. The source scaffold is committed; Windows compilation and runtime rendering remain unverified.
