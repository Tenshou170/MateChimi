use crate::core::gui::*;

use egui_material3::{theme::get_global_color, wizard::WizardDialog};
use rust_i18n::t;

use crate::core::gui::windows::SetKeybindWindow;
use crate::core::*;
use std::cell::Cell;
use std::sync::{Arc, Mutex};

#[cfg(target_os = "windows")]
type RawKeybind = u16;
#[cfg(target_os = "android")]
type RawKeybind = i32;

pub struct FirstTimeSetupWindow {
    id: egui::Id,
    meta_index_url: String,
    config: hachimi::Config,
    index_request: Arc<AsyncRequest<Vec<RepoInfo>>>,
    current_page: usize,
    current_tl_repo: Option<String>,
    current_tl_repo_mod: Option<String>,
    current_tl_repo_name: Option<String>,
    current_tl_repo_desc: Option<String>,
    has_auto_selected: bool,
    pending_keybind: Arc<Mutex<Option<RawKeybind>>>,
}

impl FirstTimeSetupWindow {
    pub fn new() -> FirstTimeSetupWindow {
        let config = (**Hachimi::instance().config.load()).clone();
        FirstTimeSetupWindow {
            id: random_id(),
            meta_index_url: config.meta_index_url.clone(),
            config,
            index_request: Arc::new(tl_repo::new_meta_index_request()),
            current_page: 0,
            current_tl_repo: None,
            current_tl_repo_mod: None,
            current_tl_repo_name: None,
            current_tl_repo_desc: None,
            has_auto_selected: false,
            pending_keybind: Arc::new(Mutex::new(None)),
        }
    }
}

/// Crisp, compact painter-drawn MD3 pill badge indicating that a translation
/// repo includes an optional addon package. Uses `tertiaryContainer` + a subtle
/// `tertiary` hairline stroke so it stays legible on both unselected
/// (`surfaceContainerHigh`) and selected (`secondaryContainer`) cards without
/// adding vertical bloat.
pub(crate) fn repo_addon_chip(ui: &mut egui::Ui) {
    let tertiary = get_global_color("tertiary");
    let tertiary_container = get_global_color("tertiaryContainer");
    let on_tertiary_container = get_global_color("onTertiaryContainer");
    let font_id = egui::FontId::proportional(9.5);
    let galley = ui.painter().layout_no_wrap(
        "+ addon".to_string(),
        font_id,
        on_tertiary_container,
    );
    let pad_x = 5.5;
    let pill_h = (galley.size().y + 3.0).round().max(14.0);
    let pill_w = (galley.size().x + pad_x * 2.0).round();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(pill_w, pill_h), egui::Sense::hover());
    let radius = egui::CornerRadius::same((pill_h * 0.5).round() as u8);
    ui.painter()
        .rect_filled(rect, radius, tertiary_container.gamma_multiply(0.88));
    ui.painter().rect_stroke(
        rect,
        radius,
        egui::Stroke::new(0.8_f32, tertiary.gamma_multiply(0.45)),
        egui::StrokeKind::Inside,
    );
    let text_pos = egui::pos2(
        rect.left() + (rect.width() - galley.size().x) * 0.5,
        rect.top() + (rect.height() - galley.size().y) * 0.5,
    );
    ui.painter().galley(text_pos, galley, on_tertiary_container);
}

