use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use log::{info, warn};

use crate::properties;

const CONFIGURATION_DIRECTORY: &str = "configuration.directory";
const SINGLE_EXECUTION: &str = "single.execution";
const AVOID_VALID_OVERWRITE: &str = "symlink.creation.avoid.valid.overwrite";
const SKIP_FILE_EXTENSIONS: &str = "skip.file.extensions";
const SOURCE_DIRECTORY: &str = "source.directory";
const TARGET_DIRECTORY: &str = "target.directory";

/// Every setting with its default. `a.b` is read from the environment as `DIRECTORY_BOT_A_B`.
const SETTINGS: [(&str, Option<&str>); 6] = [
    (CONFIGURATION_DIRECTORY, Some("/config")),
    (SINGLE_EXECUTION, Some("false")),
    (AVOID_VALID_OVERWRITE, Some("true")),
    (SKIP_FILE_EXTENSIONS, None),
    (SOURCE_DIRECTORY, None),
    (TARGET_DIRECTORY, None),
];

#[derive(Debug)]
pub struct Config {
    pub source_directory: PathBuf,
    pub target_directory: PathBuf,
    pub single_execution: bool,
    pub avoid_valid_overwrite: bool,
    pub skip_extensions: Vec<String>,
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

        let file = Path::new(&values[CONFIGURATION_DIRECTORY]).join("directory-bot.properties");
        match fs::read(&file) {
            Ok(bytes) => {
                let parsed = properties::parse(&bytes)
                    .with_context(|| format!("Invalid configuration file {}", file.display()))?;
                for (key, _) in &parsed {
                    if !SETTINGS.iter().any(|(known, _)| known == key) {
                        warn!(
                            "Unknown property: {key} in configuration file: {}",
                            file.display()
                        );
                    }
                }
                values.extend(parsed);
                info!("Ingested configuration file: {}", file.display());
            }
            Err(e) if e.kind() == ErrorKind::NotFound => info!("No configuration file: {}", file.display()),
            Err(e) => {
                return Err(e)
                    .with_context(|| format!("Could not read configuration file {}", file.display()));
            }
        }

        Self::from_values(&values)
    }

    fn from_values(values: &HashMap<String, String>) -> Result<Self> {
        let text = |key: &str| values.get(key).cloned().unwrap_or_default();
        let flag = |key: &str| parse_flag(key, &text(key));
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

        Ok(Self {
            source_directory,
            target_directory,
            single_execution: flag(SINGLE_EXECUTION)?,
            avoid_valid_overwrite: flag(AVOID_VALID_OVERWRITE)?,
            skip_extensions: text(SKIP_FILE_EXTENSIONS)
                .split(',')
                .filter(|extension| !extension.is_empty())
                .map(str::to_owned)
                .collect(),
        })
    }
}

/// Rejects anything else, because a typo must not silently switch off a safeguard.
fn parse_flag(key: &str, text: &str) -> Result<bool> {
    match text.trim().to_ascii_lowercase().as_str() {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => bail!("{key} must be true or false, not: {text:?}"),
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
        [
            ("source.directory", "/s"),
            ("target.directory", "/t"),
            ("single.execution", "false"),
            ("symlink.creation.avoid.valid.overwrite", "true"),
        ]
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
    fn normalises_directories() {
        let config = Config::from_values(&values(&[("source.directory", "/data//media/")])).unwrap();
        assert_eq!(config.source_directory.to_str(), Some("/data/media"));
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

    #[test]
    fn flags_ignore_case_and_surrounding_blanks() {
        for (text, expected) in [
            ("true ", true),
            (" TRUE", true),
            ("false ", false),
            ("False", false),
        ] {
            let config = Config::from_values(&values(&[(AVOID_VALID_OVERWRITE, text)])).unwrap();
            assert_eq!(config.avoid_valid_overwrite, expected, "{text:?}");
        }
    }

    #[test]
    fn rejects_flags_that_are_not_true_or_false() {
        for text in ["yes", "1", ""] {
            let error = Config::from_values(&values(&[(AVOID_VALID_OVERWRITE, text)])).unwrap_err();
            assert!(error.to_string().contains(AVOID_VALID_OVERWRITE), "{error}");
        }
    }
}
