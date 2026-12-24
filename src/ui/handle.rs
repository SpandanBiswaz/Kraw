use crate::config::{DockEdge, KrawConfig};
use eframe::egui;

/// Tiny always-on-top edge arrow handle.
///
/// - Idle opacity: ~30%
/// - Hover opacity: 100% with razor red accent glow (`#FF1F1F` / `#FF3D3D`)
/// - Draggable to snap to `Left`, `Right`, `Top`, or `Bottom` edge.
pub struct EdgeHandle {
    hovered: bool,
    dragging: bool,
}

impl EdgeHandle {
    pub fn new() -> Self {
        Self {
            hovered: false,
            dragging: false,
        }
    }

    /// Renders the handle and returns `true` if clicked to toggle the drawer.
    pub fn show(&mut self, ctx: &egui::Context, config: &mut KrawConfig) -> bool {
        let mut clicked = false;

        let alpha = if self.hovered || self.dragging { 255 } else { 77 }; // ~30% idle
        let accent = egui::Color32::from_rgba_unmultiplied(255, 31, 31, alpha);

        let glyph = match config.edge {
            DockEdge::Right => "‹",
            DockEdge::Left => "›",
            DockEdge::Top => "⌄",
            DockEdge::Bottom => "⌃",
        };

        egui::Area::new(egui::Id::new("kraw_edge_handle"))
            .fixed_pos(egui::pos2(332.0, 168.0)) // 40% down on 420px preview canvas
            .show(ctx, |ui| {
                let (rect, response) =
                    ui.allocate_exact_size(egui::vec2(24.0, 56.0), egui::Sense::click_and_drag());

                self.hovered = response.hovered();
                self.dragging = response.dragged();

                let painter = ui.painter();
                painter.rect_filled(
                    rect,
                    egui::Rounding::same(6.0),
                    egui::Color32::from_rgba_unmultiplied(26, 26, 26, alpha),
                );
                painter.rect_stroke(rect, egui::Rounding::same(6.0), egui::Stroke::new(1.0, accent));
                painter.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    glyph,
                    egui::FontId::proportional(20.0),
                    egui::Color32::from_rgba_unmultiplied(255, 61, 61, alpha),
                );

                if response.clicked() {
                    clicked = true;
                }

                if response.drag_stopped() {
                    // TODO: Snap to nearest monitor edge using Win32 monitor bounds.
                    let _ = config.save();
                }
            });

        clicked
    }
}
