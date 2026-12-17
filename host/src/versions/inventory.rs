//! Состав двух Windows-депо app4000. Из локальных папок и ZIP читаем только
//! имена из этого списка. В установщик не входят данные игрока и сама игра.
use super::{Release, PINNED};
use prost::Message;
use sha1::Sha1;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;

pub const DEPOTS: [u32; 2] = [4001, 4002];
const INDEX: &str = include_str!("../../assets/gmod-10260.tsv");
const MAX_MANIFEST: u64 = 8 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct Item {
    pub depot: u32,
    pub path: String,
    pub size: u64,
    pub hash: String,
}

impl Item {
    // Только штатные неизменяемые ресурсы на одном томе. Файлы, которые
    // пишет игра, настройки, Lua и файлы меню всегда независимы.
    pub fn shareable(&self) -> bool {
        self.path.ends_with(".vpk")
            || matches!(
                self.path.as_str(),
                "garrysmod/maps/gm_construct.bsp"
                    | "garrysmod/maps/gm_flatgrass.bsp"
                    | "bin/libcef.dll"
                    | "bin/win64/libcef.dll"
                    | "bin/icudtl.dat"
                    | "bin/win64/icudtl.dat"
            )
    }

    pub fn verify(&self, input: impl Read) -> Result<bool, String> {
        self.copy_checked(input, std::io::sink())
    }

    pub fn copy_checked(
        &self,
        input: impl Read,
        mut output: impl std::io::Write,
    ) -> Result<bool, String> {
        fn digest<D: Digest>(
            reader: impl Read,
            output: &mut impl std::io::Write,
            size: u64,
            hash: &str,
        ) -> Result<bool, String> {
            let mut reader = std::io::BufReader::with_capacity(256 * 1024, reader.take(size + 1));
            let mut sum = D::new();
            let mut total = 0;
            use std::io::BufRead;
            loop {
                let b = reader.fill_buf().map_err(|e| e.to_string())?;
                if b.is_empty() {
                    break;
                }
                let count = b.len();
                total += count as u64;
                if total > size {
                    return Ok(false);
                }
                sum.update(b);
                output.write_all(b).map_err(|e| e.to_string())?;
                reader.consume(count);
            }
            Ok(total == size
                && sum
                    .finalize()
                    .iter()
                    .zip(hash.as_bytes().chunks_exact(2))
                    .all(|(&v, part)| {
                        const HEX: &[u8] = b"0123456789abcdef";
                        part == [HEX[(v >> 4) as usize], HEX[(v & 15) as usize]]
                    }))
        }
        match self.hash.len() {
            64 => digest::<Sha256>(input, &mut output, self.size, &self.hash),
            40 => digest::<Sha1>(input, &mut output, self.size, &self.hash),
            _ => Err("Неизвестный формат контрольной суммы.".into()),
        }
    }
}

// Имена также попадают в консольный фильтр Steam. Не допускаем масок,
// кавычек, команд, ADS и псевдоустройств Windows.
pub fn safe_name(path: &str) -> bool {
    if path.len() > 200
        || !path
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._ -/".contains(&b))
    {
        return false;
    }
    if !matches!(
        path.split('/').next(),
        Some("bin" | "garrysmod" | "platform" | "sourceengine")
    ) && !matches!(
        path,
        "FactoryReset-GMod.bat" | "ThirdPartyLegalNotices.txt" | "gmod.exe" | "gmod_win64.exe"
    ) {
        return false;
    }
    path.split('/').all(|part| {
        let base = part
            .split('.')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_uppercase();
        !part.is_empty()
            && !part.ends_with([' ', '.'])
            && !part.starts_with(' ')
            && !matches!(base.as_str(), "CON" | "PRN" | "NUL" | "AUX")
            && !(base.len() == 4
                && (base.starts_with("COM") || base.starts_with("LPT"))
                && base.as_bytes()[3].is_ascii_digit())
    })
}

