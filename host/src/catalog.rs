//! Запасной транспорт официального JSON для сетей, где HTTP-клиент игры
//! получает HTML. Работает только по запросу открытой вкладки Shinri.
//! Отдельный WebView не имеет моста Hub, профиля пользователя и прав на
//! открытие ссылок. Сохраняем только проверенные адреса и их группировку.
use hub_backend::directory::{parse, public_url, web_cache, web_request, REGIONS, WEB_TTL};
use std::{
    io,
    os::windows::{
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
        process::CommandExt,
    },
    path::PathBuf,
    process::{Command, Stdio},
    time::{Duration, Instant},
};
use tao::{
    event::Event,
    event_loop::{ControlFlow, EventLoopBuilder},
    platform::run_return::EventLoopExtRunReturn,
    window::WindowBuilder,
};
use windows_sys::Win32::{
    Foundation::WAIT_OBJECT_0,
    System::Threading::{CreateEventW, WaitForMultipleObjects, WaitForSingleObject, INFINITE},
};
use wry::{NewWindowResponse, PageLoadEvent, WebContext, WebViewBuilder};

pub fn wait_for_client(pid: u32, client: &OwnedHandle) -> io::Result<()> {
    let events = REGIONS.map(|region| {
        let name = web_request(pid, region);
        let raw = unsafe { CreateEventW(std::ptr::null(), 0, 0, name.as_ptr()) };
        (!raw.is_null()).then(|| unsafe { OwnedHandle::from_raw_handle(raw) })
    });
    let process = client.as_raw_handle();
    if let [Some(cis), Some(global)] = &events {
        let handles = [process, cis.as_raw_handle(), global.as_raw_handle()];
        let mut jobs: [Option<(Instant, OwnedHandle)>; 2] = [None, None];
        loop {
            let code = unsafe {
                WaitForMultipleObjects(handles.len() as u32, handles.as_ptr(), 0, INFINITE)
            };
            if code == WAIT_OBJECT_0 {
                return Ok(());
            }
            if !matches!(code, 1 | 2) {
                break;
            }
            let index = code as usize - 1;
            if jobs[index]
                .as_ref()
                .is_some_and(|(started, _)| started.elapsed() < WEB_TTL)
            {
                continue;
            }
            if let Ok(job) = start(REGIONS[index]) {
                jobs[index] = Some((Instant::now(), job));
            }
        }
    }
    // Отказ каталога не должен завершить сеанс, пока игра работает.
    if unsafe { WaitForSingleObject(process, INFINITE) } != WAIT_OBJECT_0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn start(region: &str) -> io::Result<OwnedHandle> {
    let mut child = Command::new(std::env::current_exe()?)
        .args(["--public-catalog", region])
        .creation_flags(0x08000000)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    match crate::workshop_job(&child) {
        Ok(job) => Ok(job),
        Err(error) => {
            let _ = child.kill();
            let _ = child.wait();
            Err(error)
        }
    }
}

enum Update {
    Loaded,
    Document(String),
}

pub fn fetch(region: &str) -> Result<(), String> {
    let url = public_url(region).ok_or("Недопустимый регион Shinri.")?;
    let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("Нет папки профиля.")?);
    let name = web_cache(region).ok_or("Неизвестный регион Shinri.")?;
    let file = crate::game::ordinary(&dir, &format!("PanopticonHub/game-data/{name}"))?;
    let profile = crate::game::ordinary(&dir, &format!("PanopticonHub/DirectoryWebView-{region}"))?;
    let mut events = EventLoopBuilder::<Update>::with_user_event().build();
    let window = WindowBuilder::new()
        .with_visible(false)
        .build(&events)
        .map_err(|e| e.to_string())?;
    let mut context = WebContext::new(Some(profile));
    let proxy = events.create_proxy();
    let ready = proxy.clone();
    let web = WebViewBuilder::new_with_web_context(&mut context)
        .with_visible(false)
        .with_incognito(true)
        .with_clipboard(false)
        .with_autoplay(false)
        .with_navigation_handler(move |href| href == url)
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_download_started_handler(|_, _| false)
        .with_on_page_load_handler(move |state, href| {
            if matches!(state, PageLoadEvent::Finished) && href == url {
                let _ = ready.send_event(Update::Loaded);
            }
        })
        .with_url(url)
        .build(&window)
        .map_err(|e| e.to_string())?;
    let read = format!(
        r#"(() => {{
        if (location.href !== "{url}" || document.contentType !== 'application/json') return null;
        const text = document.querySelector('pre')?.textContent || document.body?.innerText;
        return text?.length <= 1048576 ? text : null;
    }})()"#
    );
    let deadline = Instant::now() + Duration::from_secs(12);
    let mut catalog = None;
    events.run_return(|event, _, flow| {
        if catalog.is_some() || Instant::now() >= deadline {
            *flow = ControlFlow::Exit;
            return;
        }
        *flow = ControlFlow::WaitUntil(deadline);
        match event {
            Event::UserEvent(Update::Loaded) => {
                let sender = proxy.clone();
                let _ = web.evaluate_script_with_callback(&read, move |raw| {
                    let _ = sender.send_event(Update::Document(raw));
                });
            }
            Event::UserEvent(Update::Document(raw)) => {
                if let Ok(document) = serde_json::from_str::<String>(&raw) {
                    catalog = parse(document.as_bytes(), url);
                    *flow = ControlFlow::Exit;
                }
            }
            _ => {}
        }
    });
    let catalog = catalog.ok_or("Каталог Shinri недоступен.")?;
    crate::write_json(&file, &catalog)
}
