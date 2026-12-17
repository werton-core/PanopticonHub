//! Команды передаются уже запущенному клиенту. Никаких логинов, cookies
//! или изменений appmanifest. Смотрим только новый ответ Steam на наш запрос.
use super::{
    inventory::{self, Item},
    Release,
};
use crate::{game::ordinary, game_profile};
use hub_backend::steam;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::{BufReader, Read, Seek, SeekFrom},
    os::windows::{
        fs::{MetadataExt, OpenOptionsExt},
        process::CommandExt,
    },
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};

const FILTER: &str = "+sDepotDownloadFileFilter";
// У клиента от декабря 2026 значение обрезается после 511 байт.
const MAX_FILTER: usize = 470;
const MAX_REPLY: u64 = 2 * 1024 * 1024;

pub(super) fn invoke(steam: &Path, args: &[&str]) -> Result<(), String> {
    if !game_profile::steam_running(steam)? {
        return Err("STEAM_NOT_RUNNING: откройте Steam и войдите в свой аккаунт.".into());
    }
    let mut child = Command::new(steam.join("steam.exe"))
        .args(args)
        .current_dir(steam)
        .creation_flags(0x08000000)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Не удалось передать запрос Steam. {e}"))?;
    let limit = Instant::now() + Duration::from_secs(8);
    loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            return if status.success() {
                Ok(())
            } else {
                Err("Steam не принял запрос.".into())
            };
        }
        if Instant::now() >= limit {
            return Err("Steam не ответил на запрос.".into());
        }
        thread::sleep(Duration::from_millis(40));
    }
}

struct Reply {
    file: File,
    bytes: Vec<u8>,
}
#[derive(Serialize, Deserialize, Clone, Copy)]
struct Pending {
    steam_pid: u32,
    offset: u64,
    created: u64,
}

impl Reply {
    fn new(steam: &Path) -> Result<Self, String> {
        let path = ordinary(steam, "logs/console_log.txt")?;
        let mut file = File::open(path)
            .map_err(|_| "Журнал Steam недоступен. Перезапустите Steam и повторите попытку.")?;
        file.seek(SeekFrom::End(0)).map_err(|e| e.to_string())?;
        Ok(Self {
            file,
            bytes: Vec::new(),
        })
    }

    fn pending(&mut self, steam: &Path) -> Result<Pending, String> {
        Ok(Pending {
            steam_pid: game_profile::steam_pid(steam)?.ok_or("Steam закрылся.")?,
            offset: self.file.stream_position().map_err(|e| e.to_string())?,
            created: self
                .file
                .metadata()
                .map_err(|e| e.to_string())?
                .creation_time(),
        })
    }

    fn poll(&mut self) -> Result<std::borrow::Cow<'_, str>, String> {
        let pos = self.file.stream_position().map_err(|e| e.to_string())?;
        let end = self.file.metadata().map_err(|e| e.to_string())?.len();
        if end < pos || (end - pos) + self.bytes.len() as u64 > MAX_REPLY {
            return Err("Журнал Steam изменился. Повторите проверку.".into());
        }
        (&mut self.file)
            .take(end - pos)
            .read_to_end(&mut self.bytes)
            .map_err(|e| e.to_string())?;
        // Иногда первая или последняя строка ещё не полностью записана.
        let last = self
            .bytes
            .iter()
            .rposition(|&b| b == b'\n')
            .map_or(0, |p| p + 1);
        Ok(String::from_utf8_lossy(&self.bytes[..last]))
    }
}

fn depot_info(text: &str) -> Option<Release> {
    let (_, info) = text.split_once("AppID : 4000,")?;
    let mut body = String::new();
    let mut depth = 0usize;
    for line in info.lines().skip_while(|line| line.trim() != "\"depots\"") {
        let line = line.trim();
        if line.starts_with('[') {
            continue;
        }
        body.push_str(line);
        body.push('\n');
        if line == "{" {
            depth += 1;
        }
        if line == "}" {
            depth = depth.checked_sub(1)?;
            if depth == 0 {
                break;
            }
        }
    }
    let info = steam::parse_vdf(&body).ok()?;
    let depots = &info["depots"];
    let gid = |key: &str| {
        depots[key]["manifests"]["public"]["gid"]
            .as_str()?
            .parse::<u64>()
            .ok()
    };
    let release = Release {
        build: depots["branches"]["public"]["buildid"]
            .as_str()?
            .parse()
            .ok()?,
        manifests: [gid("4001")?, gid("4002")?],
    };
    (release.build != 0 && !release.manifests.contains(&0)).then_some(release)
}