pub fn pinned() -> Result<Vec<Item>, String> {
    let parse_line = |line: &str| -> Option<Item> {
        let mut cols = line.split('\t');
        let depot = cols.next()?.parse().ok()?;
        let size = cols.next()?.parse().ok()?;
        let hash = cols.next()?;
        let path = cols.next()?;
        (DEPOTS.contains(&depot)
            && safe_name(path)
            && hash.len() == 64
            && cols.next().is_none()
            && hash.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| Item {
            depot,
            size,
            hash: hash.into(),
            path: path.into(),
        })
    };
    INDEX
        .lines()
        .map(|line| parse_line(line).ok_or_else(|| "Повреждён список файлов 10260.".into()))
        .collect()
}

// Valve ContentManifestPayload. Для восстановления 10260 можно повторно
// использовать совпадающие фрагменты даже при смене смещения внутри VPK.
#[derive(Message)]
struct Payload {
    #[prost(message, repeated, tag = "1")]
    files: Vec<Mapping>,
}
#[derive(Message)]
struct Mapping {
    #[prost(string, tag = "1")]
    path: String,
    #[prost(uint64, tag = "2")]
    size: u64,
    #[prost(uint32, tag = "3")]
    flags: u32,
    #[prost(bytes, tag = "5")]
    digest: Vec<u8>,
    #[prost(message, repeated, tag = "6")]
    chunks: Vec<Chunk>,
}
#[derive(Message)]
pub(super) struct Chunk {
    #[prost(bytes, tag = "1")]
    pub hash: Vec<u8>,
    #[prost(uint64, tag = "3")]
    pub offset: u64,
    #[prost(uint32, tag = "4")]
    pub size: u32,
}
#[derive(Message)]
struct Metadata {
    #[prost(uint32, tag = "1")]
    depot: u32,
    #[prost(uint64, tag = "2")]
    id: u64,
    #[prost(bool, tag = "4")]
    encrypted: bool,
    #[prost(uint64, tag = "5")]
    bytes: u64,
}

fn block<'a>(input: &mut &'a [u8], magic: u32) -> Option<&'a [u8]> {
    let (header, rest) = input.split_at_checked(8)?;
    if header[..4] != magic.to_le_bytes() {
        return None;
    }
    let size = u32::from_le_bytes(header[4..].try_into().ok()?) as usize;
    let (data, rest) = rest.split_at_checked(size)?;
    *input = rest;
    Some(data)
}

fn parse_payload(mut input: &[u8], depot: u32, id: u64) -> Option<(Payload, u64)> {
    let body = block(&mut input, 0x71f617d0)?;
    let meta = Metadata::decode(block(&mut input, 0x1f4812be)?).ok()?;
    if meta.depot != depot
        || meta.id != id
        || meta.encrypted
        || meta.bytes == 0
        || meta.bytes > 32 << 30
    {
        return None;
    }
    let payload = Payload::decode(body).ok()?;
    if payload.files.len() > 40_000 {
        return None;
    }
    Some((payload, meta.bytes))
}

fn parse_manifest(input: &[u8], depot: u32, id: u64) -> Option<Vec<Item>> {
    let (payload, bytes) = parse_payload(input, depot, id)?;
    let mut total = 0_u64;
    let mut items = Vec::new();
    for file in payload.files {
        if file.flags & 64 != 0 {
            continue;
        }
        let path = file.path.replace('\\', "/");
        if !safe_name(&path) || file.digest.len() != 20 || file.size > 4 << 30 {
            return None;
        }
        let hash = file.digest.iter().map(|v| format!("{v:02x}")).collect();
        total = total.checked_add(file.size)?;
        items.push(Item {
            depot,
            path,
            size: file.size,
            hash,
        });
    }
    (total == bytes).then_some(items)
}

