use std::ffi::{c_char, c_void, CStr, CString};

use once_cell::sync::OnceCell;

pub type GetApiFn = extern "C" fn(name: *const c_char) -> *mut c_void;
pub type GameInitializedCallback = unsafe extern "C" fn(userdata: *mut c_void);
pub type GuiMenuSectionCallback = extern "C" fn(ui: *mut c_void, userdata: *mut c_void);
pub type GuiWindowCallback = extern "C" fn(ui: *mut c_void, userdata: *mut c_void);
pub type GuiWindowCloseCallback = unsafe extern "C" fn(userdata: *mut c_void);
pub type InputEventCallback =
    unsafe extern "C" fn(event_type: i32, event_ptr: *mut c_void, userdata: *mut c_void) -> bool;

#[repr(i32)]
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum InitResult {
    Error = 0,
    Ok = 1,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct PluginInputEvent {
    pub umsg: u32,
    pub wparam: usize,
    pub lparam: isize,
}

pub struct Api {
    pub hachimi_instance: Option<unsafe extern "C" fn() -> *const c_void>,
    pub hachimi_get_interceptor: Option<unsafe extern "C" fn(*const c_void) -> *const c_void>,
    pub interceptor_hook: Option<unsafe extern "C" fn(*const c_void, *mut c_void, *mut c_void) -> *mut c_void>,
    pub interceptor_get_trampoline_addr: Option<unsafe extern "C" fn(*const c_void, *mut c_void) -> *mut c_void>,
    pub il2cpp_get_assembly_image: Option<unsafe extern "C" fn(*const c_char) -> *const c_void>,
    pub il2cpp_get_class: Option<unsafe extern "C" fn(*const c_void, *const c_char, *const c_char) -> *mut c_void>,
    pub il2cpp_get_method_addr: Option<unsafe extern "C" fn(*mut c_void, *const c_char, i32) -> *mut c_void>,
    pub hachimi_register_on_game_initialized:
        unsafe extern "C" fn(Option<GameInitializedCallback>, *mut c_void) -> bool,
    pub hachimi_register_input_callback:
        Option<unsafe extern "C" fn(Option<InputEventCallback>, *mut c_void) -> bool>,
    pub hachimi_get_data_path: unsafe extern "C" fn() -> *const c_char,
    pub hachimi_get_locale: Option<unsafe extern "C" fn(*mut c_char, usize) -> bool>,
    pub log: unsafe extern "C" fn(i32, *const c_char, *const c_char),
    pub gui_register_menu_section:
        unsafe extern "C" fn(Option<GuiMenuSectionCallback>, *mut c_void) -> bool,
    pub gui_show_notification: Option<unsafe extern "C" fn(*const c_char) -> bool>,
    pub gui_new_window_id: Option<unsafe extern "C" fn() -> i32>,
    pub gui_show_window: Option<
        unsafe extern "C" fn(
            i32,
            *const c_char,
            Option<GuiWindowCallback>,
            Option<GuiWindowCallback>,
            *mut c_void,
        ) -> bool,
    >,
    pub gui_window_on_close: Option<unsafe extern "C" fn(i32, Option<GuiWindowCloseCallback>) -> bool>,
    pub gui_close_window: Option<unsafe extern "C" fn(i32)>,
    pub gui_ui_heading: unsafe extern "C" fn(*mut c_void, *const c_char) -> bool,
    pub gui_ui_label: unsafe extern "C" fn(*mut c_void, *const c_char) -> bool,
    pub gui_ui_small: Option<unsafe extern "C" fn(*mut c_void, *const c_char) -> bool>,
    pub gui_ui_separator: Option<unsafe extern "C" fn(*mut c_void) -> bool>,
    pub gui_ui_button: Option<unsafe extern "C" fn(*mut c_void, *const c_char) -> bool>,
    pub gui_ui_checkbox: unsafe extern "C" fn(*mut c_void, *const c_char, *mut bool) -> bool,
    pub gui_ui_switch: Option<unsafe extern "C" fn(*mut c_void, *const c_char, *mut bool) -> bool>,
    pub gui_ui_slider_f32:
        Option<unsafe extern "C" fn(*mut c_void, *mut f32, f32, f32, f32, usize) -> bool>,
    pub gui_ui_slider_i32: Option<unsafe extern "C" fn(*mut c_void, *mut i32, i32, i32, i32) -> bool>,
    pub gui_ui_combo_menu: Option<
        unsafe extern "C" fn(
            *mut c_void,
            *const c_char,
            *mut i32,
            *const *const c_char,
            usize,
            *mut c_char,
            usize,
        ) -> bool,
    >,
}

static API: OnceCell<Api> = OnceCell::new();

macro_rules! load_fn {
    ($get_api:expr, $name:literal, $ty:ty) => {{
        let ptr = $get_api(concat!($name, "\0").as_ptr() as *const c_char);
        if ptr.is_null() {
            return None;
        }
        unsafe { std::mem::transmute::<*mut c_void, $ty>(ptr) }
    }};
}

macro_rules! load_opt_fn {
    ($get_api:expr, $name:literal, $ty:ty) => {{
        let ptr = $get_api(concat!($name, "\0").as_ptr() as *const c_char);
        if ptr.is_null() {
            None
        } else {
            Some(unsafe { std::mem::transmute::<*mut c_void, $ty>(ptr) })
        }
    }};
}

#[allow(clippy::missing_transmute_annotations)]
pub fn init(get_api: GetApiFn) -> Option<&'static Api> {
    let api = Api {
        hachimi_instance: load_opt_fn!(get_api, "hachimi_instance", _),
        hachimi_get_interceptor: load_opt_fn!(get_api, "hachimi_get_interceptor", _),
        interceptor_hook: load_opt_fn!(get_api, "interceptor_hook", _),
        interceptor_get_trampoline_addr: load_opt_fn!(get_api, "interceptor_get_trampoline_addr", _),
        il2cpp_get_assembly_image: load_opt_fn!(get_api, "il2cpp_get_assembly_image", _),
        il2cpp_get_class: load_opt_fn!(get_api, "il2cpp_get_class", _),
        il2cpp_get_method_addr: load_opt_fn!(get_api, "il2cpp_get_method_addr", _),
        hachimi_register_on_game_initialized: load_fn!(
            get_api,
            "hachimi_register_on_game_initialized",
            _
        ),
        hachimi_register_input_callback: load_opt_fn!(get_api, "hachimi_register_input_callback", _),
        hachimi_get_data_path: load_fn!(get_api, "hachimi_get_data_path", _),
        hachimi_get_locale: load_opt_fn!(get_api, "hachimi_get_locale", _),
        log: load_fn!(get_api, "log", _),
        gui_register_menu_section: load_fn!(get_api, "gui_register_menu_section", _),
        gui_show_notification: load_opt_fn!(get_api, "gui_show_notification", _),
        gui_new_window_id: load_opt_fn!(get_api, "gui_new_window_id", _),
        gui_show_window: load_opt_fn!(get_api, "gui_show_window", _),
        gui_window_on_close: load_opt_fn!(get_api, "gui_window_on_close", _),
        gui_close_window: load_opt_fn!(get_api, "gui_close_window", _),
        gui_ui_heading: load_fn!(get_api, "gui_ui_heading", _),
        gui_ui_label: load_fn!(get_api, "gui_ui_label", _),
        gui_ui_small: load_opt_fn!(get_api, "gui_ui_small", _),
        gui_ui_separator: load_opt_fn!(get_api, "gui_ui_separator", _),
        gui_ui_button: load_opt_fn!(get_api, "gui_ui_button", _),
        gui_ui_checkbox: load_fn!(get_api, "gui_ui_checkbox", _),
        gui_ui_switch: load_opt_fn!(get_api, "gui_ui_switch", _),
        gui_ui_slider_f32: load_opt_fn!(get_api, "gui_ui_slider_f32", _),
        gui_ui_slider_i32: load_opt_fn!(get_api, "gui_ui_slider_i32", _),
        gui_ui_combo_menu: load_opt_fn!(get_api, "gui_ui_combo_menu", _),
    };
    let _ = API.set(api);
    API.get()
}

