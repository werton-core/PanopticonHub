#![cfg(windows)]

use libloading::os::windows::Library;
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::sync::OnceLock;

mod client_settings;
mod directory;
mod engine_settings;
mod loading_dialog;
mod shared_settings;
mod video;
mod voice;
mod window;
mod shinri_protocol;
mod shinri_network;

type Lua = *mut c_void;
type Interface = *mut c_void;
type LuaCallback = unsafe extern "C" fn(Lua) -> c_int;

const LUA_GLOBALS_INDEX: c_int = -10002;
const LUA_TBOOLEAN: c_int = 1;
const SUPPORT: &CStr = c"https://panopticon-trial.neocities.org/";

unsafe fn symbol<T: Copy>(library: &Library, name: &[u8]) -> Option<T> {
    unsafe { library.get::<T>(name).ok().map(|item| *item) }
}

struct LuaApi {
    push_boolean: unsafe extern "C" fn(Lua, c_int),
    push_string: unsafe extern "C" fn(Lua, *const c_char, usize),
    read_string: unsafe extern "C" fn(Lua, c_int, *mut usize) -> *const c_char,
    push_function: unsafe extern "C" fn(Lua, LuaCallback, c_int),
    get_field: unsafe extern "C" fn(Lua, c_int, *const c_char),
    set_field: unsafe extern "C" fn(Lua, c_int, *const c_char),
    new_table: unsafe extern "C" fn(Lua, c_int, c_int),
    call: unsafe extern "C" fn(Lua, c_int, c_int, c_int) -> c_int,
    read_boolean: unsafe extern "C" fn(Lua, c_int) -> c_int,
    lua_type: unsafe extern "C" fn(Lua, c_int) -> c_int,
    push_number: unsafe extern "C" fn(Lua, f64),
    read_number: unsafe extern "C" fn(Lua, c_int) -> f64,
    is_number: unsafe extern "C" fn(Lua, c_int) -> c_int,
    set_top: unsafe extern "C" fn(Lua, c_int),
}

impl LuaApi {
    fn get() -> Option<&'static Self> {
        static API: OnceLock<Option<LuaApi>> = OnceLock::new();
        API.get_or_init(|| {
            let lib = Library::open_already_loaded("lua_shared.dll").ok()?;
            unsafe {
                Some(Self {
                    push_boolean: symbol(&lib, b"lua_pushboolean")?,
                    push_string: symbol(&lib, b"lua_pushlstring")?,
                    read_string: symbol(&lib, b"lua_tolstring")?,
                    push_function: symbol(&lib, b"lua_pushcclosure")?,
                    get_field: symbol(&lib, b"lua_getfield")?,
                    set_field: symbol(&lib, b"lua_setfield")?,
                    new_table: symbol(&lib, b"lua_createtable")?,
                    call: symbol(&lib, b"lua_pcall")?,
                    read_boolean: symbol(&lib, b"lua_toboolean")?,
                    lua_type: symbol(&lib, b"lua_type")?,
                    push_number: symbol(&lib, b"lua_pushnumber")?,
                    read_number: symbol(&lib, b"lua_tonumber")?,
                    is_number: symbol(&lib, b"lua_isnumber")?,
                    set_top: symbol(&lib, b"lua_settop")?,
                })
            }
        })
        .as_ref()
    }

    unsafe fn json(&self, lua: Lua, value: Option<serde_json::Value>) -> c_int {
        let Some(value) = value else { return 0 };
        let json = value.to_string();
        unsafe { (self.push_string)(lua, json.as_ptr().cast(), json.len()) };
        1
    }

    unsafe fn game_flag(&self, lua: Lua, name: &CStr) -> Option<bool> {
        unsafe {
            (self.get_field)(lua, LUA_GLOBALS_INDEX, name.as_ptr());
            let success = (self.call)(lua, 0, 1, 0) == 0;
            let enabled = success && (self.read_boolean)(lua, -1) != 0;
            (self.set_top)(lua, -2);
            success.then_some(enabled)
        }
    }
}

unsafe extern "C" fn directory_plan(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    // Copy each small selector before making another call into Lua.
    let read = |index| {
        let mut length = 0;
        let value = unsafe { (api.read_string)(lua, index, &mut length) };
        if value.is_null() || length > 16 {
            return None;
        }
        let bytes = unsafe { std::slice::from_raw_parts(value.cast::<u8>(), length) };
        std::str::from_utf8(bytes).ok().map(str::to_owned)
    };
    let (Some(project), Some(region), Some(category)) = (read(1), read(2), read(3)) else {
        return 0;
    };
    unsafe { api.json(lua, hub_backend::directory::plan(&project, &region, &category)) }
}

