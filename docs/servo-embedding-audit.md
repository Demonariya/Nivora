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
