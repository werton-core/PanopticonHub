//! Выбор клиента Garry’s Mod. Установка Steam остаётся источником лицензии,
//! Workshop и общих ресурсов. Сборка 10260 не зависит от активной бета-ветки.
mod chunks;
mod install;
mod inventory;
pub mod profile;
mod steam_download;

use crate::{game::ordinary, game_profile, install_receipt, workshop, write_json};
use hub_backend::{
    steam::{self, GameBranch},
    LaunchRequest,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs::{self, File, OpenOptions},
    io::{BufRead, BufReader, Read, Write},
    os::windows::fs::OpenOptionsExt,
    path::{Component, Path, PathBuf, Prefix},
    process::Stdio,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    thread,
    time::Duration,
};

const PINNED: Release = Release {
    build: 27_291_510,
    manifests: [3_884_116_665_413_479_924, 1_751_795_309_302_689_700],
};

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
struct Release {
    build: u64,
    manifests: [u64; 2],
}
impl Release {
    fn branch(self) -> GameBranch {
        if self == PINNED {
            GameBranch::X86_64
        } else {
            GameBranch::Public
        }
    }
    fn folder(self) -> String {
        if self == PINNED {
            "GMod-10260".to_string()
        } else {
            format!("GMod-x64-{}", self.build)
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Edition {
    Public,
    Pinned,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Choice {
    edition: Edition,
    auto_update: bool,
    storage: PathBuf,
    #[serde(default)]
    source: Option<PathBuf>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct Preferences {
    edition: Edition,
    public_auto: bool,
    storage: PathBuf,
    managed: Option<Release>,
    public_copy: Option<Release>,
    #[serde(default)]
    other_storage: Option<PathBuf>,
    installation: String,
    hub: String,
    steam_build: String,
}

impl Preferences {
    fn location(&self, edition: Edition) -> &Path {
        if self.edition == edition {
            &self.storage
        } else {
            self.other_storage.as_deref().unwrap_or(&self.storage)
        }
    }
}

fn local(name: &str) -> Result<PathBuf, String> {
    let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("Недоступна папка профиля.")?);
    ordinary(&dir, &format!("PanopticonHub/{name}"))
}

// Стандартная fs::rename на Windows может заменить существующий файл.
// Для резервных копий нужен атомарный отказ, если имя уже занято.
fn move_new(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    let wide = |p: &Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
    let (from, to) = (wide(from), wide(to));
    if unsafe { windows_sys::Win32::Storage::FileSystem::MoveFileW(from.as_ptr(), to.as_ptr()) }
        == 0
    {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

pub fn lock() -> Result<File, String> {
    let path = local("game-version.lock")?;
    fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    OpenOptions::new()
        .read(true)
        .write(true)
        .share_mode(0)
        .create(true)
        .truncate(false)
        .custom_flags(0x04000000)
        .open(&path)
        .map_err(|_| "Закройте Garry’s Mod или дождитесь завершения подготовки игры.".into())
}

fn preferences() -> Option<Preferences> {
    let file = File::open(local("game-version.json").ok()?).ok()?;
    serde_json::from_reader(BufReader::new(file.take(32 * 1024))).ok()
}

fn installation() -> String {
    install_receipt()
        .and_then(|v| v["installation_id"].as_str().map(str::to_owned))
        .unwrap_or_default()
}

fn library(game: &Path) -> Result<&Path, String> {
    game.parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .ok_or_else(|| "Не найдена библиотека Steam.".into())
}

fn directory(storage: &Path, release: Release) -> Result<PathBuf, String> {
    if !storage.is_absolute()
        || !matches!(storage.components().next(),Some(Component::Prefix(d)) if matches!(d.kind(),Prefix::Disk(_)))
        || storage
            .components()
            .any(|c| matches!(c, Component::ParentDir | Component::CurDir))
        || storage.as_os_str().len() > 110
    {
        return Err("Выберите короткий путь на локальном диске.".into());
    }
    ordinary(storage, &format!("PanopticonHub\\{}", release.folder()))
}

fn current(stock: &LaunchRequest) -> Result<Release, String> {
    Ok(Release {
        build: stock
            .build_id
            .parse()
            .map_err(|_| "Неизвестный номер сборки Steam.")?,
        manifests: steam::installed_manifests(&stock.game_root)?,
    })
}

fn needs_choice(prefs: &Preferences, installation: &str, steam_build: &str) -> bool {
    prefs.installation != installation
        || prefs.hub != env!("CARGO_PKG_VERSION")
        || prefs.steam_build != steam_build
}

pub fn storage_info(game: &Path, storage: &Path) -> Result<Value, String> {
    let dest = directory(storage, PINNED)?;
    if !storage.is_dir() {
        return Err("Выберите существующую папку для установки.".into());
    }
    let pinned = install::installed(&dest, PINNED);
    let estimate = if pinned {
        None
    } else {
        Some(install::estimate(&inventory::pinned()?, game, &dest, false))
    };
    Ok(
        json!({"storage":storage,"free":install::free_space(storage),"estimate":estimate,"pinnedInstalled":pinned}),
    )
}

pub fn status(steam_root: &Path, game: &Path) -> Result<Value, String> {
    let prefs = preferences();
    let stock = steam::inspect_source(steam_root, game)?;
    let storage = prefs
        .as_ref()
        .map(|p| p.storage.clone())
        .unwrap_or(library(game)?.to_owned());
    let active = prefs.as_ref().and_then(|p| p.managed);
    let managed = active.and_then(|r| directory(&storage, r).ok());
    let installed = active.is_none_or(|r| {
        managed
            .as_deref()
            .is_some_and(|dir| install::installed(dir, r))
    });
    let pending = !installed
        || prefs
            .as_ref()
            .is_none_or(|p| needs_choice(p, &installation(), &stock.build_id));
    let location = |edition| {
        let dir = prefs
            .as_ref()
            .map(|p| p.location(edition))
            .unwrap_or(&storage);
        storage_info(game, dir).unwrap_or_else(|_| json!({"storage":dir}))
    };
    let pinned = location(Edition::Pinned);
    let standard = if prefs.as_ref().is_some_and(|p| p.other_storage.is_some()) {
        location(Edition::Public)
    } else {
        pinned.clone()
    };
    let public = prefs.as_ref().is_some_and(|p| {
        p.public_copy.is_some_and(|r| {
            directory(p.location(Edition::Public), r).is_ok_and(|path| install::installed(&path, r))
        })
    });
    Ok(json!({
        "pending":pending,
        "edition":prefs.as_ref().map(|p|p.edition),
        "autoUpdate":prefs.as_ref().is_none_or(|p|p.edition==Edition::Public && p.public_auto),
        "publicAutoUpdate":prefs.as_ref().is_none_or(|p|p.public_auto),
        "storage":storage,
        "free":install::free_space(&storage),
        "locations":{"public":standard,"pinned":pinned},
        "steamPublic":stock.branch==GameBranch::Public,
        "steamBuild":stock.build_id,
        "version":active.map(|r|r.build.to_string()).unwrap_or(stock.build_id),
        "pinnedInstalled":pinned["pinnedInstalled"]==true,
        "publicInstalled":public,
        "managed":active.is_some(),
        "root":managed.as_deref().unwrap_or(game),
    }))
}

// Перечень путей процессов ограничен отмеченными сборками, без проверки
// всего дерева выбранного диска и без права закрыть произвольный процесс.
pub fn roots() -> Vec<PathBuf> {
    let Some(prefs) = preferences() else {
        return Vec::new();
    };
    [Some(PINNED), prefs.public_copy]
        .into_iter()
        .flatten()
        .filter_map(|release| {
            let edition = if release == PINNED {
                Edition::Pinned
            } else {
                Edition::Public
            };
            let root = directory(prefs.location(edition), release).ok()?;
            install::installed(&root, release).then_some(root)
        })
        .collect()
}

pub fn managed_path() -> Option<PathBuf> {
    let prefs = preferences()?;
    let release = prefs.managed?;
    let root = directory(&prefs.storage, release).ok()?;
    install::installed(&root, release).then_some(root)
}

pub fn resolve(stock: &LaunchRequest) -> Result<LaunchRequest, String> {
    let prefs = preferences().ok_or("Сначала выберите версию Garry’s Mod.")?;
    match prefs.managed {
        None if prefs.edition == Edition::Public
            && prefs.public_auto
            && stock.branch == GameBranch::Public =>
        {
            steam::inspect_launch(&stock.steam_root, &stock.game_root)
        }
        Some(release) if (prefs.edition == Edition::Pinned) == (release == PINNED) => {
            let dir = directory(&prefs.storage, release)?;
            install::ready(&dir, release)?;
            steam::validated_request(
                &stock.steam_root,
                &dir,
                release.branch(),
                &release.build.to_string(),
            )
        }
        _ => Err("Версия Steam изменилась. Выберите версию Garry’s Mod в меню запуска.".into()),
    }
}

fn prepare(
    stock: &LaunchRequest,
    choice: Option<Choice>,
    cancel: &AtomicBool,
    notify: &mut dyn FnMut(Value),
) -> Result<Value, String> {
    let _guard = lock()?;
    // Восстановление исходных файлов требует подтверждения от Steam.
    // Для чтения проверенных копий и загрузки по частям оно не нужно.
    let _ = steam_download::recover(&stock.steam_root);
    let previous = preferences();
    let install = installation();
    let explicit = choice.is_some();
    let choice = match choice {
        Some(choice) => choice,
        None => {
            let p = previous.as_ref().ok_or("Сначала выберите версию игры.")?;
            if needs_choice(p, &install, &stock.build_id) {
                return Err(
                    "Версия игры изменилась. Откройте меню запуска и подтвердите выбор.".into(),
                );
            }
            Choice {
                edition: p.edition,
                auto_update: p.public_auto,
                storage: p.storage.clone(),
                source: None,
            }
        }
    };
    let Choice {
        edition,
        auto_update,
        storage,
        source,
    } = choice;
    // У исправной 10260 доступ проверит следующий этап запуска (Workshop).
    // Здесь проверка нужна до установки, смены версии или первого ремонта.
    let authorize = || {
        workshop::run_cancellable(
            workshop::Operation::License,
            &stock.steam_root,
            &stock.game_root,
            cancel,
        )
    };
    let before_repair = if !explicit
        && edition == Edition::Pinned
        && previous.as_ref().and_then(|p| p.managed) == Some(PINNED)
    {
        Some(authorize)
    } else {
        authorize()?;
        None
    };
    let stock_only =
        edition == Edition::Public && auto_update && stock.branch == GameBranch::Public;
    let storage = if stock_only && (directory(&storage, PINNED).is_err() || !storage.is_dir()) {
        library(&stock.game_root)?.to_owned()
    } else {
        storage
    };
    let base = directory(&storage, PINNED)?;
    if !storage.is_dir() {
        return Err("Выберите существующую папку для установки.".into());
    }
    let lower = |p: &Path| p.to_string_lossy().replace('/', "\\").to_lowercase();
    if Path::new(&lower(&base)).starts_with(lower(&stock.game_root))
        || Path::new(&lower(&base)).starts_with(lower(&stock.steam_root.join("steamapps/content")))
    {
        return Err("Выберите папку за пределами игры и временных загрузок Steam.".into());
    }
    game_profile::check_running_at(&stock.game_root)?;
    let other = if edition == Edition::Pinned {
        Edition::Public
    } else {
        Edition::Pinned
    };
    let other_storage = previous
        .as_ref()
        .map(|p| p.location(other).to_owned())
        .filter(|path| *path != storage);
    let mut public_copy = previous
        .as_ref()
        .filter(|p| edition == Edition::Pinned || p.location(Edition::Public) == storage)
        .and_then(|p| p.public_copy)
        .filter(|r| *r != PINNED);
    let public_auto = if edition == Edition::Pinned {
        previous.as_ref().is_none_or(|p| p.public_auto)
    } else {
        auto_update
    };
    let managed = if edition == Edition::Pinned {
        Some(PINNED)
    } else if public_auto && stock.branch == GameBranch::Public {
        None
    } else if !public_auto
        && previous.as_ref().is_some_and(|p| {
            !p.public_auto || (p.edition == Edition::Public && p.managed.is_some())
        })
        && public_copy.is_some()
    {
        public_copy
    } else if stock.branch == GameBranch::Public {
        Some(current(stock)?)
    } else {
        notify(json!({"phase":"manifest"}));
        Some(steam_download::public_release(&stock.steam_root)?)
    };
    let mut summary = Value::Null;
    let mut superseded = None;
    if let Some(release) = managed {
        if edition == Edition::Public {
            if let Some(prior) = public_copy.filter(|r| r.build != release.build) {
                let path = directory(&storage, prior)?;
                if install::installed(&path, prior) {
                    crate::game::recover_managed(&path)?;
                    superseded = Some((prior, path));
                }
            }
            public_copy = Some(release);
        }
        let root = directory(&storage, release)?;
        if install::installed(&root, release) {
            game_profile::check_running_at(&root)?;
            crate::game::recover_managed(&root)?;
        }
        let full = explicit
            && (source.is_some()
                || previous.as_ref().is_some_and(|p| {
                    p.managed == Some(release)
                        && p.edition == edition
                        && p.storage == storage
                        && (edition == Edition::Pinned || p.public_auto == public_auto)
                }));
        summary = install::Installation {
            stock,
            root: &root,
            release,
            source: source.as_deref(),
            previous: superseded.as_ref().map(|(_, dir)| dir.as_path()),
            cancel,
            notify,
        }
        .run(full, before_repair)?;
    }
    if cancel.load(Ordering::Acquire) {
        return Err("LAUNCH_CANCELLED".into());
    }
    let latest = if managed.is_some() {
        steam::inspect_source(&stock.steam_root, &stock.game_root)?
    } else {
        steam::inspect_launch(&stock.steam_root, &stock.game_root)?
    };
    if latest.build_id != stock.build_id || latest.branch != stock.branch {
        return Err("Steam обновил игру во время установки. Повторите проверку.".into());
    }
    let prefs = Preferences {
        edition,
        public_auto,
        storage,
        managed,
        public_copy,
        other_storage,
        installation: install,
        hub: env!("CARGO_PKG_VERSION").into(),
        steam_build: stock.build_id.clone(),
    };
    write_json(&local("game-version.json")?, &prefs)?;
    if let Some((release, dir)) = superseded {
        install::retire(&dir, release);
    }
    let mut state = status(&stock.steam_root, &stock.game_root)?;
    state["summary"] = summary;
    Ok(state)
}

// Если окно Hub закроется во время загрузки, отдельный процесс закончит
// текущую серию, вернёт исходные файлы и фильтр Steam. Следующую не начнёт.
pub fn worker(steam_root: &Path, game: &Path) -> Result<(), String> {
    let mut reader = BufReader::new(std::io::stdin().take(32 * 1024));
    let mut line = String::new();
    reader.read_line(&mut line).map_err(|e| e.to_string())?;
    let choice: Option<Choice> =
        serde_json::from_str(&line).map_err(|_| "Не удалось прочитать параметры версии.")?;
    let cancel = Arc::new(AtomicBool::new(false));
    let signal = cancel.clone();
    thread::spawn(move || {
        let mut stop = String::new();
        let _ = reader.read_line(&mut stop);
        signal.store(true, Ordering::Release);
    });
    let stock = steam::inspect_source(steam_root, game)?;
    if !game_profile::steam_running(steam_root)? {
        return Err("STEAM_NOT_RUNNING: откройте Steam и войдите в свой аккаунт.".into());
    }
    let mut stdout = std::io::stdout().lock();
    let result = prepare(&stock, choice, &cancel, &mut |event| {
        let _ = writeln!(stdout, "STATUS {event}");
        let _ = stdout.flush();
    })?;
    writeln!(stdout, "OK {result}").map_err(|e| e.to_string())
}

pub fn configure(
    steam_root: &Path,
    game: &Path,
    choice: Option<Choice>,
    cancel: &AtomicBool,
    mut notify: impl FnMut(Value),
) -> Result<Value, String> {
    let mut child = crate::content_command("--game-version-worker", steam_root, game)?
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut input = child.stdin.take().ok_or("Не удалось начать установку.")?;
    writeln!(input, "{}", json!(choice)).map_err(|e| e.to_string())?;
    let out = child.stdout.take().ok_or("Нет ответа проверки версии.")?;
    let (send, recv) = mpsc::channel();
    let reader = thread::spawn(move || {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            if send.send(line).is_err() {
                break;
            }
        }
    });
    let mut result = None;
    let mut error = String::new();
    let mut stopped = false;
    loop {
        if cancel.load(Ordering::Acquire) && !stopped {
            let _ = writeln!(input, "CANCEL");
            stopped = true;
            notify(json!({"phase":"cancelling"}));
        }
        match recv.recv_timeout(Duration::from_millis(100)) {
            Ok(line) => {
                if let Some(raw) = line.strip_prefix("STATUS ") {
                    if !stopped {
                        if let Ok(value) = serde_json::from_str(raw) {
                            notify(value);
                        }
                    }
                } else if let Some(raw) = line.strip_prefix("OK ") {
                    result = serde_json::from_str(raw).ok();
                } else if line.starts_with("ERR ") {
                    error = line;
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
    }
    let _ = reader.join();
    if !child.wait().map_err(|e| e.to_string())?.success() {
        return Err(crate::content_error(&error));
    }
    result.ok_or_else(|| "Не удалось получить результат установки Garry’s Mod.".into())
}

pub fn before_play(
    stock: &LaunchRequest,
    cancel: &AtomicBool,
    notify: impl FnMut(Value),
) -> Result<LaunchRequest, String> {
    let p = preferences().ok_or("Сначала выберите версию Garry’s Mod.")?;
    if p.managed.is_some() || stock.branch != GameBranch::Public {
        configure(&stock.steam_root, &stock.game_root, None, cancel, notify)?;
    } else if needs_choice(&p, &installation(), &stock.build_id) {
        return Err("Подтвердите версию Garry’s Mod в меню запуска.".into());
    }
    resolve(stock)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn upgrade_game_update_and_reinstall_prompt_once() {
        let mut p = Preferences {
            edition: Edition::Pinned,
            public_auto: false,
            storage: "D:\\".into(),
            managed: Some(PINNED),
            public_copy: None,
            other_storage: None,
            installation: "test".into(),
            hub: env!("CARGO_PKG_VERSION").into(),
            steam_build: "12".into(),
        };
        assert!(!needs_choice(&p, "test", "12"));
        assert!(needs_choice(&p, "new", "12"));
        assert!(needs_choice(&p, "test", "13"));
        p.hub = "0.2.57".into();
        assert!(needs_choice(&p, "test", "12"));
    }
    #[test]
    fn reject_remote_relative_and_parent_locations() {
        for p in [
            r"relative",
            r"\\example\share",
            r"C:\a\..\steam",
            r"\\?\D:\Games",
        ] {
            assert!(directory(Path::new(p), PINNED).is_err());
        }
        assert_eq!(
            directory(Path::new(r"D:\Games"), PINNED).unwrap(),
            Path::new(r"D:\Games\PanopticonHub\GMod-10260")
        );
    }
}
