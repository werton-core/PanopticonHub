//! У игрового модуля нет доступа к WebView и процессам Hub. Если API и
//! зеркало устарели, сообщаем наблюдающему процессу только регион.
use hub_backend::directory::{parse, public_url, web_request};
use serde_json::{json, Value};
use windows_sys::Win32::{
    Foundation::CloseHandle,
    System::Threading::{OpenEventW, SetEvent, EVENT_MODIFY_STATE},
};

pub fn web(region: &str, request: bool) -> Option<Value> {
    public_url(region)?;
    if let Some(data) = crate::shared_settings::recent_catalog(region) {
        if let Some(result) = parse(&data, "cache") {
            return Some(result);
        }
    }
    if request {
        let name = web_request(std::process::id(), region);
        let sent = unsafe {
            let event = OpenEventW(EVENT_MODIFY_STATE, 0, name.as_ptr());
            if event.is_null() {
                return None;
            }
            let success = SetEvent(event);
            CloseHandle(event);
            success != 0
        };
        if !sent {
            return None;
        }
    }
    Some(json!({"pending":true}))
}
