//! IL2CPP & Interceptor hooks for `hachimi-freecam`.
//!
//! Uses only the host's exported C plugin API (`il2cpp_*` and `interceptor_*`)
//! so missing game symbols are logged and skipped safely without crashing.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use crate::api;
use crate::state::{self, CameraScene};

static HOOKS_INSTALLED: AtomicBool = AtomicBool::new(false);
static ORIG_CAMERA_SET_FOV: AtomicUsize = AtomicUsize::new(0);
static ORIG_RACE_CAM_UPDATE: AtomicUsize = AtomicUsize::new(0);
static ORIG_LIVE_CAM_UPDATE: AtomicUsize = AtomicUsize::new(0);

unsafe extern "C" fn camera_set_field_of_view_hook(this: *mut c_void, value: f32) {
    let orig_addr = ORIG_CAMERA_SET_FOV.load(Ordering::Acquire);
    if orig_addr == 0 {
        return;
    }
    let orig: unsafe extern "C" fn(*mut c_void, f32) = std::mem::transmute(orig_addr);
    let effective = state::active_fov().unwrap_or(value);
    orig(this, effective);
}

unsafe extern "C" fn race_camera_update_hook(this: *mut c_void) {
    state::set_scene(CameraScene::Race);
    state::tick();
    let orig_addr = ORIG_RACE_CAM_UPDATE.load(Ordering::Acquire);
    if orig_addr == 0 {
        return;
    }
    let orig: unsafe extern "C" fn(*mut c_void) = std::mem::transmute(orig_addr);
    orig(this);
}

unsafe extern "C" fn live_camera_update_hook(this: *mut c_void) {
    state::set_scene(CameraScene::Live);
    state::tick();
    let orig_addr = ORIG_LIVE_CAM_UPDATE.load(Ordering::Acquire);
    if orig_addr == 0 {
        return;
    }
    let orig: unsafe extern "C" fn(*mut c_void) = std::mem::transmute(orig_addr);
    orig(this);
}

#[allow(clippy::too_many_arguments)]
unsafe fn install_one(
    api: &api::Api,
    interceptor: *const c_void,
    assembly: &std::ffi::CStr,
    namespace: &std::ffi::CStr,
    class_name: &std::ffi::CStr,
    method_name: &std::ffi::CStr,
    arg_count: i32,
    hook_fn: *mut c_void,
    trampoline_slot: &AtomicUsize,
) -> bool {
    let (
        Some(get_image),
        Some(get_class),
        Some(get_method_addr),
        Some(hook),
        Some(get_trampoline),
    ) = (
        api.il2cpp_get_assembly_image,
        api.il2cpp_get_class,
        api.il2cpp_get_method_addr,
        api.interceptor_hook,
        api.interceptor_get_trampoline_addr,
    )
    else {
        return false;
    };

    let image = get_image(assembly.as_ptr());
    if image.is_null() {
        return false;
    }
    let klass = get_class(image, namespace.as_ptr(), class_name.as_ptr());
    if klass.is_null() {
        return false;
    }
    let addr = get_method_addr(klass, method_name.as_ptr(), arg_count);
    if addr.is_null() {
        return false;
    }
    let handle = hook(interceptor, addr, hook_fn);
    if handle.is_null() {
        return false;
    }
    let trampoline = get_trampoline(interceptor, hook_fn);
    if trampoline.is_null() {
        return false;
    }
    trampoline_slot.store(trampoline as usize, Ordering::Release);
    true
}

/// Attempts to install optional camera hooks once the game is initialized.
pub fn init() {
    if HOOKS_INSTALLED.swap(true, Ordering::AcqRel) {
        return;
    }
    let Some(api) = api::get() else {
        return;
    };
    let (Some(instance_fn), Some(get_interceptor)) =
        (api.hachimi_instance, api.hachimi_get_interceptor)
    else {
        api::log_warn("Host interceptor API unavailable; camera hooks disabled");
        return;
    };

    unsafe {
        let instance = instance_fn();
        if instance.is_null() {
            return;
        }
        let interceptor = get_interceptor(instance);
        if interceptor.is_null() {
            return;
        }

        let fov_ok = install_one(
            api,
            interceptor,
            c"UnityEngine.CoreModule.dll",
            c"UnityEngine",
            c"Camera",
            c"set_fieldOfView",
            1,
            camera_set_field_of_view_hook as *mut c_void,
            &ORIG_CAMERA_SET_FOV,
        );
        let race_ok = install_one(
            api,
            interceptor,
            c"umamusume.dll",
            c"Gallop",
            c"RaceCameraManager",
            c"OnUpdate",
            0,
            race_camera_update_hook as *mut c_void,
            &ORIG_RACE_CAM_UPDATE,
        );
        let live_ok = install_one(
            api,
            interceptor,
            c"umamusume.dll",
            c"Gallop",
            c"LiveTimelineCamera",
            c"OnUpdate",
            0,
            live_camera_update_hook as *mut c_void,
            &ORIG_LIVE_CAM_UPDATE,
        );

        api::log_info(&format!(
            "Camera hooks installed (fov={fov_ok}, race={race_ok}, live={live_ok})"
        ));
    }
}
