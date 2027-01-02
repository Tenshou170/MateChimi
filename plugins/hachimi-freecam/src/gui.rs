//! Localized MD3 sidebar section, settings window, and cheatsheet window.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

use crate::api;
use crate::config::{self, FreeCamConfig, FreeCameraMode};
use crate::i18n;
use crate::math::Vec3;
use crate::state;

static SETTINGS_WINDOW_ID: AtomicI32 = AtomicI32::new(-1);
static SETTINGS_WINDOW_OPEN: AtomicBool = AtomicBool::new(false);
static CHEATSHEET_WINDOW_ID: AtomicI32 = AtomicI32::new(-1);
static CHEATSHEET_WINDOW_OPEN: AtomicBool = AtomicBool::new(false);

unsafe extern "C" fn on_settings_window_close(_userdata: *mut c_void) {
    SETTINGS_WINDOW_OPEN.store(false, Ordering::Release);
    SETTINGS_WINDOW_ID.store(-1, Ordering::Release);
}

unsafe extern "C" fn on_cheatsheet_window_close(_userdata: *mut c_void) {
    CHEATSHEET_WINDOW_OPEN.store(false, Ordering::Release);
    CHEATSHEET_WINDOW_ID.store(-1, Ordering::Release);
}

unsafe fn draw_vec3_sliders(
    api: &api::Api,
    ui: *mut c_void,
    label_key: &str,
    v: &mut Vec3,
    min: f32,
    max: f32,
    step: f32,
) -> bool {
    let Some(slider_f32) = api.gui_ui_slider_f32 else {
        return false;
    };
    let label = i18n::tr(label_key);
    (api.gui_ui_label)(ui, label.as_ptr());
    let mut changed = false;
    if let Some(small) = api.gui_ui_small {
        small(ui, c"X".as_ptr());
    }
    changed |= slider_f32(ui, &mut v.x, min, max, step, 2);
    if let Some(small) = api.gui_ui_small {
        small(ui, c"Y".as_ptr());
    }
    changed |= slider_f32(ui, &mut v.y, min, max, step, 2);
    if let Some(small) = api.gui_ui_small {
        small(ui, c"Z".as_ptr());
    }
    changed |= slider_f32(ui, &mut v.z, min, max, step, 2);
    changed
}

