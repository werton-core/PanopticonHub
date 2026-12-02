//! Клиентские переключатели граффити в лаунчере.
//! Значения лежат в общем плоском `garrysmod/data/drp.settings.txt`
//! того же рабочего профиля игры, который Hub готовит на время сеанса.

use crate::game::ordinary;
use serde_json::{Map, Value};
use std::{
    fs::File,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

const SETTINGS: &str = "garrysmod/data/drp.settings.txt";
const MAX_FILE_BYTES: u64 = 1024 * 1024;
/// Клиентские ключи граффити; по умолчанию обе группы видны.
const GRAFFITI: &[&str] = &["showEntertainmentGraffiti", "showRoleplayGraffiti"];

fn strip_bom(data: &[u8]) -> &[u8] {
    data.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(data)
}

fn parse(data: &[u8]) -> Result<Map<String, Value>, String> {
    let data = strip_bom(data);
    if data.iter().all(u8::is_ascii_whitespace) {
        return Ok(Map::new());
    }
    serde_json::from_slice(data).map_err(|error| format!("Не удалось прочитать настройки игры: {error}"))
}

fn read_bytes(path: &Path) -> Result<Option<Vec<u8>>, String> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    let mut data = Vec::new();
    file.take(MAX_FILE_BYTES + 1).read_to_end(&mut data).map_err(|e| e.to_string())?;
    if data.len() as u64 > MAX_FILE_BYTES {
        return Err("Файл настроек игры слишком велик.".into());
    }
    Ok(Some(data))
}

fn settings_path(game: &Path) -> Result<PathBuf, String> {
    ordinary(game, SETTINGS)
}

/// Текущие значения переключателей; отсутствующий ключ считается включённым.
pub fn graffiti(game: &Path) -> Result<Value, String> {
    let stored = read_bytes(&settings_path(game)?)?.unwrap_or_default();
    let values = parse(&stored)?;
    let mut result = Map::new();
    for key in GRAFFITI {
        let enabled = values.get(*key).and_then(Value::as_bool).unwrap_or(true);
        result.insert((*key).to_owned(), Value::Bool(enabled));
    }
    Ok(Value::Object(result))
}

/// Записывает только ключи граффити и сохраняет остальные настройки файла.
pub fn set_graffiti(game: &Path, patch: &Value) -> Result<Value, String> {
    let patch = patch.as_object().ok_or("Некорректные настройки граффити.")?;
    if patch.is_empty()
        || patch.iter().any(|(key, value)| !GRAFFITI.contains(&key.as_str()) || !value.is_boolean())
    {
        return Err("Некорректные настройки граффити.".into());
    }
    let path = settings_path(game)?;
    let original = read_bytes(&path)?;
    let mut values = parse(original.as_deref().unwrap_or_default())?;
    let mut changed = false;
    for (key, value) in patch {
        if values.get(key) != Some(value) {
            values.insert(key.clone(), value.clone());
            changed = true;
        }
    }
    if !changed {
        return graffiti(game);
    }
    let bytes = serde_json::to_vec(&values).map_err(|error| error.to_string())?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err("Файл настроек игры превысил допустимый размер.".into());
    }
    let directory = path.parent().ok_or("Не найдена папка настроек игры.")?;
    std::fs::create_dir_all(directory).map_err(|error| error.to_string())?;
    let mut temporary = tempfile::NamedTempFile::new_in(directory).map_err(|e| e.to_string())?;
    temporary.write_all(&bytes).map_err(|error| error.to_string())?;
    temporary.as_file().sync_all().map_err(|error| error.to_string())?;
    // Файл мог измениться запущенной игрой: тогда запись отменяется.
    if read_bytes(&path)? != original {
        return Err("Настройки игры изменились во время записи.".into());
    }
    temporary.persist(&path).map_err(|error| error.error.to_string())?;
    graffiti(game)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn graffiti_defaults_to_visible_without_a_profile() {
        let game = tempfile::tempdir().unwrap();
        assert_eq!(
            graffiti(game.path()).unwrap(),
            json!({"showEntertainmentGraffiti": true, "showRoleplayGraffiti": true})
        );
    }

    #[test]
    fn writing_one_switch_preserves_other_game_settings() {
        let game = tempfile::tempdir().unwrap();
        let path = game.path().join(SETTINGS);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, br#"{"showHUD":false,"volume_dialogs":0.4}"#).unwrap();
        let after = set_graffiti(game.path(), &json!({"showRoleplayGraffiti": false})).unwrap();
        assert_eq!(after["showRoleplayGraffiti"], json!(false));
        assert_eq!(after["showEntertainmentGraffiti"], json!(true));
        let stored: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(stored["showHUD"], json!(false));
        assert_eq!(stored["volume_dialogs"], json!(0.4));
        assert_eq!(stored["showRoleplayGraffiti"], json!(false));
        assert!(stored.get("showEntertainmentGraffiti").is_none());
    }

    #[test]
    fn rejects_foreign_keys_and_non_boolean_values() {
        let game = tempfile::tempdir().unwrap();
        for patch in [json!({}), json!({"showHUD": true}), json!({"showRoleplayGraffiti": 1})] {
            assert!(set_graffiti(game.path(), &patch).is_err());
        }
        assert!(!game.path().join(SETTINGS).exists());
    }

    #[test]
    fn keeps_a_corrupt_profile_untouched() {
        let game = tempfile::tempdir().unwrap();
        let path = game.path().join(SETTINGS);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"{broken").unwrap();
        assert!(graffiti(game.path()).is_err());
        assert!(set_graffiti(game.path(), &json!({"showRoleplayGraffiti": false})).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"{broken");
    }
}
