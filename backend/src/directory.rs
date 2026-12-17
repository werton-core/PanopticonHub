use serde_json::{json, Value};
use std::{
    collections::HashSet,
    net::SocketAddrV4,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const CATEGORIES: &[&str] = &["lobby", "game", "story", "media", "other", "test"];
const MAX_RESPONSE: usize = 1024 * 1024;
const MAX_SHINRI_SERVERS: usize = 256;
const MAX_DIRECTORY_AGE: Duration = Duration::from_secs(10 * 60);
const MAX_PANOPTICON_AGE: Duration = Duration::from_secs(2 * 60);
const PANOPTICON_URL: &str = "https://panopticon-trial.ru/public/servers";
const SHINRI_CIS_URL: &str = "https://shinri-trial.ru/api/servers";
const SHINRI_GLOBAL_URL: &str = "https://shinri-trial.com/api/servers";
pub const REGIONS: [&str; 2] = ["cis", "global"];
pub const WEB_TTL: Duration = Duration::from_secs(22);

pub fn public_url(region: &str) -> Option<&'static str> {
    match region {
        "cis" => Some(SHINRI_CIS_URL),
        "global" => Some(SHINRI_GLOBAL_URL),
        _ => None,
    }
}

pub fn web_request(pid: u32, region: &str) -> Vec<u16> {
    format!("Local\\PanopticonHub.Directory.{pid}.{region}\0")
        .encode_utf16()
        .collect()
}

pub fn web_cache(region: &str) -> Option<&'static str> {
    match region {
        "cis" => Some("shinri-servers-cis.json"),
        "global" => Some("shinri-servers-global.json"),
        _ => None,
    }
}
const LOBBY: &[&str] = &["45.11.16.75:27713"];
const GAMES: &[&str] = &[
    "169.58.64.34:27025",
    "169.58.64.34:27035",
    "169.58.64.34:27045",
    "169.58.64.34:27055",
];

pub fn plan(project: &str, region: &str, category: &str) -> Option<Value> {
    match (project, region, category) {
        ("panopticon", "global", "lobby" | "game" | "fast_game") => {
            Some(json!({"status": "noGlobal"}))
        }
        ("panopticon", "cis", "lobby") => Some(json!({"addresses": LOBBY})),
        ("panopticon", "cis", "game" | "fast_game") => {
            Some(json!({"url": PANOPTICON_URL, "addresses": GAMES}))
        }
        ("shinri", "cis" | "global", category) if CATEGORIES.contains(&category) => {
            let url = public_url(region)?;
            Some(json!({
                "url": url,
                "fallbackUrl": PANOPTICON_URL,
                "addresses": [],
            }))
        }
        _ => None,
    }
}

pub fn parse(body: &[u8], url: &str) -> Option<Value> {
    parse_at(body, url, SystemTime::now())
}

fn parse_at(body: &[u8], url: &str, now: SystemTime) -> Option<Value> {
    if body.len() > MAX_RESPONSE {
        return None;
    }
    let response: Value = serde_json::from_slice(body).ok()?;
    match url {
        "cache" => parse_cache(&response, now),
        SHINRI_CIS_URL | SHINRI_GLOBAL_URL => {
            let region = if url == SHINRI_CIS_URL {
                "ru"
            } else {
                "global"
            };
            if response.get("region").is_some_and(|value| value != region) {
                return None;
            }
            let timestamp = response["updatedAt"].as_u64()?;
            if !fresh(timestamp, now, MAX_DIRECTORY_AGE) {
                return None;
            }
            parse_shinri(&response, timestamp)
        }
        PANOPTICON_URL => parse_mirror(&response, now),
        _ => None,
    }
}

fn catalog_time(timestamp: u64, now: SystemTime) -> Option<u64> {
    let updated = UNIX_EPOCH.checked_add(Duration::from_millis(timestamp))?;
    (timestamp > 0 && updated <= now.checked_add(MAX_DIRECTORY_AGE)?).then_some(timestamp)
}

fn parse_cache(response: &Value, now: SystemTime) -> Option<Value> {
    let timestamp = catalog_time(response["catalogUpdatedAt"].as_u64()?, now)?;
    let mut groups = json!({});
    let mut seen = HashSet::new();
    for &category in CATEGORIES {
        let rows = &response["groups"][category];
        let mut valid = Vec::new();
        // GLua может записать пустую таблицу как пустой объект JSON.
        if !rows.as_object().is_some_and(|object| object.is_empty()) {
            for row in rows.as_array()? {
                let address = row["address"]
                    .as_str()
                    .filter(|value| public_address(value))?;
                if !seen.insert(address) || seen.len() > MAX_SHINRI_SERVERS {
                    return None;
                }
                valid.push(json!({"address": address}));
            }
        }
        groups[category] = json!(valid);
    }
    Some(json!({"catalogUpdatedAt": timestamp, "groups": groups}))
}

