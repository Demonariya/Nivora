# Servo Embedding Feasibility Audit

**Decision:** Servo is the only approved rendering engine for the NIVORA product direction. Chromium, CEF, WebView2, WebKit and other Chromium/WebKit-derived engines are out of scope.

**Audit date:** 2026-11-30  
**Repository baseline:** `main`, commit `815d4d0e103f5bc88171794f23169cdf23635303`

## Executive result

Servo exposes a real Rust embedding surface, including `ServoBuilder`, `Servo`, `WebViewBuilder`, `WebView`, `RenderingContext`, `WebViewDelegate` and `EventLoopWaker`. Its documented lifecycle requires the embedder to integrate Servo's event processing with the host event loop, provide a rendering context, create WebViews, forward input, and paint/present frames.

This is a viable technical direction, but it is not a drop-in replacement for the repository's current native child-HWND WebKit bridge. The Servo embedding documentation explicitly describes itself as sparse and a work in progress. The recommended desktop reference application is servoshell; the Windows build and runtime integration must be proven on the target toolchain before any product-level claims are made.

## Existing repository facts

The current `main` branch contains:

- A Rust workspace and Slint native browser chrome.
- `nivora-engine` engine-neutral backend/view traits.
- `nivora-webkit-sys` and WebKit WinCairo C++/Rust bridge.
- `nivora-cef-sys` and a CEF bootstrap experiment.
- SQLite history primitives and an in-memory multi-tab model.
- CI checks for host Rust and Windows Rust type-checking.

The current default UI feature is still `webkit`; the browser app still constructs `WebKitEngine` directly. CEF initialization/embedding is incomplete and is not a valid production engine. Neither implementation satisfies the approved Servo-only product direction.

## Official Servo embedding model

The current Servo crate documentation describes this sequence:

1. Implement `EventLoopWaker`; its `wake` method must arrange for `Servo::spin_event_loop` to run.
2. Construct Servo using `ServoBuilder`, optionally registering a `ServoDelegate`.
3. Provide a `RenderingContext` implementation, or use one of Servo's provided window/offscreen/software contexts where appropriate.
4. Create each `WebView` through `WebViewBuilder`, supplying a `WebViewDelegate`. At minimum, `notify_new_frame_ready` must schedule repaint, call `WebView::paint`, and present the rendering context.
5. Forward host input events to the appropriate WebView and call `Servo::spin_event_loop` after actions that enqueue Servo work.

The public API also exposes WebView operations for navigation, reload, visibility, resizing, focus, input and navigation history. This provides a credible foundation for NIVORA's engine adapter without inventing a private browser protocol.

## Windows and build constraints

- Servo lists 64-bit Windows as a supported development platform.
- The embedding chapter is explicitly a work in progress; embedding consumers may need to reproduce parts of Servo's `mach` build environment.
- The Servo book documents Windows media dependencies and points to its MSVC dependency package (GStreamer 1.22.8 in the current chapter).
- Resource packaging must be decided: Servo can bake default resources into the binary, or the embedder can supply a resource reader when disabling the baked-in resource feature.
- The exact Servo revision, Rust toolchain, MSVC toolset, Windows SDK, GStreamer package, graphics backend and resource strategy must be pinned by the proof of concept.

## Slint integration risk

The current NIVORA UI embeds WebKit as a native child HWND and updates its position using Slint geometry. Servo's public embedding model instead renders through a `RenderingContext` that the embedder manages and presents.

Therefore, reusing the existing child-HWND strategy is not assumed to work. The proof of concept must determine whether NIVORA should:

- Integrate Servo's rendering context with a Slint-compatible graphics surface; or
- Host Servo in a dedicated native rendering surface coordinated with Slint's window and event loop.

The choice must be based on a working Windows prototype. Avoid running two competing UI event loops or presenting from the wrong thread. Input, DPI, resize, focus, occlusion, frame scheduling and teardown must be tested.

## Approved architecture direction

- Keep Slint as the native browser chrome.
- Add a dedicated `nivora-servo` adapter crate around Servo's supported public embedding API.
- Keep browser-core contracts engine-neutral; do not leak Servo types into tab, storage or UI domain models.
- Treat Servo and WebView lifetimes as UI/render-thread-affine until upstream guarantees otherwise.
- Use Servo's event-loop waker to schedule event processing; do not poll with an arbitrary high-frequency timer.
- Keep extension compatibility as a separate future subsystem. Servo does not automatically provide Chrome's extension runtime.
- Retire WebKit and CEF code after the Servo prototype has demonstrated a viable replacement and the migration is covered by CI. They must not remain selectable production fallbacks.

## Proof-of-concept acceptance gates

- [ ] Pin a Servo revision and compatible Rust toolchain.
- [ ] Build Servo for Windows x64 using a documented, reproducible dependency setup.
- [ ] Start and shut down Servo from a minimal Rust host.
- [ ] Create a WebView using the public builder API.
- [ ] Render and present a local HTML page and a live HTTPS page.
- [ ] Navigate, reload, traverse history and receive title/load notifications.
- [ ] Forward keyboard, pointer, wheel and touchpad input correctly.
- [ ] Resize and change DPI without stale surfaces or incorrect scaling.
- [ ] Integrate frame scheduling with the host event loop without busy polling.
- [ ] Validate GPU initialization, software fallback behavior and clean teardown.
- [ ] Demonstrate the Servo surface hosted alongside Slint chrome on Windows.
- [ ] Add Windows CI that compiles the actual adapter (not only a target type-check).

