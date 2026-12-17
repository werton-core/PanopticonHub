use super::{
    inventory::{self, Item},
    steam_download as steam, Release, PINNED,
};
use crate::{game::ordinary, write_json};
use hub_backend::LaunchRequest;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{Read, Seek, Write},
    os::windows::fs::{MetadataExt, OpenOptionsExt},
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
use tempfile::NamedTempFile;

const RECEIPT: &str = ".panopticon-build.json";
const STAGING: &str = ".panopticon-preparing.json";
const APP_ID: [&str; 2] = ["steam_appid.txt", "bin/win64/steam_appid.txt"];
const MAX_RECEIPT: u64 = 4 * 1024 * 1024;
struct Archive {
    reader: zip::ZipArchive<File>,
    index: BTreeMap<String, Vec<usize>>,
}

#[derive(Serialize, Deserialize)]
struct Receipt {
    release: Release,
    times: BTreeMap<String, u64>,
    extra: u64,
    reused: u64,
}

fn read_record<T: serde::de::DeserializeOwned>(dir: &Path, name: &str) -> Option<T> {
    let path = ordinary(dir, name).ok()?;
    let file = File::open(path).ok()?;
    if file.metadata().ok()?.len() > MAX_RECEIPT {
        return None;
    }
    serde_json::from_reader(file.take(MAX_RECEIPT)).ok()
}

pub fn installed(dir: &Path, release: Release) -> bool {
    #[derive(Deserialize)]
    struct Header {
        release: Release,
    }
    read_record::<Header>(dir, RECEIPT).is_some_and(|s| s.release == release)
}

pub fn ready(dir: &Path, release: Release) -> Result<(), String> {
    if !installed(dir, release)
        || APP_ID.iter().any(|name| {
            ordinary(dir, name)
                .ok()
                .and_then(|path| fs::read(path).ok())
                .as_deref()
                != Some(b"4000\n")
        })
    {
        return Err("Откройте «Версия игры» и повторите проверку сборки.".into());
    }
    Ok(())
}