fn parse_mirror(response: &Value, now: SystemTime) -> Option<Value> {
    let mut groups = response["checkedAt"]
        .as_u64()
        .and_then(|timestamp| parse_panopticon(&response["quickGames"], timestamp, now))
        .unwrap_or_else(|| json!({}));
    for (region, mirror_key) in [("cis", "ru"), ("global", "global")] {
        let catalog = &response["shinri"]["catalogs"][mirror_key];
        if catalog["region"] != mirror_key {
            continue;
        }
        // Зеркало может обновить онлайн, сохранив прежний список адресов.
        let timestamp = match catalog.get("catalogUpdatedAt") {
            Some(timestamp) => timestamp.as_u64(),
            None if catalog["onlineSource"] != "a2s" => catalog["updatedAt"].as_u64(),
            None => None,
        };
        let Some(timestamp) = timestamp.and_then(|timestamp| catalog_time(timestamp, now)) else {
            continue;
        };
        if let Some(catalog) = parse_shinri(catalog, timestamp) {
            groups["shinri"][region] = catalog;
        }
    }
    (!groups.as_object()?.is_empty()).then_some(groups)
}

fn parse_shinri(response: &Value, timestamp: u64) -> Option<Value> {
    let mut groups = json!({
        "lobby": [], "game": [], "story": [], "media": [], "other": [], "test": []
    });
    let mut seen = HashSet::new();
    let servers = response["servers"].as_array()?;
    if servers.len() > MAX_SHINRI_SERVERS {
        return None;
    }
    for server in servers {
        let Some(address) = server["address"]
            .as_str()
            .filter(|value| public_address(value))
        else {
            continue;
        };
        if !seen.insert(address) {
            continue;
        }
        let category = match (
            server["category"].as_str(),
            server["name"].as_str().unwrap_or(""),
        ) {
            (Some("test" | "t"), _) | (_, "Тест" | "Test") => "test",
            (_, name)
                if ["Тест ", "Тест#", "Тестовый ", "Test ", "Test#"]
                    .iter()
                    .any(|prefix| name.starts_with(prefix)) =>
            {
                "test"
            }
            (Some("lobby" | "l"), _) => "lobby",
            (Some("fast_game" | "f"), _) => "game",
            (Some("game" | "g" | "story"), _) => "story",
            (Some("media" | "m"), _) => "media",
            _ => "other",
        };
        groups[category]
            .as_array_mut()?
            .push(json!({"address": address}));
    }
    (servers.is_empty() || !seen.is_empty())
        .then_some(json!({"catalogUpdatedAt": timestamp, "groups": groups}))
}

fn fresh(timestamp: u64, now: SystemTime, max_age: Duration) -> bool {
    let Some(updated) = UNIX_EPOCH.checked_add(Duration::from_millis(timestamp)) else {
        return false;
    };
    now.duration_since(updated)
        .or_else(|_| updated.duration_since(now))
        .is_ok_and(|age| age <= max_age)
}

fn parse_panopticon(games: &Value, timestamp: u64, now: SystemTime) -> Option<Value> {
    if !fresh(timestamp, now, MAX_PANOPTICON_AGE) {
        return None;
    }
    let mut quick = Vec::new();
    let mut seen = HashSet::new();
    for row in games.as_array()? {
        let Some(address) = row["address"]
            .as_str()
            .filter(|address| GAMES.contains(address))
        else {
            continue;
        };
        let Some(name) = text(&row["name"], 512) else {
            continue;
        };
        if row["category"] == "fast_game" && seen.insert(address) {
            quick.push(json!({
                "address": address,
                "name": name,
                "map": text(&row["map"], 128),
                "players": count(&row["online"]),
                "maxplayers": count(&row["maxPlayers"]),
                "password": row["password"].as_bool(),
            }));
        }
    }
    Some(json!({"fast_game": quick}))
}

fn text(value: &Value, limit: usize) -> Option<&str> {
    let value = value.as_str()?.trim();
    (!value.is_empty() && value.len() <= limit && !value.chars().any(char::is_control))
        .then_some(value)
}

fn count(value: &Value) -> Option<u16> {
    value.as_u64()?.try_into().ok()
}

