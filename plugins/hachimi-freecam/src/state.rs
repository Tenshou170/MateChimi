//! Runtime camera state, input handling, and per-frame movement logic.

use std::collections::HashSet;
use std::sync::Mutex;

use once_cell::sync::Lazy;

use crate::api::{self, PluginInputEvent};
use crate::config::{self, FreeCamConfig, FreeCameraKeybinds, FreeCameraMode};
use crate::i18n;
use crate::math::{self, Quat, Vec3};

const WM_KEYDOWN: u32 = 0x0100;
const WM_KEYUP: u32 = 0x0101;
const WM_SYSKEYDOWN: u32 = 0x0104;
const WM_SYSKEYUP: u32 = 0x0105;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_RBUTTONDOWN: u32 = 0x0204;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_MOUSEWHEEL: u32 = 0x020A;
const WM_KILLFOCUS: u32 = 0x0008;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum CameraScene {
    #[default]
    None,
    Live,
    Race,
}

#[derive(Default)]
pub struct RuntimeState {
    pub scene: CameraScene,
    pub pos: Vec3,
    pub look_at: Vec3,
    pub rotation: Option<Quat>,
    pub yaw_deg: f32,
    pub pitch_deg: f32,
    pub reverse: bool,
    pub right_mouse_down: bool,
    pub last_mouse_pos: Option<(i32, i32)>,
    pub held_keys: HashSet<i32>,
    pub live_target_position: i32,
    pub live_target_part: i32,
    pub race_target_index: i32,
    pub live_follow_offset: Vec3,
    pub race_follow_offset: Vec3,
    pub initialized_for_scene: bool,
}

pub static STATE: Lazy<Mutex<RuntimeState>> = Lazy::new(|| Mutex::new(RuntimeState::default()));

pub fn sync_from_config(cfg: &FreeCamConfig) {
    if let Ok(mut st) = STATE.lock() {
        st.live_target_position = cfg.live_target_position_index;
        st.live_target_part = cfg.live_target_part_index;
        st.race_target_index = cfg.race_target_index;
        st.live_follow_offset = cfg.live_follow_offset;
        st.race_follow_offset = cfg.race_follow_offset;
    }
}

pub fn set_scene(scene: CameraScene) {
    let cfg = config::snapshot();
    if let Ok(mut st) = STATE.lock() {
        if st.scene != scene {
            st.scene = scene;
            st.initialized_for_scene = false;
            st.held_keys.clear();
            st.right_mouse_down = false;
            st.last_mouse_pos = None;
            if scene == CameraScene::None && cfg.reset_on_race_end {
                reset_locked(&mut st, &cfg);
            }
        }
    }
}

pub fn active_fov() -> Option<f32> {
    let cfg = config::snapshot();
    if !cfg.enabled {
        return None;
    }
    let st = STATE.lock().ok()?;
    match st.scene {
        CameraScene::Live => Some(cfg.live_fov.clamp(10.0, 140.0)),
        CameraScene::Race => Some(cfg.race_fov.clamp(10.0, 140.0)),
        CameraScene::None => None,
    }
}

fn is_key_bound(kb: &FreeCameraKeybinds, key: i32) -> bool {
    [
        kb.move_forward,
        kb.move_back,
        kb.move_left,
        kb.move_right,
        kb.move_down,
        kb.move_up,
        kb.look_up,
        kb.look_down,
        kb.look_left,
        kb.look_right,
        kb.fov_increase,
        kb.fov_decrease,
        kb.follow_offset_up,
        kb.follow_offset_down,
        kb.follow_offset_left,
        kb.follow_offset_right,
        kb.target_previous,
        kb.target_next,
        kb.part_previous,
        kb.part_next,
        kb.reset,
        kb.cycle_mode,
        kb.reverse,
    ]
    .contains(&key)
}

fn reset_locked(st: &mut RuntimeState, cfg: &FreeCamConfig) {
    st.pos = Vec3::ZERO;
    st.look_at = Vec3::new(0.0, 0.0, 1.0);
    st.rotation = None;
    st.yaw_deg = 0.0;
    st.pitch_deg = 0.0;
    st.reverse = false;
    st.live_follow_offset = cfg.live_follow_offset;
    st.race_follow_offset = cfg.race_follow_offset;
    st.initialized_for_scene = false;
}

pub fn reset_camera() {
    let cfg = config::snapshot();
    if let Ok(mut st) = STATE.lock() {
        reset_locked(&mut st, &cfg);
    }
}

fn notify_mode(mode: FreeCameraMode) {
    let mode_name = match mode {
        FreeCameraMode::Free => i18n::tr_str("mode_free"),
        FreeCameraMode::FirstPerson => i18n::tr_str("mode_first_person"),
        FreeCameraMode::SelfieStick => i18n::tr_str("mode_selfie_stick"),
    };
    api::notify(&i18n::tr_fmt("overlay_mode", &[("mode", &mode_name)]));
}