pub fn free_space(dir: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    let parent = dir.ancestors().find(|p| p.is_dir())?;
    let name = parent
        .as_os_str()
        .encode_wide()
        .chain([0])
        .collect::<Vec<_>>();
    let mut available = 0;
    (unsafe {
        windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(
            name.as_ptr(),
            &mut available,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    } != 0)
        .then_some(available)
}

fn create_archive(path: &Path) -> Result<Archive, String> {
    let file = File::open(path).map_err(|e| format!("Не удалось открыть ZIP. {e}"))?;
    if file.metadata().map_err(|e| e.to_string())?.len() > 12 << 30 {
        return Err("Слишком большой ZIP. Выберите папку с игрой.".into());
    }
    let archive = zip::ZipArchive::new(file)
        .map_err(|_| "Не удаётся прочитать ZIP. Выберите папку с игрой или другой архив.")?;
    if archive.len() > 50_000 {
        return Err("В ZIP слишком много файлов. Выберите папку с игрой.".into());
    }
    // У архива может быть внешняя папка с именем сборки. Ищем только
    // запланированные имена, никогда не распаковываем путь из самого ZIP.
    let mut index: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (number, name) in archive.file_names().enumerate() {
        let Ok(name) = name else { continue };
        if name.len() > 512 || name.contains(':') {
            continue;
        }
        let name = name.replace('\\', "/").to_ascii_lowercase();
        if name
            .split('/')
            .any(|p| p.is_empty() || p == "." || p == "..")
        {
            continue;
        }
        let mut path = name.as_str();
        while let Some((parent, rest)) = path.split_once('/') {
            if matches!(parent, "bin" | "garrysmod" | "platform" | "sourceengine") {
                break;
            }
            path = rest;
        }
        let matches = index.entry(path.into()).or_default();
        if matches.len() < 8 {
            matches.push(number);
        }
    }
    Ok(Archive {
        reader: archive,
        index,
    })
}

fn from_archive(archive: &mut Archive, item: &Item, target: &Path) -> Result<bool, String> {
    let Some(indices) = archive.index.get(&item.path.to_ascii_lowercase()) else {
        return Ok(false);
    };
    for &number in indices {
        let Ok(entry) = archive.reader.by_index(number) else {
            continue;
        };
        if !entry.is_file() || entry.size() != item.size || entry.is_symlink() {
            continue;
        }
        // Повреждение элемента равносильно неполному входному файлу.
        // Размер и хеш обязательны, ошибки записи на диск передаются наверх.
        struct Source<T>(T);
        impl<T: Read> Read for Source<T> {
            fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
                Ok(self.0.read(buf).unwrap_or(0))
            }
        }
        if copy_stream(item, Source(entry), target)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn copy_stream(item: &Item, input: impl Read, target: &Path) -> Result<bool, String> {
    let dir = target.parent().ok_or("Недопустимый путь файла игры.")?;
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut output = NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
    if !item.copy_checked(input, &mut output)? {
        return Ok(false);
    }
    output
        .persist(target)
        .map_err(|e| format!("Не удалось записать {}. {}", item.path, e.error))?;
    Ok(true)
}

fn same_volume(a: &Path, b: &Path) -> bool {
    match (a.components().next(), b.components().next()) {
        (Some(std::path::Component::Prefix(x)), Some(std::path::Component::Prefix(y))) => {
            x.kind() == y.kind()
        }
        _ => false,
    }
}

// Только файлы из проверенной установки Steam разрешено связывать.
// На другом диске и для изменяемых файлов создаём независимую копию.
fn import(item: &Item, root: &Path, target: &Path, link: bool) -> Result<Option<bool>, String> {
    let source = ordinary(root, &item.path)?;
    let Ok(input) = OpenOptions::new().read(true).share_mode(1).open(&source) else {
        return Ok(None);
    };
    let meta = input.metadata().map_err(|e| e.to_string())?;
    if !meta.is_file() || meta.len() != item.size {
        return Ok(None);
    }
    if link && item.shareable() && same_volume(&source, target) && !target.exists() {
        if !item.verify(&input)? {
            return Ok(None);
        }
        fs::create_dir_all(target.parent().unwrap()).map_err(|e| e.to_string())?;
        if fs::hard_link(&source, target).is_ok() {
            return Ok(Some(true));
        }
        (&input).rewind().map_err(|e| e.to_string())?;
    }
    Ok(copy_stream(item, input, target)?.then_some(false))
}

fn stamp(path: &Path, item: &Item) -> Option<u64> {
    let meta = fs::symlink_metadata(path).ok()?;
    if !meta.is_file() || meta.file_attributes() & 0x400 != 0 || meta.len() != item.size {
        return None;
    }
    Some(meta.last_write_time())
}

fn ensure_appid(dir: &Path) -> Result<(), String> {
    for name in APP_ID {
        let path = ordinary(dir, name)?;
        if fs::read(&path).ok().as_deref() == Some(b"4000\n") {
            continue;
        }
        let mut file = NamedTempFile::new_in(path.parent().unwrap()).map_err(|e| e.to_string())?;
        file.write_all(b"4000\n").map_err(|e| e.to_string())?;
        file.persist(path).map_err(|e| e.error.to_string())?;
    }
    Ok(())
}

pub struct Installation<'a> {
    pub stock: &'a LaunchRequest,
    pub root: &'a Path,
    pub release: Release,
    pub source: Option<&'a Path>,
    pub previous: Option<&'a Path>,
    pub can_import_depots: bool,
    pub cancel: &'a AtomicBool,
    pub notify: &'a mut dyn FnMut(Value),
}

impl Installation<'_> {
    fn check(&self) -> Result<(), String> {
        if self.cancel.load(Ordering::Acquire) {
            Err("LAUNCH_CANCELLED".into())
        } else {
            Ok(())
        }
    }

    fn manifest(&mut self, depot: u32, id: u64) -> Result<Vec<Item>, String> {
        let name = format!("{depot}_{id}.manifest");
        let steam_root = &self.stock.steam_root;
        let library = super::library(&self.stock.game_root)?;
        // Манифесты public попадают в кэш Hub только из библиотеки Steam.
        // Файлы из поставленной игроком папки не могут задавать свои хеши.
        let saved = super::local(&format!("game-manifests/{name}"))?;
        let cache = [
            ordinary(steam_root, &format!("depotcache/{name}"))?,
            ordinary(library, &format!("depotcache/{name}"))?,
        ];
        let load = || {
            for path in &cache {
                let Some((items, bytes)) = inventory::manifest(path, depot, id) else {
                    continue;
                };
                if fs::metadata(&saved).is_ok_and(|m| m.len() == bytes.len() as u64)
                    && fs::read(&saved).is_ok_and(|b| b == bytes)
                {
                    return Ok(Some(items));
                }
                let parent = saved.parent().unwrap();
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                let mut temp = NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
                temp.write_all(&bytes).map_err(|e| e.to_string())?;
                temp.persist(&saved).map_err(|e| e.to_string())?;
                return Ok(Some(items));
            }
            Ok::<_, String>(None)
        };
        if let Some(items) = load()? {
            return Ok(items);
        }
        if let Some((items, _)) = inventory::manifest(&saved, depot, id) {
            return Ok(items);
        }
        let _lock = steam::lock(steam_root)?;
        let name = if depot == 4001 {
            "garrysmod/steam.inf"
        } else {
            "gmod_win64.exe"
        };
        (self.notify)(json!({"phase":"manifest","depot":depot}));
        let mut files = None;
        steam::download(
            steam_root,
            depot,
            id,
            &[name],
            self.cancel,
            || {},
            |_| {
                files = load()?;
                Ok(())
            },
        )?;
        files
            .ok_or_else(|| format!("Steam не сохранил нужный манифест {depot}. Повторите попытку."))
    }

    pub fn run(mut self, full: bool) -> Result<Value, String> {
        self.check()?;
        let dir = self.root;
        let release = self.release;
        let receipt = read_record::<Receipt>(dir, RECEIPT);
        let fresh = receipt.is_none();
        if let Some(record) = &receipt {
            if record.release != release {
                return Err("В выбранной папке находится другая сборка.".into());
            }
        } else {
            if dir.exists()
                && fs::read_dir(dir)
                    .map_err(|e| e.to_string())?
                    .next()
                    .is_some()
                && read_record::<Release>(dir, STAGING) != Some(release)
            {
                return Err(
                    "В выбранной папке уже есть файлы. Укажите другую папку для установки.".into(),
                );
            }
            fs::create_dir_all(dir).map_err(|e| format!("Не удалось создать папку версии. {e}"))?;
            write_json(&ordinary(dir, STAGING)?, &release)?;
        }
        let items = inventory::list(release, |depot, id| self.manifest(depot, id))?;
        if fresh {
            let estimated = estimate(&items, &self.stock.game_root, dir, true);
            require_space(dir, estimated)?;
        }
        let mut files = Vec::new();
        let mut times = BTreeMap::new();
        let mut reused = 0;
        let mut bytes = 0;
        let total = items.iter().map(|i| i.size).sum::<u64>();
        let mut last = Instant::now() - Duration::from_secs(2);
        let content = ordinary(&self.stock.steam_root, "steamapps/content/app_4000")?;
        let mut sources = Vec::new();
        let mut archive = None;
        if let Some(source) = self.source {
            if source.is_file() {
                archive = Some(create_archive(source)?);
            } else if source.is_dir() {
                sources.push(source.to_owned());
            } else {
                return Err("Выбранная папка или ZIP недоступны.".into());
            }
        }
        if let Some(previous) = self.previous {
            sources.push(previous.to_owned());
        }
        if self.can_import_depots && content.is_dir() {
            sources.push(content.clone());
        }
        let selected_zip = archive.is_some();
        // ZIP пользователя может содержать только один из двух депо.
        if archive.is_none() && release == PINNED && content.with_extension("zip").is_file() {
            archive = create_archive(&content.with_extension("zip")).ok();
        }
        let mut source_roots = BTreeMap::new();
        for depot in inventory::DEPOTS {
            let mut candidates = Vec::new();
            for source in &sources {
                for candidate in [
                    source.join(format!("depot_{depot}")),
                    source.join(format!("app_4000/depot_{depot}")),
                    source.clone(),
                ] {
                    if candidate.is_dir() && !candidates.contains(&candidate) {
                        candidates.push(candidate);
                    }
                }
            }
            source_roots.insert(depot, candidates);
        }
        for item in &items {
            self.check()?;
            if last.elapsed() >= Duration::from_millis(140) {
                (self.notify)(json!({"phase":"checking","done":bytes,"total":total}));
                last = Instant::now();
            }
            bytes += item.size;
            let target = ordinary(dir, &item.path)?;
            if let Some(time) = stamp(&target, item) {
                // Проверяем заново при изменении размера/времени и на явном «Проверить».
                let binary = item.path.ends_with(".exe") || item.path.ends_with(".dll");
                let cached = !binary
                    && !full
                    && receipt
                        .as_ref()
                        .and_then(|r| r.times.get(&item.path))
                        .copied()
                        == Some(time);
                if cached || item.verify(File::open(&target).map_err(|e| e.to_string())?)? {
                    if item.shareable() && linked(&target, &self.stock.game_root.join(&item.path)) {
                        reused += item.size;
                    }
                    times.insert(item.path.clone(), time);
                    continue;
                }
            }
            let mut found = if item.size == 0 && copy_stream(item, std::io::empty(), &target)? {
                Some(false)
            } else {
                import(item, &self.stock.game_root, &target, true)?
            };
            if found.is_none() && selected_zip {
                if let Some(zip) = archive.as_mut() {
                    if from_archive(zip, item, &target)? {
                        found = Some(false);
                    }
                }
            }
            if found.is_none() {
                for source in &source_roots[&item.depot] {
                    found = import(item, source, &target, false)?;
                    if found.is_some() {
                        break;
                    }
                }
            }
            if found.is_none() && !selected_zip {
                if let Some(archive) = archive.as_mut() {
                    if from_archive(archive, item, &target)? {
                        found = Some(false);
                    }
                }
            }
            if let Some(link) = found {
                if link {
                    reused += item.size;
                }
                times.insert(
                    item.path.clone(),
                    stamp(&target, item).ok_or("Файл изменился в процессе установки.")?,
                );
            } else {
                files.push(item);
            }
        }

        let need = files.iter().map(|item| item.size).sum::<u64>();
        require_space(dir, need)?;
        if !files.is_empty() {
            self.download(&files, need, &mut times)?;
        }
        self.check()?;
        (self.notify)(json!({"phase":"finishing","done":total,"total":total}));
        ensure_appid(dir)?;
        hub_backend::steam::validated_request(
            &self.stock.steam_root,
            dir,
            release.branch(),
            &release.build.to_string(),
        )?;
        let extra = total - reused;
        if receipt
            .as_ref()
            .is_none_or(|old| old.times != times || old.reused != reused)
        {
            write_json(
                &ordinary(dir, RECEIPT)?,
                &Receipt {
                    release,
                    times,
                    extra,
                    reused,
                },
            )?;
        }
        if fresh {
            fs::remove_file(ordinary(dir, STAGING)?).map_err(|e| e.to_string())?;
        }
        Ok(
            json!({"extra":extra,"reused":reused,"downloaded":need,"total":total,"files":items.len()}),
        )
    }

    fn download(
        &mut self,
        files: &[&Item],
        total: u64,
        times: &mut BTreeMap<String, u64>,
    ) -> Result<(), String> {
        let root = &self.stock.steam_root;
        let dest = self.root;
        let _lock = steam::lock(root)?;
        let mut done = 0;
        for (depot, manifest) in inventory::DEPOTS.into_iter().zip(self.release.manifests) {
            let group = files
                .iter()
                .copied()
                .filter(|i| i.depot == depot)
                .collect::<Vec<_>>();
            let batches = steam::batches(&group)?;
            for (index, batch) in batches.iter().enumerate() {
                self.check()?;
                let names = batch.iter().map(|i| i.path.as_str()).collect::<Vec<_>>();
                let size = batch.iter().map(|i| i.size).sum::<u64>();
                // До проверки всей серии Steam и Hub одновременно хранят
                // её байты. На одном томе обеим копиям нужно место.
                if same_volume(root, dest) {
                    require_space(dest, total.saturating_sub(done) + size)?;
                }
                if free_space(root).is_some_and(|n| n < size) {
                    return Err(format!(
                        "Временным файлам Steam нужно {} МБ на диске Steam.",
                        size.div_ceil(1024 * 1024)
                    ));
                }
                let start = Instant::now();
                let mut progress = || {
                    (self.notify)(json!({"phase":"downloading","depot":depot,
                    "done":done,"total":total,"batch":index+1,"batches":batches.len(),
                    "elapsed":start.elapsed().as_secs()}))
                };
                progress();
                steam::download(
                    root,
                    depot,
                    manifest,
                    &names,
                    self.cancel,
                    &mut progress,
                    |cache| {
                        for &item in batch {
                            let target = ordinary(dest, &item.path)?;
                            if import(item, cache, &target, false)?.is_none() {
                                return Err(format!("Steam не выдал проверенный файл {} из депо {depot}. Повторите проверку или выберите другую папку с исходными файлами.",item.path));
                            }
                            times.insert(
                                item.path.clone(),
                                stamp(&target, item).ok_or("Файл загрузки изменился.")?,
                            );
                        }
                        Ok(())
                    },
                )?;
                done += size;
            }
        }
        Ok(())
    }
}

