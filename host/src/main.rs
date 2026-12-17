#![cfg_attr(not(test), windows_subsystem = "windows")]
mod assets;
mod catalog;
mod design;
mod game;
mod game_profile;
mod game_settings;
mod identity;
mod shell;
mod shortcut;
mod updates;
mod versions;
mod window_state;
mod workshop;

use hub_backend::{Action, Backend, Event as BackendEvent, WindowCommand};
use serde_json::{json, Value};
use std::{
    env, ffi::OsStr, fs,
    io::{BufRead, BufReader, Read},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    thread,
    time::{Duration, Instant},
};
use tao::{
    dpi::{LogicalPosition, LogicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    platform::windows::{WindowBuilderExtWindows, WindowExtWindows},
    window::{Fullscreen, Window, WindowBuilder},
};
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem},
    MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
};
use wry::{NewWindowResponse, WebContext, WebView, WebViewBuilder, WebViewBuilderExtWindows, WebViewExtWindows};

const ORIGIN: &str = "https://panopticon.localhost";
type Answer = Result<Option<Value>, String>;

enum DesignDialog {
    Asset(String),
    Import,
    Export(Box<design::Profile>),
}

impl DesignDialog {
    fn pick(&self, window: &Window) -> Option<PathBuf> {
        let picker = rfd::FileDialog::new().set_parent(window);
        match self {
            Self::Asset(slot) => {
                let images = ["png", "jpg", "jpeg", "webp", "gif"];
                let formats: &[&str] = match slot.as_str() {
                    "hubIcon" | "gameIcon" => &["ico"],
                    "hubMusic" | "gameMenuMusic" | "gameLoadingMusic" => &["mp3", "ogg", "wav"],
                    "hubLogo" | "gameLogo" => &images,
                    "hubBackground" | "decoration" => &["png", "jpg", "jpeg", "webp", "gif", "webm", "mp4"],
                    _ => &["png", "jpg", "jpeg", "webp", "gif", "webm"],
                };
                picker.set_title("Выберите файл оформления").add_filter("Медиафайлы", formats).pick_file()
            }
            Self::Import => picker.set_title("Импорт оформления")
                .add_filter("Оформление Panopticon Hub", &[design::DESIGN_PRESET_EXTENSION]).pick_file(),
            Self::Export(_) => picker.set_title("Экспорт оформления")
                .add_filter("Оформление Panopticon Hub", &[design::DESIGN_PRESET_EXTENSION])
                .set_file_name("Panopticon.pthubtheme").save_file(),
        }
    }

    fn finish(self, path: Option<PathBuf>) -> Answer {
        let Some(path) = path else {
            return Ok(Some(if matches!(self, Self::Export(_)) { json!(false) } else { Value::Null }));
        };
        match self {
            Self::Asset(slot) => design::pick_asset(&slot, &path).map(|key| Some(json!(key))),
            Self::Import => design::import(&path).map(|profile| Some(json!(profile))),
            Self::Export(profile) => {
                // Диалог Windows подтверждает замену именно выбранного пути.
                design::export(*profile, &path).map(|()| Some(json!(true)))
            }
        }
    }
}

fn design_profile(value: &Value) -> Result<design::Profile, String> {
    serde_json::from_value(value.clone()).map_err(|_| "Не удалось прочитать профиль оформления.".into())
}

enum Ui {
    Ipc(Value),
    Push(Value),
    Act(Option<u64>, Action),
    Pick(u64, Option<PathBuf>),
    VersionArchive(u64),
    DesignPick(u64, DesignDialog),
    DesignSaved(u64, Box<design::Profile>),
    Progress(Value),
    Game(u64, Result<game::Game, String>, bool, bool),
    WorkshopPrepared,
    GameClosed(Result<(), String>),
    Show,
    Quit,
}
enum Work {
    Ipc(Value),
    DesignFile(u64, DesignDialog, Option<PathBuf>),
    DiscardDesignDraft,
    Visible(bool),
    LaunchFinished(u64, Result<u32, String>),
    VersionFinished(u64, Result<Value, String>),
    Progress(Value),
    WorkshopPrepared,
    GameFinished(Result<(), String>),
    UpdateGameClosed(u64, bool, Result<Vec<game_profile::GameProcess>, String>),
    UpdateChecked(u64, Result<Option<updates::Update>, String>),
    UpdateDownloadProgress(u64, u64),
    UpdateDownloaded(u64, updates::Installation, Result<updates::VerifiedSetup, String>),
}

fn send_ui(proxy: &EventLoopProxy<Ui>, event: Ui) {
    let _ = proxy.send_event(event);
}
fn answer(id: u64, result: Answer) -> Value {
    match result {
        Ok(Some(v)) => json!({"kind":"result","id":id,"ok":true,"value":v}),
        Ok(None) => json!({"kind":"result","id":id,"ok":true,"isUndefined":true}),
        Err(e) => json!({"kind":"result","id":id,"ok":false,"error":{"message":e}}),
    }
}
fn launch_mode_path() -> Result<PathBuf, String> {
    let root = env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA недоступен")?;
    Ok(PathBuf::from(root).join("PanopticonHub").join("launch-mode.json"))
}
fn display_mode_path() -> Result<PathBuf, String> {
    let root = env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA недоступен")?;
    Ok(PathBuf::from(root).join("PanopticonHub").join("game-display-mode.json"))
}
/// Прежние профили без файла сохраняют режим экрана из настроек Garry’s Mod.
fn read_display_mode(path: &Path) -> game::DisplayMode {
    fs::File::open(path).ok()
        .and_then(|file| serde_json::from_reader(file.take(64)).ok())
        .unwrap_or_default()
}
fn write_display_mode(path: &Path, mode: game::DisplayMode) -> Result<(), String> {
    write_json(path, &mode)
}
fn read_launch_mode(path: &Path) -> game::LaunchMode {
    fs::File::open(path).ok()
        .and_then(|file| serde_json::from_reader(file.take(64)).ok())
        .unwrap_or_default()
}
fn write_launch_mode(path: &Path, mode: game::LaunchMode) -> Result<(), String> {
    write_json(path, &mode)
}
fn write_json<T: serde::Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let directory = path.parent().ok_or("Некорректный путь настроек")?;
    fs::create_dir_all(directory).map_err(|error| error.to_string())?;
    let mut temporary = tempfile::NamedTempFile::new_in(directory).map_err(|error| error.to_string())?;
    serde_json::to_writer(temporary.as_file_mut(), value).map_err(|error| error.to_string())?;
    temporary.as_file().sync_all().map_err(|error| error.to_string())?;
    temporary.persist(path).map_err(|error| error.to_string())?;
    Ok(())
}
fn dispatch(web: &WebView, packet: &Value) {
    let _ = web.evaluate_script(&format!("window.__panopticonReceive?.({packet});"));
}
fn addr(url: &str) -> bool {
    url == ORIGIN
        || url
            .strip_prefix(ORIGIN)
            .is_some_and(|tail| tail.starts_with('/'))
        || url.starts_with("panopticon://localhost/")
}
// Closing the hub also releases its Workshop worker, even during a long Steam download.
fn workshop_job(child: &std::process::Child) -> std::io::Result<std::os::windows::io::OwnedHandle> {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use windows_sys::Win32::System::JobObjects::*;
    unsafe {
        let raw = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if raw.is_null() {
            return Err(std::io::Error::last_os_error());
        }
        let job = OwnedHandle::from_raw_handle(raw);
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        if SetInformationJobObject(
            raw,
            JobObjectExtendedLimitInformation,
            (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            std::mem::size_of_val(&limits) as u32,
        ) == 0
            || AssignProcessToJobObject(raw, child.as_raw_handle()) == 0
        {
            return Err(std::io::Error::last_os_error());
        }
        Ok(job)
    }
}
fn content_command(operation: &str, steam: &Path, game: &Path) -> Result<Command, String> {
    let mut command = Command::new(std::env::current_exe().map_err(|e| e.to_string())?);
    command.arg(operation).arg(steam).arg(game)
        .creation_flags(0x08000000)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        // Steamworks пишет диагностические сообщения с ID игрока в stderr.
        // Протокол рабочих процессов использует только stdout.
        .stderr(Stdio::null());
    Ok(command)
}

fn content_error(output: &str) -> String {
    output.lines().rev().find_map(|line| {
        let value: String = serde_json::from_str(line.strip_prefix("ERR ")?).ok()?;
        (!value.trim().is_empty()).then_some(value)
    }).unwrap_or_else(|| "Не удалось подготовить файлы. Проверьте Steam и повторите попытку.".into())
}

fn preload_content(
    request: &hub_backend::LaunchRequest, panopticon: bool, filter: bool,
    cancel: &AtomicBool, notify: &EventLoopProxy<Ui>,
) -> Result<workshop::MountPlan, String> {
    let mut child = content_command("--content-worker", &request.steam_root, &request.game_root)?
        .args([if panopticon { "both" } else { "shinri" }, if filter { "filtered" } else { "normal" }])
        .spawn()
        .map_err(|e| e.to_string())?;
    let _job = match workshop_job(&child) {
        Ok(job) => job,
        Err(error) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(error.to_string());
        }
    };
    let out = child.stdout.take().unwrap();
    let proxy = notify.clone();
    let reader = thread::spawn(move || {
        let mut plan = None;
        let mut error = String::new();
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            if line.starts_with("ERR ") {
                error = line;
            } else if let Some((a, b)) = line
                .split_once('/')
                .and_then(|(a, b)| Some((a.parse::<u64>().ok()?, b.parse::<u64>().ok()?)))
            {
                send_ui(
                    &proxy,
                    Ui::Progress(json!({"phase":"downloadingContent","current":a,"total":b})),
                );
            } else if let Ok(result) = serde_json::from_str::<workshop::MountPlan>(&line) {
                plan = Some(result);
            }
        }
        (plan, error)
    });
    loop {
        if cancel.load(Ordering::Acquire) {
            let _ = child.kill();
            let _ = child.wait();
            let _ = reader.join();
            return Err("LAUNCH_CANCELLED".into());
        }
        if let Some(exit) = child.try_wait().map_err(|e| e.to_string())? {
            let (plan, error) = reader.join().unwrap_or_default();
            if exit.success() {
                return plan.ok_or_else(|| "Steam не вернул план загрузки Workshop.".into());
            }
            return Err(content_error(&error));
        }
        thread::sleep(Duration::from_millis(100));
    }
}

