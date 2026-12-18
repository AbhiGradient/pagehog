use std::collections::BTreeMap;

use crate::error::{AppError, Result};
use crate::storage::Database;

pub struct SettingSpec {
    pub key: &'static str,
    pub default: &'static str,
    pub allowed: &'static [&'static str],
}

pub const SETTINGS: &[SettingSpec] = &[
    SettingSpec {
        key: "theme",
        default: "system",
        allowed: &["system", "dark", "light"],
    },
    SettingSpec {
        key: "sidebar_collapsed",
        default: "false",
        allowed: &["true", "false"],
    },
    SettingSpec {
        key: "recent_limit",
        default: "10",
        allowed: &["5", "10", "20"],
    },
];

fn spec(key: &str) -> Result<&'static SettingSpec> {
    SETTINGS
        .iter()
        .find(|spec| spec.key == key)
        .ok_or_else(|| AppError::InvalidInput(format!("unknown setting {key}")))
}

pub fn validate(key: &str, value: &str) -> Result<()> {
    let spec = spec(key)?;
    if spec.allowed.contains(&value) {
        Ok(())
    } else {
        Err(AppError::InvalidInput(format!(
            "{value} is not a valid value for {key}"
        )))
    }
}

pub fn load_all(database: &Database) -> Result<BTreeMap<String, String>> {
    let mut values = BTreeMap::new();
    for spec in SETTINGS {
        let stored = database.get_setting(spec.key)?;
        let value = stored
            .filter(|candidate| spec.allowed.contains(&candidate.as_str()))
            .unwrap_or_else(|| spec.default.to_string());
        values.insert(spec.key.to_string(), value);
    }
    Ok(values)
}

pub fn save(database: &Database, key: &str, value: &str) -> Result<BTreeMap<String, String>> {
    validate(key, value)?;
    database.set_setting(key, value)?;
    load_all(database)
}

pub fn recent_limit(database: &Database) -> usize {
    load_all(database)
        .ok()
        .and_then(|values| values.get("recent_limit").and_then(|v| v.parse().ok()))
        .unwrap_or(10)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn database() -> Database {
        Database::open_in_memory().unwrap()
    }

    #[test]
    fn defaults_are_returned_for_a_fresh_database() {
        let values = load_all(&database()).unwrap();
        assert_eq!(values["theme"], "system");
        assert_eq!(values["sidebar_collapsed"], "false");
        assert_eq!(values["recent_limit"], "10");
    }

    #[test]
    fn saved_values_persist_across_reopen() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.db");
        save(&Database::open(&path).unwrap(), "theme", "dark").unwrap();
        let reopened = Database::open(&path).unwrap();
        assert_eq!(load_all(&reopened).unwrap()["theme"], "dark");
    }

    #[test]
    fn unknown_keys_and_invalid_values_are_rejected_without_writing() {
        let db = database();
        assert!(matches!(
            save(&db, "wallpaper", "x"),
            Err(AppError::InvalidInput(_))
        ));
        assert!(matches!(
            save(&db, "theme", "purple"),
            Err(AppError::InvalidInput(_))
        ));
        assert_eq!(db.get_setting("theme").unwrap(), None);
    }

    #[test]
    fn a_corrupted_stored_value_falls_back_to_the_default() {
        let db = database();
        db.set_setting("theme", "neon").unwrap();
        assert_eq!(load_all(&db).unwrap()["theme"], "system");
    }

    #[test]
    fn recent_limit_follows_the_setting() {
        let db = database();
        assert_eq!(recent_limit(&db), 10);
        save(&db, "recent_limit", "5").unwrap();
        assert_eq!(recent_limit(&db), 5);
    }
}
