use crate::core::gui::*;
use crate::core::hachimi;
use crate::core::http::AsyncRequest;
use crate::core::tl_repo;
use crate::core::tl_repo::RepoInfo;
use crate::core::Hachimi;
use egui_material3::*;
use log::warn;
use rust_i18n::t;
use std::sync::Arc;
use std::thread;

fn strip_url_scheme(url: &str) -> &str {
    url.strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or(url)
}

/// Returns a human-readable display name for a `RepoEntry`, falling back to a
/// clean host-derived label when legacy `.tl_repos` entries only store a URL.
fn repo_display_name(repo: &tl_repo::RepoEntry) -> String {
    if let Some(name) = repo.name.as_deref() {
        let trimmed = name.trim();
        if !trimmed.is_empty() {
            return normalize_gui_text(trimmed);
        }
    }
    let stripped = strip_url_scheme(&repo.index);
    let no_query = stripped.split(['?', '#']).next().unwrap_or(stripped);
    let host = no_query.split('/').next().unwrap_or(no_query);
    if !host.is_empty() {
        host.to_string()
    } else {
        repo.index.clone()
    }
}

pub struct RepoSwitcherWindow {
    id: egui::Id,
    confirm_remove: Option<(u32, String)>,
}

impl RepoSwitcherWindow {
    pub fn new() -> RepoSwitcherWindow {
        RepoSwitcherWindow {
            id: random_id(),
            confirm_remove: None,
        }
    }

    fn switch_to_repo(repo: &tl_repo::RepoEntry) {
        let hachimi = Hachimi::instance();
        let config = hachimi.config.load();
        let mut new_config = (**config).clone();
        new_config.selected_tl_repo_id = Some(repo.id);
        new_config.translation_repo_index = Some(repo.index.clone());
        new_config.translation_repo_index_mod = repo.index_mod.clone();
        drop(config);
        save_and_reload_config(new_config);
    }

    fn remove_repo_async(id: u32) {
        thread::spawn(move || {
            let hachimi = Hachimi::instance();
            let repos_path = hachimi.get_data_path(".tl_repos");
            let mut manager = hachimi.tl_repo_manager.lock().unwrap();
            manager.repos.retain(|r| r.id != id);
            if let Err(e) = manager.save(&repos_path) {
                warn!("Failed to save .tl_repos: {e}");
            }
            if id > 1 {
                let cache_path = tl_repo::get_repo_cache_path(id);
                if cache_path.exists() {
                    let _ = std::fs::remove_file(&cache_path);
                }
            }
        });
    }