fn workshop_request(operation: &str, steam: &Path, game: &Path) -> Answer {
    let output = content_command(operation, steam, game)?.output().map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(content_error(&String::from_utf8_lossy(&output.stdout)));
    }
    serde_json::from_slice(&output.stdout).map(Some).map_err(|error| error.to_string())
}

fn install_receipt() -> Option<Value> {
    use std::io::Read;
    let exe = std::env::current_exe().ok()?;
    let receipt = std::fs::File::open(exe.parent()?.join(".panopticon-hub-install.json")).ok()?;
    let mut bytes = Vec::new();
    receipt.take(128 * 1024).read_to_end(&mut bytes).ok()?;
    let data: Value = serde_json::from_slice(&bytes).ok()?;
    if data["owner"] != "PanopticonHubSetup/1" { return None; }
    Some(data)
}
fn ensure_steam(
    steam: &Path,
    mode: game::LaunchMode,
    cancel: &AtomicBool,
) -> Result<(), String> {
    if game_profile::steam_running(steam)? {
        return Ok(());
    }
    if cancel.load(Ordering::Acquire) {
        return Err("LAUNCH_CANCELLED".into());
    }
    if mode == game::LaunchMode::Direct || versions::managed_path().is_some() {
        return Err("STEAM_NOT_RUNNING: запустите Steam и войдите в аккаунт.".into());
    }
    // Workshop нужен до -applaunch. Сначала открываем только библиотеку,
    // чтобы Steam не запустил игру до подготовки файлов Hub.
    shell::open(OsStr::new("steam://open/games/details/4000"))
        .map_err(|e| format!("STEAM_PROTOCOL: {e}"))?;
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        if cancel.load(Ordering::Acquire) {
            return Err("LAUNCH_CANCELLED".into());
        }
        if game_profile::steam_running(steam)? {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err("STEAM_NOT_RUNNING: откройте Steam и повторите запуск.".into());
        }
        thread::sleep(Duration::from_millis(250));
    }
}

fn prepare_installation(
    steam: &std::path::Path,
    game: &std::path::Path,
    cancel: &AtomicBool,
    proxy: &EventLoopProxy<Ui>,
) -> Result<hub_backend::LaunchRequest, String> {
    let inspect = if versions::managed_path().is_some() {
        hub_backend::steam::inspect_source
    } else {
        hub_backend::steam::inspect_launch
    };
    let state = inspect(steam, game);
    let issue = match state {
        Ok(req) => return Ok(req),
        Err(e) => e,
    };
    if issue.starts_with("STEAM_BRANCH_UNSUPPORTED:") {
        let _ = shell::open(OsStr::new("steam://gameproperties/4000/betas"));
        return Err(issue);
    }
    if !issue.starts_with("STEAM_UPDATE_PENDING:") || !game_profile::steam_running(steam)? {
        return Err(issue);
    }
    game_profile::check_running_at(game)?;
    send_ui(proxy, Ui::Progress(json!({"phase":"waitingSteam"})));
    let deadline = std::time::Instant::now() + Duration::from_secs(1800);
    loop {
        match inspect(steam, game) {
            Ok(req) => return Ok(req),
            Err(e) if e.starts_with("STEAM_UPDATE_PENDING:") => {
                if std::time::Instant::now() >= deadline || !game_profile::steam_running(steam)? {
                    return Err(e);
                }
            }
            Err(e) if e.starts_with("STEAM_BRANCH_UNSUPPORTED:") => {
                let _ = shell::open(OsStr::new("steam://gameproperties/4000/betas"));
                return Err(e);
            }
            Err(e) => return Err(e),
        }
        for _ in 0..8 {
            if cancel.load(Ordering::Acquire) {
                return Err("LAUNCH_CANCELLED".into());
            }
            thread::sleep(Duration::from_millis(250));
        }
    }
}

fn sync_game_pid(backend: &mut Backend, managed: Option<u32>, session_finished: bool) {
    let current = backend.invoke("getGmodPid", &json!([]))
        .ok().flatten().and_then(|value| value.as_u64()).map(|pid| pid as u32);
    let running = match backend.installed_game_path() {
        Ok(Some(game)) => game_profile::running_pid(&game, managed, current),
        Ok(None) => Ok(None),
        Err(error) => Err(error),
    };
    if let Ok(pid) = running {
        if pid != current || session_finished {
            backend.set_game_pid(pid);
        }
    }
}

fn update_game_clear(backend: &Backend, launching: bool, managed: bool) -> Result<(), String> {
    if launching {
        return Err("UPDATE_GAME_LAUNCHING".into());
    }
    if managed {
        return Err("UPDATE_GAME_RUNNING".into());
    }
    let game = match backend.installed_game_path() {
        Ok(Some(game)) => game,
        Ok(None) => return Ok(()),
        Err(_) => return Err("UPDATE_GAME_UNVERIFIED".into()),
    };
    match game_profile::update_processes(&game, false) {
        Ok(processes) if processes.is_empty() => Ok(()),
        Ok(_) => Err("UPDATE_GAME_RUNNING".into()),
        Err(_) => Err("UPDATE_GAME_UNVERIFIED".into()),
    }
}