unsafe extern "C" fn directory_web(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    let mut length = 0;
    let value = unsafe { (api.read_string)(lua, 1, &mut length) };
    if value.is_null() || length > 6 { return 0; }
    let bytes = unsafe { std::slice::from_raw_parts(value.cast::<u8>(), length) };
    let Ok(region) = std::str::from_utf8(bytes) else { return 0 };
    let request = unsafe { (api.read_boolean)(lua, 2) } != 0;
    unsafe { api.json(lua, directory::web(region, request)) }
}

unsafe extern "C" fn hide_loading_dialog(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    let loading = unsafe { api.game_flag(lua, c"IsInLoading") } == Some(true);
    let hidden = loading_dialog::update(loading);
    unsafe { (api.push_boolean)(lua, i32::from(hidden)) };
    1
}

unsafe extern "C" fn directory_response(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    let mut url_length = 0;
    let url = unsafe { (api.read_string)(lua, 2, &mut url_length) };
    if url.is_null() || url_length > 64 {
        return 0;
    }
    let url = unsafe { std::slice::from_raw_parts(url.cast::<u8>(), url_length) };
    let Ok(url) = std::str::from_utf8(url).map(str::to_owned) else { return 0 };
    let mut length = 0;
    let body = unsafe { (api.read_string)(lua, 1, &mut length) };
    if body.is_null() {
        return 0;
    }
    let body = unsafe { std::slice::from_raw_parts(body.cast::<u8>(), length) };
    unsafe { api.json(lua, hub_backend::directory::parse(body, &url)) }
}

unsafe extern "C" fn game_action(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    let mut length = 0;
    let action = unsafe { (api.read_string)(lua, 1, &mut length) };
    if action.is_null() || length > 16 {
        return 0;
    }
    let command: &[u8] = match unsafe { std::slice::from_raw_parts(action.cast(), length) } {
        b"OpenOptions" => b"OpenOptionsDialog",
        b"Resume" => b"ResumeGame",
        b"Disconnect" => b"Disconnect",
        b"Quit" => b"QuitNoConfirm",
        _ => return 0,
    };

    if command == b"QuitNoConfirm" {
        voice::stop();
    }
    unsafe {
        (api.get_field)(lua, LUA_GLOBALS_INDEX, c"RunGameUICommand".as_ptr());
        (api.push_string)(lua, command.as_ptr().cast(), command.len());
        let success = (api.call)(lua, 1, 0, 0) == 0;
        (api.push_boolean)(lua, i32::from(success));
    }
    1
}

unsafe extern "C" fn game_state(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    unsafe {
        let in_game = api.game_flag(lua, c"IsInGame").unwrap_or(false);
        let loading = api.game_flag(lua, c"IsInLoading").unwrap_or(false);
        (api.push_boolean)(lua, i32::from(in_game));
        (api.push_boolean)(lua, i32::from(loading));
    }
    2
}

unsafe fn request_open_url(api: &LuaApi, lua: Lua, url: &CStr) -> bool {
    // Штатное подтверждение GMod вызывает gui.OpenURL после согласия игрока.
    unsafe {
        (api.get_field)(lua, LUA_GLOBALS_INDEX, c"RequestOpenURL".as_ptr());
        (api.push_string)(lua, url.as_ptr(), url.to_bytes().len());
        let opened = (api.call)(lua, 1, 0, 0) == 0;
        if !opened {
            (api.set_top)(lua, -2);
        }
        opened
    }
}

unsafe extern "C" fn support(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    let opened = unsafe { request_open_url(api, lua, SUPPORT) };
    unsafe { (api.push_boolean)(lua, i32::from(opened)) };
    1
}

unsafe extern "C" fn open_url(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    let mut length = 0;
    let value = unsafe { (api.read_string)(lua, 1, &mut length) };
    if value.is_null() || length > 4096 {
        return 0;
    }
    let bytes = unsafe { std::slice::from_raw_parts(value.cast::<u8>(), length) };
    let Some(url) = std::str::from_utf8(bytes).ok().and_then(web_url) else {
        return 0;
    };
    let opened = unsafe { request_open_url(api, lua, &url) };
    unsafe { (api.push_boolean)(lua, i32::from(opened)) };
    1
}