    fn repo_row(
        ui: &mut egui::Ui,
        repo: &tl_repo::RepoEntry,
        selected_id: &mut Option<u32>,
        confirm_remove: &mut Option<(u32, String)>,
        active_has_addon: bool,
        corner_radius: egui::CornerRadius,
        scale: f32,
    ) {
        let is_active = *selected_id == Some(repo.id);
        let has_addon = repo.index_mod.is_some() || (is_active && active_has_addon);
        let display_name = repo_display_name(repo);
        let short_url = strip_url_scheme(&repo.index);

        let primary = egui_material3::theme::get_global_color("primary");
        let on_surface = egui_material3::theme::get_global_color("onSurface");
        let on_surface_variant = egui_material3::theme::get_global_color("onSurfaceVariant");
        let surface_high = egui_material3::theme::get_global_color("surfaceContainerHigh");
        let secondary_container = egui_material3::theme::get_global_color("secondaryContainer");
        let on_secondary_container =
            egui_material3::theme::get_global_color("onSecondaryContainer");
        let outline_variant = egui_material3::theme::get_global_color("outlineVariant");

        let (fill, stroke, title_color, desc_color, subtle_color) = if is_active {
            (
                secondary_container,
                egui::Stroke::new(1.0_f32, primary.gamma_multiply(0.65)),
                on_secondary_container,
                on_secondary_container.gamma_multiply(0.85),
                on_secondary_container.gamma_multiply(0.70),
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
                on_surface_variant.gamma_multiply(0.78),
            )
        };

        let frame = egui::Frame::NONE
            .fill(fill)
            .stroke(stroke)
            .corner_radius(corner_radius)
            .inner_margin(egui::Margin::symmetric(14, 12));

        if confirm_remove.as_ref().map(|(id, _)| *id) == Some(repo.id) {
            let (confirm_fill, confirm_stroke, confirm_text) = if is_active {
                let error = egui_material3::theme::get_global_color("error");
                let error_container = egui_material3::theme::get_global_color("errorContainer");
                let on_error_container =
                    egui_material3::theme::get_global_color("onErrorContainer");
                (
                    error_container,
                    egui::Stroke::new(1.0_f32, error.gamma_multiply(0.45)),
                    on_error_container,
                )
            } else {
                (fill, stroke, title_color)
            };
            egui::Frame::NONE
                .fill(confirm_fill)
                .stroke(confirm_stroke)
                .corner_radius(corner_radius)
                .inner_margin(egui::Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 8.0 * scale;
                    if is_active {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(t!(
                                    "change_translation_repo.cannot_remove_active"
                                ))
                                .size(12.5)
                                .color(confirm_text),
                            )
                            .wrap(),
                        );
                        ui.horizontal(|ui| {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.add(MaterialButton::filled(t!("ok"))).clicked() {
                                        *confirm_remove = None;
                                    }
                                },
                            );
                        });
                    } else {
                        if let Some((_, ref name)) = *confirm_remove {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(t!(
                                        "change_translation_repo.confirm_remove",
                                        name = name
                                    ))
                                    .size(12.5)
                                    .color(confirm_text),
                                )
                                .wrap(),
                            );
                        }
                        ui.horizontal(|ui| {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.spacing_mut().item_spacing.x = 8.0 * scale;
                                    if ui.add(MaterialButton::filled(t!("remove"))).clicked() {
                                        let (id, _) = confirm_remove.take().unwrap();
                                        Self::remove_repo_async(id);
                                    }
                                    if ui.add(MaterialButton::outlined(t!("cancel"))).clicked() {
                                        *confirm_remove = None;
                                    }
                                },
                            );
                        });
                    }
                });
            return;
        }

        // Compose-style ListItem layout:
        // Reserve leading radio (20 dp + 12 dp gap) and trailing action
        // (28 dp + 8 dp gap) symmetrically, lay out the center text column
        // naturally with zero extra interact_size bloat, then paint/interact
        // the leading radio and trailing trash icon dead-center on the final
        // card midpoint.
        let radio_w = 20.0;
        let leading_gap = 12.0;
        let trailing_btn_w = 28.0;
        let trailing_gap = 8.0;

        let inner = frame.show(ui, |ui| {
            let total_w = ui.available_width();
            ui.set_min_width(total_w);
            let text_w = (total_w - radio_w - leading_gap - trailing_btn_w - trailing_gap).max(80.0);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.add_space(radio_w + leading_gap);

                ui.allocate_ui_with_layout(
                    egui::vec2(text_w, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.spacing_mut().interact_size.y = 0.0;

                        // Headline row: title + optional compact + addon pill.
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            ui.spacing_mut().interact_size.y = 0.0;
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&display_name)
                                        .size(13.5)
                                        .strong()
                                        .color(title_color),
                                )
                                .truncate(),
                            );
                            if has_addon {
                                super::setup::repo_addon_chip(ui);
                            }
                        });

                        // Optional description (from repo metadata).
                        if let Some(desc) = repo.short_desc.as_deref() {
                            let trimmed = desc.trim();
                            if !trimmed.is_empty() {
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(normalize_gui_text(trimmed))
                                            .size(12.0)
                                            .color(desc_color),
                                    )
                                    .wrap(),
                                );
                            }
                        }

                        // Compact URL subtitle.
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(short_url)
                                    .size(11.0)
                                    .color(subtle_color),
                            )
                            .truncate(),
                        )
                        .on_hover_text(&repo.index);
                    },
                );
            });
        });

        let card_rect = inner.response.rect;
        let inner_left = card_rect.left() + 14.0;
        let inner_right = card_rect.right() - 14.0;
        let mid_y = card_rect.center().y;

        // Paint leading MD3 radio circle mathematically centered on card midpoint.
        let radio_center = egui::pos2(inner_left + radio_w * 0.5, mid_y);
        let ring_color = if is_active {
            primary
        } else {
            on_surface_variant
        };
        ui.painter()
            .circle_stroke(radio_center, 8.5, egui::Stroke::new(1.8_f32, ring_color));
        if is_active {
            ui.painter().circle_filled(radio_center, 4.8, primary);
        }

        // Trailing remove icon button pinned flush to the right inner edge and
        // mathematically centered on card midpoint.
        let error_color = egui_material3::theme::get_global_color("error");
        let btn_rect = egui::Rect::from_center_size(
            egui::pos2(inner_right - trailing_btn_w * 0.5, mid_y),
            egui::vec2(trailing_btn_w, trailing_btn_w),
        );
        let btn_resp = ui
            .interact(
                btn_rect,
                ui.id().with(("repo_remove_btn", repo.id)),
                egui::Sense::click(),
            )
            .on_hover_text(t!("remove").as_ref());
        let btn_hovered = btn_resp.hovered();
        let icon_color = if btn_hovered { error_color } else { subtle_color };
        if btn_hovered {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            ui.painter().rect_filled(
                btn_rect,
                egui::CornerRadius::same(14),
                error_color.gamma_multiply(0.12),
            );
        }
        {
            let c = btn_rect.center();
            let s = egui::Stroke::new(1.4_f32, icon_color);
            let p = ui.painter();
            p.line_segment([egui::pos2(c.x - 6.0, c.y - 3.5), egui::pos2(c.x + 6.0, c.y - 3.5)], s);
            p.line_segment([egui::pos2(c.x - 2.2, c.y - 5.8), egui::pos2(c.x + 2.2, c.y - 5.8)], s);
            p.line_segment([egui::pos2(c.x - 2.2, c.y - 5.8), egui::pos2(c.x - 2.2, c.y - 3.5)], s);
            p.line_segment([egui::pos2(c.x + 2.2, c.y - 5.8), egui::pos2(c.x + 2.2, c.y - 3.5)], s);
            p.rect_stroke(
                egui::Rect::from_center_size(egui::pos2(c.x, c.y + 1.5), egui::vec2(9.0, 9.5)),
                egui::CornerRadius {
                    nw: 0,
                    ne: 0,
                    sw: 2,
                    se: 2,
                },
                s,
                egui::StrokeKind::Inside,
            );
            p.line_segment([egui::pos2(c.x - 1.7, c.y - 1.0), egui::pos2(c.x - 1.7, c.y + 4.0)], s);
            p.line_segment([egui::pos2(c.x + 1.7, c.y - 1.0), egui::pos2(c.x + 1.7, c.y + 4.0)], s);
        }
        let remove_clicked = btn_resp.clicked();

        // Make the card body clickable (excluding the trailing remove button).
        if !remove_clicked {
            let body_rect = egui::Rect::from_min_max(
                card_rect.min,
                egui::pos2(
                    (btn_rect.left() - trailing_gap * 0.5).max(card_rect.min.x),
                    card_rect.max.y,
                ),
            );
            let card_resp = ui.interact(
                body_rect,
                ui.id().with(("repo_card_click", repo.id)),
                egui::Sense::click(),
            );
            if card_resp.hovered() && !is_active {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                ui.painter().rect_filled(
                    card_rect,
                    corner_radius,
                    on_surface.gamma_multiply(0.05),
                );
            }
            if card_resp.clicked() && !is_active {
                *selected_id = Some(repo.id);
                Self::switch_to_repo(repo);
            }
        } else {
            *confirm_remove = Some((repo.id, display_name));
        }
    }
}