fn launch_progress(mut state: Value) -> Value {
    if let Some(phase) = state["phase"].as_str().map(str::to_owned) {
        if !matches!(phase.as_str(), "waitingSteam" | "downloadingContent" | "launching") {
            state["detail"] = json!(phase);
            state["phase"] = json!("launching");
        }
    }
    state
}

fn actor(
    rx: mpsc::Receiver<Work>,
    proxy: EventLoopProxy<Ui>,
    quit: Arc<AtomicBool>,
    tx: mpsc::Sender<Work>,
) -> Result<(), String> {
    let p = proxy.clone();
    let mut backend = Backend::new(
        move |BackendEvent {
                  channel,
                  args,
                  undefined_args,
              }| {
            send_ui(
                &p,
                Ui::Push(
                    json!({"kind":"event","channel":channel,"args":args,"undefinedArgs":undefined_args}),
                ),
            )
        },
    )?;
    let receipt = install_receipt().unwrap_or(Value::Null);
    let installation = receipt["installation_id"].as_str();
    if let Some(id) = installation { backend.workshop_installation(id)?; }
    let initial_style = installation.filter(|id| {
        receipt["initial_style_offer"] == Value::Bool(true) && design::valid_installation_id(id)
    });
    let mut busy: Option<Arc<AtomicBool>> = None;
    let mut downloading_update = false;
    let mut update_started = false;
    let mut checked_update: Option<updates::Update> = None;
    let mut checking_update = false;
    let mut closing_game = false;
    let mut waiting_for_cleanup = None;
    let mut cleanup_error = None;
    let mut force_targets = None;
    let mut managed_game = None;
    let mut last_exit_error = None;
    let mut next_pid_sync = Instant::now();
    loop {
        let now = Instant::now();
        if now >= next_pid_sync {
            if busy.is_none() {
                sync_game_pid(&mut backend, managed_game, false);
            }
            next_pid_sync = now + Duration::from_secs(3);
        }
        let work = match rx.recv_timeout(next_pid_sync.saturating_duration_since(Instant::now())) {
            Ok(work) => work,
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        };
        let packet = match work {
            Work::VersionFinished(id,result) => {
                busy = None;
                send_ui(&proxy, Ui::Push(answer(id, result.map(Some))));
                continue;
            }
            Work::DesignFile(id, dialog, path) => {
                send_ui(&proxy, Ui::Push(answer(id, dialog.finish(path))));
                continue;
            }
            Work::DiscardDesignDraft => {
                let _ = design::update_draft(Vec::new());
                continue;
            }
            Work::Visible(v) => {
                backend.set_window_visible(v);
                continue;
            }
            Work::Progress(v) => {
                backend.set_launch_state(Some(launch_progress(v)));
                continue;
            }
            Work::LaunchFinished(id, result) => {
                busy = None;
                managed_game = result.as_ref().ok().copied();
                if let Some(pid) = managed_game {
                    backend.set_game_pid(Some(pid));
                } else {
                    sync_game_pid(&mut backend, None, false);
                }
                backend.set_launch_state(None);
                send_ui(&proxy, Ui::Push(answer(id, result.map(|_| Some(json!({}))))));
                continue;
            }
            Work::WorkshopPrepared => {
                backend.invoke("store", &json!(["set", "workshopOnboarding", "done"]))?;
                continue;
            }
            Work::GameFinished(result) => {
                managed_game = None;
                // Повторное событие разрешает отложенному автообновлению продолжиться
                // после восстановления меню, даже если PID уже исчез при опросе.
                sync_game_pid(&mut backend, None, true);
                // Пока WebView закрыто, сохраняем результат только последнего сеанса.
                last_exit_error = result.as_ref().err().cloned();
                if last_exit_error.is_some() {
                    backend.emit_event("gameExitError", Value::Null);
                }
                if let Some(id) = waiting_for_cleanup.take() {
                    let response = result.and_then(|()| update_game_clear(&backend, false, false))
                        .map(|()| Some(json!({"closed": true})));
                    send_ui(&proxy, Ui::Push(answer(id, response)));
                } else if closing_game {
                    cleanup_error = result.err();
                }
                continue;
            }
            Work::UpdateGameClosed(id, force, result) => {
                closing_game = false;
                let error = cleanup_error.take();
                let result = result.and_then(|remaining| {
                    if let Some(error) = error {
                        return Err(error);
                    }
                    if remaining.is_empty() {
                        return Ok(true);
                    }
                    if !force {
                        force_targets = Some(remaining);
                    }
                    Ok(false)
                });
                match result {
                    Ok(true) if managed_game.is_some() => {
                        waiting_for_cleanup = Some(id);
                    }
                    result => {
                        let response = result.and_then(|closed| {
                            if closed {
                                sync_game_pid(&mut backend, None, false);
                                update_game_clear(&backend, false, false)?;
                            }
                            Ok(Some(json!({"closed": closed})))
                        });
                        send_ui(&proxy, Ui::Push(answer(id, response)));
                    }
                }
                continue;
            }
            Work::UpdateChecked(id, result) => {
                checking_update = false;
                let result = result.map(|update| {
                    let value = json!(update);
                    checked_update = update;
                    Some(value)
                });
                send_ui(&proxy, Ui::Push(answer(id, result)));
                continue;
            }
            Work::UpdateDownloadProgress(received, total) => {
                send_ui(&proxy, Ui::Push(json!({
                    "kind": "event",
                    "channel": "updateDownloadProgress",
                    "args": [{"received": received, "total": total}],
                })));
                continue;
            }
            Work::UpdateDownloaded(id, installation, result) => {
                downloading_update = false;
                let result = result.and_then(|setup| {
                    update_game_clear(&backend, busy.is_some(), managed_game.is_some())?;
                    installation.start(setup)?;
                    update_started = true;
                    Ok(Some(json!(true)))
                });
                let close = result.is_ok();
                send_ui(&proxy, Ui::Push(answer(id, result)));
                if close {
                    send_ui(&proxy, Ui::Quit);
                }
                continue;
            }
            Work::Ipc(v) => v,
        };
        let channel = packet["channel"].as_str().unwrap_or("");
        let args = &packet["args"];
        let id = packet["id"].as_u64().unwrap_or(0);
        if packet["kind"] == "send" {
            if let Ok(actions) = backend.send(channel, args) {
                for a in actions {
                    send_ui(&proxy, Ui::Act(None, a));
                }
            }
            continue;
        }
        if packet["kind"] != "invoke" || id == 0 || !args.is_array() {
            continue;
        }
        let result: Answer = match channel {
            "store" if args[0] == "set" && args[1] == hub_backend::identity::KEY
                && update_game_clear(&backend, busy.is_some(), managed_game.is_some()).is_err() =>
                Err("Измените идентификатор после выхода из Garry’s Mod.".into()),
            "getAppVersion" => Ok(Some(json!(env!("CARGO_PKG_VERSION")))),
            "getGameVersion" if args.as_array().is_some_and(Vec::is_empty) =>
                backend.steam_paths().and_then(|(steam,game)| versions::status(&steam,&game)).map(Some),
            "getGameStorage" if args.as_array().is_some_and(|a| a.len() == 1) && args[0].is_string() =>
                backend.steam_paths().and_then(|(_, game)| {
                    versions::storage_info(&game, Path::new(args[0].as_str().unwrap_or_default()))
                }).map(Some),
            "pickGameArchive" if args.as_array().is_some_and(Vec::is_empty) => {
                send_ui(&proxy,Ui::VersionArchive(id));
                continue;
            }
            "selectGameVersion" if args.as_array().is_some_and(|a| a.len() == 1) => {
                if busy.is_some() || managed_game.is_some() || closing_game || waiting_for_cleanup.is_some()
                    || downloading_update || update_started {
                    Err("Закройте игру или дождитесь окончания обновления.".into())
                } else if backend.invoke("store", &json!(["get","legalConsent"]))?.is_none() {
                    Err("Сначала примите условия использования.".into())
                } else {
                    match (backend.steam_paths(),serde_json::from_value::<versions::Choice>(args[0].clone())) {
                        (Err(error),_)=>Err(error),
                        (_,Err(_))=>Err("Проверьте параметры версии Garry’s Mod.".into()),
                        (Ok((steam,game)),Ok(choice))=>{
                            let cancel=Arc::new(AtomicBool::new(false));
                            busy=Some(cancel.clone());
                            let reply=tx.clone();
                            let events=proxy.clone();
                            thread::spawn(move|| {
                                let result=versions::configure(&steam,&game,Some(choice),&cancel,|event| {
                                    send_ui(&events,Ui::Push(json!({"kind":"event","channel":"gameVersionProgress","args":[event]})));
                                });
                                let _=reply.send(Work::VersionFinished(id,result));
                            });
                            continue;
                        }
                    }
                }
            }
            "updateCurrentVersion" if args.as_array().is_some_and(Vec::is_empty) =>
                Ok(Some(json!(updates::installed_version(&receipt)))),
            "updateGetMode" if args.as_array().is_some_and(Vec::is_empty) =>
                updates::mode().map(|mode| Some(json!(mode))),
            "updateSetMode" if args.as_array().is_some_and(|a| a.len() == 1) =>
                serde_json::from_value::<updates::Mode>(args[0].clone())
                    .map_err(|_| "Неизвестный режим обновлений.".to_string())
                    .and_then(updates::set_mode)
                    .map(|()| Some(json!(true))),
            "updateCheck" if args.as_array().is_some_and(Vec::is_empty) => {
                if checking_update {
                    Err("UPDATE_BUSY".into())
                } else {
                    checking_update = true;
                    checked_update = None;
                    let reply = tx.clone();
                    let current = updates::installed_version(&receipt).to_owned();
                    thread::spawn(move || {
                        let _ = reply.send(Work::UpdateChecked(id, updates::check(&current)));
                    });
                    continue;
                }
            }
            "updateInstall" if args.as_array().is_some_and(Vec::is_empty) => {
                force_targets = None;
                if downloading_update || update_started || closing_game || waiting_for_cleanup.is_some() {
                    Err("UPDATE_BUSY".into())
                } else {
                    match (updates::Installation::from_receipt(&receipt), checked_update.clone()) {
                        (None, _) => Err("UPDATE_UNMANAGED".into()),
                        (_, None) => Err("UPDATE_NOT_AVAILABLE".into()),
                        (Some(installation), Some(update)) => {
                            if let Err(error) = update_game_clear(&backend, busy.is_some(), managed_game.is_some()) {
                                send_ui(&proxy, Ui::Push(answer(id, Err(error))));
                                continue;
                            }
                            downloading_update = true;
                            let reply = tx.clone();
                            thread::spawn(move || {
                                let result = updates::download(&update, |received, total| {
                                    let _ = reply.send(Work::UpdateDownloadProgress(received, total));
                                });
                                let _ = reply.send(Work::UpdateDownloaded(id, installation, result));
                            });
                            continue;
                        }
                    }
                }
            }
            "designLoad" if args.as_array().is_some_and(Vec::is_empty) =>
                design::load().map(|profile| Some(json!(profile))),
            "designGameViewport" if args.as_array().is_some_and(Vec::is_empty) => {
                let viewport = versions::managed_path()
                    .or_else(|| backend.installed_game_path().ok().flatten())
                    .and_then(|root| {
                        let pid = backend.invoke("getGmodPid", &json!([]))
                            .ok().flatten().and_then(|value| value.as_u64())
                            .and_then(|pid| u32::try_from(pid).ok());
                        game::viewport(&root, pid)
                    });
                Ok(Some(json!(viewport)))
            }
            "designDraft" if args.as_array().is_some_and(|args| args.len() == 1) => {
                serde_json::from_value::<Vec<String>>(args[0].clone())
                    .map_err(|_| "Некорректные файлы черновика оформления.".into())
                    .and_then(design::update_draft)
                    .map(|()| None)
            }
            "designStyles" if args.as_array().is_some_and(Vec::is_empty) => {
                initial_style.map_or(Ok(false), design::needs_initial_style)
                    .map(|pending| Some(json!({"pending": pending, "themes": design::builtin_styles()})))
            }
            "designSave" | "designSelectInitialStyle" if args.as_array().is_some_and(|args| args.len() == 1) => {
                let result = if channel == "designSave" {
                    design_profile(&args[0]).and_then(design::save)
                } else if let (Some(installation), Some(choice)) = (initial_style, args[0].as_str()) {
                    design::select_initial_style(installation, choice)
                } else {
                    Err("Выбор начального оформления недоступен.".into())
                };
                match result {
                    Ok(profile) => {
                        send_ui(&proxy, Ui::DesignSaved(id, Box::new(profile)));
                        continue;
                    }
                    Err(error) => Err(error),
                }
            }
            "designPickAsset" | "designImport" | "designExport" => {
                let args = args.as_array().expect("Аргументы IPC проверены.");
                let dialog = match (channel, args.as_slice()) {
                    ("designPickAsset", [slot]) => match slot.as_str() {
                        Some(slot @ ("hubBackground" | "gameMenuBackground" | "gameBrowserBackground"
                            | "gameLoadingBackground" | "hubLogo" | "gameLogo" | "hubIcon" | "gameIcon"
                            | "hubMusic" | "gameMenuMusic" | "gameLoadingMusic"
                            | "decoration" | "gameDecoration")) => Ok(DesignDialog::Asset(slot.into())),
                        _ => Err("Неизвестный элемент оформления.".into()),
                    },
                    ("designImport", []) => Ok(DesignDialog::Import),
                    ("designExport", [profile]) => design_profile(profile)
                        .map(|profile| DesignDialog::Export(Box::new(profile))),
                    _ => Err("Некорректные параметры оформления.".into()),
                };
                match dialog {
                    Ok(dialog) => {
                        send_ui(&proxy, Ui::DesignPick(id, dialog));
                        continue;
                    }
                    Err(error) => Err(error),
                }
            }
            "workshopPreview" | "workshopSubscribe" => {
                let consent = backend.invoke("store", &json!(["get", "legalConsent"]))?.is_some();
                let pending = backend.invoke("store", &json!(["get", "workshopOnboarding"]))?
                    .as_ref().and_then(Value::as_str) == Some("pending");
                let enabled = backend.invoke("store", &json!(["get", "workshopPanopticon"]))? == Some(json!(true));
                if !consent || !pending || !enabled || args.as_array().is_some_and(|args| !args.is_empty()) {
                    Err("Предложение подписки Workshop недоступно.".into())
                } else {
                    match backend.steam_paths() {
                        Err(error) => Err(error),
                        Ok((steam, game)) => {
                            let operation = if channel == "workshopPreview" { "--workshop-preview" } else { "--workshop-subscribe" };
                            let proxy = proxy.clone();
                            thread::spawn(move || {
                                send_ui(&proxy, Ui::Push(answer(id, workshop_request(operation, &steam, &game))));
                            });
                            continue;
                        }
                    }
                }
            }
            "closeGame" if args.as_array().is_some_and(|args| {
                args.len() == 1 && args[0]["force"].is_boolean()
            }) => {
                if downloading_update || update_started || closing_game || waiting_for_cleanup.is_some() {
                    Err("UPDATE_BUSY".into())
                } else if busy.is_some() {
                    Err("UPDATE_GAME_LAUNCHING".into())
                } else {
                    let force = args[0]["force"] == Value::Bool(true);
                    let previous = force_targets.take();
                    let targets = if force {
                        previous.ok_or_else(|| "UPDATE_CLOSE_EXPIRED".into())
                    } else {
                        backend.installed_game_path()
                            .and_then(|game| match game {
                                Some(game) => game_profile::update_processes(&game, true),
                                None => Ok(Vec::new()),
                            })
                            .map_err(|_| "UPDATE_GAME_UNVERIFIED".to_string())
                    };
                    match targets {
                        Err(error) => Err(error),
                        Ok(processes) => {
                            closing_game = true;
                            let reply = tx.clone();
                            let timeout = Duration::from_secs(if force { 5 } else { 8 });
                            thread::spawn(move || {
                                let result = game_profile::close(processes, force, timeout);
                                let _ = reply.send(Work::UpdateGameClosed(id, force, result));
                            });
                            continue;
                        }
                    }
                }
            }
            "startGmod" if update_started || closing_game || waiting_for_cleanup.is_some() => Err("UPDATE_BUSY".into()),
            "startGmod" if busy.is_some() => Err("Запуск игры уже выполняется.".into()),
            "startGmod" if managed_game.is_some() => Err("GMOD_ALREADY_RUNNING".into()),
            "startGmod" => match backend.steam_paths() {
                Err(e) => Err(e),
                Ok((steam, game)) => {
                    force_targets = None;
                    backend.set_launch_state(Some(launch_progress(json!({"phase":"checkingSteam"}))));
                    let cancel = Arc::new(AtomicBool::new(false));
                    busy = Some(cancel.clone());
                    let p = proxy.clone();
                    let stopping = quit.clone();
                    let minimize = backend
                        .invoke("store", &json!(["get", "minimizeOnJoin"]))?
                        .and_then(|v| v.as_bool())
                        .unwrap_or(true);
                    let restore = backend
                        .invoke("store", &json!(["get", "returnToHub"]))?
                        .and_then(|v| v.as_bool())
                        .unwrap_or(true);
                    let skip_loading_screen = backend.invoke("store", &json!(["get", "skipLoadingScreen"]))?
                        == Some(json!(true));
                    let animated_background = backend.invoke("store", &json!(["get", "animatedBackground"]))?
                        .and_then(|value| value.as_bool());
                    let filter = backend.invoke("store", &json!(["get", "workshopFilter"]))? != Some(json!(false));
                    let panopticon_enabled = backend.invoke("store", &json!(["get", "workshopPanopticon"]))? != Some(json!(false));
                    let setup = backend.invoke("store", &json!(["get", "workshopOnboarding"]))?;
                    let workshop_pending = setup.as_ref().and_then(Value::as_str) == Some("pending");
                    let prepare_panopticon = panopticon_enabled && setup.as_ref().and_then(Value::as_str) == Some("prepare");
                    let launch_mode = launch_mode_path().ok().as_deref().map(read_launch_mode).unwrap_or_default();
                    let display_mode = display_mode_path().ok().as_deref().map(read_display_mode).unwrap_or_default();
                    thread::spawn(move || {
                        let result = (|| {
                            if stopping.load(Ordering::Acquire) {
                                return Err("LAUNCH_CANCELLED".into());
                            }
                            ensure_steam(&steam, launch_mode, &cancel)?;
                            let preview_after_update = panopticon_enabled && workshop_pending
                                && hub_backend::steam::inspect_source(&steam, &game).is_err();
                            let req = prepare_installation(&steam, &game, &cancel, &p)?;
                            if preview_after_update { return Err("WORKSHOP_PREVIEW_READY".into()); }
                            game_profile::check_running_at(&req.game_root)?;
                            versions::before_play(&req,&cancel,|event| {
                                send_ui(&p,Ui::Progress(json!({"phase":"preparingVersion","version":event})));
                            })?;
                            send_ui(&p, Ui::Progress(json!({"phase":"checkingContent"})));
                            let plan = preload_content(&req, prepare_panopticon, filter, &cancel, &p)?;
                            if prepare_panopticon { send_ui(&p, Ui::WorkshopPrepared); }
                            if !plan.unavailable.is_empty() {
                                send_ui(&p, Ui::Push(json!({"kind":"event","channel":"notify","args":["error",{"content":
                                    format!("Steam Workshop не предоставил часть аддонов Panopticon Trial: {:?}.", plan.unavailable)}]})));
                            }
                            send_ui(&p, Ui::Progress(json!({"phase":"preparingFiles"})));
                            if stopping.load(Ordering::Acquire) {
                                return Err("LAUNCH_CANCELLED".into());
                            }
                            let proxy_status = p.clone();
                            let mut actual_mode = launch_mode;
                            let mut on_status = move |status: &str| {
                                match status {
                                    "startingGame" => actual_mode = game::LaunchMode::Direct,
                                    "startingSteam" => actual_mode = game::LaunchMode::Steam,
                                    _ => {}
                                }
                                if status == "launchTimeout" {
                                    send_ui(&proxy_status, Ui::Push(json!({"kind":"event","channel":"launchTimeout",
                                        "args":[{"message":actual_mode.timeout_message(),"mode":actual_mode}]})));
                                } else {
                                    send_ui(&proxy_status, Ui::Progress(json!({"phase": status})));
                                }
                            };
                            let options = game::LaunchOptions {
                                workshop: plan, skip_loading_screen, launch_mode, display_mode, animated_background,
                            };
                            game::start(&req, &cancel, options, &mut on_status)
                        })();
                        send_ui(&p, Ui::Game(id, result, minimize, restore));
                    });
                    continue;
                }
            },
            "cancelGmodLaunch" => {
                if let Some(c) = &busy {
                    c.store(true, Ordering::Release);
                }
                Ok(None)
            }
            "getGameExitError" if args.as_array().is_some_and(Vec::is_empty) =>
                Ok(last_exit_error.take().map(Value::String)),
            "getLaunchMode" if args.as_array().is_some_and(Vec::is_empty) =>
                launch_mode_path().map(|path| Some(json!(read_launch_mode(&path)))),
            "setLaunchMode" if args.as_array().is_some_and(|items| items.len() == 1) =>
                serde_json::from_value::<game::LaunchMode>(args[0].clone())
                    .map_err(|_| "Некорректный режим запуска.".to_string())
                    .and_then(|mode| launch_mode_path().and_then(|path| write_launch_mode(&path, mode)))
                    .map(|()| None),
            "getGameDisplayMode" if args.as_array().is_some_and(Vec::is_empty) =>
                display_mode_path().map(|path| Some(json!(read_display_mode(&path)))),
            "setGameDisplayMode" if args.as_array().is_some_and(|items| items.len() == 1) =>
                serde_json::from_value::<game::DisplayMode>(args[0].clone())
                    .map_err(|_| "Некорректный режим экрана игры.".to_string())
                    .and_then(|mode| display_mode_path().and_then(|path| write_display_mode(&path, mode)))
                    .map(|()| None),
            "getGraffitiSettings" if args.as_array().is_some_and(Vec::is_empty) =>
                backend.installed_game_path().ok().flatten()
                    .ok_or_else(|| "GRAFFITI_GAME_MISSING".to_string())
                    .and_then(|game| game_settings::graffiti(&game))
                    .map(Some),
            // Запущенная игра сама владеет своим профилем, поэтому запись из лаунчера отклоняется.
            "setGraffitiSettings" if args.as_array().is_some_and(|items| items.len() == 1) => {
                if busy.is_some() || managed_game.is_some() {
                    Err("GRAFFITI_GAME_RUNNING".into())
                } else {
                    backend.installed_game_path().ok().flatten()
                        .ok_or_else(|| "GRAFFITI_GAME_MISSING".to_string())
                        .and_then(|game| {
                            game_profile::check_running_at(&game)
                                .map_err(|_| "GRAFFITI_GAME_RUNNING".to_string())?;
                            game_settings::set_graffiti(&game, &args[0])
                        })
                        .map(Some)
                }
            }
            "openBetaSettings" if args.as_array().is_some_and(Vec::is_empty) =>
                shell::open(OsStr::new("steam://gameproperties/4000/betas")).map(|()| None),
            "openHostFolder" if versions::managed_path().is_some() => {
                if let Some(path)=versions::managed_path() {
                    send_ui(&proxy, Ui::Act(Some(id), Action::OpenPath{path}));
                    continue;
                }
                Err("HOST_FOLDER_MISSING".into())
            }
            "createShortcut" | "openHostFolder" | "openLogsFolder" | "handleProtocol" => {
                match backend.action_for_invoke(channel, args) {
                    Ok(a) => {
                        send_ui(&proxy, Ui::Act(Some(id), a));
                        continue;
                    }
                    Err(e) => Err(e),
                }
            }
            "openDialog" => {
                send_ui(
                    &proxy,
                    Ui::Pick(
                        id,
                        args.get(0)
                            .and_then(|o| o["defaultPath"].as_str())
                            .map(PathBuf::from),
                    ),
                );
                continue;
            }
            _ => backend.invoke(channel, args),
        };
        send_ui(&proxy, Ui::Push(answer(id, result)));
    }
    if let Some(c) = busy {
        c.store(true, Ordering::Release);
    }
    Ok(())
}

