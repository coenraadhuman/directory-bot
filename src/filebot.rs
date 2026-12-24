use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::LazyLock;

use log::{error, info};
use regex::Regex;

use crate::persistence::RenameStore;

const DATABASES: [&str; 4] = ["TheTVDB", "TheMovieDB", "AniDB", "TheMovieDB::TV"];

static FROM_TO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"from \[(.+)] to \[(.+)]").expect("valid pattern"));
static SKIPPED_BECAUSE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"Skipped \[(.+)] because \[(.+)]").expect("valid pattern"));

pub struct Filebot {
    format: String,
    store: RenameStore,
}

impl Filebot {
    pub fn new(format: String, store: RenameStore) -> Self {
        Self { format, store }
    }

    pub fn activate(&self, configuration_directory: &Path) {
        let license = configuration_directory.join("license.psm");
        match run([OsStr::new("--license"), license.as_os_str()]) {
            Ok(lines) => lines.iter().for_each(|line| info!("{line}")),
            Err(e) => error!("Executing filebot: {e}"),
        }
    }

    /// The path FileBot would give this file, from the database if it was looked up before.
    pub fn renamed_path(&self, file: &Path, target_directory: &Path) -> Option<PathBuf> {
        let file_name = file.file_name()?.to_string_lossy();

        match self.store.find(&file_name) {
            Ok(Some(stored)) => return Some(stored.into()),
            Ok(None) => {}
            Err(e) => {
                error!("Could not look up rename of: {file_name}: {e}");
                return None;
            }
        }

        let renamed = DATABASES
            .iter()
            .find_map(|database| self.query(file, target_directory, database))?;

        if let Err(e) = self.store.save(&file_name, &renamed) {
            error!("Could not store rename of: {file_name}: {e}");
        }
        Some(renamed.into())
    }

    fn query(&self, file: &Path, target_directory: &Path, database: &str) -> Option<String> {
        // `--action test` only reports the new name; the bot creates the symlink itself.
        let lines = run([
            OsStr::new("-rename"),
            file.as_os_str(),
            OsStr::new("--action"),
            OsStr::new("test"),
            OsStr::new("--output"),
            target_directory.as_os_str(),
            OsStr::new("--format"),
            OsStr::new(&self.format),
            OsStr::new("--db"),
            OsStr::new(database),
        ])
        .inspect_err(|e| error!("Executing filebot: {e}"))
        .ok()?;

        lines.iter().find_map(|line| parse_renamed_path(line))
    }
}

/// Runs FileBot and returns the non-blank lines of its standard output.
fn run<const N: usize>(arguments: [&OsStr; N]) -> io::Result<Vec<String>> {
    let output = Command::new("filebot")
        .args(arguments)
        .stdin(Stdio::null())
        .output()?;
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(str::to_owned)
        .collect())
}

fn parse_renamed_path(line: &str) -> Option<String> {
    FROM_TO
        .captures(line)
        .or_else(|| SKIPPED_BECAUSE.captures(line))
        .map(|captures| captures[2].to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_new_path_from_filebot_output() {
        assert_eq!(
            parse_renamed_path("[TEST] from [/s/a [1080p].mkv] to [/t/A [2020]/A.mkv]").as_deref(),
            Some("/t/A [2020]/A.mkv")
        );
        assert_eq!(
            parse_renamed_path("Skipped [/s/a.mkv] because [/t/A.mkv] already exists").as_deref(),
            Some("/t/A.mkv")
        );
        assert_eq!(parse_renamed_path("Processed 0 files"), None);
    }
}
