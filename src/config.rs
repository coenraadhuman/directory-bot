use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use log::{error, info, warn};

use crate::properties;

const CONFIGURATION_DIRECTORY: &str = "configuration.directory";
const DATABASE_CONNECTION: &str = "database.connection";
const SINGLE_EXECUTION: &str = "single.execution";
const AVOID_VALID_OVERWRITE: &str = "symlink.creation.avoid.valid.overwrite";
const SKIP_FILE_EXTENSIONS: &str = "skip.file.extensions";
const FILEBOT_RENAME_ENABLE: &str = "filebot.rename.enable";
const FILEBOT_RENAME_FORMAT: &str = "filebot.rename.format";
const FILEBOT_SKIP_RENAME_FAILED_FILES: &str = "filebot.skip.rename.failed.files";
const SOURCE_DIRECTORY: &str = "source.directory";
const TARGET_DIRECTORY: &str = "target.directory";

/// Every setting with its default. `a.b` is read from the environment as `DIRECTORY_BOT_A_B`.
const SETTINGS: [(&str, Option<&str>); 9] = [
    (CONFIGURATION_DIRECTORY, Some("/config")),
    (SINGLE_EXECUTION, Some("false")),
    (AVOID_VALID_OVERWRITE, Some("true")),
    (SKIP_FILE_EXTENSIONS, None),
    (FILEBOT_RENAME_ENABLE, Some("false")),
    (FILEBOT_RENAME_FORMAT, Some("{ plex.id }")),
    (FILEBOT_SKIP_RENAME_FAILED_FILES, Some("true")),
    (SOURCE_DIRECTORY, None),
    (TARGET_DIRECTORY, None),
];

#[derive(Debug)]
pub struct Config {
    pub configuration_directory: PathBuf,
    pub database_path: PathBuf,
    pub source_directory: PathBuf,
    pub target_directory: PathBuf,
    pub single_execution: bool,
    pub avoid_valid_overwrite: bool,
    pub skip_extensions: Vec<String>,
    pub filebot_rename: bool,
    pub filebot_format: String,
    pub filebot_skip_failed: bool,
}

impl Config {
    /// Precedence, lowest to highest: defaults, environment, `directory-bot.properties`.
    pub fn load() -> Result<Self> {
        let mut values = HashMap::new();

        for (key, default) in SETTINGS {
            let variable = environment_variable(key);
            if let Ok(value) = env::var(&variable) {
                info!("Property: {key} using environment value: {value}");
                values.insert(key.to_owned(), value);
            } else if let Some(default) = default {
                info!("Property: {key} using default value: {default}");
                values.insert(key.to_owned(), default.to_owned());
            }
        }

        let directory = PathBuf::from(&values[CONFIGURATION_DIRECTORY]);
        let database = directory.join("directory-bot.db");
        values.insert(
            DATABASE_CONNECTION.to_owned(),
            database.to_string_lossy().into_owned(),
        );

        if directory.exists() {
            let file = directory.join("directory-bot.properties");
            match fs::read(&file) {
                Ok(bytes) => {
                    let parsed = properties::parse(&bytes)
                        .with_context(|| format!("Invalid configuration file {}", file.display()))?;
                    values.extend(parsed);
                    info!("Ingested configuration file: {}", file.display());
                }
                Err(e) => error!("Could not load properties from file: {}: {e}", file.display()),
            }
        } else {
            warn!("No configuration file provided");
        }

        Self::from_values(&values)
    }

    fn from_values(values: &HashMap<String, String>) -> Result<Self> {
        let text = |key: &str| values.get(key).cloned().unwrap_or_default();
        let flag = |key: &str| text(key).eq_ignore_ascii_case("true");
        let directory = |key: &str| -> Result<PathBuf> {
            let value = values
                .get(key)
                .filter(|value| !value.is_empty())
                .with_context(|| format!("Please provide {key} or {}", environment_variable(key)))?;
            normalise(Path::new(value))
        };

        let source_directory = directory(SOURCE_DIRECTORY)?;
        let target_directory = directory(TARGET_DIRECTORY)?;
        ensure!(
            source_directory != target_directory,
            "Source and target directory are both {}",
            source_directory.display()
        );

        let connection = text(DATABASE_CONNECTION);
        Ok(Self {
            configuration_directory: text(CONFIGURATION_DIRECTORY).into(),
            // Files written for the Java version may hold a JDBC URL.
            database_path: connection
                .strip_prefix("jdbc:sqlite:")
                .unwrap_or(&connection)
                .into(),
            source_directory,
            target_directory,
            single_execution: flag(SINGLE_EXECUTION),
            avoid_valid_overwrite: flag(AVOID_VALID_OVERWRITE),
            skip_extensions: text(SKIP_FILE_EXTENSIONS)
                .split(',')
                .filter(|extension| !extension.is_empty())
                .map(str::to_owned)
                .collect(),
            filebot_rename: flag(FILEBOT_RENAME_ENABLE),
            filebot_format: text(FILEBOT_RENAME_FORMAT),
            filebot_skip_failed: flag(FILEBOT_SKIP_RENAME_FAILED_FILES),
        })
    }
}

fn environment_variable(key: &str) -> String {
    format!("DIRECTORY_BOT_{}", key.replace('.', "_").to_uppercase())
}

/// Absolute, without trailing or duplicate slashes: symlink targets are compared textually.
fn normalise(path: &Path) -> Result<PathBuf> {
    Ok(std::path::absolute(path)?.components().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values(extra: &[(&str, &str)]) -> HashMap<String, String> {
        [("source.directory", "/s"), ("target.directory", "/t")]
            .iter()
            .chain(extra)
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn maps_keys_to_the_documented_environment_variables() {
        assert_eq!(
            environment_variable(AVOID_VALID_OVERWRITE),
            "DIRECTORY_BOT_SYMLINK_CREATION_AVOID_VALID_OVERWRITE"
        );
    }

    #[test]
    fn normalises_directories_and_strips_jdbc_prefix() {
        let config = Config::from_values(&values(&[
            ("source.directory", "/data//media/"),
            ("database.connection", "jdbc:sqlite:/config/x.db"),
        ]))
        .unwrap();
        assert_eq!(config.source_directory.to_str(), Some("/data/media"));
        assert_eq!(config.database_path.to_str(), Some("/config/x.db"));
    }

    #[test]
    fn empty_skip_list_skips_nothing() {
        let config = Config::from_values(&values(&[("skip.file.extensions", "")])).unwrap();
        assert!(config.skip_extensions.is_empty());
    }

    #[test]
    fn rejects_missing_or_identical_directories() {
        assert!(Config::from_values(&HashMap::new()).is_err());
        assert!(Config::from_values(&values(&[("target.directory", "/s/")])).is_err());
    }
}
