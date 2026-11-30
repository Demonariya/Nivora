/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! NIVORA Servo Windows proof of concept.
//!
//! This host follows Servo's upstream Winit example and exercises native
//! pointer, keyboard, navigation, resize, DPI and focus event forwarding.
//!
//! Upstream reference (MPL-2.0):
//! https://github.com/servo/servo/blob/538d76323bd54c85d90cc06b73cae9e23709d013/components/servo/examples/winit_minimal.rs

use std::cell::{Cell, RefCell};
use std::error::Error;
use std::rc::Rc;

use euclid::Scale;
use servo::{
    Code, ImeEvent, InputEvent, Key, KeyState, KeyboardEvent, Location, Modifiers, MouseButton,
    MouseButtonAction, MouseButtonEvent, MouseLeftViewportEvent, MouseMoveEvent, NamedKey, Servo,
    ServoBuilder, WebView, WebViewBuilder, WheelDelta, WheelEvent, WheelMode,
    WindowRenderingContext,
};
use tracing::warn;
use url::Url;
use webrender_api::units::DevicePoint;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, Ime, MouseButton as WinitMouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
use winit::keyboard::{Key as WinitKey, KeyCode, ModifiersState, NamedKey as WinitNamedKey, PhysicalKey};
use winit::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use winit::window::{Window, WindowAttributes, WindowId};

fn main() -> Result<(), Box<dyn Error>> {
    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .expect("failed to install rustls crypto provider");

    let event_loop = EventLoop::<WakerEvent>::with_user_event().build()?;
    let mut app = App::new(&event_loop);
    event_loop.run_app(&mut app)?;
    Ok(())
}

struct AppState {
    window: Window,
    servo: Servo,
    rendering_context: Rc<WindowRenderingContext>,
    webviews: RefCell<Vec<WebView>>,
    pointer_position: Cell<DevicePoint>,
    modifiers: Cell<ModifiersState>,
}

impl AppState {
    fn active_webview(&self) -> Option<WebView> {
        self.webviews.borrow().last().cloned()
    }

    fn forward_keyboard(&self, event: &winit::event::KeyEvent, state: ElementState) {
        let Some(webview) = self.active_webview() else {
            return;
        };

        let key = match &event.logical_key {
            WinitKey::Character(value) => Key::Character(value.to_string()),
            WinitKey::Named(named) => Key::Named(match named {
                WinitNamedKey::Enter => NamedKey::Enter,
                WinitNamedKey::Escape => NamedKey::Escape,
                WinitNamedKey::Backspace => NamedKey::Backspace,
                WinitNamedKey::Tab => NamedKey::Tab,
                WinitNamedKey::Delete => NamedKey::Delete,
                WinitNamedKey::ArrowDown => NamedKey::ArrowDown,
                WinitNamedKey::ArrowLeft => NamedKey::ArrowLeft,
                WinitNamedKey::ArrowRight => NamedKey::ArrowRight,
                WinitNamedKey::ArrowUp => NamedKey::ArrowUp,
                WinitNamedKey::Home => NamedKey::Home,
                WinitNamedKey::End => NamedKey::End,
                WinitNamedKey::PageDown => NamedKey::PageDown,
                WinitNamedKey::PageUp => NamedKey::PageUp,
                WinitNamedKey::Insert => NamedKey::Insert,
                WinitNamedKey::F5 => NamedKey::F5,
                WinitNamedKey::F12 => NamedKey::F12,
                _ => NamedKey::Unidentified,
            }),
            WinitKey::Dead(_) | WinitKey::Unidentified(_) => {
                Key::Named(NamedKey::Unidentified)
            }
        };

        let modifiers = servo_modifiers(self.modifiers.get());

        let key_state = match state {
            ElementState::Pressed => KeyState::Down,
            ElementState::Released => KeyState::Up,
        };

        webview.notify_input_event(InputEvent::Keyboard(KeyboardEvent::new_without_event(
            key_state,
            key,
            physical_code(event),
            Location::Standard,
            modifiers,
            event.repeat,
            false,
        )));
    }
}