// После успешного перехода на новую public-сборку освобождаем только
// неизменённые файлы прежнего депо. При любой неопределённости сохраняем их.
// Не обходим дерево рекурсивно и не удаляем пользовательские каталоги.
pub(super) fn retire(dir: &Path, release: Release) {
    if release == PINNED
        || dir.file_name() != Some(std::ffi::OsStr::new(&release.folder()))
        || !matches!(crate::game_profile::game_running(dir), Ok(false))
    {
        return;
    }
    let Some(receipt) = read_record::<Receipt>(dir, RECEIPT).filter(|r| r.release == release)
    else {
        return;
    };
    let Ok(items) = inventory::list(release, |depot, id| {
        let cached = super::local(&format!("game-manifests/{depot}_{id}.manifest"))?;
        inventory::manifest(&cached, depot, id)
            .map(|p| p.0)
            .ok_or_else(String::new)
    }) else {
        return;
    };
    if items.len() != receipt.times.len() {
        return;
    }
    let (Ok(marker), Ok(record)) = (ordinary(dir, STAGING), ordinary(dir, RECEIPT)) else {
        return;
    };
    if marker.exists() || write_json(&marker, &release).is_err() || fs::remove_file(record).is_err()
    {
        return;
    }
    remove_verified(dir, &receipt, &items);
}

