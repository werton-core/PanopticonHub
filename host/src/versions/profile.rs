//! Настройки и история Menu остаются у игрока. Синхронизация только между
//! его установкой Steam и управляемой версией. Никаких файлов из чужого ZIP.
use crate::{game::ordinary, write_json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{ErrorKind, Read, Write},
    path::Path,
};
const SHARED: &[&str] = &[
    "garrysmod/cfg/config.cfg",
    "garrysmod/cfg/client.vdf",
    "garrysmod/cfg/mountdepots.txt",
    "garrysmod/cfg/server_blacklist.txt",
    "garrysmod/cfg/addonnomount.txt",
    "garrysmod/data/drp.settings.txt",
    "garrysmod/data/panopticon_hub_region.txt",
    "garrysmod/mn.db",
];
const BASELINE: &str = ".panopticon-profile.json";
const MAX: u64 = 16 * 1024 * 1024;

fn read(path: &Path) -> Result<Option<Vec<u8>>, String> {
    let file = match File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("Не удалось прочитать {}. {e}", path.display())),
    };
    let mut bytes = Vec::new();
    file.take(MAX + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX {
        return Err(format!("Слишком большой файл профиля {}.", path.display()));
    }
    Ok(Some(bytes))
}
fn hash(data: Option<&[u8]>) -> String {
    data.map(|v| format!("{:x}", Sha256::digest(v)))
        .unwrap_or_default()
}

fn put(path: &Path, old: Option<&[u8]>, bytes: &[u8]) -> Result<(), String> {
    let parent = path.parent().unwrap();
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
    temp.write_all(bytes).map_err(|e| e.to_string())?;
    if read(path)?.as_deref() != old {
        return Err(format!(
            "Профиль изменился во время записи. {}",
            path.display()
        ));
    }
    temp.persist(path).map_err(|e| e.to_string())?;
    Ok(())
}

fn sync_change(path: &Path, old: Option<&[u8]>, new: Option<&[u8]>) -> Result<(), String> {
    if let Some(bytes) = new {
        return put(path, old, bytes);
    }
    // Удаление на одной стороне относится только к неизменившейся второй
    // копии. Оставляем её рядом под резервным именем, вне путей игры.
    if old.is_none() || read(path)?.as_deref() != old {
        return Err(format!(
            "Профиль изменился во время синхронизации. {}",
            path.display()
        ));
    }
    let mut name = path.as_os_str().to_owned();
    name.push(".pthub-removed");
    let backup = Path::new(&name);
    if backup.try_exists().map_err(|e| e.to_string())? {
        return Err(format!(
            "Сохраните предыдущую копию профиля в другой папке. {}",
            backup.display()
        ));
    }
    super::move_new(path, backup).map_err(|e| e.to_string())
}

pub fn sync(stock: &Path, game: &Path) -> Result<(), String> {
    if stock == game {
        return Ok(());
    }
    let file = ordinary(game, BASELINE)?;
    let mut known: BTreeMap<String, String> = match read(&file)? {
        Some(bytes) => serde_json::from_slice(&bytes)
            .map_err(|_| "Повреждена запись о синхронизации профиля игры.")?,
        None => BTreeMap::new(),
    };
    let mut conflict = None;
    for &name in SHARED {
        if name.ends_with(".db")
            && [stock, game].iter().any(|root| {
                ["-wal", "-journal"]
                    .iter()
                    .any(|s| root.join(format!("{name}{s}")).exists())
            })
        {
            continue;
        }
        let common = ordinary(stock, name)?;
        let local = ordinary(game, name)?;
        let a = read(&common)?;
        let b = read(&local)?;
        let ha = hash(a.as_deref());
        let hb = hash(b.as_deref());
        let base = known.get(name);
        let same = a == b;
        let result = if same {
            ha
        } else if base == Some(&hb) || (base.is_none() && a.is_some() && b.is_none()) {
            sync_change(&local, b.as_deref(), a.as_deref())?;
            ha
        } else if base == Some(&ha) {
            sync_change(&common, a.as_deref(), b.as_deref())?;
            hb
        } else {
            // Конфликт не разрешаем слепой заменой одной из двух копий.
            conflict.get_or_insert_with(||format!("Файл {name} менялся в обеих версиях. Обе копии сохранены. Сверьте его в Steam и {}.",game.display()));
            continue;
        };
        known.insert(name.to_string(), result);
    }
    write_json(&file, &known)?;
    conflict.map_or(Ok(()), Err)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_sided_removal_retains_a_recoverable_copy() {
        for stock_first in [true, false] {
            let root = tempfile::tempdir().unwrap();
            let a = root.path().join("steam");
            let b = root.path().join("hub");
            let p = a.join(SHARED[0]);
            let q = b.join(SHARED[0]);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, b"saved").unwrap();
            sync(&a, &b).unwrap();
            let (removed, other) = if stock_first { (&p, &q) } else { (&q, &p) };
            fs::remove_file(removed).unwrap();
            sync(&a, &b).unwrap();
            sync(&a, &b).unwrap();
            assert!(!p.exists() && !q.exists());
            assert_eq!(
                fs::read(other.with_extension("cfg.pthub-removed")).unwrap(),
                b"saved"
            );
        }
    }
    #[test]
    fn stock_changes_and_game_changes_survive_switching() {
        let root = tempfile::tempdir().unwrap();
        let a = root.path().join("steam");
        let b = root.path().join("hub");
        let p = a.join(SHARED[0]);
        let q = b.join(SHARED[0]);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, b"one").unwrap();
        sync(&a, &b).unwrap();
        assert_eq!(fs::read(&q).unwrap(), b"one");
        fs::write(&q, b"two").unwrap();
        sync(&a, &b).unwrap();
        assert_eq!(fs::read(&p).unwrap(), b"two");
        fs::write(&q, b"three").unwrap();
        fs::write(&p, b"four").unwrap();
        assert!(sync(&a, &b).is_err());
        assert_eq!(fs::read(p).unwrap(), b"four");
        assert_eq!(fs::read(q).unwrap(), b"three");
    }
}