fn physical_code(event: &winit::event::KeyEvent) -> Code {
    let PhysicalKey::Code(code) = event.physical_key else {
        return Code::Unidentified;
    };
    match code {
        KeyCode::KeyA => Code::KeyA,
        KeyCode::KeyB => Code::KeyB,
        KeyCode::KeyC => Code::KeyC,
        KeyCode::KeyD => Code::KeyD,
        KeyCode::KeyE => Code::KeyE,
        KeyCode::KeyF => Code::KeyF,
        KeyCode::KeyG => Code::KeyG,
        KeyCode::KeyH => Code::KeyH,
        KeyCode::KeyI => Code::KeyI,
        KeyCode::KeyJ => Code::KeyJ,
        KeyCode::KeyK => Code::KeyK,
        KeyCode::KeyL => Code::KeyL,
        KeyCode::KeyM => Code::KeyM,
        KeyCode::KeyN => Code::KeyN,
        KeyCode::KeyO => Code::KeyO,
        KeyCode::KeyP => Code::KeyP,
        KeyCode::KeyQ => Code::KeyQ,
        KeyCode::KeyR => Code::KeyR,
        KeyCode::KeyS => Code::KeyS,
        KeyCode::KeyT => Code::KeyT,
        KeyCode::KeyU => Code::KeyU,
        KeyCode::KeyV => Code::KeyV,
        KeyCode::KeyW => Code::KeyW,
        KeyCode::KeyX => Code::KeyX,
        KeyCode::KeyY => Code::KeyY,
        KeyCode::KeyZ => Code::KeyZ,
        KeyCode::Digit0 => Code::Digit0,
        KeyCode::Digit1 => Code::Digit1,
        KeyCode::Digit2 => Code::Digit2,
        KeyCode::Digit3 => Code::Digit3,
        KeyCode::Digit4 => Code::Digit4,
        KeyCode::Digit5 => Code::Digit5,
        KeyCode::Digit6 => Code::Digit6,
        KeyCode::Digit7 => Code::Digit7,
        KeyCode::Digit8 => Code::Digit8,
        KeyCode::Digit9 => Code::Digit9,
        KeyCode::Enter => Code::Enter,
        KeyCode::Escape => Code::Escape,
        KeyCode::Backspace => Code::Backspace,
        KeyCode::Tab => Code::Tab,
        KeyCode::Space => Code::Space,
        KeyCode::ArrowDown => Code::ArrowDown,
        KeyCode::ArrowLeft => Code::ArrowLeft,
        KeyCode::ArrowRight => Code::ArrowRight,
        KeyCode::ArrowUp => Code::ArrowUp,
        KeyCode::Home => Code::Home,
        KeyCode::End => Code::End,
        KeyCode::PageDown => Code::PageDown,
        KeyCode::PageUp => Code::PageUp,
        KeyCode::Insert => Code::Insert,
        KeyCode::Delete => Code::Delete,
        KeyCode::F1 => Code::F1,
        KeyCode::F2 => Code::F2,
        KeyCode::F3 => Code::F3,
        KeyCode::F4 => Code::F4,
        KeyCode::F5 => Code::F5,
        KeyCode::F6 => Code::F6,
        KeyCode::F7 => Code::F7,
        KeyCode::F8 => Code::F8,
        KeyCode::F9 => Code::F9,
        KeyCode::F10 => Code::F10,
        KeyCode::F11 => Code::F11,
        KeyCode::F12 => Code::F12,
        KeyCode::ShiftLeft => Code::ShiftLeft,
        KeyCode::ShiftRight => Code::ShiftRight,
        KeyCode::ControlLeft => Code::ControlLeft,
        KeyCode::ControlRight => Code::ControlRight,
        KeyCode::AltLeft => Code::AltLeft,
        KeyCode::AltRight => Code::AltRight,
        KeyCode::SuperLeft => Code::MetaLeft,
        KeyCode::SuperRight => Code::MetaRight,
        _ => Code::Unidentified,
    }
}