extern "C" fn draw_settings_window_body(ui: *mut c_void, _userdata: *mut c_void) {
    let Some(api) = api::get() else {
        return;
    };
    let Ok(mut cfg) = config::CONFIG.lock() else {
        return;
    };
    let mut changed = false;

    unsafe {
        // ── General ─────────────────────────────────────────────────────────
        (api.gui_ui_heading)(ui, i18n::tr("section_general").as_ptr());
        changed |= api::ui_toggle(api, ui, &i18n::tr("enable"), &mut cfg.enabled);
        changed |= api::ui_toggle(
            api,
            ui,
            &i18n::tr("remove_camera_effects"),
            &mut cfg.remove_camera_effects,
        );
        changed |= api::ui_toggle(api, ui, &i18n::tr("show_overlay"), &mut cfg.show_overlay);

        if let Some(combo) = api.gui_ui_combo_menu {
            (api.gui_ui_label)(ui, i18n::tr("mode").as_ptr());
            let m0 = i18n::tr("mode_free");
            let m1 = i18n::tr("mode_first_person");
            let m2 = i18n::tr("mode_selfie_stick");
            let items = [m0.as_ptr(), m1.as_ptr(), m2.as_ptr()];
            let mut idx = match cfg.mode {
                FreeCameraMode::Free => 0,
                FreeCameraMode::FirstPerson => 1,
                FreeCameraMode::SelfieStick => 2,
            };
            let mut search = [0 as std::ffi::c_char; 64];
            if combo(
                ui,
                c"freecam_mode_combo".as_ptr(),
                &mut idx,
                items.as_ptr(),
                items.len(),
                search.as_mut_ptr(),
                search.len(),
            ) {
                cfg.mode = match idx {
                    1 => FreeCameraMode::FirstPerson,
                    2 => FreeCameraMode::SelfieStick,
                    _ => FreeCameraMode::Free,
                };
                changed = true;
            }
        }

        if let Some(slider_f32) = api.gui_ui_slider_f32 {
            (api.gui_ui_label)(ui, i18n::tr("look_step").as_ptr());
            changed |= slider_f32(ui, &mut cfg.look_step, 0.1, 10.0, 0.1, 1);

            (api.gui_ui_label)(ui, i18n::tr("mouse_speed").as_ptr());
            changed |= slider_f32(ui, &mut cfg.mouse_speed, 0.5, 40.0, 0.5, 1);

            (api.gui_ui_label)(ui, i18n::tr("gamepad_deadzone").as_ptr());
            changed |= slider_f32(ui, &mut cfg.gamepad_deadzone, 0.0, 0.5, 0.01, 2);

            (api.gui_ui_label)(ui, i18n::tr("gamepad_move_speed").as_ptr());
            changed |= slider_f32(ui, &mut cfg.gamepad_move_speed, 0.1, 5.0, 0.1, 1);

            (api.gui_ui_label)(ui, i18n::tr("gamepad_look_speed").as_ptr());
            changed |= slider_f32(ui, &mut cfg.gamepad_look_speed, 0.1, 5.0, 0.1, 1);
        }

        if cfg!(target_os = "android") {
            changed |= api::ui_toggle(
                api,
                ui,
                &i18n::tr("android_controls_button"),
                &mut cfg.android_touch_controls,
            );
            if let Some(slider_f32) = api.gui_ui_slider_f32 {
                (api.gui_ui_label)(ui, i18n::tr("touch_sensitivity").as_ptr());
                changed |= slider_f32(ui, &mut cfg.touch_sensitivity, 0.5, 40.0, 0.5, 1);

                (api.gui_ui_label)(ui, i18n::tr("gyro_sensitivity").as_ptr());
                changed |= slider_f32(ui, &mut cfg.gyro_sensitivity, 0.5, 40.0, 0.5, 1);

                (api.gui_ui_label)(ui, i18n::tr("gyro_deadzone").as_ptr());
                changed |= slider_f32(ui, &mut cfg.gyro_deadzone, 0.0, 0.2, 0.005, 3);

                (api.gui_ui_label)(ui, i18n::tr("accelero_sensitivity").as_ptr());
                changed |= slider_f32(ui, &mut cfg.accelero_sensitivity, 0.5, 40.0, 0.5, 1);

                (api.gui_ui_label)(ui, i18n::tr("accelero_deadzone").as_ptr());
                changed |= slider_f32(ui, &mut cfg.accelero_deadzone, 0.0, 0.5, 0.01, 2);
            }
        }

        // ── Live ────────────────────────────────────────────────────────────
        if let Some(sep) = api.gui_ui_separator {
            sep(ui);
        }
        (api.gui_ui_heading)(ui, i18n::tr("section_live").as_ptr());
        changed |= api::ui_toggle(
            api,
            ui,
            &i18n::tr("live_remove_screen_effects"),
            &mut cfg.live_remove_screen_effects,
        );
        changed |= api::ui_toggle(
            api,
            ui,
            &i18n::tr("live_disable_character_teleport"),
            &mut cfg.live_disable_character_teleport,
        );
        changed |= api::ui_toggle(
            api,
            ui,
            &i18n::tr("live_force_all_characters_visible"),
            &mut cfg.live_force_all_characters_visible,
        );
        changed |= api::ui_toggle(
            api,
            ui,
            &i18n::tr("selfie_use_head_transform"),
            &mut cfg.selfie_use_head_transform,
        );
        changed |= api::ui_toggle(
            api,
            ui,
            &i18n::tr("live_follow_smooth"),
            &mut cfg.live_follow_smooth,
        );

        if let Some(slider_f32) = api.gui_ui_slider_f32 {
            (api.gui_ui_label)(ui, i18n::tr("live_move_step").as_ptr());
            changed |= slider_f32(ui, &mut cfg.live_move_step, 0.05, 5.0, 0.05, 2);

            (api.gui_ui_label)(ui, i18n::tr("live_fov").as_ptr());
            changed |= slider_f32(ui, &mut cfg.live_fov, 10.0, 140.0, 1.0, 0);

            (api.gui_ui_label)(ui, i18n::tr("live_selfie_horizontal_stabilization").as_ptr());
            changed |= slider_f32(
                ui,
                &mut cfg.live_selfie_horizontal_stabilization,
                0.0,
                1.0,
                0.05,
                2,
            );

            (api.gui_ui_label)(ui, i18n::tr("live_selfie_vertical_stabilization").as_ptr());
            changed |= slider_f32(
                ui,
                &mut cfg.live_selfie_vertical_stabilization,
                0.0,
                1.0,
                0.05,
                2,
            );

            (api.gui_ui_label)(ui, i18n::tr("live_follow_smooth_lookat_step").as_ptr());
            changed |= slider_f32(
                ui,
                &mut cfg.live_follow_smooth_lookat_step,
                0.05,
                1.0,
                0.05,
                2,
            );

            (api.gui_ui_label)(ui, i18n::tr("live_follow_smooth_pos_step").as_ptr());
            changed |= slider_f32(ui, &mut cfg.live_follow_smooth_pos_step, 0.05, 1.0, 0.05, 2);
        }

        if let Some(slider_i32) = api.gui_ui_slider_i32 {
            (api.gui_ui_label)(ui, i18n::tr("live_target_position").as_ptr());
            changed |= slider_i32(ui, &mut cfg.live_target_position_index, 0, 18, 1);

            (api.gui_ui_label)(ui, i18n::tr("live_target_part").as_ptr());
            changed |= slider_i32(ui, &mut cfg.live_target_part_index, 0, 6, 1);
        }

        changed |= draw_vec3_sliders(
            api,
            ui,
            "live_follow_offset",
            &mut cfg.live_follow_offset,
            -10.0,
            10.0,
            0.1,
        );
        changed |= draw_vec3_sliders(
            api,
            ui,
            "live_follow_lookat_offset",
            &mut cfg.live_follow_lookat_offset,
            -5.0,
            5.0,
            0.05,
        );
        changed |= draw_vec3_sliders(
            api,
            ui,
            "live_first_person_offset",
            &mut cfg.live_first_person_offset,
            -2.0,
            2.0,
            0.01,
        );

        // ── Race ────────────────────────────────────────────────────────────
        if let Some(sep) = api.gui_ui_separator {
            sep(ui);
        }
        (api.gui_ui_heading)(ui, i18n::tr("section_race").as_ptr());
        changed |= api::ui_toggle(
            api,
            ui,
            &i18n::tr("reset_on_race_end"),
            &mut cfg.reset_on_race_end,
        );

        if let Some(slider_f32) = api.gui_ui_slider_f32 {
            (api.gui_ui_label)(ui, i18n::tr("race_move_step").as_ptr());
            changed |= slider_f32(ui, &mut cfg.race_move_step, 0.05, 5.0, 0.05, 2);

            (api.gui_ui_label)(ui, i18n::tr("race_fov").as_ptr());
            changed |= slider_f32(ui, &mut cfg.race_fov, 10.0, 140.0, 1.0, 0);

            (api.gui_ui_label)(ui, i18n::tr("race_follow_distance").as_ptr());
            changed |= slider_f32(ui, &mut cfg.race_follow_distance, 0.0, 30.0, 0.5, 1);
        }

        if let Some(slider_i32) = api.gui_ui_slider_i32 {
            (api.gui_ui_label)(ui, i18n::tr("race_target_index").as_ptr());
            changed |= slider_i32(ui, &mut cfg.race_target_index, -1, 17, 1);
        }

        changed |= draw_vec3_sliders(
            api,
            ui,
            "race_follow_offset",
            &mut cfg.race_follow_offset,
            -20.0,
            20.0,
            0.25,
        );
        changed |= draw_vec3_sliders(
            api,
            ui,
            "race_first_person_lookat_offset",
            &mut cfg.race_first_person_lookat_offset,
            -5.0,
            5.0,
            0.05,
        );
    }

    if changed {
        config::save(&cfg);
        state::sync_from_config(&cfg);
    }
}

