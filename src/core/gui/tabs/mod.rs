use crate::core::gui::config::{ConfigEditor, OPTION_ROW_GAP};

pub mod general;
pub mod graphics;
pub mod gameplay;
pub mod advanced;

pub(crate) fn collapsible_section(
    ui: &mut egui::Ui,
    id_salt: &str,
    title: impl Into<String>,
    default_open: bool,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    // During search filtering, skip collapsing so matching rows are always visible.
    if ConfigEditor::is_searching() {
        add_contents(ui);
        return;
    }

    let id = ui.make_persistent_id(id_salt);
    let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
        ui.ctx(),
        id,
        default_open,
    );
    let cr = egui_material3::theme::get_global_card_corner_radius().unwrap_or(16.0);
    let cr_u8 = cr.round().clamp(0.0, 255.0) as u8;
    let fill = egui_material3::theme::get_global_color("surfaceContainerHigh");
    let primary = egui_material3::theme::get_global_color("primary");
    let outline = egui_material3::theme::get_global_color("outlineVariant");
    let title = title.into();
    let is_open = state.is_open();

    // Tonal surfaceContainerHigh card with subtle outlineVariant border
    // (HachiDroid SectionCard / morphe-manager CardBorder).
    egui::Frame::NONE
        .fill(fill)
        .stroke(egui::Stroke::new(
            1.0_f32,
            outline.linear_multiply(egui_material3::tokens::accent_alpha::BORDER),
        ))
        .corner_radius(egui::CornerRadius::same(cr_u8))
        .inner_margin(egui::Margin::ZERO)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.set_width(ui.available_width());

            let header_h = 38.0;
            let (rect, resp) = ui.allocate_exact_size(
                egui::vec2(ui.available_width(), header_h),
                egui::Sense::click(),
            );
            if resp.clicked() {
                state.toggle(ui);
            }

            // Subtle tinted header band when expanded (HachiDroid CardHeader / morphe-manager AccentAlpha).
            let header_corners = if is_open {
                egui::CornerRadius {
                    nw: cr_u8,
                    ne: cr_u8,
                    sw: 0,
                    se: 0,
                }
            } else {
                egui::CornerRadius::same(cr_u8)
            };
            if is_open {
                ui.painter().rect_filled(
                    rect,
                    header_corners,
                    primary.linear_multiply(egui_material3::tokens::accent_alpha::CARD_HEADER),
                );
            }
            if resp.hovered() {
                let hover = egui_material3::theme::get_global_color("onSurface")
                    .linear_multiply(0.06);
                ui.painter().rect_filled(rect, header_corners, hover);
            }

            let galley = ui.painter().layout_no_wrap(
                title,
                egui::FontId::proportional(14.0),
                primary,
            );
            ui.painter().galley(
                egui::pos2(rect.min.x + 14.0, rect.center().y - galley.size().y * 0.5),
                galley,
                primary,
            );

            // Crisp vector chevron (avoids missing glyph issues across fonts)
            let c = egui::pos2(rect.max.x - 16.0, rect.center().y);
            let s = 4.5;
            let stroke = egui::Stroke::new(1.8_f32, primary);
            let pts = if state.is_open() {
                [
                    egui::pos2(c.x - s, c.y - s * 0.45),
                    egui::pos2(c.x, c.y + s * 0.55),
                    egui::pos2(c.x + s, c.y - s * 0.45),
                ]
            } else {
                [
                    egui::pos2(c.x - s * 0.45, c.y - s),
                    egui::pos2(c.x + s * 0.55, c.y),
                    egui::pos2(c.x - s * 0.45, c.y + s),
                ]
            };
            ui.painter().line_segment([pts[0], pts[1]], stroke);
            ui.painter().line_segment([pts[1], pts[2]], stroke);

            if state.is_open() {
                let y = ui.cursor().top();
                ui.painter().line_segment(
                    [egui::pos2(rect.min.x, y), egui::pos2(rect.max.x, y)],
                    egui::Stroke::new(1.0_f32, outline.linear_multiply(0.45)),
                );
                egui::Frame::NONE
                    .inner_margin(egui::Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = OPTION_ROW_GAP;
                        add_contents(ui);
                    });
            }
        });
    state.store(ui.ctx());
}