fn servo_modifiers(state: ModifiersState) -> Modifiers {
    let mut modifiers = Modifiers::empty();
    if state.shift_key() {
        modifiers |= Modifiers::SHIFT;
    }
    if state.control_key() {
        modifiers |= Modifiers::CONTROL;
    }
    if state.alt_key() {
        modifiers |= Modifiers::ALT;
    }
    if state.super_key() {
        modifiers |= Modifiers::META;
    }
    modifiers
}

impl servo::WebViewDelegate for AppState {
    fn notify_new_frame_ready(&self, _: WebView) {
        self.window.request_redraw();
    }
}

enum App {
    Initial(Waker),
    Running(Rc<AppState>),
}

impl App {
    fn new(event_loop: &EventLoop<WakerEvent>) -> Self {
        Self::Initial(Waker::new(event_loop))
    }

    fn create_browser_window(&mut self, event_loop: &ActiveEventLoop) {
        let Self::Initial(waker) = self else {
            return;
        };

        let display_handle = event_loop
            .display_handle()
            .expect("failed to obtain display handle");
        let window = event_loop
            .create_window(
                WindowAttributes::default()
                    .with_title("NIVORA — Servo Proof of Concept")
                    .with_inner_size(winit::dpi::LogicalSize::new(1280.0, 800.0)),
            )
            .expect("failed to create native window");
        let window_handle = window
            .window_handle()
            .expect("failed to obtain window handle");

        let rendering_context = Rc::new(
            WindowRenderingContext::new(display_handle, window_handle, window.inner_size())
                .expect("failed to create Servo rendering context"),
        );
        let _ = rendering_context.make_current();

        let servo = ServoBuilder::default()
            .event_loop_waker(Box::new(waker.clone()))
            .build();
        servo.setup_logging();

        let state = Rc::new(AppState {
            window,
            servo,
            rendering_context,
            webviews: RefCell::default(),
            pointer_position: Cell::new(DevicePoint::default()),
            modifiers: Cell::new(ModifiersState::default()),
        });

        let initial_url = std::env::args()
            .nth(1)
            .unwrap_or_else(|| "https://example.com/".to_owned());
        let url = Url::parse(&initial_url).unwrap_or_else(|error| {
            eprintln!("Invalid initial URL '{initial_url}': {error}; loading example.com");
            Url::parse("https://example.com/").expect("static URL is valid")
        });

        let webview = WebViewBuilder::new(&state.servo, state.rendering_context.clone())
            .url(url)
            .hidpi_scale_factor(Scale::new(state.window.scale_factor() as f32))
            .delegate(state.clone())
            .build();

        state.webviews.borrow_mut().push(webview);
        *self = Self::Running(state);
    }
}