fn window_action(
    action: Action,
    win: &Window,
    control: &mut ControlFlow,
    resize: &mut Option<window_state::Resize>,
) -> Answer {
    match action {
        Action::Window {
            command: WindowCommand::Close,
        } => {
            *control = ControlFlow::Exit;
        }
        Action::Window {
            command: WindowCommand::Drag,
        } => {
            win.drag_window().map_err(|err| err.to_string())?;
        }
        Action::Window {
            command: WindowCommand::Minimize,
        } => {
            win.set_minimized(true);
        }
        Action::Window {
            command: WindowCommand::Show,
        } => {
            win.set_visible(true);
            win.set_minimized(false);
            win.set_focus();
        }
        Action::Window {
            command: WindowCommand::ToggleFullscreen,
        } => {
            *resize = None;
            toggle_fullscreen(win);
        }
        Action::Window {
            command: WindowCommand::ExitFullscreen,
        } => {
            if win.fullscreen().is_some() {
                win.set_fullscreen(None);
            }
        }
        Action::Window {
            command: WindowCommand::BeginResize(edge),
        } => {
            *resize = window_state::Resize::begin(win, edge);
        }
        Action::Window {
            command: WindowCommand::ResizeBy(x, y),
        } => {
            if let Some(resize) = resize {
                resize.apply(win, x, y)?;
            }
        }
        Action::Window { command: WindowCommand::EndResize } => *resize = None,
        Action::OpenExternal { url } => shell::open(OsStr::new(&url))?,
        Action::OpenPath { path } => {
            shell::open(path.as_os_str())?;
            return Ok(Some(json!(path)));
        }
        Action::CreateShortcut { .. } => {
            let exe = std::env::current_exe().map_err(|err| err.to_string())?;
            shortcut::create(&exe, &exe.with_file_name("PanopticonHubCore.exe"))
                .map_err(|error| match error.kind() {
                    std::io::ErrorKind::AlreadyExists => format!("SHORTCUT_OTHER_INSTALLATION: {error}"),
                    _ => error.to_string(),
                })?;
        }
    }
    Ok(None)
}