pub fn get() -> Option<&'static Api> {
    API.get()
}

pub fn log_info(msg: &str) {
    if let Some(api) = get() {
        if let (Ok(target), Ok(m)) = (CString::new("hachimi_freecam"), CString::new(msg)) {
            unsafe { (api.log)(3, target.as_ptr(), m.as_ptr()) };
        }
    }
}

pub fn log_warn(msg: &str) {
    if let Some(api) = get() {
        if let (Ok(target), Ok(m)) = (CString::new("hachimi_freecam"), CString::new(msg)) {
            unsafe { (api.log)(2, target.as_ptr(), m.as_ptr()) };
        }
    }
}

pub fn notify(msg: &str) {
    if let Some(api) = get() {
        if let Some(show) = api.gui_show_notification {
            if let Ok(cmsg) = CString::new(msg) {
                unsafe { show(cmsg.as_ptr()) };
            }
        }
    }
}

pub fn current_host_locale() -> String {
    let Some(api) = get() else {
        return "en".to_string();
    };
    let Some(get_locale) = api.hachimi_get_locale else {
        return "en".to_string();
    };
    let mut buf = [0u8; 32];
    let ok = unsafe { get_locale(buf.as_mut_ptr() as *mut c_char, buf.len()) };
    if !ok {
        return "en".to_string();
    }
    CStr::from_bytes_until_nul(&buf)
        .ok()
        .and_then(|s| s.to_str().ok())
        .map(|s| s.to_lowercase())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "en".to_string())
}

pub fn data_dir() -> Option<std::path::PathBuf> {
    let api = get()?;
    let ptr = unsafe { (api.hachimi_get_data_path)() };
    if ptr.is_null() {
        return None;
    }
    let s = unsafe { CStr::from_ptr(ptr) }.to_str().ok()?;
    Some(std::path::PathBuf::from(s))
}

/// Uses MD3 `MaterialSwitch` when available on the host, falling back to
/// `gui_ui_checkbox` on older hosts.
pub unsafe fn ui_toggle(api: &Api, ui: *mut c_void, label: &CStr, value: *mut bool) -> bool {
    if let Some(switch_fn) = api.gui_ui_switch {
        switch_fn(ui, label.as_ptr(), value)
    } else {
        (api.gui_ui_checkbox)(ui, label.as_ptr(), value)
    }
}