impl ApplicationHandler<WakerEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.create_browser_window(event_loop);
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, _event: WakerEvent) {
        if let Self::Running(state) = self {
            state.servo.spin_event_loop();
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                if let Self::Running(state) = self {
                    if let Some(webview) = state.active_webview() {
                        webview.paint();
                        state.rendering_context.present();
                    }
                }
            }
            WindowEvent::Resized(size) => {
                if let Self::Running(state) = self {
                    if let Some(webview) = state.active_webview() {
                        webview.resize(size);
                    }
                }
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                if let Self::Running(state) = self {
                    if let Some(webview) = state.active_webview() {
                        webview.set_hidpi_scale_factor(Scale::new(scale_factor as f32));
                        let size = state.window.inner_size();
                        webview.resize(size);
                    }
                }
            }
            WindowEvent::Focused(focused) => {
                if let Self::Running(state) = self {
                    if let Some(webview) = state.active_webview() {
                        webview.set_focused(focused);
                    }
                }
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                if let Self::Running(state) = self {
                    state.modifiers.set(modifiers.state());
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                if let Self::Running(state) = self {
                    let point = DevicePoint::new(position.x as f32, position.y as f32);
                    state.pointer_position.set(point);
                    if let Some(webview) = state.active_webview() {
                        webview.notify_input_event(InputEvent::MouseMove(MouseMoveEvent::new(point.into())));
                    }
                }
            }
            WindowEvent::CursorLeft { .. } => {
                if let Self::Running(state) = self {
                    if let Some(webview) = state.active_webview() {
                        webview.notify_input_event(InputEvent::MouseLeftViewport(
                            MouseLeftViewportEvent::default(),
                        ));
                    }
                }
            }
            WindowEvent::MouseInput { state: button_state, button, .. } => {
                if let Self::Running(state) = self {
                    let button = match button {
                        WinitMouseButton::Left => MouseButton::Primary,
                        WinitMouseButton::Middle => MouseButton::Auxiliary,
                        WinitMouseButton::Right => MouseButton::Secondary,
                        WinitMouseButton::Back => MouseButton::Back,
                        WinitMouseButton::Forward => MouseButton::Forward,
                        WinitMouseButton::Other(value) => MouseButton::Other(value),
                    };
                    let action = match button_state {
                        ElementState::Pressed => MouseButtonAction::Down,
                        ElementState::Released => MouseButtonAction::Up,
                    };
                    if let Some(webview) = state.active_webview() {
                        webview.notify_input_event(InputEvent::MouseButton(MouseButtonEvent::new(
                            action,
                            button,
                            state.pointer_position.get().into(),
                        )));
                    }
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                if let Self::Running(state) = self {
                    if let Some(webview) = state.active_webview() {
                        let (x, y, mode) = match delta {
                            MouseScrollDelta::LineDelta(dx, dy) => (
                                (dx * 76.0) as f64,
                                (dy * 76.0) as f64,
                                WheelMode::DeltaLine,
                            ),
                            MouseScrollDelta::PixelDelta(delta) => {
                                (delta.x, delta.y, WheelMode::DeltaPixel)
                            }
                        };

                        webview.notify_input_event(InputEvent::Wheel(WheelEvent::new(
                            WheelDelta { x, y, z: 0.0, mode },
                            state.pointer_position.get().into(),
                            servo_modifiers(state.modifiers.get()),
                        )));
                    }
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let Self::Running(state) = self {
                    let mut handled_shortcut = false;
                    if event.state == ElementState::Pressed {
                        let modifiers = state.modifiers.get();
                        match (&event.logical_key, modifiers) {
                            (WinitKey::Named(WinitNamedKey::ArrowLeft), value) if value.alt_key() => {
                                if let Some(webview) = state.active_webview() {
                                    if webview.can_go_back() {
                                        webview.go_back(1);
                                    }
                                }
                                handled_shortcut = true;
                            }
                            (WinitKey::Named(WinitNamedKey::ArrowRight), value) if value.alt_key() => {
                                if let Some(webview) = state.active_webview() {
                                    if webview.can_go_forward() {
                                        webview.go_forward(1);
                                    }
                                }
                                handled_shortcut = true;
                            }
                            (WinitKey::Character(value), modifiers)
                                if value.eq_ignore_ascii_case("r") && modifiers.control_key() =>
                            {
                                if let Some(webview) = state.active_webview() {
                                    webview.reload();
                                }
                                handled_shortcut = true;
                            }
                            _ => {}
                        }
                    }
                    if !handled_shortcut {
                        state.forward_keyboard(&event, event.state);
                    }
                }
            }
            WindowEvent::Ime(Ime::Commit(text)) => {
                if let Self::Running(state) = self {
                    if let Some(webview) = state.active_webview() {
                        webview.notify_input_event(InputEvent::Ime(ImeEvent::Commit(text)));
                    }
                }
            }
            _ => {}
        }

        // Servo's embedder contract requires queued WebView/input operations to
        // be followed by event-loop processing on the host thread.
        if let Self::Running(state) = self {
            state.servo.spin_event_loop();
        }
    }
}

#[derive(Clone)]
struct Waker(EventLoopProxy<WakerEvent>);

#[derive(Debug)]
struct WakerEvent;

impl Waker {
    fn new(event_loop: &EventLoop<WakerEvent>) -> Self {
        Self(event_loop.create_proxy())
    }
}

impl embedder_traits::EventLoopWaker for Waker {
    fn clone_box(&self) -> Box<dyn embedder_traits::EventLoopWaker> {
        Box::new(self.clone())
    }

    fn wake(&self) {
        if let Err(error) = self.0.send_event(WakerEvent) {
            warn!(?error, "failed to wake winit event loop");
        }
    }
}
