# NIVORA Servo POC (Windows x64)

This is the first isolated Servo host prototype for NIVORA. It intentionally does **not** link Slint yet. The goal is to prove that the pinned upstream Servo revision can build, start, create a WebView, render frames, handle native input, resize, and shut down in a minimal native Windows host before adding Slint event-loop and surface-sharing complexity.

## Pinned upstream

- Servo repository: https://github.com/servo/servo
- Exact revision: `538d76323bd54c85d90cc06b73cae9e23709d013`
- Servo crate version at that revision: `0.8.0`
- Required Rust toolchain: `1.99.1`
- Upstream reference implementation: [components/servo/examples/winit_minimal.rs](https://github.com/servo/servo/blob/538d76323bd54c85d90cc06b73cae9e23709d013/components/servo/examples/winit_minimal.rs)
- Windows graphics feature: `no-wgl`, matching Servo's Windows servoshell target configuration.

The prototype uses Servo's public embedding API and the upstream minimal Winit pattern. Servo is MPL-2.0; preserve its license and required notices when redistributing derived code.

## Windows prerequisites

Use a 64-bit Windows development environment with:

- Visual Studio 2022 Build Tools, including the MSVC C++ build tools.
- A Windows 10/11 SDK supported by the installed MSVC toolset.
- Git and Rustup.
- The native dependencies required by the pinned Servo revision. Consult the [Servo Windows build guide](https://book.servo.org/building/windows.html) and install its documented MSVC/media packages where required. Do not assume that the older WebKit SDK or CEF SDK satisfies Servo dependencies.

The upstream Servo checkout pins Rust `1.99.1`. The nested `rust-toolchain.toml` pins this isolated POC to that version without changing NIVORA's root workspace toolchain.

## Build and run (PowerShell)

From the NIVORA repository root, enter the nested directory first. Rustup selects the toolchain from the current working directory; passing a nested manifest path from the root would still select the root workspace toolchain.

```powershell
Push-Location .\tools\servo-poc
rustup show active-toolchain
rustc --version
cargo build
cargo run -- https://example.com/
Pop-Location
```

The first build is expected to be large: Servo compiles a substantial browser engine and its rendering/JavaScript dependencies. Do not interrupt the first dependency build unless necessary.

## Current scope

Implemented in source:

- Native Winit window creation.
- Servo initialization with the pinned upstream revision.
- Rustls AWS-LC crypto provider initialization.
- Servo `WindowRenderingContext`.
- WebView creation and initial URL loading.
- Event-loop wakeup via Servo's `EventLoopWaker` contract (no timer-based busy polling), with `Servo::spin_event_loop` called after host window/input event dispatch.
- Frame notification, paint and present.
- Window resize forwarding.
- Mouse pointer movement, leave-viewport, and primary/auxiliary/secondary/back/forward button forwarding.
- Common logical keys and physical codes, including modifier and repeat metadata.
- IME committed-text forwarding.
- Alt+Left / Alt+Right history navigation and Ctrl+R reload shortcuts.
- HiDPI scale-factor updates and focus forwarding.
- Mouse-wheel forwarding at the current pointer location with modifier-aware deltas.
- Initial URL argument with a safe example.com fallback.

Not implemented or verified yet:

- Complete physical-key/location mapping and IME composition/preedit handling (the POC currently maps common physical codes and forwards committed IME text).
- URL/title/load UI and editable address-bar input.
- GPU/software fallback and device-loss recovery.
- Clean repeated create/destroy and crash recovery.
- Slint surface and event-loop integration.
- Windows build/runtime success in CI or on a developer machine.

A source file existing is not proof that it compiles or renders. Keep every acceptance gate unchecked until the exact Windows build/run has been executed and its logs recorded.

## Next integration gate

1. Build and run this isolated POC on Windows x64.
2. Fix API/build/runtime issues against the pinned Servo revision.
3. Validate pointer, keyboard, IME and navigation forwarding against real pages.
4. Measure resize/DPI and teardown behavior.
5. Only then prototype Slint integration; do not prematurely add Servo to the main workspace or change the root MSRV.
