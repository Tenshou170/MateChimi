use crate::core::gui::*;

use egui_material3::{theme::get_global_color, *};
use rust_i18n::t;

use super::*;

pub struct AboutWindow {
    id: egui::Id,
}

impl AboutWindow {
    pub fn new() -> AboutWindow {
        AboutWindow { id: random_id() }
    }
}

impl AppWindow for AboutWindow {
    fn run(&mut self, ctx: &egui::Context) -> bool {
        let scale = get_scale(ctx);
        let mut open = true;

        new_window(ctx, self.id, t!("about.title"))
            .max_width(310.0 * scale)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.set_min_width(ui.available_width());

                settings_card(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0 * scale;
                        ui.add(Gui::icon_2x(ctx));
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0 * scale;
                            ui.add(egui::Label::new(
                                egui::RichText::new(t!("hachimi"))
                                    .size(16.0 * scale)
                                    .strong()
                                    .color(get_global_color("onSurface")),
                            ));
                            ui.add(egui::Label::new(
                                egui::RichText::new(env!("HACHIMI_DISPLAY_VERSION"))
                                    .size(12.0 * scale)
                                    .color(get_global_color("onSurfaceVariant")),
                            ));
                        });
                    });

                    ui.separator();

                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(t!(
                                "about.copyright",
                                year = time::OffsetDateTime::now_utc().year()
                            ))
                            .size(12.0 * scale)
                            .color(get_global_color("onSurfaceVariant")),
                        )
                        .wrap(),
                    );
                });

                settings_card(ui, |ui| {
                    if ui
                        .add(
                            MaterialButton::filled_tonal(t!("about.view_license"))
                                .content_align(egui::Align::Min)
                                .min_size(egui::vec2(ui.available_width(), LIST_TILE_H)),
                        )
                        .clicked()
                    {
                        thread::spawn(|| {
                            Gui::instance()
                                .unwrap()
                                .lock()
                                .unwrap()
                                .show_window(Box::new(LicenseWindow::new()));
                        });
                    }

                    if ui
                        .add(
                            MaterialButton::filled_tonal(t!("about.open_website"))
                                .content_align(egui::Align::Min)
                                .min_size(egui::vec2(ui.available_width(), LIST_TILE_H)),
                        )
                        .clicked()
                    {
                        Application::OpenURL(WEBSITE_URL.to_il2cpp_string());
                    }

                    if ui
                        .add(
                            MaterialButton::filled_tonal(t!("about.view_source_code"))
                                .content_align(egui::Align::Min)
                                .min_size(egui::vec2(ui.available_width(), LIST_TILE_H)),
                        )
                        .clicked()
                    {
                        Application::OpenURL(
                            format!("https://github.com/{}", REPO_PATH).to_il2cpp_string(),
                        );
                    }
                });
            });

        open
    }

    fn window_id(&self) -> Option<egui::Id> {
        Some(self.id)
    }
}