impl AppWindow for RepoSwitcherWindow {
    fn run(&mut self, ctx: &egui::Context) -> bool {
        let scale = get_scale(ctx);
        let size = subwindow_size(ctx);
        let max_scroll_h = (ctx.viewport_rect().height() * 0.50).clamp(220.0 * scale, 380.0 * scale);
        let mut open = true;
        let mut open2 = true;

        let hachimi = Hachimi::instance();
        let manager = hachimi.tl_repo_manager.lock().unwrap();
        let config = hachimi.config.load();
        let current_repo_id = config.selected_tl_repo_id;
        let active_has_addon = config.translation_repo_index_mod.is_some();
        drop(config);
        let mut selected_id = current_repo_id;
        let has_repos = !manager.repos.is_empty();

        new_window(ctx, self.id, t!("change_translation_repo.title"))
            .open(&mut open)
            .min_width(size.x)
            .max_width(size.x)
            .show(ctx, |ui| {
                simple_window_layout(
                    ui,
                    self.id,
                    |ui| {
                        let avail_w = ui.available_width();
                        egui::ScrollArea::vertical()
                            .id_salt("repo_switcher_scroll")
                            .auto_shrink([false, true])
                            .max_height(max_scroll_h)
                            .show(ui, |ui| {
                                ui.set_width(avail_w);
                                egui::Frame::NONE
                                    .inner_margin(egui::Margin::symmetric(
                                        (LIST_TILE_PAD_H * scale) as i8,
                                        (4.0 * scale) as i8,
                                    ))
                                    .show(ui, |ui| {
                                        if !has_repos {
                                            ui.vertical_centered(|ui| {
                                                ui.add_space(20.0 * scale);
                                                ui.label(
                                                    egui::RichText::new(t!(
                                                        "change_translation_repo.no_repos"
                                                    ))
                                                    .color(
                                                        egui_material3::theme::get_global_color(
                                                            "onSurfaceVariant",
                                                        ),
                                                    ),
                                                );
                                                ui.add_space(10.0 * scale);
                                            });
                                        } else {
                                            let outer_cr =
                                                egui_material3::theme::get_global_card_corner_radius()
                                                    .unwrap_or(16.0);
                                            let inner_cr =
                                                egui_material3::tokens::CONNECTED_INNER_CORNER;
                                            let group_gap =
                                                egui_material3::tokens::CONNECTED_GROUP_GAP;

                                            let active_repos: Vec<_> = manager
                                                .repos
                                                .iter()
                                                .filter(|r| current_repo_id == Some(r.id))
                                                .collect();
                                            let available_repos: Vec<_> = manager
                                                .repos
                                                .iter()
                                                .filter(|r| current_repo_id != Some(r.id))
                                                .collect();

                                            ui.spacing_mut().item_spacing.y = group_gap;

                                            if !active_repos.is_empty() {
                                                section_heading(
                                                    ui,
                                                    t!("change_translation_repo.active"),
                                                );
                                                let count = active_repos.len();
                                                for (idx, repo) in active_repos.iter().enumerate() {
                                                    let radius =
                                                        egui_material3::tokens::connected_column_radius(
                                                            idx, count, outer_cr, inner_cr,
                                                        );
                                                    Self::repo_row(
                                                        ui,
                                                        repo,
                                                        &mut selected_id,
                                                        &mut self.confirm_remove,
                                                        active_has_addon,
                                                        radius,
                                                        scale,
                                                    );
                                                }
                                            }

                                            if !available_repos.is_empty() {
                                                if !active_repos.is_empty() {
                                                    ui.add_space(8.0 * scale);
                                                }
                                                section_heading(
                                                    ui,
                                                    t!("change_translation_repo.available"),
                                                );
                                                let count = available_repos.len();
                                                for (idx, repo) in
                                                    available_repos.iter().enumerate()
                                                {
                                                    let radius =
                                                        egui_material3::tokens::connected_column_radius(
                                                            idx, count, outer_cr, inner_cr,
                                                        );
                                                    Self::repo_row(
                                                        ui,
                                                        repo,
                                                        &mut selected_id,
                                                        &mut self.confirm_remove,
                                                        active_has_addon,
                                                        radius,
                                                        scale,
                                                    );
                                                }
                                            }
                                        }
                                    });
                                let ime_pad = ime_scroll_padding(ui.ctx());
                                if ime_pad > 0.0 {
                                    ui.add_space(ime_pad);
                                }
                            });
                    },
                    |ui| {
                        if ui.add(MaterialButton::outlined(t!("cancel"))).clicked() {
                            open2 = false;
                        }
                        if ui
                            .add(MaterialButton::filled(t!(
                                "change_translation_repo.browse_repositories"
                            )))
                            .clicked()
                        {
                            thread::spawn(|| {
                                let Some(gui_mutex) = Gui::instance() else {
                                    return;
                                };
                                let mut gui = gui_mutex.lock().unwrap();
                                gui.show_window(Box::new(AddRepoWindow::new()));
                            });
                        }
                    },
                );
            });

        open &= open2;
        open
    }