fn steam_overlay(url: &CStr) -> Option<()> {
    let sdk = Library::open_already_loaded("steam_api64.dll").ok()?;
    unsafe {
        let utils: unsafe extern "C" fn() -> Interface = symbol(&sdk, b"SteamAPI_SteamUtils_v010")?;
        let friends: unsafe extern "C" fn() -> Interface =
            symbol(&sdk, b"SteamAPI_SteamFriends_v018")?;
        let enabled: unsafe extern "C" fn(Interface) -> bool =
            symbol(&sdk, b"SteamAPI_ISteamUtils_IsOverlayEnabled")?;
        let activate: unsafe extern "C" fn(Interface, *const c_char, i32) =
            symbol(&sdk, b"SteamAPI_ISteamFriends_ActivateGameOverlayToWebPage")?;
        let utils = utils();
        let friends = friends();
        if utils.is_null() || friends.is_null() || !enabled(utils) {
            return None;
        }
        activate(friends, url.as_ptr(), 0);
    }
    Some(())
}

unsafe extern "C" fn open_confirmed_url(lua: Lua) -> c_int {
    use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
    let Some(api) = LuaApi::get() else { return 0 };
    let mut length = 0;
    let value = unsafe { (api.read_string)(lua, 1, &mut length) };
    if value.is_null() || length > 4096 {
        return 0;
    }
    let bytes = unsafe { std::slice::from_raw_parts(value.cast::<u8>(), length) };
    let Some(url) = std::str::from_utf8(bytes).ok().and_then(web_url) else {
        return 0;
    };
    let opened = steam_overlay(&url).is_some() || {
        let wide: Vec<u16> = url
            .to_str()
            .unwrap_or_default()
            .encode_utf16()
            .chain([0])
            .collect();
        let operation = [b'o' as u16, b'p' as u16, b'e' as u16, b'n' as u16, 0];
        let result = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                operation.as_ptr(),
                wide.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        result as isize > 32
    };
    unsafe { (api.push_boolean)(lua, i32::from(opened)) };
    1
}

fn web_url(value: &str) -> Option<CString> {
    let rest = value
        .strip_prefix("https://")
        .or_else(|| value.strip_prefix("http://"))?;
    let authority = rest.split(['/', '?', '#']).next()?;
    if authority.is_empty()
        || authority.contains(['@', '\\'])
        || value.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return None;
    }
    CString::new(value).ok()
}

unsafe fn offline_menu(api: &LuaApi, lua: Lua) -> bool {
    unsafe {
        api.game_flag(lua, c"IsInGame") == Some(false)
            && api.game_flag(lua, c"IsInLoading") == Some(false)
    }
}

unsafe extern "C" fn voice_start(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    let started = unsafe { offline_menu(api, lua) } && voice::start();
    unsafe { (api.push_boolean)(lua, i32::from(started)) };
    1
}

unsafe extern "C" fn voice_stop(_: Lua) -> c_int {
    voice::stop();
    0
}

unsafe extern "C" fn voice_poll(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    if !unsafe { offline_menu(api, lua) } {
        voice::stop();
        return 0;
    }
    let Some(level) = voice::poll() else {
        return 0;
    };
    unsafe { (api.push_number)(lua, level) };
    1
}

unsafe extern "C" fn voice_gain(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    let Some(gain) = voice::gain() else { return 0 };
    unsafe { (api.push_number)(lua, gain) };
    1
}

unsafe extern "C" fn voice_set_gain(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    if !unsafe { offline_menu(api, lua) } {
        return 0;
    }
    let value = unsafe { (api.read_number)(lua, 1) };
    let Some(gain) = voice::set_gain(value) else {
        return 0;
    };
    unsafe { (api.push_number)(lua, gain) };
    1
}

unsafe extern "C" fn apply_window_identity(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    unsafe { (api.push_boolean)(lua, i32::from(window::apply())) };
    1
}

unsafe extern "C" fn window_media_visible(lua: Lua) -> c_int {
    let (Some(api), Some(visible)) = (LuaApi::get(), window::visible()) else {
        return 0;
    };
    unsafe { (api.push_boolean)(lua, i32::from(visible)) };
    1
}

unsafe extern "C" fn video_modes(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    let width = unsafe { (api.read_number)(lua, 1) } as c_int;
    let height = unsafe { (api.read_number)(lua, 2) } as c_int;
    let windowed = unsafe { (api.read_boolean)(lua, 3) } != 0;
    unsafe { api.json(lua, video::modes(width, height, windowed)) }
}

unsafe extern "C" fn voice_settings(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    unsafe { api.json(lua, voice::settings()) }
}