/// F11 переключает полноэкранный режим самого Hub без смены режима игры.
fn toggle_fullscreen(win: &Window) {
    if win.fullscreen().is_some() {
        win.set_fullscreen(None);
    } else {
        win.set_fullscreen(Some(Fullscreen::Borderless(None)));
    }
}

fn window_mode(win: &Window) -> (bool, bool) {
    (win.fullscreen().is_some(), win.is_maximized())
}

/// Нормальный размер окна запоминается только вне полноэкранного и развёрнутого состояния.
fn remember_geometry(win: &Window, saved: &mut Option<window_state::Geometry>) {
    if win.fullscreen().is_some() || win.is_maximized() || win.is_minimized() || !win.is_visible() {
        return;
    }
    let scale = win.scale_factor();
    let size = win.inner_size().to_logical::<f64>(scale);
    if size.width < 1.0 || size.height < 1.0 {
        return;
    }
    let position = win
        .outer_position()
        .ok()
        .map(|position| position.to_logical::<f64>(scale));
    let geometry = window_state::Geometry {
        width: size.width,
        height: size.height,
        x: position.map(|point| point.x),
        y: position.map(|point| point.y),
        fullscreen: false,
    };
    if *saved == Some(geometry) {
        return;
    }
    *saved = Some(geometry);
    if let Ok(path) = window_state::path() {
        let _ = window_state::write(&path, geometry);
    }
}