pub fn public_release(steam: &Path) -> Result<Release, String> {
    let mut log = Reply::new(steam)?;
    invoke(steam, &["+app_info_print", "4000"])?;
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(release) = depot_info(&log.poll()?) {
            return Ok(release);
        }
        if Instant::now() >= deadline {
            return Err("Steam не сообщил версию x64. Проверьте подключение или выберите общедоступную ветку в Steam.".into());
        }
        thread::sleep(Duration::from_millis(150));
    }
}

fn read_filter(text: &str) -> Option<&str> {
    text.lines().rev().find_map(|line| {
        let (_, value) = line.split_once("\"sDepotDownloadFileFilter\" = \"")?;
        value.trim_end().strip_suffix('"')
    })
}

fn filter_value(steam: &Path, set: Option<&str>) -> Result<String, String> {
    let mut reply = Reply::new(steam)?;
    if let Some(value) = set {
        invoke(steam, &[FILTER, value])?;
    } else {
        invoke(steam, &[FILTER])?;
    }
    let start = Instant::now();
    loop {
        if let Some(value) = read_filter(&reply.poll()?) {
            return Ok(value.to_owned());
        }
        if start.elapsed() > Duration::from_secs(5) {
            return Err("Steam не подтвердил выборочную загрузку. Попробуйте импортировать папку или архив.".into());
        }
        thread::sleep(Duration::from_millis(100));
    }
}

struct Filter<'a> {
    steam: &'a Path,
    value: String,
    active: bool,
}

impl Filter<'_> {
    fn clear(&mut self) -> Result<(), String> {
        if self.active {
            let current = filter_value(self.steam, None)?;
            if !current.is_empty() && current != self.value {
                self.active = false;
                return Err(
                    "Другая загрузка изменила фильтр Steam. Дождитесь её завершения.".into(),
                );
            }
            if !current.is_empty() && !filter_value(self.steam, Some(""))?.is_empty() {
                return Err(
                    "Steam не подтвердил сброс фильтра загрузки. Перезапустите Steam.".into(),
                );
            }
            self.active = false;
        }
        Ok(())
    }
}
impl Drop for Filter<'_> {
    fn drop(&mut self) {
        let _ = self.clear();
    }
}

pub fn content_path(steam: &Path, depot: u32) -> Result<PathBuf, String> {
    ordinary(steam, &format!("steamapps/content/app_4000/depot_{depot}"))
}

fn filter_name(name: &str) -> Result<String, String> {
    if !inventory::safe_name(name) {
        return Err("Недопустимый путь в манифесте Steam.".into());
    }
    Ok(name.replace('/', "\\"))
}

pub fn batches<'a>(items: &[&'a Item]) -> Result<Vec<Vec<&'a Item>>, String> {
    let mut groups = Vec::new();
    let mut group = Vec::new();
    let mut count = 0;
    for &item in items {
        let size = filter_name(&item.path)?.len() + 1;
        if count + size > MAX_FILTER {
            groups.push(std::mem::take(&mut group));
            count = 0;
        }
        group.push(item);
        count += size;
    }
    if !group.is_empty() {
        groups.push(group);
    }
    Ok(groups)
}

fn completed(text: &str, depot: u32, manifest: u64) -> bool {
    text.lines().any(|line| {
        line.contains("Depot download complete")
            && line.contains(&format!("\\depot_{depot}\""))
            && line.contains(&format!("manifest {manifest})"))
    })
}

// Незавершённая команда может продолжать запись и после закрытия Hub.
// Список хранит только имена депо, без личных путей или данных Steam.
#[derive(Serialize, Deserialize)]
struct Batch {
    depot: u32,
    manifest: u64,
    names: Vec<String>,
    pending: Option<Pending>,
}

fn journal(steam: &Path) -> Result<PathBuf, String> {
    ordinary(
        steam,
        "steamapps/content/app_4000/.panopticon-download.json",
    )
}