extern "C" fn draw_settings_window_footer(ui: *mut c_void, _userdata: *mut c_void) {
    let Some(api) = api::get() else {
        return;
    };
    let Some(button) = api.gui_ui_button else {
        return;
    };
    unsafe {
        if button(ui, i18n::tr("restore_defaults").as_ptr()) {
            if let Ok(mut cfg) = config::CONFIG.lock() {
                *cfg = FreeCamConfig::default();
                config::save(&cfg);
                state::sync_from_config(&cfg);
            }
            state::reset_camera();
        }
        if button(ui, i18n::tr("cheatsheet_title").as_ptr()) {
            open_cheatsheet_window();
        }
        if button(ui, i18n::tr("done").as_ptr()) {
            let win_id = SETTINGS_WINDOW_ID.load(Ordering::Acquire);
            if win_id >= 0 {
                if let Some(close_fn) = api.gui_close_window {
                    close_fn(win_id);
                }
            }
        }
    }
}

extern "C" fn draw_cheatsheet_body(ui: *mut c_void, _userdata: *mut c_void) {
    let Some(api) = api::get() else {
        return;
    };
    let contents = i18n::tr_str("cheatsheet_contents");
    unsafe {
        for line in contents.lines() {
            if let Some(heading) = line.strip_prefix("### ").or_else(|| line.strip_prefix("## ")) {
                (api.gui_ui_heading)(ui, i18n::tr(heading).as_ptr());
            } else if let Some(heading) = line.strip_prefix("# ") {
                (api.gui_ui_heading)(ui, i18n::tr(heading).as_ptr());
            } else if line.trim() == "---" {
                if let Some(sep) = api.gui_ui_separator {
                    sep(ui);
                }
            } else {
                let c = std::ffi::CString::new(line).unwrap_or_default();
                (api.gui_ui_label)(ui, c.as_ptr());
            }
        }
    }
}