No item above is marked complete until it has been executed and the logs or repeatable test are available.

## References

- Servo crate embedding instructions: https://doc.servo.org/servo/
- Servo embedding overview: https://book.servo.org/embedding/overview.html
- Servo WebView source: https://github.com/servo/servo/blob/main/components/servo/webview.rs
- Servo project platform and embedding overview: https://servo.org/
- Servo desktop reference browser: https://github.com/servo/servo/tree/main/ports/servoshell


## Source-level prototype findings (verified 2026-11-30)

The upstream Servo source was inspected directly at revision `538d76323bd54c85d90cc06b73cae9e23709d013`.

- Servo's upstream `components/servo/examples/winit_minimal.rs` is a concrete minimal embedder. It creates a Winit event loop/window, constructs `WindowRenderingContext`, creates Servo with `ServoBuilder`, creates a WebView with `WebViewBuilder`, paints on redraw and calls `RenderingContext::present`.
- The example's event-loop waker posts a Winit user event; the user-event handler then calls `Servo::spin_event_loop`. This confirms that event-loop integration is an explicit part of the embedder contract.
- The example uses a Winit-owned window. It does not demonstrate embedding Servo into an existing Slint-owned HWND.
- Servo's current `rust-toolchain.toml` at that revision specifies Rust `1.99.1`. The NIVORA workspace currently declares Rust `1.88`; this is a toolchain compatibility gate, not something to silently override. The exact Servo release/toolchain pairing must be tested before changing the repository's MSRV.
- The Servo workspace package version at the inspected revision is `0.8.0`. The upstream revision and package version are related evidence, but a release crate and the moving `main` branch must not be treated as interchangeable.
- Servo's Windows servoshell manifest enables the `no-wgl` feature for its Windows target. NIVORA's proof of concept must follow the supported Windows graphics configuration rather than copying Linux/macOS defaults.

### Integration conclusion

The first prototype should initially reproduce the upstream Winit minimal embedder as a standalone Windows x64 executable using the exact pinned Servo source/toolchain. This isolates Servo build and rendering viability from Slint integration.

Only after that baseline works should a second prototype attempt to share the Slint-owned native window/rendering surface. This sequencing prevents a Slint event-loop or HWND integration failure from being misdiagnosed as a Servo engine failure.

Upstream reference files:

- Minimal embedder: https://github.com/servo/servo/blob/538d76323bd54c85d90cc06b73cae9e23709d013/components/servo/examples/winit_minimal.rs
- Servo crate manifest: https://github.com/servo/servo/blob/538d76323bd54c85d90cc06b73cae9e23709d013/components/servo/Cargo.toml
- Servo workspace toolchain: https://github.com/servo/servo/blob/538d76323bd54c85d90cc06b73cae9e23709d013/rust-toolchain.toml
- Windows servoshell features: https://github.com/servo/servo/blob/538d76323bd54c85d90cc06b73cae9e23709d013/ports/servoshell/Cargo.toml


## NIVORA isolated POC scaffold (2026-11-30)

An initial standalone host has been added at `tools/servo-poc`. It is intentionally outside the root Cargo workspace so that the Servo-required Rust `1.99.1` toolchain does not silently raise the existing workspace's declared Rust `1.88` MSRV.

The POC pins Servo source revision `538d76323bd54c85d90cc06b73cae9e23709d013` and follows the upstream `components/servo/examples/winit_minimal.rs` structure. It currently contains:

- A Winit native window and event loop.
- Rustls AWS-LC provider initialization.
- Servo `ServoBuilder` and `EventLoopWaker`, with event-loop processing after host event dispatch.
- Servo `WindowRenderingContext`.
- A `WebViewBuilder` and minimal `WebViewDelegate`.
- Frame notification, `WebView::paint` and rendering-context presentation.
- Window resize, HiDPI scale-factor and focus forwarding.
- Mouse pointer movement, viewport-leave, button and wheel forwarding.
- Common logical keys and physical key codes, modifier/repeat metadata, committed IME text, Alt+Left/Right history navigation and Ctrl+R reload.
- A command-line initial URL with an `https://example.com/` default.

The scaffold is **not yet compiled or executed**. No Windows build, successful navigation, visible frame, GPU initialization, or shutdown result is claimed. The expanded pointer/keyboard/navigation path is still source-only and uncompiled. Full physical-key mapping, IME composition/preedit, title/load UI, Slint integration and Windows CI remain open.

Build instructions and the current scope are in [`tools/servo-poc/README.md`](../tools/servo-poc/README.md). The isolated crate has its own Rust toolchain pin and uses Servo's Windows `no-wgl` feature, matching the upstream Windows servoshell manifest at the pinned revision.

A dedicated GitHub Actions workflow now targets a native Windows x64 build of this isolated POC. The next evidence-producing gate is its first completed run; fix any actual compiler/API/dependency errors before attempting Slint integration.
