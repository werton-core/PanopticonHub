use super::{symbol, voice::module_of, Interface, Library};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::HMODULE;

type Factory = unsafe extern "C" fn(*const c_char, *mut c_int) -> Interface;
type GetVideoModes = unsafe extern "system" fn(Interface, *mut *const VideoMode, *mut c_int);
type ClientCommand = unsafe extern "system" fn(Interface, *const c_char);

// These are the slots used by the installed x64 GameUI for these interface versions.
const GET_VIDEO_MODES: usize = 3;
const CLIENT_COMMAND: usize = 106;

#[repr(C)]
struct VideoMode {
    width: c_int,
    height: c_int,
    bits_per_pixel: c_int,
    refresh_rate: c_int,
}

pub(super) struct EngineObject {
    _library: Library,
    pub(super) interface: Interface,
    vtable: *const *const c_void,
    module: HMODULE,
}

impl EngineObject {
    pub(super) fn get(dll: &str, version: &CStr) -> Option<Self> {
        let library = Library::open_already_loaded(dll).ok()?;
        let factory: Factory = unsafe { symbol(&library, b"CreateInterface")? };
        let module = module_of(factory as *const c_void)?;
        let interface = unsafe { factory(version.as_ptr(), null_mut()) };
        if module_of(interface) != Some(module) {
            return None;
        }
        let vtable = unsafe { *interface.cast::<*const *const c_void>() };
        if module_of(vtable.cast()) != Some(module) {
            return None;
        }
        Some(Self {
            _library: library,
            interface,
            vtable,
            module,
        })
    }

    pub(super) fn method(&self, index: usize) -> Option<*const c_void> {
        let method = unsafe { *self.vtable.add(index) };
        (module_of(method) == Some(self.module)).then_some(method)
    }
}

pub(super) fn client_command(command: &CStr) -> Option<()> {
    let engine = EngineObject::get("engine.dll", c"VEngineClient015")?;
    let run: ClientCommand = unsafe { std::mem::transmute(engine.method(CLIENT_COMMAND)?) };
    unsafe { run(engine.interface, command.as_ptr()) };
    Some(())
}

fn sensible_size(width: c_int, height: c_int) -> bool {
    (640..=16384).contains(&width) && (480..=16384).contains(&height)
}

fn available() -> Option<BTreeSet<(c_int, c_int)>> {
    let engine = EngineObject::get("engine.dll", c"VENGINE_GAMEUIFUNCS_VERSION005")?;
    let get_video_modes: GetVideoModes =
        unsafe { std::mem::transmute(engine.method(GET_VIDEO_MODES)?) };
    let mut modes = std::ptr::null();
    let mut count = 0;
    unsafe { get_video_modes(engine.interface, &mut modes, &mut count) };
    if !(1..=4096).contains(&count) || modes.is_null() || !modes.is_aligned() {
        return None;
    }
    let modes = unsafe { std::slice::from_raw_parts(modes, count as usize) };
    Some(
        modes
            .iter()
            .filter(|mode| sensible_size(mode.width, mode.height))
            .map(|mode| (mode.width, mode.height))
            .collect(),
    )
}

pub fn modes(width: c_int, height: c_int, windowed: bool) -> Option<Value> {
    let (_, _, no_caption) = super::window::video_geometry()?;
    if !sensible_size(width, height) {
        return None;
    }
    let borderless = windowed && no_caption;
    let mut available = available()?;
    available.insert((width, height));
    let choices: Vec<_> = available
        .into_iter()
        .map(|(width, height)| json!({"w": width, "h": height}))
        .collect();
    Some(json!({
        "modes": choices,
        "current": {"w": width, "h": height, "windowed": windowed, "borderless": borderless}
    }))
}

pub fn apply(width: c_int, height: c_int, mode: &[u8]) -> Option<()> {
    let (windowed, borderless) = match mode {
        b"fullscreen" => (0, 0),
        b"windowed" => (1, 0),
        b"borderless" => (1, 1),
        _ => return None,
    };
    if !sensible_size(width, height) {
        return None;
    }
    let supported = available()?;
    let requested = (width, height);
    let (width, height) = if mode == b"fullscreen" {
        let desktop = if supported.contains(&requested) { None } else { super::window::desktop_resolution() };
        fullscreen_resolution(&supported, requested, desktop)?
    } else {
        let (active_width, active_height, _) = super::window::video_geometry()?;
        if !supported.contains(&requested) && (active_width, active_height) != requested {
            return None;
        }
        requested
    };
    let command = CString::new(format!("mat_setvideomode {width} {height} {windowed} {borderless}\n")).ok()?;
    client_command(&command)
}

fn fullscreen_resolution(
    supported: &BTreeSet<(c_int, c_int)>,
    requested: (c_int, c_int),
    desktop: Option<(c_int, c_int)>,
) -> Option<(c_int, c_int)> {
    if supported.contains(&requested) {
        return Some(requested);
    }
    if let Some(desktop) = desktop.filter(|mode| supported.contains(mode)) {
        return Some(desktop);
    }
    let (width, height) = desktop.filter(|&(w, h)| sensible_size(w, h)).unwrap_or(requested);
    supported.iter().copied().min_by_key(|&(w, h)| w.abs_diff(width) + h.abs_diff(height))
}

#[cfg(test)]
mod tests {
    use super::fullscreen_resolution;

    #[test]
    fn fullscreen_keeps_supported_modes_and_replaces_window_only_sizes() {
        let modes = [(640, 480), (1280, 720), (1600, 1200)].into_iter().collect();
        assert_eq!(fullscreen_resolution(&modes, (1280, 720), Some((1600, 1200))), Some((1280, 720)));
        assert_eq!(fullscreen_resolution(&modes, (1536, 900), Some((1600, 1200))), Some((1600, 1200)));
        assert_eq!(fullscreen_resolution(&modes, (1536, 900), Some((1700, 1200))), Some((1600, 1200)));
    }
}
