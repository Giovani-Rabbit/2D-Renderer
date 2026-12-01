pub struct SettingsUi {
    value: f32,
    enabled: bool,
    clicks: u32,
    name: String,
    color: [f32; 3],
    frame_count: u32,
}

impl Default for SettingsUi {
    fn default() -> Self {
        Self {
            value: 0.5,
            enabled: true,
            clicks: 0,
            name: String::from("egui"),
            color: [0.2, 0.6, 1.0],
            frame_count: 0,
        }
    }
}

impl SettingsUi {
    pub fn show(&mut self, ctx: &egui::Context) {
        egui::Window::new("Settings").show(ctx, |ui| {
            ui.label(format!("Frame count: {}", self.frame_count));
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
    }

    pub fn increment_frame_count(&mut self) {
        self.frame_count += 1;
    }
}