unsafe extern "C" fn set_voice_setting(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    let mut length = 0;
    let key = unsafe { (api.read_string)(lua, 1, &mut length) };
    let value = unsafe { (api.read_number)(lua, 2) };
    let applied = !key.is_null()
        && length <= 15
        && unsafe { (api.is_number)(lua, 2) } != 0
        && voice::set_setting(
            unsafe { std::slice::from_raw_parts(key.cast(), length) },
            value,
        )
        .is_some();
    unsafe { (api.push_boolean)(lua, i32::from(applied)) };
    1
}

unsafe extern "C" fn apply_video_mode(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    let width = unsafe { (api.read_number)(lua, 1) };
    let height = unsafe { (api.read_number)(lua, 2) };
    let mut length = 0;
    let mode = unsafe { (api.read_string)(lua, 3, &mut length) };
    let applied = width == f64::from(width as c_int)
        && height == f64::from(height as c_int)
        && !mode.is_null()
        && length <= 10
        && video::apply(width as c_int, height as c_int, unsafe {
            std::slice::from_raw_parts(mode.cast(), length)
        })
        .is_some();
    unsafe { (api.push_boolean)(lua, i32::from(applied)) };
    1
}

unsafe extern "C" fn read_shared_settings(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    let mut stored = shared_settings::read().ok();
    if unsafe { api.game_flag(lua, c"IsInGame") } == Some(true) {
        if let (Some(serde_json::Value::Object(disk)), Some(serde_json::Value::Object(active))) =
            (&mut stored, client_settings::read())
        {
            disk.extend(active);
        }
    }
    unsafe { api.json(lua, stored) }
}

unsafe extern "C" fn apply_shared_settings(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    let mut length = 0;
    let raw = unsafe { (api.read_string)(lua, 1, &mut length) };
    if raw.is_null() || length > shared_settings::MAX_PATCH_BYTES {
        unsafe { (api.push_boolean)(lua, 0) };
        return 1;
    }
    let raw = unsafe { std::slice::from_raw_parts(raw.cast(), length) };
    if unsafe { api.game_flag(lua, c"IsInGame") } == Some(true)
        && client_settings::has_custom_settings() != Some(false)
    {
        let applied = shared_settings::read().is_ok()
            && serde_json::from_slice(raw)
                .ok()
                .and_then(|patch| client_settings::apply(&patch))
                .is_some();
        unsafe {
            (api.push_boolean)(lua, i32::from(applied));
            (api.push_boolean)(lua, 1);
        }
        return 2;
    }
    unsafe { (api.push_boolean)(lua, i32::from(shared_settings::apply(raw).is_ok())) };
    1
}

unsafe extern "C" fn reset_shared_settings(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    let offline = unsafe { api.game_flag(lua, c"IsInGame") } == Some(false);
    unsafe { (api.push_boolean)(lua, i32::from(offline && shared_settings::reset().is_ok())) };
    1
}

unsafe fn engine_settings_patch(lua: Lua, apply: fn(&[u8]) -> Option<()>) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    let result = (|| {
        shared_settings::config().ok()?;
        if unsafe { api.game_flag(lua, c"IsInLoading") } != Some(false) { return None; }
        let mut length = 0;
        let raw = unsafe { (api.read_string)(lua, 1, &mut length) };
        if raw.is_null() || length > 4096 { return None; }
        apply(unsafe { std::slice::from_raw_parts(raw.cast(), length) })
    })();
    unsafe { (api.push_boolean)(lua, i32::from(result.is_some())) };
    1
}

unsafe extern "C" fn apply_engine_bindings(lua: Lua) -> c_int {
    unsafe { engine_settings_patch(lua, engine_settings::apply_bindings) }
}

unsafe extern "C" fn apply_engine_settings(lua: Lua) -> c_int {
    unsafe { engine_settings_patch(lua, engine_settings::apply_variables) }
}

unsafe extern "C" fn save_engine_config(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    let applied = shared_settings::config().is_ok()
        && engine_settings::save(unsafe { (api.read_boolean)(lua, 1) } != 0).is_some();
    unsafe { (api.push_boolean)(lua, i32::from(applied)) };
    1
}

unsafe extern "C" fn read_custom_bindings(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    let available = shared_settings::config().is_ok()
        && unsafe { api.game_flag(lua, c"IsInGame") } == Some(true)
        && unsafe { api.game_flag(lua, c"IsInLoading") } == Some(false);
    unsafe { api.json(lua, available.then(client_settings::read_bindings).flatten()) }
}