fn public_address(value: &str) -> bool {
    let Ok(address) = value.parse::<SocketAddrV4>() else {
        return false;
    };
    let [a, b, c, _] = address.ip().octets();
    address.port() > 0
        && (1..224).contains(&a)
        && !matches!(
            (a, b, c),
            (10 | 127, _, _)
                | (100, 64..=127, _)
                | (169, 254, _)
                | (172, 16..=31, _)
                | (192, 0, 0 | 2)
                | (192, 88, 99)
                | (192, 168, _)
                | (198, 18 | 19, _)
                | (198, 51, 100)
                | (203, 0, 113)
        )
        && address.to_string() == value
}

#[cfg(test)]
mod tests {
    use super::*;

    const UPDATED: u64 = 1_795_028_205_833;

    fn current_time() -> SystemTime {
        UNIX_EPOCH + Duration::from_millis(UPDATED)
    }

    #[test]
    fn groups_announced_addresses_in_order_without_api_server_details() {
        let body = json!({"updatedAt": UPDATED, "servers": [
            {"address": "185.71.66.87:28015", "name": "Lobby", "online": 0, "category": "lobby", "password": true},
            {"address": "185.71.66.87:28016", "name": "Fast", "online": null, "category": "fast_game"},
            {"address": "185.71.66.87:28017", "name": "Story", "online": 2, "category": "game"},
            {"address": "185.71.66.87:28018", "name": "Media", "online": 3, "category": "media"},
            {"address": "185.71.66.87:28019", "name": "Test #1", "online": 4, "category": "game"},
            {"address": "185.71.66.87:28020", "name": "Other", "online": 5},
            {"address": "185.71.66.87:28015", "name": "Duplicate", "online": 0, "category": "other"},
            {"address": "127.0.0.1:28016", "name": "Private", "online": 0, "category": "lobby"},
            {"address": "185.71.66.87:0", "name": "Invalid", "online": 0, "category": "lobby"},
            {"address": "185.71.66.87:28021", "category": "f"},
            {"address": "185.71.66.87:28022", "name": "Offline", "online": false, "category": "f"},
        ]});
        let catalog =
            parse_at(body.to_string().as_bytes(), SHINRI_CIS_URL, current_time()).unwrap();
        let groups = &catalog["groups"];
        for &category in CATEGORIES.iter().filter(|&&category| category != "game") {
            assert_eq!(groups[category].as_array().unwrap().len(), 1, "{category}");
        }
        assert_eq!(groups["lobby"][0], json!({"address": "185.71.66.87:28015"}));
        assert_eq!(
            groups["game"],
            json!([
                {"address": "185.71.66.87:28016"}, {"address": "185.71.66.87:28021"},
                {"address": "185.71.66.87:28022"}
            ])
        );
        assert!(parse(b"<html>Unavailable</html>", SHINRI_CIS_URL).is_none());
    }

    #[test]
    fn distinguishes_empty_current_data_from_stale_or_invalid_data() {
        let empty = json!({"updatedAt": UPDATED, "servers": []}).to_string();
        assert!(parse_at(empty.as_bytes(), SHINRI_CIS_URL, current_time()).is_some());
        assert!(parse_at(
            empty.as_bytes(),
            SHINRI_CIS_URL,
            current_time() + MAX_DIRECTORY_AGE * 2
        )
        .is_none());
        assert!(parse_at(empty.as_bytes(), PANOPTICON_URL, current_time()).is_none());
        let invalid = json!({"updatedAt": UPDATED, "servers": [
            {"address": "localhost:28015", "category": "f"}
        ]})
        .to_string();
        assert!(parse_at(invalid.as_bytes(), SHINRI_GLOBAL_URL, current_time()).is_none());
    }

    #[test]
    fn plans_queries_only_for_available_regions_and_categories() {
        assert_eq!(
            plan("panopticon", "global", "lobby").unwrap()["status"],
            "noGlobal"
        );
        assert!(plan("panopticon", "cis", "test").is_none());
        assert_eq!(
            plan("panopticon", "cis", "game").unwrap()["addresses"],
            json!(GAMES)
        );
        assert_eq!(
            plan("panopticon", "cis", "fast_game").unwrap()["url"],
            PANOPTICON_URL
        );
        for (region, url) in [("cis", SHINRI_CIS_URL), ("global", SHINRI_GLOBAL_URL)] {
            let plan = plan("shinri", region, "lobby").unwrap();
            assert_eq!(plan["url"], url);
            assert_eq!(plan["fallbackUrl"], PANOPTICON_URL);
            assert_eq!(plan["addresses"], json!([]));
        }
    }