/// Renders an auto-height MD3 selectable option card with a leading radio
/// circle and supporting description aligned strictly beneath the title text.
pub(crate) fn repo_radio_card(
    ui: &mut egui::Ui,
    id: egui::Id,
    selected: bool,
    title: &str,
    recommended: bool,
    has_addon: bool,
    description: Option<&str>,
    corner_radius: egui::CornerRadius,
) -> bool {
    let primary = get_global_color("primary");
    let on_surface = get_global_color("onSurface");
    let on_surface_variant = get_global_color("onSurfaceVariant");
    let surface_high = get_global_color("surfaceContainerHigh");
    let secondary_container = get_global_color("secondaryContainer");
    let on_secondary_container = get_global_color("onSecondaryContainer");
    let outline_variant = get_global_color("outlineVariant");
    let primary_container = get_global_color("primaryContainer");
    let on_primary_container = get_global_color("onPrimaryContainer");

    let (fill, stroke, title_color, desc_color) = if selected {
        (
            secondary_container,
            egui::Stroke::new(1.0_f32, primary.gamma_multiply(0.65)),
            on_secondary_container,
            on_secondary_container.gamma_multiply(0.85),
        )
    } else {
        (
            surface_high,
            egui::Stroke::new(
                1.0_f32,
                outline_variant.linear_multiply(egui_material3::tokens::accent_alpha::BORDER),
            ),
            on_surface,
            on_surface_variant,
        )
    };

    let card_frame = egui::Frame::NONE
        .fill(fill)
        .stroke(stroke)
        .corner_radius(corner_radius)
        .inner_margin(egui::Margin::symmetric(14, 10));

    let inner = card_frame.show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;

            // Leading 20 dp MD3 radio circle aligned to the title baseline.
            let (radio_rect, _) =
                ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::hover());
            let center = radio_rect.center();
            let ring_color = if selected {
                primary
            } else {
                on_surface_variant
            };
            ui.painter()
                .circle_stroke(center, 8.5, egui::Stroke::new(1.8_f32, ring_color));
            if selected {
                ui.painter().circle_filled(center, 4.8, primary);
            }

            // Title + optional compact badges + aligned wrapped description.
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(6.0, 2.0);
                    ui.label(
                        egui::RichText::new(title)
                            .size(13.5)
                            .strong()
                            .color(title_color),
                    );
                    if recommended {
                        egui::Frame::NONE
                            .fill(primary_container)
                            .corner_radius(egui::CornerRadius::same(6))
                            .inner_margin(egui::Margin::symmetric(6, 1))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new("★")
                                        .size(10.5)
                                        .color(on_primary_container),
                                );
                            });
                    }
                    if has_addon {
                        repo_addon_chip(ui);
                    }
                });
                if let Some(desc) = description {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(desc).size(12.0).color(desc_color),
                        )
                        .wrap(),
                    );
                }
            });
        });
    });

    let resp = ui.interact(inner.response.rect, id, egui::Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        if !selected {
            ui.painter().rect_filled(
                inner.response.rect,
                corner_radius,
                on_surface.gamma_multiply(0.05),
            );
        }
    }
    resp.clicked()
}

/// Draws a compact MD3 section label directly above a `settings_card` inside
/// the setup wizard.
fn setup_section_label(ui: &mut egui::Ui, text: impl Into<String>) {
    let primary = get_global_color("primary");
    ui.add_space(6.0);
    ui.label(
        egui::RichText::new(text.into())
            .size(12.5)
            .strong()
            .color(primary),
    );
    ui.add_space(3.0);
}

/// Draws a crisp centered checkmark inside a circular badge using painter lines.
fn draw_completion_badge(ui: &mut egui::Ui) {
    let primary = get_global_color("primary");
    let primary_container = get_global_color("primaryContainer");
    let (rect, _) = ui.allocate_exact_size(egui::vec2(56.0, 56.0), egui::Sense::hover());
    let center = rect.center();
    let painter = ui.painter();
    painter.circle_filled(center, 28.0, primary_container);
    painter.circle_stroke(center, 28.0, egui::Stroke::new(1.5_f32, primary.gamma_multiply(0.3)));

    let stroke = egui::Stroke::new(2.8_f32, primary);
    let r = 11.0;
    let p0 = egui::pos2(center.x - r * 0.85, center.y + r * 0.05);
    let p1 = egui::pos2(center.x - r * 0.2, center.y + r * 0.65);
    let p2 = egui::pos2(center.x + r * 0.9, center.y - r * 0.55);
    painter.line_segment([p0, p1], stroke);
    painter.line_segment([p1, p2], stroke);
}