fn manifest_bytes(path: &Path) -> Option<Vec<u8>> {
    let file = std::fs::File::open(path).ok()?;
    if file.metadata().ok()?.len() > MAX_MANIFEST {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(MAX_MANIFEST).read_to_end(&mut bytes).ok()?;
    Some(bytes)
}

pub(super) fn chunks(path: &Path, depot: u32, id: u64) -> Option<Vec<(String, Vec<Chunk>)>> {
    let (payload, _) = parse_payload(&manifest_bytes(path)?, depot, id)?;
    let mut result = Vec::new();
    for mut file in payload.files {
        let name = file.path.replace('\\', "/");
        if file.flags & 64 != 0 || !safe_name(&name) || file.size > 4 << 30 {
            continue;
        }
        file.chunks.sort_unstable_by_key(|c| c.offset);
        let mut offset = 0;
        for c in &file.chunks {
            if c.offset != offset || c.hash.len() != 20 || !(1..=1_048_576).contains(&c.size) {
                return None;
            }
            offset += u64::from(c.size);
        }
        if offset != file.size {
            return None;
        }
        result.push((name, file.chunks));
    }
    Some(result)
}

pub fn manifest(path: &Path, depot: u32, id: u64) -> Option<(Vec<Item>, Vec<u8>)> {
    let bytes = manifest_bytes(path)?;
    parse_manifest(&bytes, depot, id).map(|items| (items, bytes))
}

pub fn list(
    release: Release,
    mut load: impl FnMut(u32, u64) -> Result<Vec<Item>, String>,
) -> Result<Vec<Item>, String> {
    if release == PINNED {
        return pinned();
    }
    let mut unique = BTreeMap::new();
    for (depot, id) in DEPOTS.into_iter().zip(release.manifests) {
        for entry in load(depot, id)? {
            if let Some(old) = unique.insert(entry.path.to_ascii_lowercase(), entry.clone()) {
                if old.hash != entry.hash || old.size != entry.size {
                    return Err("Манифесты Steam расходятся. Повторите проверку.".into());
                }
            }
        }
    }
    for required in [
        "gmod_win64.exe",
        "garrysmod/gameinfo.txt",
        "bin/win64/engine.dll",
        "bin/win64/steam_api64.dll",
        "garrysmod/bin/win64/client.dll",
        "garrysmod/bin/win64/lua_shared.dll",
    ] {
        if !unique.contains_key(required) {
            return Err(format!("В версии Steam нет {required}. Обновите Hub."));
        }
    }
    Ok(unique.into_values().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_build_has_no_player_files() {
        let files = pinned().unwrap();
        assert_eq!(files.len(), 2854);
        assert_eq!(files.iter().map(|f| f.size).sum::<u64>(), 7_283_222_299);
        let mut paths = std::collections::HashSet::new();
        for f in files {
            assert!(paths.insert(f.path.to_ascii_lowercase()));
            assert!(
                !f.path.starts_with("garrysmod/data/")
                    && !f.path.ends_with(".db")
                    && !f.path.ends_with("cfg/config.cfg")
            );
        }
        assert!(paths.contains("bin/win64/gmod.exe"));
    }
    #[test]
    fn reject_unsafe_names_and_truncated_blocks() {
        for name in [
            "bin/../../x",
            "bin/CON.dat",
            "bin/.",
            "garrysmod/one;two",
            "bin/y/*.exe",
            "C:/bad",
            "//host/dir",
            "bin/a:b",
            "bin/hello +quit",
            "bin/a//b",
            "bin\\foo",
            "bin/file. ",
            "garrysmod/lpt4.txt",
            "bin/ok\n",
        ] {
            assert!(!safe_name(name), "{name}");
        }
        assert!(safe_name("garrysmod/settings/presets/a b.txt"));
        assert!(parse_manifest(&[208, 23, 246, 113, 255, 255, 255, 255], 4001, 1).is_none());
    }
    #[test]
    fn bytes_must_match_size_and_digest() {
        let f = Item {
            depot: 4001,
            size: 3,
            path: "bin/a".into(),
            hash: format!("{:x}", Sha256::digest(b"abc")),
        };
        assert!(f.verify(&b"abc"[..]).unwrap());
        for corrupt in ["ab", "abd", "abcd"] {
            assert!(!f.verify(corrupt.as_bytes()).unwrap());
        }
    }
}
