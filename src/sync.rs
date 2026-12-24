use std::ffi::{OsStr, OsString};
use std::fs::{self, File, FileTimes, OpenOptions};
use std::io;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use log::{error, info, warn};
use walkdir::WalkDir;

use crate::config::Config;
use crate::filebot::Filebot;

pub struct Syncer<'a> {
    config: &'a Config,
    filebot: Option<&'a Filebot>,
    stop: &'a AtomicBool,
}

impl<'a> Syncer<'a> {
    pub fn new(config: &'a Config, filebot: Option<&'a Filebot>, stop: &'a AtomicBool) -> Self {
        Self {
            config,
            filebot,
            stop,
        }
    }

    pub fn run(&self) {
        let source = &self.config.source_directory;
        let target = &self.config.target_directory;

        // Without this a source that is not mounted yet makes every symlink look invalid, and the
        // clean-up below would empty the target directory.
        if let Err(e) = fs::read_dir(source) {
            error!(
                "Skipping sync, source directory: {} is not readable: {e}",
                source.display()
            );
            return;
        }

        self.for_each_file(source, target, |file| self.link_into_target(file));
        // Only moves the file; the next run creates its symlink.
        self.for_each_file(target, source, |file| self.move_into_source(file));
        self.for_each_file(target, source, remove_if_dangling);
    }

    /// Visits everything below `root` that is not a directory. `exclude` is not entered, for setups
    /// where one directory lives inside the other.
    fn for_each_file(&self, root: &Path, exclude: &Path, action: impl Fn(&Path)) {
        let entries = WalkDir::new(root)
            .sort_by_file_name()
            .into_iter()
            .filter_entry(|entry| entry.path() != exclude);

        for entry in entries {
            if self.stop.load(Ordering::Relaxed) {
                return;
            }
            match entry {
                // `is_dir` follows symlinks: symlinked directories are left alone as well.
                Ok(entry) if entry.path().is_dir() || self.is_skipped(entry.path()) => {}
                Ok(entry) => action(entry.path()),
                Err(e) => warn!("Could not read below: {}: {e}", root.display()),
            }
        }
    }

    fn is_skipped(&self, file: &Path) -> bool {
        let name = file.file_name().unwrap_or_default().as_bytes();
        let matched = self
            .config
            .skip_extensions
            .iter()
            .find(|extension| name.ends_with(extension.as_bytes()));

        if let Some(extension) = matched {
            info!("Skipping extension: {extension} for file: {}", file.display());
        }
        matched.is_some()
    }

    fn link_into_target(&self, source_file: &Path) {
        if is_missing(source_file) {
            warn!(
                "Skipping source file: {}, it is an invalid symlink or was removed",
                source_file.display()
            );
            return;
        }

        let renamed = self
            .filebot
            .and_then(|filebot| filebot.renamed_path(source_file, &self.config.target_directory));
        if self.filebot.is_some() && self.config.filebot_skip_failed && renamed.is_none() {
            error!("Could not rename: {}", source_file.display());
            return;
        }

        let Some(link) = renamed.or_else(|| {
            rebase(
                source_file,
                &self.config.source_directory,
                &self.config.target_directory,
            )
        }) else {
            return;
        };

        info!(
            "Processing source file: {} with determined symlink: {}",
            source_file.display(),
            link.display()
        );
        if let Err(e) = create_symlink(source_file, &link, self.config.avoid_valid_overwrite) {
            error!(
                "Could not create symlink: {} for source file: {}: {e}",
                link.display(),
                source_file.display()
            );
        }
    }

    fn move_into_source(&self, target_file: &Path) {
        if !fs::symlink_metadata(target_file).is_ok_and(|metadata| metadata.is_file()) {
            return;
        }
        let Some(destination) = rebase(
            target_file,
            &self.config.target_directory,
            &self.config.source_directory,
        ) else {
            return;
        };

        info!(
            "Processing existing file: {} in target directory that should be moved to source directory: {}",
            target_file.display(),
            destination.display()
        );
        let result = create_parent(&destination).and_then(|()| move_file(target_file, &destination));
        if let Err(e) = result {
            error!(
                "Could not move file: {} in target directory to source directory: {}: {e}",
                target_file.display(),
                destination.display()
            );
        }
    }
}

fn rebase(file: &Path, from: &Path, to: &Path) -> Option<PathBuf> {
    file.strip_prefix(from).ok().map(|relative| to.join(relative))
}

fn create_symlink(source_file: &Path, wanted: &Path, avoid_overwrite: bool) -> io::Result<()> {
    create_parent(wanted)?;

    let mut link = wanted.to_owned();
    if points_elsewhere(&link, source_file) && avoid_overwrite && !is_missing(&link) {
        link.set_file_name(clash_name(wanted.file_name().unwrap_or_default(), source_file));
    }

    match fs::read_link(&link) {
        Ok(existing) if existing == source_file => {
            info!(
                "Skipping creation of symlink: {}, already exists for source file: {}",
                link.display(),
                source_file.display()
            );
            return Ok(());
        }
        // Never replaces a valid symlink under its clash name; creation below then reports it.
        Ok(_) if is_missing(&link) || !avoid_overwrite => {
            warn!(
                "Symlink: {} is invalid or has an incorrect target, removing it",
                link.display()
            );
            fs::remove_file(&link)?;
        }
        // Absent, or a regular file which `symlink` refuses to replace.
        _ => {}
    }

    symlink(source_file, &link)?;
    info!(
        "Created symlink: {} for source file: {}",
        link.display(),
        source_file.display()
    );
    Ok(())
}