unsafe extern "C" fn set_custom_binding(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    let result = (|| {
        shared_settings::config().ok()?;
        if unsafe { api.game_flag(lua, c"IsInGame") } != Some(true)
            || unsafe { api.game_flag(lua, c"IsInLoading") } != Some(false) { return None; }
        let mut length = 0;
        let command = unsafe { (api.read_string)(lua, 1, &mut length) };
        if command.is_null() || length > 30 { return None; }
        let bytes = unsafe { std::slice::from_raw_parts(command.cast(), length) };
        let command = std::str::from_utf8(bytes).ok()?.to_owned();
        let key = match unsafe { (api.lua_type)(lua, 2) } {
            0 => None,
            3 => {
                let number = unsafe { (api.read_number)(lua, 2) };
                if number != f64::from(number as i32) { return None; }
                Some(number as i32)
            }
            _ => return None,
        };
        client_settings::apply_binding(&command, key)
    })();
    unsafe { (api.push_boolean)(lua, i32::from(result.is_some())) };
    1
}

unsafe extern "C" fn get_server_loading_screens(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    let Some(enabled) = shared_settings::server_loading_screens() else { return 0 };
    unsafe { (api.push_boolean)(lua, i32::from(enabled)) };
    1
}

unsafe extern "C" fn set_server_loading_screens(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    let applied = unsafe { (api.lua_type)(lua, 1) } == LUA_TBOOLEAN
        && shared_settings::set_server_loading_screens(unsafe { (api.read_boolean)(lua, 1) != 0 }).is_ok();
    unsafe { (api.push_boolean)(lua, i32::from(applied)) };
    1
}

unsafe extern "C" fn get_loading_indicator(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    let Some(enabled) = shared_settings::loading_indicator() else { return 0 };
    unsafe { (api.push_boolean)(lua, i32::from(enabled)) };
    1
}

unsafe extern "C" fn set_loading_indicator(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    let applied = unsafe { (api.lua_type)(lua, 1) } == LUA_TBOOLEAN
        && shared_settings::set_loading_indicator(unsafe { (api.read_boolean)(lua, 1) != 0 }).is_ok();
    unsafe { (api.push_boolean)(lua, i32::from(applied)) };
    1
}

unsafe extern "C" fn get_shinri_identity(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    if shared_settings::config().is_err() { return 0; }
    let enabled = hub_backend::identity::enabled().unwrap_or(false);
    unsafe { (api.push_boolean)(lua, i32::from(enabled)) };
    1
}

unsafe extern "C" fn set_shinri_identity(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    let applied = (|| {
        if unsafe { (api.lua_type)(lua, 1) } != LUA_TBOOLEAN || shared_settings::config().is_err()
            || unsafe { api.game_flag(lua, c"IsInGame") } != Some(false)
            || unsafe { api.game_flag(lua, c"IsInLoading") } != Some(false) || shinri_network::busy() {
            return false;
        }
        let desired = unsafe { (api.read_boolean)(lua, 1) != 0 };
        let previous = hub_backend::identity::enabled().unwrap_or(false);
        // Режим включается для выбранного Shinri-сервера, а не для всей игры.
        if !desired && shinri_protocol::set(false).is_err() { return false; }
        if hub_backend::identity::set_enabled(desired).is_err() {
            if previous { let _ = shinri_protocol::set(false); }
            return false;
        }
        true
    })();
    unsafe { (api.push_boolean)(lua, i32::from(applied)) };
    1
}

fn connection_reply(result: Result<serde_json::Value, String>) -> serde_json::Value {
    result.unwrap_or_else(|message| serde_json::json!({"status":"error","message":message}))
}

unsafe extern "C" fn prepare_connection(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    let result = (|| {
        let config = shared_settings::config().map_err(|error| error.to_string())?;
        let mut length = 0;
        let address = unsafe { (api.read_string)(lua, 1, &mut length) };
        if address.is_null() || length > 64 { return Err("Некорректный адрес подключения.".into()); }
        let bytes = unsafe { std::slice::from_raw_parts(address.cast::<u8>(), length) };
        let address = std::str::from_utf8(bytes).map_err(|_| "Некорректный адрес подключения.")?;
        let mut project_length = 0;
        let project = unsafe { (api.read_string)(lua, 2, &mut project_length) };
        if project.is_null() || project_length > 16 { return Err("Не указан проект сервера.".into()); }
        let project = unsafe { std::slice::from_raw_parts(project.cast::<u8>(), project_length) };
        if project != b"shinri" && project != b"panopticon" { return Err("Неизвестный проект сервера.".into()); }
        let root = config.parent().and_then(std::path::Path::parent).ok_or("Не найден каталог игры.")?;
        shinri_network::start(address, root.to_path_buf(), project == b"shinri")
    })();
    unsafe { api.json(lua, Some(connection_reply(result))) }
}

