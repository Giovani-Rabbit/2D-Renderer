use std::time::{Duration, Instant};

use egui_winit::EventResponse;
use render::EguiFrame;
use winit::{event::WindowEvent, window::Window};

pub struct EguiHost {
    pub ctx: egui::Context,
    pub repaint: Repaint,
    state: egui_winit::State,
}

impl EguiHost {
    pub fn new(window: &Window) -> Self {
        let ctx = egui::Context::default();
        let state = egui_winit::State::new(
            ctx.clone(),
            egui::ViewportId::ROOT,
            window,
            Some(window.scale_factor() as f32),
            None,
            None,
        );

        set_egui_visuals(&ctx);

        Self {
            ctx,
            state,
            repaint: Repaint::default(),
        }
    }

    pub fn on_event(&mut self, window: &Window, event: &WindowEvent) -> EventResponse {
        self.state.on_window_event(window, event)
    }

    /// Roda a UI e devolve o frame pronto para o renderer
    pub fn run(
        &mut self,
        window: &Window,
        build_ui: impl FnMut(&mut egui::Ui),
    ) -> (EguiFrame, Duration) {
        let raw = self.state.take_egui_input(window);
        let out = self.ctx.run_ui(raw, build_ui);

        self.state
            .handle_platform_output(window, out.platform_output);

        let repaint = out
            .viewport_output
            .get(&egui::ViewportId::ROOT)
            .map_or(Duration::MAX, |v| v.repaint_delay);

        let frame = render::EguiFrame {
            paint_jobs: self.ctx.tessellate(out.shapes, out.pixels_per_point),
            textures_delta: out.textures_delta,
            pixels_per_point: out.pixels_per_point,
        };
        (frame, repaint)
    }
}

fn set_egui_visuals(ctx: &egui::Context) {
    let visuals = egui::Visuals {
        window_shadow: egui::Shadow::NONE,
        ..Default::default()
    };

    ctx.set_visuals(visuals);
}

#[derive(Default)]
pub struct Repaint {
    pub redraw: bool,
    pub deadline: Option<Instant>,
}

impl Repaint {
    pub fn request_after(&mut self, egui_d: Duration) {
        if egui_d.is_zero() {
            self.redraw = true;
        } else if let Some(time) = Instant::now().checked_add(egui_d) {
            self.deadline = Some(time);
        } else {
            self.deadline = None;
        }
    }

    pub fn should_draw(&mut self) -> bool {
        if let Some(t) = self.deadline {
            if t <= Instant::now() {
                self.deadline = None;
                self.request_redraw();
            }
        }
        std::mem::take(&mut self.redraw)
    }

    pub fn request_redraw(&mut self) {
        self.redraw = true;
    }
}