fn cycle_mode() {
    let next = if let Ok(mut cfg) = config::CONFIG.lock() {
        cfg.mode = match cfg.mode {
            FreeCameraMode::Free => FreeCameraMode::FirstPerson,
            FreeCameraMode::FirstPerson => FreeCameraMode::SelfieStick,
            FreeCameraMode::SelfieStick => FreeCameraMode::Free,
        };
        let next = cfg.mode;
        config::save(&cfg);
        next
    } else {
        return;
    };
    notify_mode(next);
}

fn adjust_fov(delta: f32) {
    let scene = STATE.lock().map(|s| s.scene).unwrap_or(CameraScene::None);
    if let Ok(mut cfg) = config::CONFIG.lock() {
        match scene {
            CameraScene::Race => cfg.race_fov = (cfg.race_fov + delta).clamp(10.0, 140.0),
            _ => cfg.live_fov = (cfg.live_fov + delta).clamp(10.0, 140.0),
        }
        config::save(&cfg);
    }
}

fn handle_action_key(st: &mut RuntimeState, cfg: &mut FreeCamConfig, key: i32) {
    let kb = &cfg.keybinds;
    if key == kb.reset {
        reset_locked(st, cfg);
    } else if key == kb.cycle_mode {
        cycle_mode();
    } else if key == kb.reverse {
        st.reverse = !st.reverse;
    } else if key == kb.target_previous {
        if st.scene == CameraScene::Race {
            st.race_target_index = (st.race_target_index - 1).max(-1);
            cfg.race_target_index = st.race_target_index;
            let target_str = if st.race_target_index < 0 {
                i18n::tr_str("target_auto")
            } else {
                i18n::tr_fmt("target_gate", &[("index", &st.race_target_index.to_string())])
            };
            api::notify(&i18n::tr_fmt("overlay_target", &[("target", &target_str)]));
        } else {
            st.live_target_position = (st.live_target_position - 1).max(0);
            cfg.live_target_position_index = st.live_target_position;
            api::notify(&i18n::tr_fmt(
                "overlay_target",
                &[("target", &st.live_target_position.to_string())],
            ));
        }
        config::save(cfg);
    } else if key == kb.target_next {
        if st.scene == CameraScene::Race {
            st.race_target_index = (st.race_target_index + 1).min(17);
            cfg.race_target_index = st.race_target_index;
            let target_str = i18n::tr_fmt("target_gate", &[("index", &st.race_target_index.to_string())]);
            api::notify(&i18n::tr_fmt("overlay_target", &[("target", &target_str)]));
        } else {
            st.live_target_position = (st.live_target_position + 1).min(18);
            cfg.live_target_position_index = st.live_target_position;
            api::notify(&i18n::tr_fmt(
                "overlay_target",
                &[("target", &st.live_target_position.to_string())],
            ));
        }
        config::save(cfg);
    } else if key == kb.part_previous {
        st.live_target_part = (st.live_target_part - 1).max(0);
        cfg.live_target_part_index = st.live_target_part;
        api::notify(&i18n::tr_fmt(
            "overlay_part",
            &[("part", &st.live_target_part.to_string())],
        ));
        config::save(cfg);
    } else if key == kb.part_next {
        st.live_target_part = (st.live_target_part + 1).min(6);
        cfg.live_target_part_index = st.live_target_part;
        api::notify(&i18n::tr_fmt(
            "overlay_part",
            &[("part", &st.live_target_part.to_string())],
        ));
        config::save(cfg);
    }
}