fn points_elsewhere(link: &Path, source_file: &Path) -> bool {
    fs::read_link(link).is_ok_and(|existing| existing != source_file)
}

/// `name.ext` becomes `name - <md5 of source path>.ext`. Must stay stable between versions, or
/// existing symlinks would be created a second time under a new name.
fn clash_name(file_name: &OsStr, source_file: &Path) -> OsString {
    let name = file_name.as_bytes();
    let dot = name.iter().rposition(|&byte| byte == b'.').unwrap_or(name.len());
    let checksum = format!(" - {:x}", md5::compute(source_file.as_os_str().as_bytes()));
    OsString::from_vec([&name[..dot], checksum.as_bytes(), &name[dot..]].concat())
}

fn remove_if_dangling(file: &Path) {
    if file.is_symlink() && is_missing(file) {
        info!("Found invalid symlink: {} removing it", file.display());
        if let Err(e) = fs::remove_file(file) {
            error!("Could not remove invalid symlink: {}: {e}", file.display());
        }
    }
}

/// Whether the file, after following symlinks, is known not to exist. Other failures, such as a
/// lack of permission or an I/O error, do not count: they must not get symlinks removed.
fn is_missing(file: &Path) -> bool {
    matches!(file.try_exists(), Ok(false))
}

fn create_parent(file: &Path) -> io::Result<()> {
    match file.parent() {
        Some(parent) if !parent.exists() => {
            fs::create_dir_all(parent)?;
            info!(
                "Created missing root directory: {} for: {}",
                parent.display(),
                file.display()
            );
            Ok(())
        }
        _ => Ok(()),
    }
}

/// Moves without ever replacing an existing destination, also between file systems.
fn move_file(from: &Path, to: &Path) -> io::Result<()> {
    // `rename` silently replaces its destination, so check first.
    if fs::symlink_metadata(to).is_ok() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "destination already exists",
        ));
    }
    match fs::rename(from, to) {
        Err(e) if e.kind() == io::ErrorKind::CrossesDevices => copy_then_remove(from, to),
        result => result,
    }
}

fn copy_then_remove(from: &Path, to: &Path) -> io::Result<()> {
    let mut reader = File::open(from)?;
    let mut writer = OpenOptions::new().write(true).create_new(true).open(to)?;

    let result = (|| {
        io::copy(&mut reader, &mut writer)?;
        let metadata = reader.metadata()?;
        writer.set_permissions(metadata.permissions())?;
        writer.set_times(
            FileTimes::new()
                .set_accessed(metadata.accessed()?)
                .set_modified(metadata.modified()?),
        )?;
        // The original is about to go: make sure the copy is on disk.
        writer.sync_all()?;
        fs::remove_file(from)
    })();

    if result.is_err() {
        // The original is still there; do not leave a partial copy that would block a retry.
        let _ = fs::remove_file(to);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clash_name_matches_the_java_version() {
        // printf /s/b/x.mkv | md5sum
        let sum = format!("{:x}", md5::compute("/s/b/x.mkv"));
        let name = |file: &str| {
            clash_name(OsStr::new(file), Path::new("/s/b/x.mkv"))
                .into_string()
                .unwrap()
        };
        assert_eq!(name("a.b.mkv"), format!("a.b - {sum}.mkv"));
        assert_eq!(name("plain"), format!("plain - {sum}"));
        assert_eq!(name(".hidden"), format!(" - {sum}.hidden"));
    }

    #[test]
    fn rebase_only_touches_the_leading_directory() {
        assert_eq!(
            rebase(
                Path::new("/data/tv/data/x"),
                Path::new("/data"),
                Path::new("/links")
            ),
            Some(PathBuf::from("/links/tv/data/x"))
        );
    }

    #[test]
    fn moving_never_replaces_the_destination() {
        let dir = tempfile::tempdir().unwrap();
        let (from, to) = (dir.path().join("from"), dir.path().join("to"));
        fs::write(&from, "new").unwrap();
        fs::write(&to, "old").unwrap();

        assert!(move_file(&from, &to).is_err());
        assert!(copy_then_remove(&from, &to).is_err());
        assert_eq!(fs::read_to_string(&from).unwrap(), "new");
        assert_eq!(fs::read_to_string(&to).unwrap(), "old");
    }

    #[test]
    fn copying_between_file_systems_keeps_content_and_metadata() {
        let dir = tempfile::tempdir().unwrap();
        let (from, to) = (dir.path().join("from"), dir.path().join("to"));
        fs::write(&from, "content").unwrap();
        let before = fs::metadata(&from).unwrap();

        copy_then_remove(&from, &to).unwrap();
        let after = fs::metadata(&to).unwrap();
        assert!(!from.exists());
        assert_eq!(fs::read_to_string(&to).unwrap(), "content");
        assert_eq!(after.modified().unwrap(), before.modified().unwrap());
        assert_eq!(after.permissions(), before.permissions());
    }
}
