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

- [ ] Pin a Servo git revision and compatible Rust toolchain.
- [ ] Record the exact MSVC, Windows SDK, GStreamer and graphics dependencies.
- [ ] Build Servo for Windows x64 using a reproducible setup.
- [ ] Add a dedicated `nivora-servo` crate using Servo's public embedding API.
- [ ] Implement `EventLoopWaker` without busy polling.
- [ ] Implement a minimal `ServoDelegate` and `WebViewDelegate`.
- [ ] Implement or adapt a supported `RenderingContext`.
- [ ] Create and present a WebView.
- [ ] Load local HTML and a live HTTPS page.
- [ ] Verify title/load notifications, navigation, reload and history traversal.
- [ ] Forward keyboard, pointer and wheel input.
- [ ] Verify resize, DPI, focus, visibility and teardown.
- [ ] Integrate the rendering surface with the existing Slint chrome on Windows.
- [ ] Add a native Windows CI job that compiles and launches the Servo host.

**Acceptance gate:** a Windows x64 prototype visibly renders and navigates real web content through Servo, with repeatable startup/shutdown and no WebKit, Chromium, CEF or WebView2 runtime.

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

**Current milestone:** Milestone 1 — Servo feasibility and Windows proof of concept. The repository audit is complete; the Servo adapter and native rendering integration are not yet implemented.
