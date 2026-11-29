pub struct DemoUi {
    value: f32,
    enabled: bool,
    clicks: u32,
    name: String,
    color: [f32; 3],
}

impl Default for DemoUi {
    fn default() -> Self {
        Self {
            value: 0.5,
            enabled: true,
            clicks: 0,
            name: String::from("egui"),
            color: [0.2, 0.6, 1.0],
        }
    }
}

impl DemoUi {
    pub fn show(&mut self, ctx: &egui::Context) {
        egui::Window::new("Demo").show(ctx, |ui| {
            ui.heading("Olá, egui!");

            let fps = 1.0 / ctx.input(|i| i.stable_dt).max(f32::EPSILON);

            ui.label(format!("FPS: {fps:.0}"));
            ui.separator();

            ui.checkbox(&mut self.enabled, "Ativado");

            ui.add_enabled_ui(self.enabled, |ui| {
                ui.add(egui::Slider::new(&mut self.value, 0.0..=1.0).text("Valor"));

                ui.horizontal(|ui| {
                    ui.label("Nome:");
                    ui.text_edit_singleline(&mut self.name);
                });

                ui.horizontal(|ui| {
                    ui.label("Cor:");
                    ui.color_edit_button_rgb(&mut self.color);
                });

                if ui.button("Clique aqui").clicked() {
                    self.clicks += 1;
                }

                ui.label(format!("Cliques: {}", self.clicks));
            });
        });

        egui::Window::new("Sobre")
            .default_pos([320.0, 40.0])
            .show(ctx, |ui| {
                ui.label("Renderizado com egui + wgpu.");
                ui.label("Arraste as janelas pelo título.");
            });
    }
}