fn open_web(win: &Window, proxy: &EventLoopProxy<Ui>) -> Result<WebView, String> {
    let p = proxy.clone();
    let q = proxy.clone();
    let z = proxy.clone();
    let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("Отсутствует LOCALAPPDATA")?)
        .join("PanopticonHub/WebView2");
    let mut context = WebContext::new(Some(dir));
    let (fullscreen, maximized) = window_mode(win);
    let web = WebViewBuilder::new_with_web_context(&mut context)
        .with_https_scheme(true)
        .with_background_color((11, 10, 9, 255))
        .with_autoplay(true)
        .with_initialization_script(format!("window.__ptInitialWindowMode = [{fullscreen}, {maximized}];"))
        .with_custom_protocol("panopticon".into(), |_, req| assets::serve(req))
        .with_ipc_handler(move |request| {
            if request.body().len() > 65536 || !addr(&request.uri().to_string()) {
                return;
            }
            if let Ok(v) = serde_json::from_str(request.body()) {
                send_ui(&p, Ui::Ipc(v));
            }
        })
        .with_navigation_handler(move |url| {
            if addr(&url) {
                return true;
            }
            if let Ok(url) = hub_backend::allowed_external(&url) {
                send_ui(&q, Ui::Act(None, Action::OpenExternal { url }));
            }
            false
        })
        .with_new_window_req_handler(move |url, _| {
            if let Ok(url) = hub_backend::allowed_external(&url) {
                send_ui(&z, Ui::Act(None, Action::OpenExternal { url }));
            }
            NewWindowResponse::Deny
        })
        .with_url("panopticon://localhost/index.html")
        .build(win)
        .map_err(|e| format!("Не удалось открыть интерфейс WebView2: {e}"))?;
    Ok(web)
}
fn run_window(
    show: bool,
    win: &Window,
    web: &mut Option<WebView>,
    proxy: &EventLoopProxy<Ui>,
    tx: &mpsc::Sender<Work>,
    tray: &TrayIcon,
) {
    if show {
        if web.is_none() {
            match open_web(win, proxy) {
                Ok(view) => *web = Some(view),
                Err(err) => {
                    std::thread::spawn(move || shell::error(&err));
                    return;
                }
            }
        }
        win.set_visible(true);
        win.set_minimized(false);
        win.set_focus();
        let _ = tray.set_visible(false);
    } else {
        if tray.set_visible(true).is_err() {
            win.set_minimized(true);
            return;
        }
        win.set_visible(false);
        if web.take().is_some() {
            let _ = tx.send(Work::DiscardDesignDraft);
        }
    }
}

