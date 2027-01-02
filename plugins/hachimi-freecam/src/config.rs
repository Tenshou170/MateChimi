//! Free Camera configuration schema and persistence (`hachimi_freecam.json`).

use std::sync::Mutex;

use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};

use crate::api;
use crate::math::Vec3;

pub type Vec3Config = Vec3;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub enum FreeCameraMode {
    #[default]
    Free,
    FirstPerson,
    SelfieStick,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub enum FreeCameraLookaroundMode {
    #[default]
    Default,
    Gyroscope,
    Accelerometer,
}

/// Platform-agnostic keybind storage using numeric virtual key / Android keycodes.
/// Mirrors upstream `FreeCameraKeybinds` from `Hachimi-Edge-kairusds`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct FreeCameraKeybinds {
    pub move_forward: i32,
    pub move_back: i32,
    pub move_left: i32,
    pub move_right: i32,
    pub move_down: i32,
    pub move_up: i32,
    pub look_up: i32,
    pub look_down: i32,
    pub look_left: i32,
    pub look_right: i32,
    pub fov_increase: i32,
    pub fov_decrease: i32,
    pub follow_offset_up: i32,
    pub follow_offset_down: i32,
    pub follow_offset_left: i32,
    pub follow_offset_right: i32,
    pub target_previous: i32,
    pub target_next: i32,
    pub part_previous: i32,
    pub part_next: i32,
    pub reset: i32,
    pub cycle_mode: i32,
    pub reverse: i32,
}