    fn window_id(&self) -> Option<egui::Id> {
        Some(self.id)
    }
}

pub struct AddRepoWindow {
    id: egui::Id,
    index_request: Arc<AsyncRequest<Vec<RepoInfo>>>,
    config: hachimi::Config,
    current_tl_repo: Option<String>,
    current_tl_repo_mod: Option<String>,
    current_tl_repo_name: Option<String>,
    current_tl_repo_desc: Option<String>,
    has_auto_selected: bool,
}

impl AddRepoWindow {
    pub fn new() -> AddRepoWindow {
        let config = (**Hachimi::instance().config.load()).clone();
        AddRepoWindow {
            id: random_id(),
            index_request: Arc::new(tl_repo::new_meta_index_request()),
            config,
            current_tl_repo: None,
            current_tl_repo_mod: None,
            current_tl_repo_name: None,
            current_tl_repo_desc: None,
            has_auto_selected: false,
        }
    }
}

impl AppWindow for AddRepoWindow {
    fn run(&mut self, ctx: &egui::Context) -> bool {
        let scale = get_scale(ctx);
        let size = subwindow_size(ctx);
        let max_scroll_h = (ctx.viewport_rect().height() * 0.52).clamp(240.0 * scale, 400.0 * scale);
        let mut open = true;
        let mut open2 = true;

        let builder = egui::UiBuilder::new()
            .id(self.id)
            .layout(egui::Layout::top_down(egui::Align::Center).with_cross_justify(true));

        new_window(ctx, self.id, t!("add_translation_repo.title"))
            .open(&mut open)
            .min_width(size.x)
            .max_width(size.x)
            .show(ctx, |ui| {
                ui.scope_builder(builder, |ui| {
                    ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                        let avail_w = ui.available_width();
                        egui::ScrollArea::vertical()
                            .id_salt("add_repo_scroll")
                            .auto_shrink([false, true])
                            .max_height(max_scroll_h)
                            .show(ui, |ui| {
                                ui.set_width(avail_w);
                                egui::Frame::NONE
                                    .inner_margin(egui::Margin::symmetric(
                                        (LIST_TILE_PAD_H * scale) as i8,
                                        (4.0 * scale) as i8,
                                    ))
                                    .show(ui, |ui| {
                                        let on_surface_variant =
                                            egui_material3::theme::get_global_color(
                                                "onSurfaceVariant",
                                            );
                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(t!(
                                                    "add_translation_repo.select_translation_repo"
                                                ))
                                                .size(13.0)
                                                .color(on_surface_variant),
                                            )
                                            .wrap(),
                                        );
                                        ui.add_space(8.0 * scale);

                                        let index_req = self.index_request.clone();
                                        let current_lang_str = self.config.language.locale_str();

                                        async_request_ui_content(
                                            ui,
                                            index_req,
                                            || {
                                                self.index_request =
                                                    Arc::new(tl_repo::new_meta_index_request());
                                            },
                                            |ui, repo_list| {
                                                let hachimi = Hachimi::instance();

                                                let mut filtered_repos: Vec<_> = repo_list
                                                    .iter()
                                                    .filter(|repo| {
                                                        repo.region == hachimi.game.region
                                                    })
                                                    .collect();

                                                if !self.has_auto_selected
                                                    && self.current_tl_repo.is_none()
                                                {
                                                    if let Some(matched) = filtered_repos
                                                        .iter()
                                                        .find(|r| {
                                                            r.is_recommended(current_lang_str)
                                                        })
                                                    {
                                                        self.current_tl_repo =
                                                            Some(matched.index.clone());
                                                        self.current_tl_repo_mod =
                                                            matched.index_mod.clone();
                                                        self.current_tl_repo_name = Some(
                                                            normalize_gui_text(&matched.name),
                                                        );
                                                        self.current_tl_repo_desc = matched
                                                            .short_desc
                                                            .as_deref()
                                                            .map(normalize_gui_text);
                                                    }
                                                    self.has_auto_selected = true;
                                                }

                                                filtered_repos.sort_by_key(|repo| {
                                                    !repo.is_recommended(current_lang_str)
                                                });

                                                if filtered_repos.is_empty() {
                                                    ui.label(t!(
                                                        "first_time_setup.no_compatible_repo"
                                                    ));
                                                    return;
                                                }

                                                let outer_cr =
                                                    egui_material3::theme::get_global_card_corner_radius()
                                                        .unwrap_or(16.0);
                                                let inner_cr =
                                                    egui_material3::tokens::CONNECTED_INNER_CORNER;
                                                let group_gap =
                                                    egui_material3::tokens::CONNECTED_GROUP_GAP;

                                                ui.spacing_mut().item_spacing.y = group_gap;

                                                if super::setup::repo_radio_card(
                                                    ui,
                                                    ui.id().with("add_repo_skip"),
                                                    self.current_tl_repo.is_none(),
                                                    t!("first_time_setup.skip_translation")
                                                        .as_ref(),
                                                    false,
                                                    false,
                                                    None,
                                                    egui_material3::tokens::connected_column_radius(
                                                        0, 1, outer_cr, inner_cr,
                                                    ),
                                                ) {
                                                    self.current_tl_repo = None;
                                                    self.current_tl_repo_mod = None;
                                                    self.current_tl_repo_name = None;
                                                    self.current_tl_repo_desc = None;
                                                }

                                                let (recommended_repos, other_repos): (
                                                    Vec<_>,
                                                    Vec<_>,
                                                ) = filtered_repos
                                                    .iter()
                                                    .copied()
                                                    .partition(|repo| {
                                                        repo.is_recommended(current_lang_str)
                                                    });

                                                for (group_idx, group) in
                                                    [recommended_repos, other_repos]
                                                        .iter()
                                                        .enumerate()
                                                {
                                                    if group.is_empty() {
                                                        continue;
                                                    }
                                                    ui.add_space(10.0);
                                                    let group_len = group.len();
                                                    for (item_idx, repo) in
                                                        group.iter().enumerate()
                                                    {
                                                        let is_matched = repo
                                                            .is_recommended(current_lang_str);
                                                        let is_selected = self
                                                            .current_tl_repo
                                                            .as_ref()
                                                            == Some(&repo.index);
                                                        let repo_name =
                                                            normalize_gui_text(&repo.name);
                                                        let short_desc = repo
                                                            .short_desc
                                                            .as_deref()
                                                            .map(normalize_gui_text);
                                                        let radius =
                                                            egui_material3::tokens::connected_column_radius(
                                                                item_idx, group_len, outer_cr,
                                                                inner_cr,
                                                            );

                                                        if super::setup::repo_radio_card(
                                                            ui,
                                                            ui.id().with((
                                                                "add_repo_opt",
                                                                group_idx,
                                                                item_idx,
                                                            )),
                                                            is_selected,
                                                            &repo_name,
                                                            is_matched,
                                                            repo.index_mod.is_some(),
                                                            short_desc.as_deref(),
                                                            radius,
                                                        ) {
                                                            self.current_tl_repo =
                                                                Some(repo.index.clone());
                                                            self.current_tl_repo_mod =
                                                                repo.index_mod.clone();
                                                            self.current_tl_repo_name =
                                                                Some(repo_name);
                                                            self.current_tl_repo_desc = short_desc;
                                                        }
                                                    }
                                                }
                                            },
                                        );
                                    });
                                let ime_pad = ime_scroll_padding(ui.ctx());
                                if ime_pad > 0.0 {
                                    ui.add_space(ime_pad);
                                }
                            });
                    });

                    window_action_bar(
                        ui,
                        scale,
                        |_| {},
                        |ui| {
                            if ui.add(MaterialButton::outlined(t!("cancel"))).clicked() {
                                open2 = false;
                            }
                            if ui
                                .add_enabled(
                                    self.current_tl_repo.is_some(),
                                    MaterialButton::filled(t!("save")),
                                )
                                .clicked()
                            {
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
                                    let config = hachimi.config.load();
                                    let mut new_config = (**config).clone();
                                    new_config.selected_tl_repo_id = Some(id);
                                    new_config.translation_repo_index = Some(index);
                                    new_config.translation_repo_index_mod =
                                        self.current_tl_repo_mod.clone();
                                    drop(config);
                                    save_and_reload_config(new_config);
                                }
                                open2 = false;
                            }
                        },
                    );
                });
            });

        open &= open2;
        open
    }

    fn window_id(&self) -> Option<egui::Id> {
        Some(self.id)
    }
}