impl Batch {
    fn filter(&self) -> Result<String, String> {
        let filter = self
            .names
            .iter()
            .map(|name| filter_name(name))
            .collect::<Result<Vec<_>, _>>()?
            .join(";");
        if !inventory::DEPOTS.contains(&self.depot)
            || self.manifest == 0
            || filter.is_empty()
            || filter.len() > MAX_FILTER
        {
            return Err("Некорректный запрос файлов Garry’s Mod.".into());
        }
        Ok(filter)
    }

    fn paths(&self, steam: &Path) -> Result<Vec<(PathBuf, PathBuf)>, String> {
        let root = content_path(steam, self.depot)?;
        self.names
            .iter()
            .map(|name| {
                Ok((
                    ordinary(&root, name)?,
                    ordinary(&root, &format!("{name}.pthub-before"))?,
                ))
            })
            .collect()
    }

    fn protect(&self, steam: &Path) -> Result<(), String> {
        let paths = self.paths(steam)?;
        for (file, backup) in &paths {
            if backup.try_exists().map_err(|e| e.to_string())? {
                return Err(format!(
                    "Сохраните резервную копию {} в другой папке перед продолжением.",
                    backup.display()
                ));
            }
            if file.try_exists().map_err(|e| e.to_string())? && !file.is_file() {
                return Err(format!("Путь {} занят папкой.", file.display()));
            }
        }
        crate::write_json(&journal(steam)?, self)?;
        for (file, backup) in paths {
            if file.try_exists().map_err(|e| e.to_string())? {
                super::move_new(&file, &backup)
                    .map_err(|e| format!("Не удалось сохранить {}. {e}", file.display()))?;
            }
        }
        Ok(())
    }

    fn finished(&self, steam: &Path) -> Result<bool, String> {
        let Some(pending) = self.pending else {
            return Ok(true);
        };
        if game_profile::steam_pid(steam)? != Some(pending.steam_pid) {
            return Ok(true);
        }
        let mut reply = Reply::new(steam)?;
        let info = reply.file.metadata().map_err(|e| e.to_string())?;
        if info.creation_time() != pending.created || info.len() < pending.offset {
            return Ok(false);
        }
        reply
            .file
            .seek(SeekFrom::Start(pending.offset))
            .map_err(|e| e.to_string())?;
        let text = reply.poll()?;
        Ok(completed(&text, self.depot, self.manifest))
    }

    fn restore(&self, steam: &Path) -> Result<(), String> {
        // После сбоя никогда не удаляем файлы с неподтверждённым содержимым.
        for (file, backup) in self.paths(steam)? {
            if !backup.try_exists().map_err(|e| e.to_string())? {
                continue;
            }
            if !backup.is_file() {
                return Err("Некорректная резервная копия депо.".into());
            }
            if file.try_exists().map_err(|e| e.to_string())? {
                if !file.is_file() {
                    return Err(format!("Файл сохранён в {}.", backup.display()));
                }
                let part = tempfile::Builder::new()
                    .prefix("pthub-")
                    .suffix(".part")
                    .tempfile_in(file.parent().unwrap())
                    .map_err(|e| e.to_string())?;
                let path = part.into_temp_path().keep().map_err(|e| e.to_string())?;
                fs::rename(&file, &path).map_err(|e| e.to_string())?;
            }
            super::move_new(&backup, &file)
                .map_err(|e| format!("Исходный файл сохранён в {}. {e}", backup.display()))?;
        }
        fs::remove_file(journal(steam)?).map_err(|e| e.to_string())
    }