impl Default for FreeCameraKeybinds {
    fn default() -> Self {
        #[cfg(target_os = "windows")]
        {
            Self {
                move_forward: 0x57,        // VK_W
                move_back: 0x53,           // VK_S
                move_left: 0x41,           // VK_A
                move_right: 0x44,          // VK_D
                move_down: 0xA2,           // VK_LCONTROL
                move_up: 0x20,             // VK_SPACE
                look_up: 0x26,             // VK_UP
                look_down: 0x28,           // VK_DOWN
                look_left: 0x25,           // VK_LEFT
                look_right: 0x27,          // VK_RIGHT
                fov_increase: 0x51,        // VK_Q
                fov_decrease: 0x45,        // VK_E
                follow_offset_up: 0x49,    // VK_I
                follow_offset_down: 0x4B,  // VK_K
                follow_offset_left: 0x4A,  // VK_J
                follow_offset_right: 0x4C, // VK_L
                target_previous: 0xDB,     // VK_OEM_4 ([)
                target_next: 0xDD,         // VK_OEM_6 (])
                part_previous: 0xBA,       // VK_OEM_1 (;)
                part_next: 0xDE,           // VK_OEM_7 (')
                reset: 0x52,               // VK_R
                cycle_mode: 0x46,          // VK_F
                reverse: 0x56,             // VK_V
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            Self {
                move_forward: 51,        // KEYCODE_W
                move_back: 47,           // KEYCODE_S
                move_left: 29,           // KEYCODE_A
                move_right: 32,          // KEYCODE_D
                move_down: 113,          // KEYCODE_CTRL_LEFT
                move_up: 62,             // KEYCODE_SPACE
                look_up: 19,             // KEYCODE_DPAD_UP
                look_down: 20,           // KEYCODE_DPAD_DOWN
                look_left: 21,           // KEYCODE_DPAD_LEFT
                look_right: 22,          // KEYCODE_DPAD_RIGHT
                fov_increase: 45,        // KEYCODE_Q
                fov_decrease: 33,        // KEYCODE_E
                follow_offset_up: 37,    // KEYCODE_I
                follow_offset_down: 39,  // KEYCODE_K
                follow_offset_left: 38,  // KEYCODE_J
                follow_offset_right: 40, // KEYCODE_L
                target_previous: 71,     // KEYCODE_LEFT_BRACKET
                target_next: 72,         // KEYCODE_RIGHT_BRACKET
                part_previous: 74,       // KEYCODE_SEMICOLON
                part_next: 75,           // KEYCODE_APOSTROPHE
                reset: 46,               // KEYCODE_R
                cycle_mode: 34,          // KEYCODE_F
                reverse: 50,             // KEYCODE_V
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct FreeCamConfig {
    pub enabled: bool,
    pub remove_camera_effects: bool,
    pub live_remove_screen_effects: bool,
    pub live_disable_character_teleport: bool,
    pub live_force_all_characters_visible: bool,
    pub show_overlay: bool,
    pub android_touch_controls: bool,
    pub touch_sensitivity: f32,
    pub lookaround_mode: FreeCameraLookaroundMode,
    pub gyro_sensitivity: f32,
    pub gyro_deadzone: f32,
    pub accelero_sensitivity: f32,
    pub accelero_deadzone: f32,
    pub reset_on_race_end: bool,
    pub selfie_use_head_transform: bool,
    pub live_selfie_horizontal_stabilization: f32,
    pub live_selfie_vertical_stabilization: f32,
    pub mode: FreeCameraMode,
    pub live_move_step: f32,
    pub race_move_step: f32,
    pub look_step: f32,
    pub mouse_speed: f32,
    pub live_fov: f32,
    pub race_fov: f32,
    pub live_target_position_index: i32,
    pub live_target_part_index: i32,
    pub live_follow_offset: Vec3Config,
    pub live_follow_lookat_offset: Vec3Config,
    pub live_follow_smooth: bool,
    pub live_follow_smooth_lookat_step: f32,
    pub live_follow_smooth_pos_step: f32,
    pub live_first_person_offset: Vec3Config,
    pub race_target_index: i32,
    pub race_follow_offset: Vec3Config,
    pub race_follow_distance: f32,
    pub race_first_person_lookat_offset: Vec3Config,
    pub gamepad_deadzone: f32,
    pub gamepad_move_speed: f32,
    pub gamepad_look_speed: f32,
    pub keybinds: FreeCameraKeybinds,
}

impl Default for FreeCamConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            remove_camera_effects: true,
            live_remove_screen_effects: false,
            live_disable_character_teleport: false,
            live_force_all_characters_visible: false,
            show_overlay: true,
            android_touch_controls: false,
            touch_sensitivity: 10.0,
            lookaround_mode: FreeCameraLookaroundMode::Default,
            gyro_sensitivity: 10.0,
            gyro_deadzone: 0.015,
            accelero_sensitivity: 10.0,
            accelero_deadzone: 0.08,
            reset_on_race_end: false,
            selfie_use_head_transform: false,
            live_selfie_horizontal_stabilization: 0.0,
            live_selfie_vertical_stabilization: 0.0,
            mode: FreeCameraMode::Free,
            live_move_step: 0.2,
            race_move_step: 0.25,
            look_step: 1.0,
            mouse_speed: 10.0,
            live_fov: 60.0,
            race_fov: 60.0,
            live_target_position_index: 0,
            live_target_part_index: 0,
            live_follow_offset: Vec3Config::new(0.0, 0.0, -2.0),
            live_follow_lookat_offset: Vec3Config::ZERO,
            live_follow_smooth: false,
            live_follow_smooth_lookat_step: 0.35,
            live_follow_smooth_pos_step: 0.25,
            live_first_person_offset: Vec3Config::new(0.0, 0.075, 0.015),
            race_target_index: -1,
            race_follow_offset: Vec3Config::new(0.0, 2.5, -8.0),
            race_follow_distance: 0.0,
            race_first_person_lookat_offset: Vec3Config::ZERO,
            gamepad_deadzone: 0.18,
            gamepad_move_speed: 1.0,
            gamepad_look_speed: 1.0,
            keybinds: FreeCameraKeybinds::default(),
        }
    }
}

pub static CONFIG: Lazy<Mutex<FreeCamConfig>> = Lazy::new(|| Mutex::new(FreeCamConfig::default()));

fn config_path() -> Option<std::path::PathBuf> {
    api::data_dir().map(|d| d.join("hachimi_freecam.json"))
}

pub fn load() {
    let Some(path) = config_path() else {
        return;
    };
    if let Ok(text) = std::fs::read_to_string(path) {
        if let Ok(cfg) = serde_json::from_str::<FreeCamConfig>(&text) {
            if let Ok(mut guard) = CONFIG.lock() {
                *guard = cfg;
            }
        }
    }
}

pub fn save(cfg: &FreeCamConfig) {
    let Some(path) = config_path() else {
        return;
    };
    if let Ok(text) = serde_json::to_string_pretty(cfg) {
        let _ = std::fs::write(path, text);
    }
}

pub fn snapshot() -> FreeCamConfig {
    CONFIG.lock().map(|g| g.clone()).unwrap_or_default()
}
