#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod system;
mod tools;
mod ui;

use config::KrawConfig;
use eframe::egui;
use system::tray::TrayController;
use ui::drawer::DrawerPanel;
use ui::handle::EdgeHandle;

fn main() -> eframe::Result<()> {
    let config = KrawConfig::load();

    let viewport = egui::ViewportBuilder::default()
        .with_title("Kraw")
        .with_decorations(false)
        .with_transparent(true)
        .with_always_on_top()
        .with_taskbar(false)
        .with_resizable(false)
        .with_inner_size([360.0, 420.0]);

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Kraw",
        options,
        Box::new(move |cc| Ok(Box::new(KrawApp::new(cc, config)))),
    )
}

struct KrawApp {
    config: KrawConfig,
    handle: EdgeHandle,
    drawer: DrawerPanel,
    _tray: Option<TrayController>,
}

impl KrawApp {
    fn new(cc: &eframe::CreationContext<'_>, config: KrawConfig) -> Self {
        // Apply dark matte charcoal visual style matching AGENTS.md tokens.
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = egui::Color32::from_rgba_unmultiplied(20, 20, 20, 220);
        visuals.selection.bg_fill = egui::Color32::from_rgb(255, 31, 31);
        visuals.selection.stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(255, 61, 61));
        visuals.window_stroke = egui::Stroke::new(
            1.0,
            egui::Color32::from_rgba_unmultiplied(255, 255, 255, 20),
        );
        cc.egui_ctx.set_visuals(visuals);

        let tray = TrayController::new().ok();

        Self {
            config,
            handle: EdgeHandle::new(),
            drawer: DrawerPanel::new(),
            _tray: tray,
        }
    }
}

impl eframe::App for KrawApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(tray) = &self._tray {
            if let Some(action) = tray.poll_action() {
                match action {
                    system::tray::TrayAction::ResetPosition => {
                        self.config = KrawConfig::default();
                        let _ = self.config.save();
                    }
                    system::tray::TrayAction::ToggleStartup => {
                        let next = !self.config.auto_launch;
                        if system::startup::set_auto_launch(next).is_ok() {
                            self.config.auto_launch = next;
                            let _ = self.config.save();
                        }
                    }
                    system::tray::TrayAction::Quit => {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
            }
        }

        // Toggle drawer via handle interaction.
        if self.handle.show(ctx, &mut self.config) {
            self.drawer.toggle();
        }

        // Render slide-out acrylic drawer.
        self.drawer.show(ctx, &self.config);
    }
}