fn sync_window_visibility(
    win: &Window,
    web: Option<&WebView>,
    previous: &mut Option<bool>,
    tx: &mpsc::Sender<Work>,
) {
    let visible = win.is_visible() && !win.is_minimized();
    if *previous == Some(visible) {
        return;
    }
    if let Some(view) = web {
        let controller = view.controller();
        let _ = unsafe { controller.SetIsVisible(visible) };
        if visible {
            let _ = unsafe { controller.NotifyParentWindowPositionChanged() };
            win.request_redraw();
        }
    }
    *previous = Some(visible);
    let _ = tx.send(Work::Visible(visible));
}
fn run() -> Result<(), String> {
    let _lock = match shell::Instance::acquire()? {
        Some(lock) => lock,
        None => {
            shell::activate();
            return Ok(());
        }
    };
    let _ = design::update_draft(Vec::new());
    assets::start();
    let profile = design::load().unwrap_or_default();
    let appearance = identity::Identity::from_profile(&profile);
    unsafe {
        let _ = windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID(windows::core::w!("org.panopticon.hub"));
    }
    let ev = EventLoopBuilder::<Ui>::with_user_event().build();
    let proxy = ev.create_proxy();
    // Рабочая область основного монитора в логических точках учитывает масштаб DPI.
    let monitor = ev
        .primary_monitor()
        .map(|m| m.size().to_logical::<f64>(m.scale_factor()))
        .unwrap_or(LogicalSize::new(window_state::DEFAULT_WIDTH, window_state::DEFAULT_HEIGHT));
    let geometry = window_state::path().ok().as_deref().and_then(window_state::read)
        .unwrap_or(window_state::Geometry {
            width: window_state::DEFAULT_WIDTH,
            height: window_state::DEFAULT_HEIGHT,
            ..window_state::Geometry::default()
        })
        .clamped(monitor.width, monitor.height);
    let mut builder = WindowBuilder::new()
        .with_title(&appearance.title)
        .with_window_classname(shell::WINDOW_CLASS)
        .with_inner_size(LogicalSize::new(geometry.width, geometry.height))
        .with_min_inner_size(LogicalSize::new(
            window_state::MIN_WIDTH.min(monitor.width),
            window_state::MIN_HEIGHT.min(monitor.height),
        ))
        .with_window_icon(appearance.window_icon())
        .with_taskbar_icon(appearance.window_icon())
        .with_decorations(false)
        .with_undecorated_shadow(false)
        // WebView обрабатывает края сам. Сохраняем прежнюю безрамочную форму Win32.
        .with_resizable(false);
    if let (Some(x), Some(y)) = (geometry.x, geometry.y) {
        builder = builder.with_position(LogicalPosition::new(x, y));
    }
    let win = builder.build(&ev).map_err(|e| e.to_string())?;
    let mut saved_geometry = Some(geometry);
    shell::round_window_corners(win.hwnd());
    if geometry.fullscreen {
        win.set_fullscreen(Some(Fullscreen::Borderless(None)));
    }
    let initial_size = win.outer_size();
    let initial_scale = win.scale_factor();
    shell::clip_window_corners(win.hwnd(), initial_size.width, initial_size.height, initial_scale, geometry.fullscreen);
    let mut corner_layout = Some((initial_size, initial_scale, geometry.fullscreen));
    let _ = appearance.update_taskbar(&win);
    let mut web = Some(open_web(&win, &proxy)?);
    let menu = Menu::new();
    let show = MenuItem::with_id("show", appearance.tray_label(), true, None);
    let exit = MenuItem::with_id("exit", "Выход", true, None);
    menu.append_items(&[&show, &exit])
        .map_err(|e| e.to_string())?;
    let tray = TrayIconBuilder::new()
        .with_tooltip(&appearance.title)
        .with_icon(appearance.tray_icon()?)
        .with_menu_on_left_click(false)
        .with_menu(Box::new(menu))
        .build()
        .map_err(|e| e.to_string())?;
    tray.set_visible(false).map_err(|e| e.to_string())?;
    let p = proxy.clone();
    MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
        send_ui(
            &p,
            if e.id.as_ref() == "exit" {
                Ui::Quit
            } else {
                Ui::Show
            },
        )
    }));
    let p = proxy.clone();
    TrayIconEvent::set_event_handler(Some(move |e| {
        if matches!(
            e,
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            }
        ) {
            send_ui(&p, Ui::Show)
        }
    }));
    let (tx, rx) = mpsc::channel();
    let quit = Arc::new(AtomicBool::new(false));
    let stop = quit.clone();
    let worker_proxy = proxy.clone();
    let worker_tx = tx.clone();
    thread::spawn(move || {
        if let Err(err) = actor(rx, worker_proxy.clone(), stop, worker_tx) {
            shell::error(&err);
            send_ui(&worker_proxy, Ui::Quit)
        }
    });
    let mut active_game: Option<bool> = None;
    let mut visible = None;
    let mut previous_window_mode = window_mode(&win);
    sync_window_visibility(&win, web.as_ref(), &mut visible, &tx);
    // Размер пишется на диск с паузой после последнего изменения, а не на каждый кадр.
    let mut geometry_changed: Option<Instant> = None;
    let mut resize = None;
    ev.run(move|event,_,control|{
        let _keep=(&tray,&_lock);
        *control = match geometry_changed.filter(|_| resize.is_none()) {
            Some(at) => ControlFlow::WaitUntil(at + Duration::from_millis(600)),
            None => ControlFlow::Wait,
        };
        match event{
            Event::WindowEvent{event:WindowEvent::Resized(_)|WindowEvent::Moved(_)|WindowEvent::ScaleFactorChanged{..},..}=>{
                let now = Instant::now();
                geometry_changed = Some(now);
                if resize.is_none() {
                    *control = ControlFlow::WaitUntil(now + Duration::from_millis(600));
                }
            }
            Event::UserEvent(Ui::Ipc(v))=>{let _=tx.send(Work::Ipc(v));}
            Event::UserEvent(Ui::Push(v))=>{if let Some(view)=&web {dispatch(view,&v)}}
            Event::UserEvent(Ui::Show)=>{run_window(true,&win,&mut web,&proxy,&tx,&tray);}
            Event::UserEvent(Ui::Quit)|Event::WindowEvent{event:WindowEvent::CloseRequested,..}=>*control=ControlFlow::Exit,
            Event::UserEvent(Ui::Pick(id,default))=>{
                let mut picker=rfd::FileDialog::new().set_title("Выберите каталог").set_parent(&win);
                if let Some(dir)=default.filter(|p|p.is_dir()){picker=picker.set_directory(dir);}
                let selection=picker.pick_folder();
                if let Some(view)=&web { dispatch(view,&answer(id,Ok(Some(json!({"canceled":selection.is_none(),"filePaths":selection.into_iter().collect::<Vec<_>>()}))))); }
            }
            Event::UserEvent(Ui::VersionArchive(id))=>{
                let selection=rfd::FileDialog::new().set_title("Архив с файлами Garry’s Mod")
                    .set_parent(&win).add_filter("ZIP",&["zip"]).pick_file();
                if let Some(view)=&web {dispatch(view,&answer(id,Ok(Some(json!(selection)))));}
            }
            Event::UserEvent(Ui::DesignPick(id, dialog)) => {
                let path = dialog.pick(&win);
                let _ = tx.send(Work::DesignFile(id, dialog, path));
            }
            Event::UserEvent(Ui::DesignSaved(id, profile)) => {
                identity::Identity::from_profile(&profile).apply(&win, &tray, &show);
                if let Some(view) = &web {
                    dispatch(view, &answer(id, Ok(Some(json!(profile)))));
                }
            }
            Event::UserEvent(Ui::Act(id,a))=>{
                if matches!(a, Action::Window { command: WindowCommand::ToggleFullscreen }) && win.fullscreen().is_none() {
                    remember_geometry(&win, &mut saved_geometry);
                }
                let was_resizing = resize.is_some();
                let r=window_action(a,&win,control,&mut resize);
                // Не переустанавливаем GDI-область и не запускаем лишнюю перерисовку на каждом шаге.
                if !was_resizing && resize.is_some() {
                    shell::clear_window_corners(win.hwnd());
                    corner_layout = None;
                } else if was_resizing && resize.is_none() {
                    if let Some(at) = geometry_changed {
                        *control = ControlFlow::WaitUntil(at + Duration::from_millis(600));
                    }
                }
                if let (Some(id),Some(view))=(id,&web){dispatch(view,&answer(id,r));}
            }
            Event::UserEvent(Ui::Progress(v))=>{let _=tx.send(Work::Progress(v));}
            Event::UserEvent(Ui::WorkshopPrepared)=>{let _=tx.send(Work::WorkshopPrepared);}
            Event::UserEvent(Ui::Game(id,result,minimize,restore))=>{
                let _ = tx.send(Work::LaunchFinished(id, result.as_ref().map(game::Game::id).map_err(Clone::clone)));
                if let Ok(mut child) = result {
                    if minimize && !restore { *control=ControlFlow::Exit; } else {
                        active_game=Some(restore);
                        let p=proxy.clone();
                        thread::spawn(move||{let result=child.wait();send_ui(&p,Ui::GameClosed(result));});
                        if minimize { run_window(false,&win,&mut web,&proxy,&tx,&tray); }
                    }
                }
            }
            Event::UserEvent(Ui::GameClosed(result))=>{
                let _=tx.send(Work::GameFinished(result));
                if active_game.take()==Some(true) {run_window(true,&win,&mut web,&proxy,&tx,&tray);}
            }
            Event::WindowEvent{event:WindowEvent::Focused(true),..} if web.is_none() && win.is_visible()=>{
                run_window(true,&win,&mut web,&proxy,&tx,&tray);
            }
            Event::MainEventsCleared=>{
                sync_window_visibility(&win,web.as_ref(),&mut visible,&tx);
                let mode = window_mode(&win);
                if resize.is_some() && (visible != Some(true) || mode.0 || mode.1) {
                    resize = None;
                    if let Some(at) = geometry_changed {
                        *control = ControlFlow::WaitUntil(at + Duration::from_millis(600));
                    }
                }
                if resize.is_none() && geometry_changed.is_some_and(|at| at.elapsed() >= Duration::from_millis(500)) {
                    geometry_changed = None;
                    remember_geometry(&win, &mut saved_geometry);
                }
                if previous_window_mode != mode {
                    previous_window_mode = mode;
                    if let Some(geometry) = &mut saved_geometry {
                        if geometry.fullscreen != mode.0 {
                            geometry.fullscreen = mode.0;
                            if let Ok(path) = window_state::path() {
                                let _ = window_state::write(&path, *geometry);
                            }
                        }
                    }
                    if let Some(view) = &web {
                        let (fullscreen, maximized) = mode;
                        let _ = view.evaluate_script(&format!(
                            "window.__ptInitialWindowMode = [{fullscreen}, {maximized}]; \
                             window.__ptSetWindowMode?.(...window.__ptInitialWindowMode);"
                        ));
                    }
                }
                if visible == Some(true) && resize.is_none() {
                    let size = win.outer_size();
                    let layout = (size, win.scale_factor(), mode.0 || mode.1);
                    if corner_layout != Some(layout) && size.width > 0 && size.height > 0 {
                        shell::clip_window_corners(win.hwnd(), size.width, size.height, layout.1, layout.2);
                        corner_layout = Some(layout);
                    }
                }
            }
            Event::LoopDestroyed => {
                if geometry_changed.take().is_some() { remember_geometry(&win,&mut saved_geometry); }
                identity::Identity::clear_taskbar(&win);
                quit.store(true, Ordering::Release);
                let _ = tx.send(Work::Ipc(json!({"kind":"invoke","channel":"cancelGmodLaunch","args":[],"id":1})));
            }
            _=>{}
        }
    });
}
fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let result = match args.as_slice() {
        [] => run(),
        [arg, region] if arg == "--public-catalog" => catalog::fetch(region),
        [arg] if arg == "--check-cache" => workshop::run(workshop::Operation::Verify),
        [arg, steam, root] if arg == "--game-version-worker" =>
            versions::worker(Path::new(steam), Path::new(root)),
        [arg, steam, root, packs, mode] if arg == "--content-worker"
            && matches!(packs.as_str(), "both" | "shinri") && matches!(mode.as_str(), "filtered" | "normal") =>
            workshop::run_at(workshop::Operation::Prepare { panopticon: packs == "both", filter: mode == "filtered" }, Path::new(steam), Path::new(root)),
        [arg, steam, root] if matches!(arg.as_str(), "--workshop-preview" | "--workshop-subscribe") => {
            let operation = if arg == "--workshop-preview" { workshop::Operation::Preview } else { workshop::Operation::Subscribe };
            workshop::run_at(operation, Path::new(steam), Path::new(root))
        }
        [arg, steam, root, ..] if arg == "--stock-game-worker"
            && (args.len() == 3 || (args.len() == 4 && args[3] == "stream")) => {
            if let Err(error) = game::run(Path::new(steam), Path::new(root), args.len() == 4) {
                use std::io::Write as _;
                let _ = writeln!(std::io::stdout().lock(), "ERR {}", error.replace(['\r', '\n'], " "));
                std::process::exit(1);
            }
            Ok(())
        }
        _ => Err("Неизвестные параметры Panopticon Hub".into()),
    };
    if let Err(e) = result {
        if args.is_empty() {
            shell::error(&e)
        } else if matches!(args[0].as_str(), "--game-version-worker" | "--content-worker" | "--workshop-preview" | "--workshop-subscribe") {
            use std::io::Write as _;
            let _ = writeln!(std::io::stdout().lock(), "ERR {}", json!(e));
        } else {
            eprintln!("{e}")
        }
        std::process::exit(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancelled_and_explicit_direct_launch_never_start_a_closed_steam_client() {
        let absent = tempfile::tempdir().unwrap();
        let cancel = AtomicBool::new(true);
        assert_eq!(ensure_steam(absent.path(), game::LaunchMode::Steam, &cancel).unwrap_err(), "LAUNCH_CANCELLED");
        cancel.store(false, Ordering::Release);
        let error = ensure_steam(absent.path(), game::LaunchMode::Direct, &cancel).unwrap_err();
        assert!(error.starts_with("STEAM_NOT_RUNNING"));
    }

    #[test]
    fn worker_error_only_uses_our_framed_messages() {
        let trace = "Setting breakpad minidump AppID = 4000\nSteamInternal_SetMinidumpSteamID: Caching Steam ID: 123 [API loaded no]\n";
        assert_eq!(content_error(trace), content_error(""));
        assert_eq!(content_error("ERR invalid json"), content_error(""));
        for error in ["STEAM_NOT_RUNNING: откройте Steam.", "LAUNCH_CANCELLED", "Ошибка\nподготовки"] {
            assert_eq!(content_error(&format!("{trace}ERR {}\r\n{trace}", json!(error))), error);
        }
    }

    #[test]
    fn launch_mode_uses_the_existing_json_format() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("launch-mode.json");
        assert_eq!(read_launch_mode(&path), game::LaunchMode::Steam);
        fs::write(&path, b"\"direct\"").unwrap();
        assert_eq!(read_launch_mode(&path), game::LaunchMode::Direct);
        write_launch_mode(&path, game::LaunchMode::Steam).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"\"steam\"");
        assert_eq!(read_launch_mode(&path), game::LaunchMode::Steam);
    }

    #[test]
    fn display_mode_defaults_to_the_game_profile() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("game-display-mode.json");
        assert_eq!(read_display_mode(&path), game::DisplayMode::Profile);
        write_display_mode(&path, game::DisplayMode::Fullscreen).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"\"fullscreen\"");
        assert_eq!(read_display_mode(&path), game::DisplayMode::Fullscreen);
        write_display_mode(&path, game::DisplayMode::Profile).unwrap();
        assert_eq!(read_display_mode(&path), game::DisplayMode::Profile);
    }

    #[test]
    fn initial_launch_phase_keeps_the_existing_progress_panel() {
        assert_eq!(
            launch_progress(json!({"phase":"checkingSteam"})),
            json!({"phase":"launching","detail":"checkingSteam"})
        );
    }
}