impl AppWindow for FirstTimeSetupWindow {
    fn run(&mut self, ctx: &egui::Context) -> bool {
        let mut open = true;
        let finished = Cell::new(false);

        if let Some(raw) = self.pending_keybind.lock().unwrap().take() {
            #[cfg(target_os = "windows")]
            {
                self.config.windows.menu_open_key = raw;
            }
            #[cfg(target_os = "android")]
            {
                self.config.android.menu_open_key = raw;
            }
        }

        let repo_ready = (**self.index_request.result.load())
            .as_ref()
            .map_or(false, |r| r.is_ok());

        let content_rect = ctx.content_rect();
        let screen_w = content_rect.width();
        let screen_h = content_rect.height();
        let portrait = is_portrait(ctx);

        let max_w = if portrait {
            (screen_w * 0.92).min(460.0)
        } else {
            (screen_w * 0.88).min(520.0)
        };
        let min_w = if portrait {
            (screen_w * 0.84).min(max_w)
        } else {
            (screen_w * 0.72).min(max_w).min(420.0)
        };
        let max_h = (screen_h * 0.84).min(560.0);
        let min_h = (screen_h * 0.72).min(max_h).min(470.0);

        let FirstTimeSetupWindow {
            id,
            meta_index_url,
            config,
            index_request,
            current_page,
            current_tl_repo,
            current_tl_repo_mod,
            current_tl_repo_name,
            current_tl_repo_desc,
            has_auto_selected,
            pending_keybind,
        } = self;

        // Disallow scrim dismissal so spawning `SetKeybindWindow` above the
        // setup wizard never accidentally closes the wizard.
        let step_labels = [
            t!("first_time_setup.welcome_heading"),
            t!("first_time_setup.translation_repo_heading"),
            t!("first_time_setup.common_settings_heading"),
            t!("first_time_setup.complete_heading"),
        ];
        let resp = WizardDialog::new(*id, t!("first_time_setup.title"), &mut open)
            .current_step(current_page)
            .can_next_if(move |step| if step == 1 { repo_ready } else { true })
            .back_label(t!("previous"))
            .next_label(t!("next"))
            .finish_label(t!("done"))
            .min_width(min_w)
            .max_width(max_w)
            .min_height(min_h)
            .max_height(max_h)
            .close_button(true)
            .dismiss_on_escape(true)
            .dismiss_on_scrim(false)
            .on_finish(|| finished.set(true))
            .steps_with(step_labels, |ui, step| match step {
                0 => {
                    let on_surface = get_global_color("onSurface");
                    let on_surface_variant = get_global_color("onSurfaceVariant");
                    let surface_low = get_global_color("surfaceContainerLow");
                    let cr =
                        egui_material3::theme::get_global_card_corner_radius().unwrap_or(12.0);

                    // Group language & meta URL inside a clean card.
                    settings_card(ui, |ui| {
                        let mut language = config.language;
                        let lang_changed = ConfigEditor::list_tile_combo(
                            ui,
                            t!("config_editor.language"),
                            "language",
                            &mut language,
                            Language::CHOICES,
                        );
                        if lang_changed {
                            config.language = language;
                            save_and_reload_config(config.clone());
                            *current_tl_repo = None;
                            *has_auto_selected = false;
                        }

                        ui.add_space(4.0);

                        let res = ConfigEditor::list_tile_text_field(
                            ui,
                            t!("config_editor.meta_index_url"),
                            meta_index_url,
                        );
                        if res.changed() {
                            meta_index_url.retain(|c| !matches!(c, '\r' | '\n' | '\t' | ' '));
                        }
                        #[cfg(target_os = "windows")]
                        if res.has_focus() {
                            ui.memory_mut(|mem| {
                                mem.set_focus_lock_filter(
                                    res.id,
                                    egui::EventFilter {
                                        tab: true,
                                        horizontal_arrows: true,
                                        vertical_arrows: true,
                                        escape: true,
                                        ..Default::default()
                                    },
                                )
                            });
                        }

                        if res.lost_focus() {
                            let cleaned = tl_repo::sanitize_url(meta_index_url)
                                .replace(' ', "");
                            *meta_index_url = if cleaned.is_empty() {
                                hachimi::Config::default().meta_index_url
                            } else {
                                cleaned
                            };

                            if *meta_index_url != config.meta_index_url {
                                config.meta_index_url = meta_index_url.clone();
                                save_and_reload_config(config.clone());
                                *index_request = Arc::new(tl_repo::new_meta_index_request());
                            }
                        }
                    });

                    ui.add_space(10.0);

                    // Render welcome text cleanly; place trailing disclaimer paragraph
                    // in a subtle muted callout card when present.
                    let welcome = t!("first_time_setup.welcome_content");
                    if let Some((intro, disclaimer)) = welcome.split_once("\n\n") {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(intro.trim())
                                    .size(13.5)
                                    .color(on_surface),
                            )
                            .wrap(),
                        );
                        ui.add_space(12.0);
                        egui::Frame::NONE
                            .fill(surface_low)
                            .corner_radius(egui::CornerRadius::same(cr.max(0.0) as u8))
                            .inner_margin(egui::Margin::symmetric(12, 10))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(disclaimer.trim())
                                            .size(12.0)
                                            .color(on_surface_variant),
                                    )
                                    .wrap(),
                                );
                            });
                    } else {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(welcome.as_ref())
                                    .size(13.5)
                                    .color(on_surface_variant),
                            )
                            .wrap(),
                        );
                    }
                }
                1 => {
                    let on_surface_variant = get_global_color("onSurfaceVariant");
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(t!("first_time_setup.select_translation_repo"))
                                .size(13.0)
                                .color(on_surface_variant),
                        )
                        .wrap(),
                    );
                    ui.add_space(10.0);

                    let req_clone = index_request.clone();
                    let current_lang_str = config.language.locale_str();
                    async_request_ui_content(
                        ui,
                        req_clone,
                        || {
                            *index_request = Arc::new(tl_repo::new_meta_index_request());
                        },
                        |ui, repo_list| {
                            let hachimi = Hachimi::instance();

                            let mut filtered_repos: Vec<_> = repo_list
                                .iter()
                                .filter(|repo| repo.region == hachimi.game.region)
                                .collect();

                            if !*has_auto_selected && current_tl_repo.is_none() {
                                if let Some(matched) = filtered_repos
                                    .iter()
                                    .find(|r| r.is_recommended(current_lang_str))
                                {
                                    *current_tl_repo = Some(matched.index.clone());
                                    *current_tl_repo_mod = matched.index_mod.clone();
                                    *current_tl_repo_name = Some(normalize_gui_text(&matched.name));
                                    *current_tl_repo_desc = matched
                                        .short_desc
                                        .as_deref()
                                        .map(normalize_gui_text);
                                }
                                *has_auto_selected = true;
                            }

                            filtered_repos
                                .sort_by_key(|repo| !repo.is_recommended(current_lang_str));

                            if filtered_repos.is_empty() {
                                ui.label(t!("first_time_setup.no_compatible_repo"));
                                return;
                            }

                            let outer_cr =
                                egui_material3::theme::get_global_card_corner_radius()
                                    .unwrap_or(16.0);
                            let inner_cr = egui_material3::tokens::CONNECTED_INNER_CORNER;
                            let group_gap = egui_material3::tokens::CONNECTED_GROUP_GAP;

                            ui.spacing_mut().item_spacing.y = group_gap;

                            // Skip translations option (standalone card)
                            if repo_radio_card(
                                ui,
                                ui.id().with("tl_repo_skip"),
                                current_tl_repo.is_none(),
                                t!("first_time_setup.skip_translation").as_ref(),
                                false,
                                false,
                                None,
                                egui_material3::tokens::connected_column_radius(
                                    0, 1, outer_cr, inner_cr,
                                ),
                            ) {
                                *current_tl_repo = None;
                                *current_tl_repo_mod = None;
                                *current_tl_repo_name = None;
                                *current_tl_repo_desc = None;
                            }

                            // Split recommended and other repos into separate M3E
                            // connected card groups (HachiDroid / morphe-manager).
                            let (recommended_repos, other_repos): (Vec<_>, Vec<_>) = filtered_repos
                                .iter()
                                .copied()
                                .partition(|repo| repo.is_recommended(current_lang_str));

                            for (group_idx, group) in
                                [recommended_repos, other_repos].iter().enumerate()
                            {
                                if group.is_empty() {
                                    continue;
                                }
                                ui.add_space(10.0);
                                let group_len = group.len();
                                for (item_idx, repo) in group.iter().enumerate() {
                                    let is_matched = repo.is_recommended(current_lang_str);
                                    let is_selected =
                                        current_tl_repo.as_ref() == Some(&repo.index);
                                    let repo_name = normalize_gui_text(&repo.name);
                                    let short_desc =
                                        repo.short_desc.as_deref().map(normalize_gui_text);
                                    let radius = egui_material3::tokens::connected_column_radius(
                                        item_idx, group_len, outer_cr, inner_cr,
                                    );

                                    if repo_radio_card(
                                        ui,
                                        ui.id().with(("tl_repo_opt", group_idx, item_idx)),
                                        is_selected,
                                        &repo_name,
                                        is_matched,
                                        repo.index_mod.is_some(),
                                        short_desc.as_deref(),
                                        radius,
                                    ) {
                                        *current_tl_repo = Some(repo.index.clone());
                                        *current_tl_repo_mod = repo.index_mod.clone();
                                        *current_tl_repo_name = Some(repo_name);
                                        *current_tl_repo_desc = short_desc;
                                    }
                                }
                            }

                            let ime_pad = ime_scroll_padding(ui.ctx());
                            if ime_pad > 0.0 {
                                ui.add_space(ime_pad);
                            }
                        },
                    );
                }
                2 => {
                    use crate::core::hachimi::{BgUpdateMode, FinalPostPreset};
                    use crate::il2cpp::hook::umamusume::GraphicSettings::GraphicsQuality;

                    let on_surface_variant = get_global_color("onSurfaceVariant");
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(t!("first_time_setup.common_settings_content"))
                                .size(13.0)
                                .color(on_surface_variant),
                        )
                        .wrap(),
                    );
                    ui.add_space(6.0);

                    let scale = get_scale(ui.ctx());

                    // ── Performance & Display ───────────────────────────────
                    setup_section_label(ui, t!("config_editor.graphics_section_performance"));
                    settings_card(ui, |ui| {
                        // Target FPS
                        ConfigEditor::list_tile_option_slider(
                            ui,
                            &t!("config_editor.target_fps"),
                            &mut config.target_fps,
                            30..=240,
                            1.0,
                            0,
                        );

                        // Graphics quality
                        ConfigEditor::list_tile_combo(
                            ui,
                            t!("config_editor.graphics_quality"),
                            "setup_graphics_quality",
                            &mut config.graphics_quality,
                            &[
                                (GraphicsQuality::Default, &t!("default")),
                                (GraphicsQuality::Toon1280, "Toon1280"),
                                (GraphicsQuality::Toon1280x2, "Toon1280x2"),
                                (GraphicsQuality::Toon1280x4, "Toon1280x4"),
                                (GraphicsQuality::ToonFull, "ToonFull"),
                                (GraphicsQuality::Max, "Max"),
                            ],
                        );

                        // Enhanced Final Post Pass preset (simplified for onboarding)
                        #[cfg(any(target_os = "windows", target_os = "android"))]
                        {
                            let fp = &mut config.final_post;
                            if fp.preset == FinalPostPreset::Off && fp.enabled {
                                fp.preset = FinalPostPreset::Custom;
                            }
                            let mut preset_choices = vec![
                                (FinalPostPreset::Off, t!("off")),
                                (
                                    FinalPostPreset::GameColors,
                                    t!("config_editor.final_post_preset_game"),
                                ),
                                (
                                    FinalPostPreset::EnhancedColors,
                                    t!("config_editor.final_post_preset_enhanced"),
                                ),
                            ];
                            if fp.preset == FinalPostPreset::Custom {
                                preset_choices.push((
                                    FinalPostPreset::Custom,
                                    t!("config_editor.final_post_preset_custom"),
                                ));
                            }
                            let combo_items: Vec<(FinalPostPreset, &str)> = preset_choices
                                .iter()
                                .map(|(val, label)| (*val, label.as_ref()))
                                .collect();
                            ConfigEditor::list_tile_combo_tip(
                                ui,
                                t!("config_editor.final_post_preset"),
                                "setup_final_post_preset",
                                &mut fp.preset,
                                &combo_items,
                                &t!("config_editor.final_post_preset_tip"),
                            );
                            fp.enabled = fp.preset != FinalPostPreset::Off;
                        }

                        #[cfg(target_os = "windows")]
                        ConfigEditor::list_tile_switch(
                            ui,
                            t!("config_editor.auto_full_screen"),
                            &mut config.windows.auto_full_screen,
                            true,
                        );

                        #[cfg(target_os = "android")]
                        ConfigEditor::list_tile_combo(
                            ui,
                            t!("config_editor.force_orientation_mode"),
                            "setup_force_orientation_mode",
                            &mut config.android.force_orientation_mode,
                            &[
                                (
                                    crate::il2cpp::types::ScreenOrientation_Unknown,
                                    t!("disabled").as_ref(),
                                ),
                                (
                                    crate::il2cpp::types::ScreenOrientation_LandscapeLeft,
                                    t!("config_editor.landscape").as_ref(),
                                ),
                                (
                                    crate::il2cpp::types::ScreenOrientation_Portrait,
                                    t!("config_editor.portrait").as_ref(),
                                ),
                            ],
                        );
                    });

                    // ── Overlay & Controls ──────────────────────────────────
                    setup_section_label(ui, t!("config_editor.graphics_section_display"));
                    settings_card(ui, |ui| {
                        // Orientation-aware overlay scale slider
                        let is_landscape = !is_portrait(ui.ctx());
                        let scale_label = format!(
                            "{} ({})",
                            t!("config_editor.gui_scale"),
                            if is_landscape {
                                t!("config_editor.landscape")
                            } else {
                                t!("config_editor.portrait")
                            }
                        );
                        if is_landscape {
                            #[cfg(target_os = "android")]
                            let target = &mut config.android.gui_landscape_ratio;
                            #[cfg(target_os = "windows")]
                            let target = &mut config.windows.gui_landscape_ratio;

                            if ConfigEditor::list_tile_slider(
                                ui,
                                scale_label,
                                target,
                                0.25..=2.0,
                                0.05,
                                2,
                            )
                            .changed()
                            {
                                #[cfg(target_os = "android")]
                                {
                                    config.android.enable_gui_landscape_ratio = true;
                                }
                                #[cfg(target_os = "windows")]
                                {
                                    config.windows.enable_gui_landscape_ratio = true;
                                }
                            }
                        } else {
                            ConfigEditor::list_tile_slider(
                                ui,
                                scale_label,
                                &mut config.gui_scale,
                                0.25..=2.0,
                                0.05,
                                2,
                            );
                        }

                        // Menu Open Keybind (hidden on touch-only Android devices)
                        #[cfg(target_os = "android")]
                        let show_keybind = crate::android::utils::has_hardware_input_device();
                        #[cfg(target_os = "windows")]
                        let show_keybind = true;
                        if show_keybind {
                            ConfigEditor::space(ui, scale * 4.0);
                            ui.separator();
                            ConfigEditor::space(ui, scale * 4.0);
                            #[cfg(target_os = "windows")]
                            let key_label = crate::windows::utils::vk_to_display_label(
                                config.windows.menu_open_key,
                            );
                            #[cfg(target_os = "android")]
                            let key_label =
                                crate::android::gui_impl::keymap::keycode_display_label(
                                    config.android.menu_open_key,
                                );

                            if keybind_row(
                                ui,
                                t!("config_editor.menu_open_key"),
                                key_label,
                                t!("config_editor.menu_open_key_set"),
                            ) {
                                let keybind_slot = pending_keybind.clone();
                                std::thread::spawn(move || {
                                    let Some(gui_mutex) = Gui::instance() else {
                                        return;
                                    };
                                    let mut gui =
                                        gui_mutex.lock().unwrap_or_else(|e| e.into_inner());
                                    gui.show_window(Box::new(SetKeybindWindow::new(
                                        move |result| {
                                            let Some(raw) = result else { return };
                                            let hachimi = Hachimi::instance();
                                            let mut new_config =
                                                hachimi.config.load().as_ref().clone();
                                            #[cfg(target_os = "windows")]
                                            {
                                                new_config.windows.menu_open_key = raw;
                                            }
                                            #[cfg(target_os = "android")]
                                            {
                                                new_config.android.menu_open_key = raw;
                                            }
                                            save_and_reload_config(new_config);
                                            *keybind_slot.lock().unwrap() = Some(raw);
                                        },
                                    )));
                                });
                            }
                        }
                    });

                    // ── Gameplay & Captions ─────────────────────────────────
                    setup_section_label(ui, t!("config_editor.gameplay_section_general"));
                    settings_card(ui, |ui| {
                        // Captions / Subtitles Toggle
                        ConfigEditor::list_tile_switch(
                            ui,
                            t!("config_editor.captions"),
                            &mut config.caption.caption_enable,
                            true,
                        );

                        // Disable Skill Name Translation
                        ConfigEditor::list_tile_switch(
                            ui,
                            t!("config_editor.disable_skill_name_translation"),
                            &mut config.disable_skill_name_translation,
                            true,
                        );

                        // Disable Tap Effect
                        ConfigEditor::list_tile_switch(
                            ui,
                            t!("config_editor.disable_tap_effect"),
                            &mut config.disable_tap_effect,
                            true,
                        );
                    });

                    // ── Updates & Integrations ──────────────────────────────
                    setup_section_label(ui, t!("config_editor.advanced_section_platform"));
                    settings_card(ui, |ui| {
                        #[cfg(target_os = "windows")]
                        ConfigEditor::list_tile_switch(
                            ui,
                            t!("config_editor.discord_rpc"),
                            &mut config.windows.discord_rpc,
                            true,
                        );

                        ConfigEditor::list_tile_combo(
                            ui,
                            t!("config_editor.bg_update_mode"),
                            "setup_bg_update_mode",
                            &mut config.bg_update_mode,
                            &[
                                (BgUpdateMode::Disabled, &t!("disabled")),
                                (
                                    BgUpdateMode::Periodic,
                                    &t!("config_editor.bg_update_periodic"),
                                ),
                                (BgUpdateMode::Silent, &t!("config_editor.bg_update_silent")),
                            ],
                        );
                    });

                    let ime_pad = ime_scroll_padding(ui.ctx());
                    if ime_pad > 0.0 {
                        ui.add_space(ime_pad);
                    }
                }
                3 => {
                    let on_surface = get_global_color("onSurface");
                    let on_surface_variant = get_global_color("onSurfaceVariant");
                    let avail_h = ui.available_height();
                    let top_pad = ((avail_h - 150.0) * 0.42).max(16.0);

                    ui.add_space(top_pad);
                    ui.vertical_centered(|ui| {
                        draw_completion_badge(ui);
                        ui.add_space(16.0);
                        ui.label(
                            egui::RichText::new(t!("first_time_setup.complete_heading"))
                                .size(18.0)
                                .strong()
                                .color(on_surface),
                        );
                        ui.add_space(8.0);
                        let content_w = ui.available_width().min(360.0);
                        ui.allocate_ui(egui::vec2(content_w, 0.0), |ui| {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(t!("first_time_setup.complete_content"))
                                        .size(13.5)
                                        .color(on_surface_variant),
                                )
                                .wrap(),
                            );
                        });
                    });
                }
                _ => {}
            })
            .show(ctx);

        let did_finish = finished.get();
        let open_res = open && !did_finish && !resp.closed();

        if !open_res {
            self.config.skip_first_time_setup = true;

            if did_finish {
                self.config.translation_repo_index = self.current_tl_repo.clone();
                self.config.translation_repo_index_mod = self.current_tl_repo_mod.clone();

                // Register the chosen repo so the registry + active dir are set up
                // immediately, not only after the first update check.
                if let Some(index) = self.current_tl_repo.clone() {
                    let hachimi = Hachimi::instance();
                    let id = {
                        let mut manager = hachimi.tl_repo_manager.lock().unwrap();
                        let repos_path = hachimi.get_data_path(".tl_repos");
                        let id = match manager.find_by_index(&index) {
                            Some(existing) => existing,
                            None => manager.add(index.clone()),
                        };
                        manager.update_metadata(
                            id,
                            self.current_tl_repo_name.clone(),
                            self.current_tl_repo_desc.clone(),
                            self.current_tl_repo_mod.clone(),
                        );
                        if let Err(e) = manager.save(&repos_path) {
                            warn!("Failed to save .tl_repos: {e}");
                        }
                        id
                    };
                    self.config.selected_tl_repo_id = Some(id);
                }
            }

            save_and_reload_config(self.config.clone());

            if did_finish {
                Hachimi::instance()
                    .tl_updater
                    .clone()
                    .check_for_updates(false, false);
            }
        }

        open_res
    }

    fn window_id(&self) -> Option<egui::Id> {
        Some(self.id)
    }
}
