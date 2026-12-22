//! Hand-written libmpv bindings for the calls this crate makes.
//!
//! Values match the headers shipped with client API 1.109 (`client.h`, `render.h`).
//! `libmpv2` is not a dependency: it refuses a 1.x library, and Patmos still builds
//! against Ubuntu 22.04's libmpv.

use std::ffi::CStr;
use std::os::raw::{c_char, c_int, c_void};

pub const MPV_FORMAT_NONE: c_int = 0;
pub const MPV_FORMAT_STRING: c_int = 1;
pub const MPV_FORMAT_FLAG: c_int = 3;
pub const MPV_FORMAT_INT64: c_int = 4;
pub const MPV_FORMAT_DOUBLE: c_int = 5;
pub const MPV_FORMAT_NODE: c_int = 6;
pub const MPV_FORMAT_NODE_ARRAY: c_int = 7;
pub const MPV_FORMAT_NODE_MAP: c_int = 8;

pub const MPV_EVENT_NONE: c_int = 0;
pub const MPV_EVENT_SHUTDOWN: c_int = 1;
pub const MPV_EVENT_END_FILE: c_int = 7;
pub const MPV_EVENT_FILE_LOADED: c_int = 8;
pub const MPV_EVENT_VIDEO_RECONFIG: c_int = 17;
pub const MPV_EVENT_SEEK: c_int = 20;
pub const MPV_EVENT_PLAYBACK_RESTART: c_int = 21;

pub const MPV_END_FILE_REASON_EOF: c_int = 0;
pub const MPV_END_FILE_REASON_ERROR: c_int = 4;

pub const MPV_RENDER_PARAM_INVALID: c_int = 0;
pub const MPV_RENDER_PARAM_API_TYPE: c_int = 1;
pub const MPV_RENDER_PARAM_SW_SIZE: c_int = 17;
pub const MPV_RENDER_PARAM_SW_FORMAT: c_int = 18;
pub const MPV_RENDER_PARAM_SW_STRIDE: c_int = 19;
pub const MPV_RENDER_PARAM_SW_POINTER: c_int = 20;

pub const MPV_RENDER_UPDATE_FRAME: u64 = 1;

pub const RENDER_API_SW: &[u8] = b"sw\0";
pub const SW_FORMAT_RGB0: &[u8] = b"rgb0\0";

/// `LC_NUMERIC` from the C library's `locale.h`: 4 on Windows and macOS, 1 in glibc.
#[cfg(any(windows, target_os = "macos"))]
pub const LC_NUMERIC: c_int = 4;
#[cfg(not(any(windows, target_os = "macos")))]
pub const LC_NUMERIC: c_int = 1;

#[repr(C)]
pub struct MpvHandle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct MpvRenderContext {
    _private: [u8; 0],
}

#[repr(C)]
pub struct MpvRenderParam {
    pub kind: c_int,
    pub data: *mut c_void,
}

#[repr(C)]
pub struct MpvEvent {
    pub event_id: c_int,
    pub error: c_int,
    pub reply_userdata: u64,
    pub data: *mut c_void,
}

#[repr(C)]
pub struct MpvEventEndFile {
    pub reason: c_int,
    pub error: c_int,
    pub playlist_entry_id: i64,
    pub playlist_insert_id: i64,
    pub playlist_insert_num_entries: c_int,
}

#[repr(C)]
pub union MpvNodeValue {
    pub string: *mut c_char,
    pub flag: c_int,
    pub int64: i64,
    pub double_: f64,
    pub list: *mut MpvNodeList,
}

#[repr(C)]
pub struct MpvNode {
    pub u: MpvNodeValue,
    pub format: c_int,
}

#[repr(C)]
pub struct MpvNodeList {
    pub num: c_int,
    pub values: *mut MpvNode,
    pub keys: *mut *mut c_char,
}

impl MpvNode {
    pub fn empty() -> Self {
        Self {
            u: MpvNodeValue { int64: 0 },
            format: MPV_FORMAT_NONE,
        }
    }
}

// SAFETY: each symbol is the C function of the same name in libmpv (`client.h`,
// `render.h`) or in the C library (`setlocale`, `atexit`). Callers document pointer and
// lifetime rules at the call.
unsafe extern "C" {
    pub fn mpv_client_api_version() -> std::os::raw::c_ulong;
    pub fn mpv_error_string(error: c_int) -> *const c_char;
    pub fn mpv_free_node_contents(node: *mut MpvNode);
    pub fn mpv_create() -> *mut MpvHandle;
    pub fn mpv_set_option_string(
        ctx: *mut MpvHandle,
        name: *const c_char,
        data: *const c_char,
    ) -> c_int;
    pub fn mpv_initialize(ctx: *mut MpvHandle) -> c_int;
    pub fn mpv_command(ctx: *mut MpvHandle, args: *const *const c_char) -> c_int;
    pub fn mpv_set_property(
        ctx: *mut MpvHandle,
        name: *const c_char,
        format: c_int,
        data: *mut c_void,
    ) -> c_int;
    pub fn mpv_set_property_string(
        ctx: *mut MpvHandle,
        name: *const c_char,
        data: *const c_char,
    ) -> c_int;
    pub fn mpv_get_property(
        ctx: *mut MpvHandle,
        name: *const c_char,
        format: c_int,
        data: *mut c_void,
    ) -> c_int;
    pub fn mpv_wait_event(ctx: *mut MpvHandle, timeout: f64) -> *mut MpvEvent;
    pub fn mpv_wakeup(ctx: *mut MpvHandle);
    pub fn mpv_terminate_destroy(ctx: *mut MpvHandle);
    pub fn mpv_render_context_create(
        res: *mut *mut MpvRenderContext,
        mpv: *mut MpvHandle,
        params: *mut MpvRenderParam,
    ) -> c_int;
    pub fn mpv_render_context_set_update_callback(
        ctx: *mut MpvRenderContext,
        callback: Option<extern "C" fn(*mut c_void)>,
        callback_ctx: *mut c_void,
    );
    pub fn mpv_render_context_update(ctx: *mut MpvRenderContext) -> u64;
    pub fn mpv_render_context_render(
        ctx: *mut MpvRenderContext,
        params: *mut MpvRenderParam,
    ) -> c_int;
    pub fn mpv_render_context_free(ctx: *mut MpvRenderContext);

    pub fn setlocale(category: c_int, locale: *const c_char) -> *mut c_char;

    /// C `atexit`. Handlers run newest first, before the libraries loaded earlier are torn down.
    pub fn atexit(handler: extern "C" fn()) -> c_int;
}

/// `(major, minor)` from `mpv_client_api_version`.
pub fn client_version() -> (u32, u32) {
    // SAFETY: `mpv_client_api_version` takes no handle and does not touch player state.
    let raw = unsafe { mpv_client_api_version() } as u64;
    ((raw >> 16) as u32, (raw & 0xffff) as u32)
}

pub fn error_to_string(code: c_int) -> String {
    // SAFETY: `mpv_error_string` returns a static C string for every code, including
    // codes it does not recognise.
    let ptr = unsafe { mpv_error_string(code) };
    if ptr.is_null() {
        return format!("mpv error {code}");
    }
    // SAFETY: the pointer just returned is a valid static C string.
    let text = unsafe { CStr::from_ptr(ptr) };
    text.to_string_lossy().into_owned()
}