/// Applies held movement/look/offset keys once per frame/tick.
pub fn tick() {
    let cfg = config::snapshot();
    if !cfg.enabled {
        return;
    }
    let Ok(mut st) = STATE.lock() else {
        return;
    };
    if st.held_keys.is_empty() {
        return;
    }

    let kb = &cfg.keybinds;
    let move_step = match st.scene {
        CameraScene::Race => cfg.race_move_step,
        _ => cfg.live_move_step,
    };
    let look_step = cfg.look_step;

    if st.held_keys.contains(&kb.look_left) {
        st.yaw_deg -= look_step;
    }
    if st.held_keys.contains(&kb.look_right) {
        st.yaw_deg += look_step;
    }
    if st.held_keys.contains(&kb.look_up) {
        st.pitch_deg = (st.pitch_deg + look_step).clamp(-89.0, 89.0);
    }
    if st.held_keys.contains(&kb.look_down) {
        st.pitch_deg = (st.pitch_deg - look_step).clamp(-89.0, 89.0);
    }

    let (fwd, right, up) = math::yaw_pitch_basis(st.yaw_deg, st.pitch_deg);
    if st.held_keys.contains(&kb.move_forward) {
        st.pos = st.pos.add(fwd.scale(move_step));
    }
    if st.held_keys.contains(&kb.move_back) {
        st.pos = st.pos.sub(fwd.scale(move_step));
    }
    if st.held_keys.contains(&kb.move_right) {
        st.pos = st.pos.add(right.scale(move_step));
    }
    if st.held_keys.contains(&kb.move_left) {
        st.pos = st.pos.sub(right.scale(move_step));
    }
    if st.held_keys.contains(&kb.move_up) {
        st.pos = st.pos.add(up.scale(move_step));
    }
    if st.held_keys.contains(&kb.move_down) {
        st.pos = st.pos.sub(up.scale(move_step));
    }

    let offset_step = 0.05;
    if st.held_keys.contains(&kb.follow_offset_up) {
        st.live_follow_offset.y += offset_step;
        st.race_follow_offset.y += offset_step;
    }
    if st.held_keys.contains(&kb.follow_offset_down) {
        st.live_follow_offset.y -= offset_step;
        st.race_follow_offset.y -= offset_step;
    }
    if st.held_keys.contains(&kb.follow_offset_right) {
        st.live_follow_offset.x += offset_step;
        st.race_follow_offset.x += offset_step;
    }
    if st.held_keys.contains(&kb.follow_offset_left) {
        st.live_follow_offset.x -= offset_step;
        st.race_follow_offset.x -= offset_step;
    }

    if st.held_keys.contains(&kb.fov_increase) {
        drop(st);
        adjust_fov(1.0);
        return;
    }
    if st.held_keys.contains(&kb.fov_decrease) {
        drop(st);
        adjust_fov(-1.0);
        return;
    }

    st.look_at = st.pos.add(fwd);
    st.rotation = Some(Quat::from_yaw_pitch(st.yaw_deg, st.pitch_deg));
}

/// Processes a Win32 input event dispatched by MateChimi's `wnd_hook`.
/// Returns `true` when the event was consumed by Free Camera.
pub fn handle_input_event(ev: &PluginInputEvent) -> bool {
    let mut cfg = config::snapshot();
    if !cfg.enabled {
        return false;
    }

    match ev.umsg {
        WM_KILLFOCUS => {
            if let Ok(mut st) = STATE.lock() {
                st.held_keys.clear();
                st.right_mouse_down = false;
                st.last_mouse_pos = None;
            }
            false
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            let key = ev.wparam as i32;
            let repeat = (ev.lparam & (1 << 30)) != 0;
            if !is_key_bound(&cfg.keybinds, key) {
                return false;
            }
            if let Ok(mut st) = STATE.lock() {
                st.held_keys.insert(key);
                if !repeat {
                    handle_action_key(&mut st, &mut cfg, key);
                }
            }
            true
        }
        WM_KEYUP | WM_SYSKEYUP => {
            let key = ev.wparam as i32;
            if !is_key_bound(&cfg.keybinds, key) {
                return false;
            }
            if let Ok(mut st) = STATE.lock() {
                st.held_keys.remove(&key);
            }
            true
        }
        WM_RBUTTONDOWN => {
            if let Ok(mut st) = STATE.lock() {
                st.right_mouse_down = true;
                st.last_mouse_pos = None;
            }
            true
        }
        WM_RBUTTONUP => {
            if let Ok(mut st) = STATE.lock() {
                st.right_mouse_down = false;
                st.last_mouse_pos = None;
            }
            true
        }
        WM_MOUSEMOVE => {
            let x = (ev.lparam & 0xFFFF) as i16 as i32;
            let y = ((ev.lparam >> 16) & 0xFFFF) as i16 as i32;
            let Ok(mut st) = STATE.lock() else {
                return false;
            };
            if !st.right_mouse_down {
                return false;
            }
            if let Some((lx, ly)) = st.last_mouse_pos {
                let dx = (x - lx) as f32;
                let dy = (y - ly) as f32;
                let sens = cfg.mouse_speed * 0.025;
                st.yaw_deg += dx * sens;
                st.pitch_deg = (st.pitch_deg - dy * sens).clamp(-89.0, 89.0);
                let (fwd, _, _) = math::yaw_pitch_basis(st.yaw_deg, st.pitch_deg);
                st.look_at = st.pos.add(fwd);
                st.rotation = Some(Quat::from_yaw_pitch(st.yaw_deg, st.pitch_deg));
            }
            st.last_mouse_pos = Some((x, y));
            true
        }
        WM_MOUSEWHEEL => {
            let delta = ((ev.wparam >> 16) & 0xFFFF) as i16;
            if delta != 0 {
                let step = if delta > 0 { -2.0 } else { 2.0 };
                adjust_fov(step);
                return true;
            }
            false
        }
        _ => false,
    }
}
