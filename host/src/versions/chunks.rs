//! Резервный путь для 10260. Клиент Steam получает блоки в steamapps/content
//! независимо от download_depot, его фильтра, журнала и файлов app_4000.
//! В Hub есть только размеры и идентификаторы блоков. Последнее слово всегда
//! за SHA-256 целого файла из gmod-10260.tsv.
use super::{
    install::{file_id, free_space, FileId},
    inventory::{self, Item},
    steam_download,
};
use crate::{game::ordinary, game_profile};
use hub_backend::LaunchRequest;
use sha1::{Digest, Sha1};
use std::{
    collections::{HashMap, HashSet},
    fs::{self, File, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
    os::windows::{
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
    },
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};
use tempfile::NamedTempFile;
use windows_sys::Win32::Storage::FileSystem::{
    FileDispositionInfo, SetFileInformationByHandle, DELETE, FILE_DISPOSITION_INFO,
    FILE_FLAG_OPEN_REPARSE_POINT, FILE_GENERIC_READ, FILE_SHARE_READ,
};

// В порядке TSV и смещения в файле. Запись = длина (u32 LE) + SHA-1 (20 байт).
const INDEX: &[u8] = include_bytes!("../../assets/gmod-10260.chunks");
const BATCH: usize = 12;
const BAD_INDEX: &str = "Повреждён список частей сборки 10260. Обновите Hub.";

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct Part {
    size: u32,
    hash: [u8; 20],
}

impl Part {
    fn id(self) -> String {
        self.hash.iter().map(|b| format!("{b:02x}")).collect()
    }

    fn read(self, mut reader: impl Read) -> Option<Vec<u8>> {
        let mut bytes = vec![0; self.size as usize];
        reader.read_exact(&mut bytes).ok()?;
        (Sha1::digest(&bytes)[..] == self.hash).then_some(bytes)
    }
}

fn index(mut raw: &[u8]) -> Result<HashMap<String, Vec<Part>>, String> {
    let mut result = HashMap::new();
    for file in inventory::pinned()? {
        let mut parts = Vec::new();
        let mut remaining = file.size;
        while remaining != 0 {
            let (record, rest) = raw.split_at_checked(24).ok_or(BAD_INDEX)?;
            let size = u32::from_le_bytes(record[..4].try_into().unwrap());
            if !(1..=1_048_576).contains(&size) {
                return Err(BAD_INDEX.into());
            }
            remaining = remaining.checked_sub(u64::from(size)).ok_or(BAD_INDEX)?;
            parts.push(Part {
                size,
                hash: record[4..].try_into().unwrap(),
            });
            raw = rest;
        }
        result.insert(file.path, parts);
    }
    if !raw.is_empty() {
        return Err(BAD_INDEX.into());
    }
    Ok(result)
}

type Local = HashMap<Part, (String, u64)>;

fn installed_parts(stock: &LaunchRequest, depot: u32) -> Local {
    let mut local = HashMap::new();
    let Ok(ids) = hub_backend::steam::installed_manifests(&stock.game_root) else {
        return local;
    };
    let Some((_, id)) = inventory::DEPOTS
        .into_iter()
        .zip(ids)
        .find(|(d, _)| *d == depot)
    else {
        return local;
    };
    let library = super::library(&stock.game_root).ok();
    for root in [Some(stock.steam_root.as_path()), library]
        .into_iter()
        .flatten()
    {
        let Ok(path) = ordinary(root, &format!("depotcache/{depot}_{id}.manifest")) else {
            continue;
        };
        let Some(files) = inventory::chunks(&path, depot, id) else {
            continue;
        };
        for (name, chunks) in files {
            for c in chunks {
                if let Ok(hash) = c.hash.try_into() {
                    local.insert(Part { hash, size: c.size }, (name.clone(), c.offset));
                }
            }
        }
        break;
    }
    local
}

fn read_local(root: &Path, part: Part, location: &(String, u64)) -> Option<Vec<u8>> {
    let mut file = File::open(ordinary(root, &location.0).ok()?).ok()?;
    file.seek(SeekFrom::Start(location.1)).ok()?;
    part.read(file)
}

fn check(cancel: &AtomicBool) -> Result<(), String> {
    if cancel.load(Ordering::Acquire) {
        return Err("LAUNCH_CANCELLED".into());
    }
    Ok(())
}

struct Request {
    part: Part,
    path: PathBuf,
    owned: Option<FileId>,
}

impl Request {
    fn new(steam: &Path, depot: u32, part: Part) -> Result<Self, String> {
        let path = ordinary(
            steam,
            &format!("steamapps/content/4000_{depot}_{}.chunk", part.id()),
        )?;
        Ok(Self {
            part,
            path,
            owned: None,
        })
    }

    fn read(&self) -> Option<Vec<u8>> {
        let file = OpenOptions::new()
            .read(true)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(&self.path)
            .ok()?;
        let meta = file.metadata().ok()?;
        if !meta.is_file()
            || meta.file_attributes() & 0x400 != 0
            || meta.len() != u64::from(self.part.size)
        {
            return None;
        }
        self.part.read(file)
    }

    fn reserve(&mut self) -> Result<bool, String> {
        // Steam заполняет существующий файл. Резервируем имя атомарно,
        // чтобы не перезаписать другую загрузку даже при гонке.
        match OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&self.path)
        {
            Ok(file) => {
                self.owned =
                    Some(file_id(&file).ok_or("Не удалось проверить временный файл Steam.")?);
                Ok(true)
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(self.owned.is_some()
                && self.owned == File::open(&self.path).ok().as_ref().and_then(file_id)),
            Err(e) => Err(format!("Не удалось создать временный файл Steam. {e}")),
        }
    }

    fn cleanup(&self, complete: bool) {
        let Some(id) = self.owned else { return };
        // Один и тот же дескриптор для проверки и удаления. Если Steam
        // заменил объект или файл ещё открыт для записи, оставляем его.
        let Ok(file) = OpenOptions::new()
            .access_mode(FILE_GENERIC_READ | DELETE)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .share_mode(FILE_SHARE_READ)
            .open(&self.path)
        else {
            return;
        };
        let Ok(meta) = file.metadata() else { return };
        if !meta.is_file() || meta.file_attributes() & 0x400 != 0 || file_id(&file) != Some(id) {
            return;
        }
        if meta.len() != 0
            && !(complete
                && meta.len() == u64::from(self.part.size)
                && self.part.read(&file).is_some())
        {
            return;
        }
        let delete = FILE_DISPOSITION_INFO { DeleteFile: 1 };
        unsafe {
            SetFileInformationByHandle(
                file.as_raw_handle(),
                FileDispositionInfo,
                std::ptr::from_ref(&delete).cast(),
                std::mem::size_of_val(&delete) as u32,
            );
        }
    }

    fn occupied(&self) -> String {
        format!("Steam не может заменить файл {}. Переместите его в другую папку и повторите проверку или выберите ZIP со сборкой 10260.", self.path.display())
    }
}

impl Drop for Request {
    fn drop(&mut self) {
        // При отмене/сбое сохраняем полученные части для следующей попытки.
        self.cleanup(false);
    }
}

type Ready = HashMap<Part, Request>;

fn request(
    tasks: &mut [Request],
    depot: u32,
    available: Option<u64>,
    invoke: &mut impl FnMut(&[&str]) -> Result<(), String>,
) -> Result<(), String> {
    let id = depot.to_string();
    let mut hashes = Vec::new();
    let mut size = 0;
    for task in tasks {
        if task.reserve()? {
            hashes.push(task.part.id());
            size += u64::from(task.part.size);
        }
    }
    if hashes.is_empty() {
        return Ok(());
    }
    if let Some(free) = available.filter(|n| *n < size) {
        return Err(format!(
            "Освободите ещё {} МБ на диске Steam для загрузки частей игры.",
            (size - free).div_ceil(1024 * 1024)
        ));
    }
    let args = hashes
        .iter()
        .flat_map(|hash| ["+download_chunk", "4000", id.as_str(), hash.as_str()])
        .collect::<Vec<_>>();
    invoke(&args)
}

fn collect(tasks: &mut Vec<Request>, ready: &mut Ready) -> u64 {
    let mut received = 0;
    for index in (0..tasks.len()).rev() {
        if tasks[index].read().is_some() {
            let item = tasks.swap_remove(index);
            if item.owned.is_some() {
                received += u64::from(item.part.size);
            }
            ready.insert(item.part, item);
        }
    }
    received
}

fn fetch(
    steam: &Path,
    depot: u32,
    parts: &[Part],
    ready: &mut Ready,
    cancel: &AtomicBool,
    progress: &mut impl FnMut(),
) -> Result<u64, String> {
    let mut todo = parts
        .iter()
        .map(|p| Request::new(steam, depot, *p))
        .collect::<Result<Vec<_>, _>>()?;
    let mut invoke = |args: &[&str]| steam_download::invoke(steam, args);
    collect(&mut todo, ready);
    let mut remote = 0;
    for timeout in [25, 60] {
        check(cancel)?;
        if todo.is_empty() {
            return Ok(remote);
        }
        request(&mut todo, depot, free_space(steam), &mut invoke)?;
        let mut last_data = Instant::now();
        let mut last_check = last_data;
        while last_data.elapsed() < Duration::from_secs(timeout) {
            check(cancel)?;
            let before = todo.len();
            remote += collect(&mut todo, ready);
            if before != todo.len() {
                if todo.is_empty() {
                    return Ok(remote);
                }
                last_data = Instant::now();
            }
            if last_check.elapsed() >= Duration::from_secs(2) {
                if !game_profile::steam_running(steam)? {
                    return Err("STEAM_NOT_RUNNING: откройте Steam и повторите проверку.".into());
                }
                if let Some(foreign) = todo.iter().find(|t| {
                    t.owned.is_none()
                        && OpenOptions::new()
                            .read(true)
                            .share_mode(FILE_SHARE_READ)
                            .open(&t.path)
                            .is_ok()
                }) {
                    return Err(foreign.occupied());
                }
                last_check = Instant::now();
                progress();
            }
            thread::sleep(Duration::from_millis(150));
        }
    }
    if let Some(foreign) = todo.iter().find(|t| t.owned.is_none()) {
        return Err(foreign.occupied());
    }
    Err(format!("Steam не выдал часть файлов {depot}. Проверьте подключение и нажмите «Повторить» или выберите папку или ZIP со сборкой 10260."))
}

fn assemble(
    target: &Path,
    item: &Item,
    parts: &[Part],
    mut read: impl FnMut(Part) -> Result<Vec<u8>, String>,
) -> Result<(), String> {
    let dir = target.parent().ok_or("Недопустимый путь файла игры.")?;
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut file = NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
    for &part in parts {
        file.write_all(&read(part)?).map_err(|e| e.to_string())?;
    }
    file.rewind().map_err(|e| e.to_string())?;
    if !item.verify(&mut file)? {
        return Err(format!(
            "Не удалось проверить {}. Повторите проверку или выберите ZIP со сборкой 10260.",
            item.path
        ));
    }
    file.persist(target)
        .map_err(|e| format!("Не удалось сохранить {}. {}", item.path, e.error))?;
    Ok(())
}

pub(super) fn repair(
    stock: &LaunchRequest,
    dest: &Path,
    depot: u32,
    items: &[&Item],
    cancel: &AtomicBool,
    mut progress: impl FnMut(u64),
) -> Result<u64, String> {
    if items.is_empty() {
        return Ok(0);
    }
    if !inventory::DEPOTS.contains(&depot) || items.iter().any(|i| i.depot != depot) {
        return Err(BAD_INDEX.into());
    }
    let index = index(INDEX)?;
    let local = installed_parts(stock, depot);
    let mut ready = Ready::new();
    let mut uses = HashMap::<Part, usize>::new();
    for item in items {
        for &part in index.get(&item.path).ok_or(BAD_INDEX)? {
            *uses.entry(part).or_default() += 1;
        }
    }
    let mut seen = HashSet::new();
    let mut pending = items
        .iter()
        .filter_map(|item| index.get(&item.path))
        .flatten()
        .copied()
        .filter(|p| !local.contains_key(p) && seen.insert(*p))
        .peekable();
    let mut done = 0;
    let mut remote = 0;
    let mut last = Instant::now();
    progress(done);
    for item in items {
        let target = ordinary(dest, &item.path)?;
        let parts = index.get(&item.path).ok_or(BAD_INDEX)?;
        assemble(&target, item, parts, |part| {
            check(cancel)?;
            let data = if let Some(bytes) = local
                .get(&part)
                .and_then(|loc| read_local(&stock.game_root, part, loc))
            {
                bytes
            } else {
                if !ready.contains_key(&part) {
                    // Если поменялся локальный файл, запрашиваем только его
                    // недостающую часть. План последующих запросов остаётся.
                    let batch = if pending.peek() == Some(&part) {
                        pending.by_ref().take(BATCH).collect::<Vec<_>>()
                    } else {
                        vec![part]
                    };
                    remote += fetch(
                        &stock.steam_root,
                        depot,
                        &batch,
                        &mut ready,
                        cancel,
                        &mut || progress(done),
                    )?;
                }
                let entry = ready.get(&part).ok_or(BAD_INDEX)?;
                entry.read().ok_or_else(|| entry.occupied())?
            };
            done += u64::from(part.size);
            if last.elapsed() > Duration::from_millis(150) {
                progress(done);
                last = Instant::now();
            }
            Ok(data)
        })?;
        // Освобождаем часть после сохранения последнего использующего её
        // файла. Повторяющиеся блоки запрашиваются у Steam один раз.
        for part in parts {
            let count = uses.get_mut(part).ok_or(BAD_INDEX)?;
            *count -= 1;
            if *count == 0 {
                if let Some(mut entry) = ready.remove(part) {
                    entry.cleanup(true);
                    entry.owned = None;
                }
            }
        }
    }
    progress(done);
    Ok(remote)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::Sha256;

    fn sample(bytes: &[u8]) -> Part {
        Part {
            size: bytes.len() as u32,
            hash: Sha1::digest(bytes).into(),
        }
    }

    fn task(steam: &Path, bytes: &[u8]) -> Request {
        fs::create_dir_all(steam.join("steamapps/content")).unwrap();
        Request::new(steam, 4001, sample(bytes)).unwrap()
    }

    #[test]
    fn block_layout_covers_the_exact_release() {
        let map = index(INDEX).unwrap();
        assert_eq!(map.len(), 2854);
        assert_eq!(map.values().map(Vec::len).sum::<usize>(), 9805);
        assert_eq!(
            map["garrysmod/garrysmod.ver"][0].id(),
            "7d36f0b44e23d407ff8373c85cfad19a48cae07b"
        );
        assert_eq!(
            map["bin/garrysmod.fgd"][0].id(),
            "bddd6c78a9a573ac3d59742d88aac23ce46b7447"
        );
        assert!(index(&INDEX[..INDEX.len() - 1]).is_err());
        assert!(index(&[0; 24]).is_err());
    }

    #[test]
    #[ignore = "Requires both original Steam 10260 manifests in PANOPTICON_DEPOTCACHE"]
    fn check_index_against_local_manifests() {
        let cache = PathBuf::from(std::env::var_os("PANOPTICON_DEPOTCACHE").unwrap());
        let mut all = HashMap::new();
        for (depot, id) in inventory::DEPOTS
            .into_iter()
            .zip(super::super::PINNED.manifests)
        {
            let path = cache.join(format!("{depot}_{id}.manifest"));
            for (file, parts) in inventory::chunks(&path, depot, id).unwrap() {
                all.insert((depot, file.to_ascii_lowercase()), parts);
            }
        }
        let mut expected = Vec::new();
        for item in inventory::pinned().unwrap() {
            let parts = &all[&(item.depot, item.path.to_ascii_lowercase())];
            for part in parts {
                expected.extend_from_slice(&part.size.to_le_bytes());
                expected.extend_from_slice(&part.hash);
            }
        }
        assert_eq!(expected.len(), INDEX.len());
        assert!(expected == INDEX);
    }

    #[test]
    fn offset_reuse_requires_verified_bytes_and_safe_path() {
        let temp = tempfile::tempdir().unwrap();
        fs::write(temp.path().join("game.vpk"), b"abcdEFG").unwrap();
        assert_eq!(
            read_local(temp.path(), sample(b"EFG"), &("game.vpk".into(), 4)).unwrap(),
            b"EFG"
        );
        assert!(read_local(temp.path(), sample(b"EFG"), &("game.vpk".into(), 1)).is_none());
        assert!(read_local(temp.path(), sample(b"EFG"), &("../game.vpk".into(), 4)).is_none());
        assert!(read_local(temp.path(), sample(b"EFG"), &("game.vpk".into(), 7)).is_none());
    }

    #[test]
    fn retry_requests_only_missing_parts_and_reuses_partial_success() {
        let temp = tempfile::tempdir().unwrap();
        let mut list = vec![task(temp.path(), b"abc"), task(temp.path(), b"def")];
        let first = list[0].path.clone();
        let second = list[1].path.clone();
        let mut ready = Ready::new();
        let mut calls = Vec::new();
        let mut sender = |args: &[&str]| {
            calls.push(args.join(" "));
            Ok(())
        };
        request(&mut list, 4001, None, &mut sender).unwrap();
        fs::write(&first, b"abc").unwrap();
        assert_eq!(collect(&mut list, &mut ready), 3);
        assert_eq!(list.len(), 1);
        request(&mut list, 4001, None, &mut sender).unwrap();
        assert_eq!(
            calls[0],
            format!(
                "+download_chunk 4000 4001 {} +download_chunk 4000 4001 {}",
                sample(b"abc").id(),
                sample(b"def").id()
            )
        );
        assert_eq!(
            calls[1],
            format!("+download_chunk 4000 4001 {}", sample(b"def").id())
        );
        drop(list);
        drop(ready);
        assert!(!second.exists());
        assert_eq!(fs::read(&first).unwrap(), b"abc");
        let mut ready = Ready::new();
        let mut pending = vec![task(temp.path(), b"abc")];
        assert_eq!(collect(&mut pending, &mut ready), 0);
        assert!(pending.is_empty());
        assert_eq!(ready[&sample(b"abc")].read().unwrap(), b"abc");
    }

    #[test]
    fn preserve_foreign_and_replaced_files_even_when_contents_match() {
        let temp = tempfile::tempdir().unwrap();
        let mut other = task(temp.path(), b"xyz");
        fs::write(&other.path, b"bad").unwrap();
        assert!(!other.reserve().unwrap());
        assert!(other.read().is_none());
        other.cleanup(true);
        assert_eq!(fs::read(&other.path).unwrap(), b"bad");
        let mut owned = task(temp.path(), b"abc");
        assert!(owned.reserve().unwrap());
        fs::rename(&owned.path, temp.path().join("original")).unwrap();
        fs::write(&owned.path, b"abc").unwrap();
        assert!(!owned.reserve().unwrap());
        owned.cleanup(true);
        assert_eq!(fs::read(&owned.path).unwrap(), b"abc");
        let mut mine = task(temp.path(), b"complete");
        assert!(mine.reserve().unwrap());
        fs::write(&mine.path, b"complete").unwrap();
        mine.cleanup(true);
        assert!(!mine.path.exists());
    }

    #[test]
    fn insufficient_space_and_cancellation_send_no_commands() {
        let temp = tempfile::tempdir().unwrap();
        let mut list = vec![task(temp.path(), b"abc")];
        let path = list[0].path.clone();
        let err = request(&mut list, 4001, Some(2), &mut |_| {
            panic!("Unexpected download")
        })
        .unwrap_err();
        assert!(err.contains("МБ"));
        drop(list);
        assert!(!path.exists());
        let err = fetch(
            temp.path(),
            4001,
            &[sample(b"abc")],
            &mut Ready::new(),
            &AtomicBool::new(true),
            &mut || {},
        )
        .unwrap_err();
        assert_eq!(err, "LAUNCH_CANCELLED");
        assert!(!path.exists());
    }

    #[test]
    fn only_a_complete_verified_file_replaces_the_destination() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("engine.dll");
        let item = Item {
            path: "bin/engine.dll".into(),
            depot: 4002,
            size: 6,
            hash: format!("{:x}", Sha256::digest(b"abcdef")),
        };
        let parts = [sample(b"abc"), sample(b"def")];
        fs::write(&path, b"old").unwrap();
        assert!(assemble(&path, &item, &parts, |_| Ok(b"abc".to_vec())).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"old");
        assert!(assemble(&path, &item, &parts, |_| Err("LAUNCH_CANCELLED".into())).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"old");
        assemble(&path, &item, &parts, |p| {
            Ok(if p == parts[0] { b"abc" } else { b"def" }.to_vec())
        })
        .unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"abcdef");
    }
}