    #[test]
    fn reads_current_panopticon_matches_without_claiming_unreported_slots() {
        let body = json!({"checkedAt": UPDATED, "quickGames": [
            {"address": GAMES[0], "name": "Quick game", "category": "fast_game", "online": null},
            {"address": GAMES[0], "name": "Duplicate", "category": "fast_game", "online": 22},
            {"address": GAMES[1], "name": "Private game", "category": "game", "online": 1},
            {"address": "127.0.0.1:27025", "name": "Unknown host", "category": "fast_game"},
        ]})
        .to_string();
        let rows = parse_at(body.as_bytes(), PANOPTICON_URL, current_time()).unwrap();
        assert_eq!(rows["fast_game"].as_array().unwrap().len(), 1);
        assert_eq!(rows["fast_game"][0]["address"], GAMES[0]);
        assert_eq!(rows["fast_game"][0]["players"], Value::Null);
        assert!(rows.get("game").is_none());
        assert!(parse_at(
            body.as_bytes(),
            PANOPTICON_URL,
            current_time() + MAX_PANOPTICON_AGE * 2
        )
        .is_none());
    }

    #[test]
    fn validates_each_mirrored_catalog_independently() {
        let mut body = json!({
            "checkedAt": UPDATED - 900_000, "quickGames": [],
            "shinri": {"catalogs": {
                "ru": {"region": "ru", "updatedAt": UPDATED, "catalogUpdatedAt": UPDATED - 900_000, "onlineSource": "a2s", "servers": [
                    {"address": "185.71.66.87:28016", "name": "CIS quick", "category": "f", "online": 3},
                    {"address": "192.168.1.1:28015", "name": "LAN", "category": "f", "online": 1}
                ]},
                "global": {"region": "global", "updatedAt": UPDATED, "servers": [
                    {"address": "203.23.179.220:27027", "name": "Global quick", "category": "f", "online": 6}
                ]}
            }}
        });
        let parsed = parse_at(body.to_string().as_bytes(), PANOPTICON_URL, current_time()).unwrap();
        assert!(parsed.get("fast_game").is_none());
        assert_eq!(
            parsed["shinri"]["cis"]["catalogUpdatedAt"],
            UPDATED - 900_000
        );
        assert_eq!(
            parsed["shinri"]["cis"]["groups"]["game"],
            json!([{"address": "185.71.66.87:28016"}])
        );
        assert_eq!(
            parsed["shinri"]["global"]["groups"]["game"],
            json!([{"address": "203.23.179.220:27027"}])
        );

        body["checkedAt"] = json!(UPDATED);
        body["shinri"]["catalogs"]["ru"]
            .as_object_mut()
            .unwrap()
            .remove("catalogUpdatedAt");
        body["shinri"]["catalogs"]["global"]["region"] = json!("ru");
        let parsed = parse_at(body.to_string().as_bytes(), PANOPTICON_URL, current_time()).unwrap();
        assert!(parsed.get("shinri").is_none());
        assert_eq!(parsed["fast_game"], json!([]));
    }

    #[test]
    fn revalidates_persisted_addresses_and_timestamp() {
        let mut cached = json!({"catalogUpdatedAt": UPDATED - 900_000, "groups": {
            "lobby": [{"address": "185.71.66.87:28016", "name": "Discard this", "players": 9000}],
            "game": {}, "story": [], "media": [], "test": [], "other": []
        }});
        let body = cached.to_string();
        let parsed = parse_at(body.as_bytes(), "cache", current_time()).unwrap();
        assert_eq!(
            parsed["groups"]["lobby"],
            json!([{"address": "185.71.66.87:28016"}])
        );
        assert_eq!(parsed["groups"]["game"], json!([]));

        cached["groups"]["game"] = json!([{"address": "185.71.66.87:28016"}]);
        assert!(parse_at(cached.to_string().as_bytes(), "cache", current_time()).is_none());
        cached["groups"]["game"] = json!([]);
        cached["catalogUpdatedAt"] = json!(UPDATED + 900_000);
        assert!(parse_at(cached.to_string().as_bytes(), "cache", current_time()).is_none());
    }

    #[test]
    fn rejects_special_purpose_and_noncanonical_addresses() {
        for address in [
            "100.64.0.1:27015",
            "169.254.169.254:80",
            "192.0.2.1:27015",
            "198.19.0.1:27015",
            "198.51.100.1:27015",
            "203.0.113.1:27015",
            "240.0.0.1:27015",
            "185.71.66.87:027015",
            "[2001:4860::1]:27015",
            "example.org:27015",
        ] {
            assert!(!public_address(address), "{address}");
        }
    }
}