    fn request(
        &mut self,
        steam: &Path,
        filter: &str,
        progress: &mut impl FnMut(),
    ) -> Result<(), String> {
        let mut guard = Filter {
            steam,
            value: filter.to_owned(),
            active: true,
        };
        let printed = filter_value(steam, Some(filter))?;
        if printed != filter {
            if filter.starts_with(&printed) {
                guard.value = printed;
                guard.clear()?;
            }
            return Err("Steam не подтвердил точный список файлов. Выберите папку или ZIP.".into());
        }
        let mut log = Reply::new(steam)?;
        let depot = self.depot;
        self.pending = Some(log.pending(steam)?);
        crate::write_json(&journal(steam)?, self)?;
        invoke(
            steam,
            &[
                "+download_depot",
                "4000",
                &depot.to_string(),
                &self.manifest.to_string(),
            ],
        )?;
        let started = Instant::now();
        let begin = format!("Downloading depot {depot} (");
        let mut last_check = started;
        let mut clear_error = None;
        let mut failure = None;
        loop {
            let text = log.poll()?;
            // Сбрасываем только свой фильтр после построения плана Steam.
            // Даже при ошибке сброса ждём окончания записи в депо.
            if guard.active && clear_error.is_none() && text.contains(&begin) {
                clear_error = guard.clear().err();
            }
            if completed(&text, depot, self.manifest) {
                self.pending = None;
                guard.clear()?;
                if let Some(error) = clear_error {
                    return Err(error);
                }
                return Ok(());
            }
            if let Some(error) = text
                .lines()
                .find(|line| line.contains("Depot download failed"))
            {
                let since = failure.get_or_insert_with(Instant::now);
                // Строка ошибки не содержит ID. Она не доказывает, что
                // запись завершилась и можно вернуть старые файлы на место.
                if since.elapsed() >= Duration::from_secs(3) {
                    let hint = if error.contains("File locked") {
                        "Файл занят другой загрузкой."
                    } else if error.contains("No subscription") {
                        "Проверьте лицензию Garry’s Mod."
                    } else if error.contains("disk space") {
                        "Проверьте свободное место на диске Steam."
                    } else {
                        "Проверьте подключение и доступ к версии."
                    };
                    return Err(format!("Steam не подтвердил загрузку депо {depot}. {hint}"));
                }
            }
            if started.elapsed()
                > Duration::from_secs(if text.contains(&begin) { 3600 } else { 90 })
            {
                return Err(format!("Steam не подтвердил загрузку депо {depot}."));
            }
            if last_check.elapsed() > Duration::from_secs(2) {
                if !game_profile::steam_running(steam)? {
                    return Err("Steam закрылся во время загрузки.".into());
                }
                last_check = Instant::now();
                progress();
            }
            thread::sleep(Duration::from_millis(180));
        }
    }
}

fn recover_locked(steam: &Path) -> Result<(), String> {
    let path = journal(steam)?;
    if !path.try_exists().map_err(|e| e.to_string())? {
        return Ok(());
    }
    let file = File::open(&path).map_err(|e| e.to_string())?;
    let batch: Batch = serde_json::from_reader(BufReader::new(file.take(8192)))
        .map_err(|_| format!("Не удалось прочитать запись загрузки {}.", path.display()))?;
    let value = batch.filter()?;
    if !batch.finished(steam)? {
        return Err(format!("Дождитесь загрузки депо {} или перезапустите Steam, затем повторите проверку. Резервные копии сохранены.",batch.depot));
    }
    if game_profile::steam_running(steam)? && filter_value(steam, None)? == value {
        Filter {
            steam,
            value,
            active: true,
        }
        .clear()?;
    }
    batch.restore(steam)
}

pub fn recover(steam: &Path) -> Result<(), String> {
    if journal(steam)?.try_exists().map_err(|e| e.to_string())? {
        let _lock = lock(steam)?;
        recover_locked(steam)?;
    }
    Ok(())
}

pub fn lock(steam: &Path) -> Result<File, String> {
    let path = ordinary(
        steam,
        "steamapps/content/app_4000/.panopticon-download.lock",
    )?;
    fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    OpenOptions::new()
        .read(true)
        .write(true)
        .share_mode(0)
        .create(true)
        .truncate(false)
        .custom_flags(0x04000000)
        .open(path)
        .map_err(|e| {
            format!("Загрузка Garry’s Mod уже выполняется или папка Steam недоступна. {e}")
        })
}