extern "C" fn draw_cheatsheet_footer(ui: *mut c_void, _userdata: *mut c_void) {
    let Some(api) = api::get() else {
        return;
    };
    let Some(button) = api.gui_ui_button else {
        return;
    };
    unsafe {
        if button(ui, i18n::tr("done").as_ptr()) {
            let win_id = CHEATSHEET_WINDOW_ID.load(Ordering::Acquire);
            if win_id >= 0 {
                if let Some(close_fn) = api.gui_close_window {
                    close_fn(win_id);
                }
            }
        }
    }
}

fn open_settings_window() {
    let Some(api) = api::get() else {
        return;
    };
    if SETTINGS_WINDOW_OPEN.load(Ordering::Acquire) {
        return;
    }
    let (Some(new_id), Some(show_win)) = (api.gui_new_window_id, api.gui_show_window) else {
        return;
    };
    let title = i18n::tr("settings_title");
    unsafe {
        let id = new_id();
        if let Some(on_close) = api.gui_window_on_close {
            on_close(id, Some(on_settings_window_close));
        }
        SETTINGS_WINDOW_ID.store(id, Ordering::Release);
        SETTINGS_WINDOW_OPEN.store(true, Ordering::Release);
        show_win(
            id,
            title.as_ptr(),
            Some(draw_settings_window_body),
            Some(draw_settings_window_footer),
            std::ptr::null_mut(),
        );
    }
}

fn open_cheatsheet_window() {
    let Some(api) = api::get() else {
        return;
    };
    if CHEATSHEET_WINDOW_OPEN.load(Ordering::Acquire) {
        return;
    }
    let (Some(new_id), Some(show_win)) = (api.gui_new_window_id, api.gui_show_window) else {
        return;
    };
    let title = i18n::tr("cheatsheet_title");
    unsafe {
        let id = new_id();
        if let Some(on_close) = api.gui_window_on_close {
            on_close(id, Some(on_cheatsheet_window_close));
        }
        CHEATSHEET_WINDOW_ID.store(id, Ordering::Release);
        CHEATSHEET_WINDOW_OPEN.store(true, Ordering::Release);
        show_win(
            id,
            title.as_ptr(),
            Some(draw_cheatsheet_body),
            Some(draw_cheatsheet_footer),
            std::ptr::null_mut(),
        );
    }
}

pub extern "C" fn draw_menu_section(ui: *mut c_void, _userdata: *mut c_void) {
    let Some(api) = api::get() else {
        return;
    };
    unsafe {
        (api.gui_ui_heading)(ui, i18n::tr("menu_title").as_ptr());

        if let Ok(mut cfg) = config::CONFIG.lock() {
            if api::ui_toggle(api, ui, &i18n::tr("enable"), &mut cfg.enabled) {
                config::save(&cfg);
                state::sync_from_config(&cfg);
            }
        }

        if let Some(button) = api.gui_ui_button {
            if button(ui, i18n::tr("settings_title").as_ptr()) {
                open_settings_window();
            }
        }
    }
}
