mod api;
mod config;
mod gui;
mod hooks;
mod i18n;
mod math;
mod state;

use std::ffi::c_void;

use api::{GetApiFn, InitResult, PluginInputEvent};

unsafe extern "C" fn on_game_initialized(_userdata: *mut c_void) {
    config::load();
    state::sync_from_config(&config::snapshot());
    hooks::init();
    api::log_info("hachimi-freecam initialized");
}

unsafe extern "C" fn on_input_event(
    _event_type: i32,
    event_ptr: *mut c_void,
    _userdata: *mut c_void,
) -> bool {
    if event_ptr.is_null() {
        return false;
    }
    let ev = &*(event_ptr as *const PluginInputEvent);
    state::handle_input_event(ev)
}

#[no_mangle]
pub extern "C" fn hachimi_init_v3(get_api: GetApiFn, version: i32) -> InitResult {
    if version < 4 {
        return InitResult::Error;
    }
    let Some(api) = api::init(get_api) else {
        return InitResult::Error;
    };
    unsafe {
        (api.hachimi_register_on_game_initialized)(Some(on_game_initialized), std::ptr::null_mut());
        if let Some(reg_input) = api.hachimi_register_input_callback {
            reg_input(Some(on_input_event), std::ptr::null_mut());
        }
        (api.gui_register_menu_section)(Some(gui::draw_menu_section), std::ptr::null_mut());
    }
    api::log_info("hachimi-freecam plugin loaded");
    InitResult::Ok
}
