use oa_database::{Database, DatabaseStatus, database_file_path};
use serde_json::Value;
use std::fs;
use std::path::Path;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AppMode {
    #[default]
    Run,
    Demo,
}

impl AppMode {
    pub fn from_config(path: &Path) -> Self {
        let Ok(contents) = fs::read_to_string(path) else {
            return Self::Run;
        };
        let Ok(config) = serde_json::from_str::<Value>(&contents) else {
            return Self::Run;
        };

        let configured_mode = config
            .get("mode")
            .and_then(Value::as_str)
            .or_else(|| config.get("dashboard_window").and_then(Value::as_str));

        match configured_mode
            .map(str::trim)
            .map(str::to_ascii_lowercase)
            .as_deref()
        {
            Some("demo") => Self::Demo,
            _ => Self::Run,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Run => "RUN",
            Self::Demo => "DEMO",
        }
    }
}

#[derive(Debug)]
pub enum StartupDatabaseState {
    Missing,
    Ready(DatabaseStatus),
    Invalid(String),
}

pub fn inspect_database(directory: &Path) -> StartupDatabaseState {
    let path = database_file_path(directory);
    if !path.exists() {
        return StartupDatabaseState::Missing;
    }

    let result = Database::open(&path).and_then(|database| database.status());
    match result {
        Ok(status) if status.schema_ok && status.has_primary_user => {
            StartupDatabaseState::Ready(status)
        }
        Ok(_) => StartupDatabaseState::Invalid(
            "The existing database is missing required schema or Admin user data.".to_owned(),
        ),
        Err(error) => StartupDatabaseState::Invalid(error.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn config_path() -> std::path::PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after the Unix epoch")
            .as_nanos();
        std::env::temp_dir().join(format!("oa-config-test-{unique}.json"))
    }

    #[test]
    fn invalid_or_missing_mode_defaults_to_run() {
        let path = config_path();
        assert_eq!(AppMode::from_config(&path), AppMode::Run);
        fs::write(&path, r#"{"dashboard_window":"production"}"#)
            .expect("test config should be written");
        assert_eq!(AppMode::from_config(&path), AppMode::Run);
        fs::remove_file(path).expect("test config should be removed");
    }

    #[test]
    fn demo_mode_respects_the_existing_dashboard_window_setting() {
        let path = config_path();
        fs::write(&path, r#"{"dashboard_window":"demo"}"#).expect("test config should be written");
        assert_eq!(AppMode::from_config(&path), AppMode::Demo);
        fs::remove_file(path).expect("test config should be removed");
    }
}
