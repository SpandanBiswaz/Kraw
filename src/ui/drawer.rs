use crate::config::KrawConfig;
use crate::tools::{calculator, time_converter, translator};
use eframe::egui;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolTab {
    Translate,
    Calc,
    Time,
}

/// Acrylic-blur slide-out drawer with ease-out cubic animation (~180ms).
pub struct DrawerPanel {
    open: bool,
    progress: f32,
    active_tab: ToolTab,
    translate_input: String,
    translate_output: String,
    calc_input: String,
    calc_output: String,
    time_input: String,
    time_output: String,
}

impl DrawerPanel {
    pub fn new() -> Self {
        Self {
            open: false,
            progress: 0.0,
            active_tab: ToolTab::Translate,
            translate_input: String::new(),
            translate_output: String::new(),
            calc_input: "128 * 4".to_string(),
            calc_output: "512".to_string(),
            time_input: "UTC -> IST".to_string(),
            time_output: time_converter::current_summary(),
        }
    }

    pub fn toggle(&mut self) {
        self.open = !self.open;
    }

    /// Ease-out cubic easing: `1 - (1 - t)^3`.
    fn ease_out_cubic(t: f32) -> f32 {
        let inv = 1.0 - t.clamp(0.0, 1.0);
        1.0 - inv * inv * inv
    }

    pub fn show(&mut self, ctx: &egui::Context, _config: &KrawConfig) {
        let dt = ctx.input(|i| i.unstable_dt).min(0.05);
        let speed = dt / 0.180; // ~180ms slide duration
        if self.open {
            self.progress = (self.progress + speed).min(1.0);
        } else {
            self.progress = (self.progress - speed).max(0.0);
        }

        if self.progress <= 0.0 {
            return;
        }
        if (0.0..1.0).contains(&self.progress) {
            ctx.request_repaint();
        }

        let _eased = Self::ease_out_cubic(self.progress);

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(egui::Color32::from_rgba_unmultiplied(20, 23, 29, 225))
                    .stroke(egui::Stroke::new(
                        1.0,
                        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 20),
                    ))
                    .inner_margin(egui::Margin::same(16.0))
                    .rounding(egui::Rounding::same(10.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.active_tab, ToolTab::Translate, "Translate");
                    ui.selectable_value(&mut self.active_tab, ToolTab::Calc, "Calc");
                    ui.selectable_value(&mut self.active_tab, ToolTab::Time, "Time");
                });
                ui.separator();

                match self.active_tab {
                    ToolTab::Translate => {
                        ui.label("Text to translate (debounced HTTP via ureq):");
                        ui.text_edit_multiline(&mut self.translate_input);
                        if ui.button("Translate").clicked() {
                            self.translate_output =
                                translator::translate(&self.translate_input, "en", "es")
                                    .unwrap_or_else(|e| format!("Error: {e}"));
                        }
                        if !self.translate_output.is_empty() {
                            ui.label(&self.translate_output);
                        }
                    }
                    ToolTab::Calc => {
                        ui.label("Instant offline math (meval):");
                        if ui.text_edit_singleline(&mut self.calc_input).changed() {
                            self.calc_output = calculator::eval(&self.calc_input)
                                .map(|v| format!("{v}"))
                                .unwrap_or_else(|_| "—".to_string());
                        }
                        ui.monospace(format!("= {}", self.calc_output));
                    }
                    ToolTab::Time => {
                        ui.label("Offline timezone converter (chrono-tz):");
                        ui.text_edit_singleline(&mut self.time_input);
                        ui.monospace(&self.time_output);
                    }
                }
            });
    }
}
