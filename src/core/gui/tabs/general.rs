use crate::core::gui::config::ConfigEditor;
use crate::core::gui::dialogs::SimpleOkDialog;
use crate::core::gui::windows::theme::ThemeEditorWindow;
use crate::core::gui::Gui;
use crate::core::hachimi::*;
use rust_i18n::t;
use std::thread;

pub fn render(editor: &ConfigEditor, config: &mut crate::core::hachimi::Config, ui: &mut egui::Ui) {
    if ConfigEditor::is_searching() {
        render_settings(editor, config, ui);
        return;
    }

    let surface = egui_material3::theme::get_global_color("surfaceContainerHigh");
    let outline = egui_material3::theme::get_global_color("outlineVariant")
        .linear_multiply(egui_material3::tokens::accent_alpha::BORDER);
    let corner_radius = egui_material3::theme::get_global_card_corner_radius().unwrap_or(16.0);

    egui::Frame::new()
        .fill(surface)
        .stroke(egui::Stroke::new(1.0_f32, outline))
        .corner_radius(corner_radius)
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = crate::core::gui::config::OPTION_ROW_GAP;
            render_settings(editor, config, ui);
        });
}

fn render_settings(
    editor: &ConfigEditor,
    config: &mut crate::core::hachimi::Config,
    ui: &mut egui::Ui,
) {
    let lang_changed = ConfigEditor::list_tile_combo(
        ui,
        t!("config_editor.language"),
        "language",
        &mut config.language,
        Language::CHOICES,
    );
    if lang_changed {
        config.language.set_locale();
    }

    if ConfigEditor::list_tile_switch(
        ui,
        t!("config_editor.disable_overlay"),
        &mut config.disable_gui,
        true,
    )
    .clicked()
        && config.disable_gui
    {
        thread::spawn(|| {
            Gui::instance()
                .unwrap()
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .show_window(Box::new(SimpleOkDialog::new(
                    &t!("warning"),
                    &t!("config_editor.disable_overlay_warning"),
                    || {},
                )));
        });
    }

    // Single orientation-aware overlay scale slider: edits the saved scale
    // value for whichever orientation the viewport is currently in.
    let is_landscape = !crate::core::gui::utils::is_portrait(ui.ctx());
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

        if ConfigEditor::list_tile_slider(ui, scale_label, target, 0.25..=2.0, 0.05, 2).changed() {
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

    #[cfg(target_os = "android")]
    if config.android.force_orientation_mode
        == crate::il2cpp::types::ScreenOrientation_LandscapeLeft
    {
        if ConfigEditor::list_tile_button(ui, t!("config_editor.recommended_ui_scale")) {
            config.ui_scale = 0.6;
            crate::core::gui::request_notification(crate::core::gui::NotificationRequest::Custom(
                t!("notification.recommended_ui_scale_applied").to_string(),
            ));
        }
    }

    if ConfigEditor::list_tile_action_button(ui, t!("theme_editor.title"), t!("open")) {
        thread::spawn(|| {
            Gui::instance()
                .unwrap()
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .show_window(Box::new(ThemeEditorWindow::new()));
        });
    }
    // Hidden on touch-only Android devices: no way to press a keybind without
    // a hardware keyboard or gamepad.
    #[cfg(target_os = "android")]
    let show_keybind = crate::android::utils::has_hardware_input_device();
    #[cfg(target_os = "windows")]
    let show_keybind = true;
    if show_keybind {
        #[cfg(target_os = "windows")]
        let key_label = crate::windows::utils::vk_to_display_label(config.windows.menu_open_key);
        #[cfg(target_os = "android")]
        let key_label =
            crate::android::gui_impl::keymap::keycode_display_label(config.android.menu_open_key);

        if ConfigEditor::list_tile_keybind(
            ui,
            t!("config_editor.menu_open_key"),
            key_label,
            t!("bind_key"),
        ) {
            editor.open_keybind_window(|config, raw| {
                #[cfg(target_os = "windows")]
                {
                    config.windows.menu_open_key = raw;
                }
                #[cfg(target_os = "android")]
                {
                    config.android.menu_open_key = raw;
                }
            });
        }
    }
}