fn remove_verified(dir: &Path, receipt: &Receipt, items: &[Item]) {
    for item in items {
        let name = item.path.to_ascii_lowercase();
        if name.ends_with(".db")
            || [
                "garrysmod/cfg/",
                "garrysmod/data/",
                "garrysmod/save/",
                "garrysmod/saves/",
                "garrysmod/addons/",
                "garrysmod/demos/",
                "garrysmod/screenshots/",
            ]
            .iter()
            .any(|prefix| name.starts_with(prefix))
        {
            continue;
        }
        let Ok(file) = ordinary(dir, &item.path) else {
            continue;
        };
        let Some(&known) = receipt.times.get(&item.path) else {
            continue;
        };
        if stamp(&file, item) != Some(known) {
            continue;
        }
        let Ok(reader) = OpenOptions::new().read(true).share_mode(1).open(&file) else {
            continue;
        };
        if !matches!(item.verify(reader), Ok(true)) || stamp(&file, item) != Some(known) {
            continue;
        }
        let _ = fs::remove_file(file);
    }
}

pub(super) fn estimate(items: &[Item], stock: &Path, dest: &Path, resume: bool) -> u64 {
    let share = same_volume(stock, dest);
    items
        .iter()
        .filter(|item| {
            !(resume && stamp(&dest.join(&item.path), item).is_some()
                || share && item.shareable() && stamp(&stock.join(&item.path), item).is_some())
        })
        .map(|i| i.size)
        .sum()
}