pub fn download(
    steam: &Path,
    depot: u32,
    manifest: u64,
    names: &[&str],
    cancel: &AtomicBool,
    mut progress: impl FnMut(),
    mut consume: impl FnMut(&Path) -> Result<(), String>,
) -> Result<(), String> {
    let mut batch = Batch {
        depot,
        manifest,
        names: names.iter().map(|name| name.to_string()).collect(),
        pending: None,
    };
    let filter = batch.filter()?;
    let dir = content_path(steam, depot)?;
    recover_locked(steam)?;
    if cancel.load(Ordering::Acquire) {
        return Err("LAUNCH_CANCELLED".into());
    }
    if !filter_value(steam, None)?.is_empty() {
        return Err(
            "В Steam уже задан фильтр загрузки. Дождитесь окончания другой загрузки депо.".into(),
        );
    }
    if cancel.load(Ordering::Acquire) {
        return Err("LAUNCH_CANCELLED".into());
    }
    if let Err(error) = batch.protect(steam) {
        recover_locked(steam)?;
        return Err(error);
    }
    let result = batch.request(steam, &filter, &mut progress);
    if let Err(error) = result {
        if let Err(pending) = recover_locked(steam) {
            return Err(format!("{error} {pending}"));
        }
        return Err(format!(
            "{error} Повторите попытку или выберите папку с игрой, депо либо ZIP."
        ));
    }
    let result = consume(&dir).and_then(|_| {
        for (file, _) in batch.paths(steam)? {
            if file.is_file() {
                fs::remove_file(file)
                    .map_err(|e| format!("Не удалось убрать временный файл. {e}"))?;
            }
        }
        Ok(())
    });
    batch.restore(steam)?;
    if cancel.load(Ordering::Acquire) {
        return Err("LAUNCH_CANCELLED".into());
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_filters_stay_within_client_limit() {
        let all = inventory::pinned().unwrap();
        let refs = all.iter().collect::<Vec<_>>();
        let mut count = 0;
        for batch in batches(&refs).unwrap() {
            let text = batch
                .iter()
                .map(|i| filter_name(&i.path).unwrap())
                .collect::<Vec<_>>()
                .join(";");
            assert!(text.len() < MAX_FILTER && !text.contains('/'));
            count += batch.len();
        }
        assert_eq!(count, refs.len());
        assert!(filter_name("bin/q;+quit").is_err());
    }
    #[test]
    fn filter_confirmation_requires_the_full_value() {
        let value = r#"bin\win64\engine.dll;garrysmod\bin\win64\client.dll"#;
        let text = format!("[date] \"sDepotDownloadFileFilter\" = \"{value}\"\r\n");
        assert_eq!(read_filter(&text), Some(value));
        assert_ne!(read_filter(&text), Some(&value[..20]));
        assert_eq!(
            read_filter(&(text + "[date] \"sDepotDownloadFileFilter\" = \"\"\n")),
            Some("")
        );
        assert_eq!(
            read_filter("ExecCommandLine: +sDepotDownloadFileFilter"),
            None
        );
    }
    #[test]
    fn unrelated_messages_are_not_success() {
        let message = r#"Depot download complete : "C:\steamapps\content\app_4000\depot_4002" (manifest 1751795309302689700)"#;
        assert!(completed(message, 4002, 1751795309302689700));
        assert!(!completed(message, 4001, 1751795309302689700));
        assert!(!completed(message, 4002, 1));
    }
    #[test]
    fn preserve_existing_file_on_interrupted_download() {
        let steam = tempfile::tempdir().unwrap();
        let dir = content_path(steam.path(), 4002).unwrap();
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("gmod.exe");
        fs::write(&path, b"old").unwrap();
        let foreign = dir.join("unrelated");
        fs::write(&foreign, b"preserve").unwrap();
        for _ in 0..2 {
            let batch = Batch {
                depot: 4002,
                manifest: 1,
                names: vec!["gmod.exe".into()],
                pending: None,
            };
            batch.protect(steam.path()).unwrap();
            fs::write(&path, b"partial").unwrap();
            assert!(journal(steam.path()).unwrap().is_file());
            recover(steam.path()).unwrap();
            assert!(!journal(steam.path()).unwrap().exists());
        }
        assert_eq!(
            fs::read_dir(&dir)
                .unwrap()
                .filter_map(Result::ok)
                .filter(|e| e.path().extension().is_some_and(|ext| ext == "part"))
                .count(),
            2
        );
        assert_eq!(fs::read(path).unwrap(), b"old");
        assert_eq!(fs::read(foreign).unwrap(), b"preserve");
    }
}
