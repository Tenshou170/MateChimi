use crate::core::gui::*;

use egui_material3::theme::get_global_color;
use rust_i18n::t;

struct FontNotice {
    name: &'static str,
    license: &'static str,
    copyright: &'static str,
}

const FONT_NOTICES: &[FontNotice] = &[
    FontNotice {
        name: "Google Sans",
        license: "SIL Open Font License 1.1",
        copyright: "Copyright (c) 2015 Google LLC. All Rights Reserved.",
    },
    FontNotice {
        name: "Material Symbols Outlined",
        license: "SIL Open Font License 1.1",
        copyright: "Copyright (c) 2026 Google LLC. All Rights Reserved.",
    },
    FontNotice {
        name: "HarmonyOS Sans",
        license: "HarmonyOS Sans Font License Agreement",
        copyright: "Copyright (c) 2021 Huawei Device (Dongguan) Co., Ltd. All rights reserved.",
    },
    FontNotice {
        name: "Pretendard",
        license: "SIL Open Font License 1.1",
        copyright: "Copyright © 2023 Kil Hyung-jin",
    },
    FontNotice {
        name: "M PLUS 1",
        license: "SIL Open Font License 1.1",
        copyright: "Copyright 2021 The M+ FONTS Project Authors (https://github.com/coz-m/MPLUS_FONTS)",
    },
];

pub struct LicenseWindow {
    id: egui::Id,
}

impl LicenseWindow {
    pub fn new() -> LicenseWindow {
        LicenseWindow { id: random_id() }
    }
}

fn license_text_box(ui: &mut egui::Ui, mut text: &str) {
    ui.add(
        egui::TextEdit::multiline(&mut text)
            .font(egui::TextStyle::Monospace)
            .desired_width(f32::INFINITY)
            .desired_rows(10)
            .interactive(false),
    );
}

impl AppWindow for LicenseWindow {
    fn run(&mut self, ctx: &egui::Context) -> bool {
        let mut open = true;
        let scale = get_scale(ctx);

        new_window(ctx, self.id, t!("license.title"))
            .open(&mut open)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("license_window_scroll")
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                        ui.spacing_mut().item_spacing.y = 8.0 * scale;

                        let heading = |ui: &mut egui::Ui, text: &str| {
                            ui.add(egui::Label::new(
                                egui::RichText::new(text)
                                    .size(15.0)
                                    .strong()
                                    .color(get_global_color("onSurface")),
                            ));
                        };

                        heading(ui, &t!("hachimi"));
                        crate::core::gui::tabs::collapsible_section(
                            ui,
                            "license_gpl_v3",
                            t!("license.gpl_v3_only_notice"),
                            false,
                            |ui| {
                                license_text_box(ui, include_str!("../../../../LICENSE"));
                            },
                        );

                        crate::core::gui::tabs::collapsible_section(
                            ui,
                            "license_notice",
                            "Upstream & Fork Attributions (NOTICE)",
                            false,
                            |ui| {
                                license_text_box(ui, include_str!("../../../../NOTICE"));
                            },
                        );

                        ui.add_space(6.0 * scale);
                        heading(ui, "Font Licenses");
                        ui.add(egui::Label::new(
                            egui::RichText::new("This software bundles the following fonts:")
                                .color(get_global_color("onSurfaceVariant")),
                        ));

                        let outer_cr =
                            egui_material3::theme::get_global_card_corner_radius().unwrap_or(16.0);
                        let inner_cr = egui_material3::tokens::CONNECTED_INNER_CORNER;
                        let group_gap = egui_material3::tokens::CONNECTED_GROUP_GAP;
                        let surface_high = get_global_color("surfaceContainerHigh");
                        let outline = get_global_color("outlineVariant")
                            .linear_multiply(egui_material3::tokens::accent_alpha::BORDER);
                        let primary = get_global_color("primary");
                        let on_surface = get_global_color("onSurface");
                        let on_surface_variant = get_global_color("onSurfaceVariant");

                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = group_gap;
                            let count = FONT_NOTICES.len();
                            for (i, font) in FONT_NOTICES.iter().enumerate() {
                                let radius = egui_material3::tokens::connected_column_radius(
                                    i, count, outer_cr, inner_cr,
                                );
                                egui::Frame::NONE
                                    .fill(surface_high)
                                    .stroke(egui::Stroke::new(1.0_f32, outline))
                                    .corner_radius(radius)
                                    .inner_margin(egui::Margin::symmetric(12, 8))
                                    .show(ui, |ui| {
                                        ui.set_min_width(ui.available_width());
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.add(egui::Label::new(
                                            egui::RichText::new(font.name)
                                                .strong()
                                                .color(primary),
                                        ));
                                        ui.add(egui::Label::new(
                                            egui::RichText::new(format!(
                                                "License: {}",
                                                font.license
                                            ))
                                            .size(12.0)
                                            .color(on_surface),
                                        ));
                                        ui.add(egui::Label::new(
                                            egui::RichText::new(font.copyright)
                                                .size(11.5)
                                                .color(on_surface_variant),
                                        ));
                                    });
                            }
                        });

                        crate::core::gui::tabs::collapsible_section(
                            ui,
                            "license_ofl",
                            "SIL OFL 1.1 License Text",
                            false,
                            |ui| {
                                license_text_box(
                                    ui,
                                    include_str!("../../../../assets/fonts/OFL.txt"),
                                );
                            },
                        );

                        crate::core::gui::tabs::collapsible_section(
                            ui,
                            "license_harmony",
                            "HarmonyOS Sans License Text",
                            false,
                            |ui| {
                                license_text_box(
                                    ui,
                                    include_str!(
                                        "../../../../assets/fonts/HarmonyOSSansLicense.txt"
                                    ),
                                );
                            },
                        );
                    });
            });

        open
    }

    fn window_id(&self) -> Option<egui::Id> {
        Some(self.id)
    }
}





