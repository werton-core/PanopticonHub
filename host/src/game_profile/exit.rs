use super::CLOSED_FOR_UPDATE;
use std::os::windows::io::{AsRawHandle, OwnedHandle};
use windows::{
    core::{w, Owned, HSTRING},
    Win32::System::EventLog::{
        EvtCreateRenderContext, EvtNext, EvtQuery, EvtQueryChannelPath, EvtQueryReverseDirection,
        EvtRender, EvtRenderContextValues, EvtRenderEventValues, EvtVarTypeString, EVT_HANDLE,
        EVT_VARIANT,
    },
};
use windows_sys::Win32::{Foundation::FILETIME, System::Threading::GetProcessTimes};

pub(super) fn check(code: u32, module: impl FnOnce() -> Option<String>) -> Result<(), String> {
    if matches!(code, 0 | CLOSED_FOR_UPDATE) {
        return Ok(());
    }
    let message = format!("Garry’s Mod завершился с кодом 0x{code:08X}.");
    Err(match module() {
        Some(name) => format!("{message} Windows зарегистрировала сбой в модуле {name}."),
        None => message,
    })
}

pub(super) fn fault_module(pid: u32, process: &OwnedHandle, code: u32) -> Option<String> {
    let mut times = [FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    }; 4];
    let [start, end, kernel, user] = &mut times;
    if unsafe { GetProcessTimes(process.as_raw_handle(), start, end, kernel, user) } == 0 {
        return None;
    }
    let created = (u64::from(start.dwHighDateTime) << 32) | u64::from(start.dwLowDateTime);
    lookup(pid, created, code, 120_000)
}

// PID может быть переиспользован. Запрашиваем только событие завершившейся
// игры, сверяя время создания процесса и код исключения. Пути не выводим.
fn lookup(pid: u32, created: u64, code: u32, age_ms: u32) -> Option<String> {
    let filter = HSTRING::from(format!(
        "*[System[Provider[@Name='Application Error'] and EventID=1000 and \
         TimeCreated[timediff(@SystemTime) <= {age_ms}]] and EventData[\
         Data[@Name='ProcessId']='0x{pid:x}' and Data[@Name='ProcessCreationTime']='0x{created:x}' \
         and Data[@Name='ExceptionCode']='{code:08x}']]"
    ));
    let mut event = [0];
    let mut count = 0;
    // Каждому полученному дескриптору соответствует один EvtClose через Owned.
    unsafe {
        let query = Owned::new(
            EvtQuery(
                None,
                w!("Application"),
                &filter,
                EvtQueryChannelPath.0 | EvtQueryReverseDirection.0,
            )
            .ok()?,
        );
        EvtNext(*query, &mut event, 100, 0, &mut count).ok()?;
        if count != 1 {
            return None;
        }
        let record = Owned::new(EVT_HANDLE(event[0]));
        let context = Owned::new(
            EvtCreateRenderContext(
                Some(&[w!("Event/EventData/Data[@Name='ModuleName']")]),
                EvtRenderContextValues.0,
            )
            .ok()?,
        );
        let mut values = [EVT_VARIANT::default(); 64];
        let mut used = 0;
        EvtRender(
            Some(*context),
            *record,
            EvtRenderEventValues.0,
            std::mem::size_of_val(&values) as u32,
            Some(values.as_mut_ptr().cast()),
            &mut used,
            &mut count,
        )
        .ok()?;
        if count != 1 || values[0].Type != EvtVarTypeString.0 as u32 {
            return None;
        }
        let value = values[0].Anonymous.StringVal;
        if value.is_null() {
            return None;
        }
        let name = value.to_string().ok()?;
        safe_module(&name).then_some(name)
    }
}

fn safe_module(name: &str) -> bool {
    name.len() <= 128
        && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._- ".contains(&c))
        && name.rsplit_once('.').is_some_and(|(stem, ext)| {
            !stem.is_empty() && (ext.eq_ignore_ascii_case("dll") || ext.eq_ignore_ascii_case("exe"))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_exit_never_reads_the_event_log() {
        for code in [0, CLOSED_FOR_UPDATE] {
            assert!(check(code, || panic!("Лишнее чтение журнала")).is_ok());
        }
    }

    #[test]
    fn abnormal_exit_retains_the_original_code_with_or_without_a_record() {
        assert!(check(1, || None).unwrap_err().contains("0x00000001"));
        let message = check(0xc0000409, || Some("engine.dll".into())).unwrap_err();
        assert!(message.contains("0xC0000409") && message.contains("engine.dll"));
        for name in [
            "C:\\Game\\module.dll",
            "module.dll\n",
            "Unknown",
            "<x>.dll",
            ".exe",
        ] {
            assert!(!safe_module(name));
        }
        assert!(safe_module("gmsv_panopticon_native_win64.dll"));
    }
}
