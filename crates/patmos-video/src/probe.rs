//! File probe and the audio-device list. Both open a short-lived mpv core.

use std::ffi::CStr;
use std::os::raw::c_void;
use std::path::Path;
use std::time::{Duration, Instant};

use crate::ffi::{self, MpvHandle, MpvNode};
use crate::player::{self, open_until};
use crate::{AudioDevice, AudioOutput, Frame, VideoError, VideoOptions};

/// Size, duration, and one frame fitted inside 320×180.
pub struct Probe {
    pub width: u32,
    pub height: u32,
    pub duration_ms: u64,
    pub thumbnail: Frame,
}

/// Opens the file paused and silent, reads its size and duration, and renders one frame
/// at 10% of the duration (or 1 s, whichever is earlier) fitted in 320×180.
/// The whole call gives up after 5 s.
pub fn probe(path: &Path) -> Result<Probe, VideoError> {
    let deadline = Instant::now() + Duration::from_secs(5);
    let video = open_until(
        path,
        VideoOptions {
            looping: false,
            silent: true,
            volume: 0.0,
            audio: AudioOutput::Null,
            max_render: [320, 180],
            paused: true,
        },
        Box::new(|| {}),
        None,
        true,
        deadline,
    )?;
    let Some((size, duration_ms)) = video.media_info() else {
        return Err(VideoError::Timeout);
    };
    let Some(thumbnail) = video.take_frame() else {
        return Err(VideoError::Timeout);
    };
    Ok(Probe {
        width: size[0],
        height: size[1],
        duration_ms,
        thumbnail,
    })
}

/// mpv's `audio-device-list`. `"auto"` is first. An empty list means mpv could not be opened.
pub fn audio_devices() -> Vec<AudioDevice> {
    if player::ensure_runtime().is_err() {
        return Vec::new();
    }
    let Some(core) = IdleCore::create() else {
        return Vec::new();
    };
    let listed = read_devices(core.0).unwrap_or_default();
    move_auto_first(listed)
}

/// An mpv core with no picture and no file. One thread uses it.
pub(crate) struct IdleCore(*mut MpvHandle);

impl IdleCore {
    fn create() -> Option<Self> {
        Self::with_options(&[])
    }

    /// Valid for as long as `self`.
    pub(crate) fn handle(&self) -> *mut MpvHandle {
        self.0
    }

    pub(crate) fn with_options(options: &[(&str, &str)]) -> Option<Self> {
        // SAFETY: a new core. `Drop` frees it with `mpv_terminate_destroy` if this returns
        // `Some`. No other thread sees the pointer.
        let core = unsafe { ffi::mpv_create() };
        if core.is_null() {
            return None;
        }
        let core = Self(core);
        if configure(core.0).is_err()
            || options
                .iter()
                .any(|(name, value)| player::set_option(core.0, name, value).is_err())
        {
            return None;
        }
        // SAFETY: options are set and the core has not been initialized. No file is loaded.
        let code = unsafe { ffi::mpv_initialize(core.0) };
        (code >= 0).then_some(core)
    }
}

impl Drop for IdleCore {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: this core is not shared with a render context or another thread.
            // `mpv_terminate_destroy` waits for the core to shut down and frees it.
            unsafe { ffi::mpv_terminate_destroy(self.0) };
            self.0 = std::ptr::null_mut();
        }
    }
}

fn configure(core: *mut MpvHandle) -> Result<(), String> {
    for (name, value) in [
        ("config", "no"),
        ("load-scripts", "no"),
        ("terminal", "no"),
        ("vo", "null"),
        ("idle", "yes"),
        ("force-window", "no"),
        ("audio-display", "no"),
        ("input-default-bindings", "no"),
    ] {
        player::set_option(core, name, value)?;
    }
    Ok(())
}

fn read_devices(core: *mut MpvHandle) -> Option<Vec<AudioDevice>> {
    let mut node = MpvNode::empty();
    // SAFETY: `core` is initialized and this thread is its only user. `node` is a writable
    // `mpv_node`. On success mpv allocates the tree, which `mpv_free_node_contents` releases.
    let code = unsafe {
        ffi::mpv_get_property(
            core,
            c"audio-device-list".as_ptr(),
            ffi::MPV_FORMAT_NODE,
            (&raw mut node).cast::<c_void>(),
        )
    };
    if code < 0 {
        return None;
    }
    let devices = devices_from(&node);
    // SAFETY: `mpv_get_property` just filled `node`. `MPV_FORMAT_NONE` would make this a
    // no-op; a filled node is freed by this call and must not be used afterwards.
    unsafe { ffi::mpv_free_node_contents(&raw mut node) };
    Some(devices)
}

fn devices_from(node: &MpvNode) -> Vec<AudioDevice> {
    if node.format != ffi::MPV_FORMAT_NODE_ARRAY {
        return Vec::new();
    }
    // SAFETY: `format` is `NODE_ARRAY`, so `u.list` is the array mpv just allocated.
    // It stays valid until `mpv_free_node_contents` below in `read_devices`.
    let list = unsafe { node.u.list };
    if list.is_null() {
        return Vec::new();
    }
    // SAFETY: `list` is the non-null array from the property value.
    let list = unsafe { &*list };
    if list.num <= 0 || list.values.is_null() {
        return Vec::new();
    }
    let mut devices = Vec::with_capacity(list.num as usize);
    for index in 0..list.num {
        // SAFETY: `index` is in range of the array mpv reported, and `values` is non-null.
        let item = unsafe { &*list.values.add(index as usize) };
        if let Some(device) = device_from(item) {
            devices.push(device);
        }
    }
    devices
}

fn device_from(node: &MpvNode) -> Option<AudioDevice> {
    if node.format != ffi::MPV_FORMAT_NODE_MAP {
        return None;
    }
    // SAFETY: `format` is `NODE_MAP`, so `u.list` points at that map for the property's life.
    let list = unsafe { node.u.list };
    if list.is_null() {
        return None;
    }
    // SAFETY: `list` is the non-null map from this node.
    let list = unsafe { &*list };
    if list.num <= 0 || list.values.is_null() || list.keys.is_null() {
        return None;
    }
    let mut name = None;
    let mut description = None;
    for index in 0..list.num {
        // SAFETY: `index` is in range. `keys` and `values` are the parallel arrays of the map.
        let key_ptr = unsafe { *list.keys.add(index as usize) };
        if key_ptr.is_null() {
            continue;
        }
        // SAFETY: mpv's map keys are non-null C strings freed with the node.
        let key = unsafe { CStr::from_ptr(key_ptr) };
        // SAFETY: `values[index]` is a live node in the map.
        let value = unsafe { &*list.values.add(index as usize) };
        if value.format != ffi::MPV_FORMAT_STRING {
            continue;
        }
        // SAFETY: `format` is `STRING`, so `u.string` is the C string for this entry.
        let text_ptr = unsafe { value.u.string };
        if text_ptr.is_null() {
            continue;
        }
        // SAFETY: the pointer is a non-null C string owned by the node.
        let text = unsafe { CStr::from_ptr(text_ptr) }
            .to_string_lossy()
            .into_owned();
        match key.to_bytes() {
            b"name" => name = Some(text),
            b"description" => description = Some(text),
            _ => {}
        }
    }
    Some(AudioDevice {
        name: name?,
        description: description.unwrap_or_default(),
    })
}

fn move_auto_first(mut devices: Vec<AudioDevice>) -> Vec<AudioDevice> {
    if let Some(index) = devices.iter().position(|device| device.name == "auto")
        && index != 0
    {
        let auto = devices.remove(index);
        devices.insert(0, auto);
    }
    devices
}
