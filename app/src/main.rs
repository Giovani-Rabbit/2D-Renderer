use std::{sync::Arc, time::Instant};

use render::Renderer;
use winit::{
    application::ApplicationHandler,
    event::{KeyEvent, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::Window,
};

use crate::{egui_host::EguiHost, settings_ui::SettingsUi};

mod egui_host;
mod settings_ui;

fn main() {
    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Wait);

    let mut app = App::default();
    event_loop.run_app(&mut app).unwrap();
}

#[derive(Default)]
struct App {
    renderer: Option<Renderer>,
    window: Option<Arc<Window>>,
    egui: Option<EguiHost>,
    settings_ui: SettingsUi,
    next_repaint: Option<Instant>,
    frame_count: u32,
}

impl App {
    fn handle_key(&mut self, event_loop: &ActiveEventLoop, code: KeyCode, is_pressed: bool) {
        if code == KeyCode::Escape && is_pressed {
            event_loop.exit();
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let window = Arc::new(
            event_loop
                .create_window(Window::default_attributes())
                .unwrap(),
        );

        let size = window.inner_size();
        let renderer = pollster::block_on(Renderer::new(window.clone(), (size.width, size.height)));

        self.egui = Some(EguiHost::new(&window));
        self.window = Some(window);
        self.renderer = Some(renderer);
    }

    // decide quando deve renderizar
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        match self.next_repaint {
            Some(t) if t <= Instant::now() => {
                self.next_repaint = None;
                if let Some(w) = &self.window {
                    w.request_redraw();
                }
                event_loop.set_control_flow(ControlFlow::Wait);
            }
            Some(t) => event_loop.set_control_flow(ControlFlow::WaitUntil(t)),
            None => event_loop.set_control_flow(ControlFlow::Wait),
        }
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        let (Some(window), Some(renderer), Some(egui)) =
            (&self.window, &mut self.renderer, &mut self.egui)
        else {
            return;
        };

        if let WindowEvent::RedrawRequested = event {
            self.frame_count += 1;

            let (frame, repaint_delay) = egui.run(window, |ui| {
                self.settings_ui.show(ui.ctx(), &self.frame_count);
            });

            renderer.run(frame);

            if repaint_delay.is_zero() {
                window.request_redraw();
            } else if let Some(t) = Instant::now().checked_add(repaint_delay) {
                self.next_repaint = Some(t);
            } else {
                self.next_repaint = None; // Duration::MAX
            }

            return;
        }

        // a partir daqui lida apenas com eventos de input
        let response = egui.on_event(window, &event);
        if response.repaint {
            window.request_redraw();
        }

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                renderer.resize(size.width, size.height);
                window.request_redraw();
            }
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(code),
                        state: key_state,
                        ..
                    },
                ..
            } => self.handle_key(event_loop, code, key_state.is_pressed()),
            _ => (),
        }
    }
}