fn require_space(dir: &Path, needed: u64) -> Result<(), String> {
    if let Some(available) = free_space(dir).filter(|n| *n < needed) {
        return Err(format!(
            "Недостаточно места для версии. Освободите ещё {} МБ.",
            (needed - available).div_ceil(1024 * 1024)
        ));
    }
    Ok(())
}

fn linked(a: &Path, b: &Path) -> bool {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION,
    };
    fn id(p: &Path) -> Option<(u32, u32, u32)> {
        let f = File::open(p).ok()?;
        let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
        if unsafe { GetFileInformationByHandle(f.as_raw_handle(), &mut info) } == 0 {
            return None;
        }
        Some((
            info.dwVolumeSerialNumber,
            info.nFileIndexHigh,
            info.nFileIndexLow,
        ))
    }
    id(a).is_some_and(|first| Some(first) == id(b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    fn fixture(path: &str) -> Item {
        Item {
            depot: 4002,
            path: path.into(),
            size: 3,
            hash: format!("{:x}", Sha256::digest(b"abc")),
        }
    }

    #[test]
    fn retired_copy_keeps_modified_extra_and_profile_files() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let mut receipt = Receipt {
            release: Release {
                build: 1,
                manifests: [1, 2],
            },
            times: BTreeMap::new(),
            extra: 0,
            reused: 0,
        };
        let mut files = vec![];
        for name in [
            "bin/old.dll",
            "bin/modified.dll",
            "garrysmod/cfg/config.cfg",
            "garrysmod/data/setting.txt",
        ] {
            let item = fixture(name);
            let path = root.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(
                &path,
                if name == "bin/modified.dll" {
                    b"xyz"
                } else {
                    b"abc"
                },
            )
            .unwrap();
            receipt
                .times
                .insert(name.into(), stamp(&path, &item).unwrap());
            files.push(item);
        }
        fs::write(root.join("bin/extra.dll"), b"abc").unwrap();
        remove_verified(root, &receipt, &files);
        assert!(!root.join("bin/old.dll").exists());
        for name in [
            "bin/modified.dll",
            "bin/extra.dll",
            "garrysmod/cfg/config.cfg",
            "garrysmod/data/setting.txt",
        ] {
            assert!(root.join(name).is_file());
        }
    }

    #[test]
    fn only_exact_static_resources_are_shared() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("steam");
        let dest = root.path().join("output");
        fs::create_dir_all(source.join("garrysmod")).unwrap();
        for name in ["garrysmod/test.vpk", "garrysmod/test.lua"] {
            let path = source.join(name);
            let out = dest.join(name);
            fs::write(&path, "bad").unwrap();
            let item = fixture(name);
            assert_eq!(import(&item, &source, &out, true).unwrap(), None);
            assert!(!out.exists());
            fs::write(&path, "abc").unwrap();
            assert_eq!(
                import(&item, &source, &out, true).unwrap(),
                Some(item.shareable())
            );
            assert_eq!(linked(&path, &out), item.shareable());
            fs::write(&path, "xyz").unwrap();
            assert!(copy_stream(&item, &b"abc"[..], &out).unwrap());
            assert_eq!(fs::read(&path).unwrap(), b"xyz");
        }
    }

    #[test]
    fn archive_only_imports_verified_entries() {
        use zip::write::SimpleFileOptions;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("app_4000.zip");
        let mut zip = zip::ZipWriter::new(File::create(&file).unwrap());
        for (name, bytes) in [
            ("../extra.dll", "abc"),
            ("app_4000/depot_4002/bin/a.dll", "abc"),
            ("bin/b.dll", "bad"),
            ("GMod-10260/Bin/C.DLL", "abc"),
            ("PanopticonHub/GMod-x64-42/bin/d.dll", "abc"),
            ("../bin/traversal.dll", "abc"),
        ] {
            zip.start_file(name, SimpleFileOptions::default()).unwrap();
            zip.write_all(bytes.as_bytes()).unwrap();
        }
        zip.finish().unwrap();
        let mut zip = create_archive(&file).unwrap();
        let a = dir.path().join("target/bin/a.dll");
        assert!(from_archive(&mut zip, &fixture("bin/a.dll"), &a).unwrap());
        for name in ["bin/c.dll", "bin/d.dll"] {
            assert!(from_archive(
                &mut zip,
                &fixture(name),
                &dir.path().join("target").join(name)
            )
            .unwrap());
        }
        assert!(!from_archive(
            &mut zip,
            &fixture("bin/traversal.dll"),
            &dir.path().join("target/bin/traversal.dll")
        )
        .unwrap());
        assert!(!from_archive(
            &mut zip,
            &fixture("bin/b.dll"),
            &dir.path().join("target/bin/b.dll")
        )
        .unwrap());
        assert!(!dir.path().join("extra.dll").exists());
    }
}