unsafe extern "C" fn poll_connection(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    let number = unsafe { (api.read_number)(lua, 1) };
    let result = if number.is_finite() && number >= 1.0 && number <= 9_007_199_254_740_991.0 && number.fract() == 0.0 {
        shinri_network::poll(number as u64)
    } else { Err("Некорректная попытка подключения.".into()) };
    unsafe { api.json(lua, Some(connection_reply(result))) }
}

unsafe extern "C" fn cancel_connection(_: Lua) -> c_int { shinri_network::cancel(); 0 }

unsafe extern "C" fn reset_connection_protocol(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    let idle = unsafe { api.game_flag(lua, c"IsInGame") } == Some(false)
        && unsafe { api.game_flag(lua, c"IsInLoading") } == Some(false);
    let result = if !idle || shinri_network::busy() { Err("busy".into()) } else { shinri_protocol::set(false) };
    unsafe { (api.push_boolean)(lua, i32::from(result.is_ok())) };
    if let Err(message)=result {
        unsafe { (api.push_string)(lua,message.as_ptr().cast(),message.len()) };
        return 2;
    }
    1
}

/// # Safety
/// Garry's Mod passes its active LuaJIT state through its public module API.
#[no_mangle]
pub unsafe extern "C" fn gmod13_open(lua: Lua) -> c_int {
    let Some(api) = LuaApi::get() else { return 0 };
    let methods: &[(&CStr, LuaCallback)] = &[
        (c"DirectoryPlan", directory_plan),
        (c"HideLoadingDialog", hide_loading_dialog),
        (c"DirectoryResponse", directory_response),
        (c"DirectoryWeb", directory_web),
        (c"OpenSupport", support),
        (c"OpenURL", open_url),
        (c"OpenConfirmedURL", open_confirmed_url),
        (c"GameAction", game_action),
        (c"GameState", game_state),
        (c"VoiceStart", voice_start),
        (c"VoiceStop", voice_stop),
        (c"VoicePoll", voice_poll),
        (c"VoiceGain", voice_gain),
        (c"VoiceSetGain", voice_set_gain),
        (c"ApplyWindowIdentity", apply_window_identity),
        (c"WindowMediaVisible", window_media_visible),
        (c"VideoModes", video_modes),
        (c"ApplyVideoMode", apply_video_mode),
        (c"GetVoiceSettings", voice_settings),
        (c"SetVoiceSetting", set_voice_setting),
        (c"ReadSharedSettings", read_shared_settings),
        (c"ApplySharedSettings", apply_shared_settings),
        (c"ResetSharedSettings", reset_shared_settings),
        (c"GetServerLoadingScreens", get_server_loading_screens),
        (c"SetServerLoadingScreens", set_server_loading_screens),
        (c"GetLoadingIndicator", get_loading_indicator),
        (c"SetLoadingIndicator", set_loading_indicator),
        (c"GetShinriIdentity", get_shinri_identity),
        (c"SetShinriIdentity", set_shinri_identity),
        (c"ApplyEngineBindings", apply_engine_bindings),
        (c"ApplyEngineSettings", apply_engine_settings),
        (c"SaveEngineConfig", save_engine_config),
        (c"ReadCustomBindings", read_custom_bindings),
        (c"SetCustomBinding", set_custom_binding),
        (c"PrepareConnection", prepare_connection),
        (c"PollConnection", poll_connection),
        (c"CancelConnection", cancel_connection),
        (c"ResetConnectionProtocol", reset_connection_protocol),
    ];
    unsafe {
        (api.new_table)(lua, 0, methods.len() as c_int);
        for &(name, method) in methods {
            (api.push_function)(lua, method, 0);
            (api.set_field)(lua, -2, name.as_ptr());
        }
        (api.set_field)(lua, LUA_GLOBALS_INDEX, c"PanopticonNative".as_ptr());
    }
    0
}

/// # Safety
/// Garry's Mod calls this when destroying the Lua realm.
#[no_mangle]
pub unsafe extern "C" fn gmod13_close(_: Lua) -> c_int {
    shinri_network::shutdown();
    let _ = shinri_protocol::set(false);
    voice::stop();
    0
}

