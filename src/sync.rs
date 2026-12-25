use std::ffi::{OsStr, OsString};
use std::fs::{self, File, FileTimes, OpenOptions};
use std::io::{self, Read};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::{Context, Result, bail, ensure};
use log::{debug, error, info, warn};
use rustix::fs::{CWD, RenameFlags, renameat_with};
use rustix::io::Errno;
use walkdir::WalkDir;

use crate::config::Config;

/// Marks unfinished copies, which are never linked or moved.
const PARTIAL_PREFIX: &str = ".directory-bot-partial-";
/// How much is copied between two checks of the stop signal.
const COPY_CHUNK: u64 = 16 * 1024 * 1024;

pub struct Syncer<'a> {
    config: &'a Config,
    stop: &'a AtomicBool,
}

impl<'a> Syncer<'a> {
    pub fn new(config: &'a Config, stop: &'a AtomicBool) -> Self {
        Self { config, stop }
    }

    /// A file that fails does not keep the others from being synced, but does fail the sync.
    pub fn run(&self) -> Result<()> {
        let source = &self.config.source_directory;
        let target = &self.config.target_directory;

        // A source that is not mounted makes every symlink look invalid, and the clean-up below would
        // empty the target directory.
        let source_is_empty = is_empty(source).with_context(|| {
            format!(
                "Skipping sync, source directory: {} is not readable",
                source.display()
            )
        })?;
        if source_is_empty && self.target_links_into_source() {
            bail!(
                "Skipping sync, source directory: {} is empty while target directory: {} has symlinks into it, \
                 is it mounted?",
                source.display(),
                target.display()
            );
        }

        let failures = self.for_each_file(source, target, |file| self.link_into_target(file))
            // Only moves the file; the next run creates its symlink.
            + self.for_each_file(target, source, |file| self.move_into_source(file))
            + self.for_each_file(target, source, remove_if_dangling);
        ensure!(
            failures == 0,
            "Sync finished with {failures} failed file(s), see the log"
        );
        Ok(())
    }

    fn target_links_into_source(&self) -> bool {
        let source = &self.config.source_directory;
        WalkDir::new(&self.config.target_directory)
            .into_iter()
            .filter_entry(|entry| entry.path() != source)
            .filter_map(Result::ok)
            .any(|entry| fs::read_link(entry.path()).is_ok_and(|link| link.starts_with(source)))
    }

    /// Visits everything below `root` that is not a directory. `exclude` is not entered, for setups
    /// where one directory lives inside the other. Returns how many files failed.
    fn for_each_file(&self, root: &Path, exclude: &Path, action: impl Fn(&Path) -> Result<()>) -> usize {
        let entries = WalkDir::new(root)
            .sort_by_file_name()
            .into_iter()
            .filter_entry(|entry| entry.path() != exclude);

        let mut failures = 0;
        for entry in entries {
            if self.stop.load(Ordering::Relaxed) {
                break;
            }
            match entry {
                // `is_dir` follows symlinks: symlinked directories are left alone as well.
                Ok(entry) if entry.path().is_dir() || self.is_skipped(entry.path()) => {}
                Ok(entry) => {
                    if let Err(e) = action(entry.path()) {
                        error!("{e:#}");
                        failures += 1;
                    }
                }
                Err(e) => warn!("Could not read below: {}: {e}", root.display()),
            }
        }
        failures
    }

    fn is_skipped(&self, file: &Path) -> bool {
        let name = file.file_name().unwrap_or_default().as_bytes();
        if name.starts_with(PARTIAL_PREFIX.as_bytes()) {
            return true;
        }
        let matched = self
            .config
            .skip_extensions
            .iter()
            .find(|extension| name.ends_with(extension.as_bytes()));

        if let Some(extension) = matched {
            debug!("Skipping extension: {extension} for file: {}", file.display());
        }
        matched.is_some()
    }

    fn link_into_target(&self, source_file: &Path) -> Result<()> {
        if is_missing(source_file) {
            warn!(
                "Skipping source file: {}, it is an invalid symlink or was removed",
                source_file.display()
            );
            return Ok(());
        }

        let link = rebase(
            source_file,
            &self.config.source_directory,
            &self.config.target_directory,
        )?;
        debug!(
            "Processing source file: {} with determined symlink: {}",
            source_file.display(),
            link.display()
        );
        create_symlink(source_file, &link, self.config.avoid_valid_overwrite).with_context(|| {
            format!(
                "Could not create symlink: {} for source file: {}",
                link.display(),
                source_file.display()
            )
        })
    }

    fn move_into_source(&self, target_file: &Path) -> Result<()> {
        if !fs::symlink_metadata(target_file).is_ok_and(|metadata| metadata.is_file()) {
            return Ok(());
        }

        let destination = rebase(
            target_file,
            &self.config.target_directory,
            &self.config.source_directory,
        )?;
        info!(
            "Processing existing file: {} in target directory that should be moved to source directory: {}",
            target_file.display(),
            destination.display()
        );
        create_parent(&destination)
            .and_then(|()| move_file(target_file, &destination, self.stop))
            .with_context(|| {
                format!(
                    "Could not move file: {} in target directory to source directory: {}",
                    target_file.display(),
                    destination.display()
                )
            })
    }
}

fn is_empty(directory: &Path) -> io::Result<bool> {
    let first = fs::read_dir(directory)?.next().transpose()?;
    Ok(first.is_none())
}

fn rebase(file: &Path, from: &Path, to: &Path) -> Result<PathBuf> {
    let relative = file
        .strip_prefix(from)
        .with_context(|| format!("{} is not inside {}", file.display(), from.display()))?;
    Ok(to.join(relative))
}

fn create_symlink(source_file: &Path, wanted: &Path, avoid_overwrite: bool) -> io::Result<()> {
    create_parent(wanted)?;

    let mut link = wanted.to_owned();
    if points_elsewhere(&link, source_file) && avoid_overwrite && !is_missing(&link) {
        link.set_file_name(clash_name(wanted.file_name().unwrap_or_default(), source_file));
    }

    match fs::read_link(&link) {
        Ok(existing) if existing == source_file => {
            debug!(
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

fn remove_if_dangling(file: &Path) -> Result<()> {
    if file.is_symlink() && is_missing(file) {
        info!("Found invalid symlink: {} removing it", file.display());
        fs::remove_file(file)
            .with_context(|| format!("Could not remove invalid symlink: {}", file.display()))?;
    }
    Ok(())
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
fn move_file(from: &Path, to: &Path, stop: &AtomicBool) -> io::Result<()> {
    // Between file systems this fails before a pointless copy.
    ensure_absent(to)?;
    match rename_without_replacing(from, to) {
        Err(e) if e.kind() == io::ErrorKind::CrossesDevices => copy_then_remove(from, to, stop),
        result => result,
    }
}

/// Where a copy to `to` is built up. Derived from `to`, so a retry finds and replaces what a killed
/// run left behind, and hashed, so it never exceeds the file name limit.
fn partial_path(to: &Path) -> PathBuf {
    let checksum = md5::compute(to.as_os_str().as_bytes());
    to.with_file_name(format!("{PARTIAL_PREFIX}{checksum:x}"))
}

/// The copy only gets its final name once complete, so being killed halfway cannot leave a truncated
/// file that looks real.
fn copy_then_remove(from: &Path, to: &Path, stop: &AtomicBool) -> io::Result<()> {
    let partial = partial_path(to);
    remove_if_present(&partial)?;

    let result =
        copy_with_metadata(from, &partial, stop).and_then(|()| rename_without_replacing(&partial, to));
    if result.is_err() {
        // The original is still there, and the error that matters is already being returned.
        let _ = fs::remove_file(&partial);
        return result;
    }
    fs::remove_file(from)
}

fn copy_with_metadata(from: &Path, to: &Path, stop: &AtomicBool) -> io::Result<()> {
    let reader = File::open(from)?;
    let mut writer = OpenOptions::new().write(true).create_new(true).open(to)?;

    while io::copy(&mut (&reader).take(COPY_CHUNK), &mut writer)? > 0 {
        if stop.load(Ordering::Relaxed) {
            return Err(io::Error::other("stopped before the copy was complete"));
        }
    }

    let metadata = reader.metadata()?;
    writer.set_permissions(metadata.permissions())?;
    writer.set_times(
        FileTimes::new()
            .set_accessed(metadata.accessed()?)
            .set_modified(metadata.modified()?),
    )?;
    // The original is about to go: make sure the copy is on disk.
    writer.sync_all()
}

/// `fs::rename` silently replaces its destination; this lets the kernel refuse that atomically.
fn rename_without_replacing(from: &Path, to: &Path) -> io::Result<()> {
    match renameat_with(CWD, from, CWD, to, RenameFlags::NOREPLACE) {
        // Not every kernel and file system knows the flag, NFS for example.
        Err(Errno::INVAL | Errno::NOSYS | Errno::NOTSUP) => check_then_rename(from, to),
        result => Ok(result?),
    }
}

fn check_then_rename(from: &Path, to: &Path) -> io::Result<()> {
    ensure_absent(to)?;
    fs::rename(from, to)
}

fn ensure_absent(path: &Path) -> io::Result<()> {
    if fs::symlink_metadata(path).is_ok() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "destination already exists",
        ));
    }
    Ok(())
}

fn remove_if_present(file: &Path) -> io::Result<()> {
    match fs::remove_file(file) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;
    use std::thread;
    use std::time::{Duration, Instant};

    use super::*;

    static RUNNING: AtomicBool = AtomicBool::new(false);
    static STOPPED: AtomicBool = AtomicBool::new(true);

    #[test]
    fn clash_name_matches_the_java_version() {
        // printf /s/b/x.mkv | md5sum
        let sum = "8e321f4f720d3f02bc04e2f48a096e9a";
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
            )
            .unwrap(),
            PathBuf::from("/links/tv/data/x")
        );
    }

    #[test]
    fn moving_never_replaces_the_destination() {
        let dir = tempfile::tempdir().unwrap();
        let (from, to) = (dir.path().join("from"), dir.path().join("to"));
        fs::write(&from, "new").unwrap();
        fs::write(&to, "old").unwrap();

        assert!(move_file(&from, &to, &RUNNING).is_err());
        assert!(copy_then_remove(&from, &to, &RUNNING).is_err());
        assert_eq!(fs::read_to_string(&from).unwrap(), "new");
        assert_eq!(fs::read_to_string(&to).unwrap(), "old");
    }

    #[test]
    fn copying_between_file_systems_keeps_content_and_metadata() {
        let dir = tempfile::tempdir().unwrap();
        let (from, to) = (dir.path().join("from"), dir.path().join("to"));
        fs::write(&from, "content").unwrap();
        fs::set_permissions(&from, fs::Permissions::from_mode(0o600)).unwrap();
        let before = fs::metadata(&from).unwrap();

        copy_then_remove(&from, &to, &RUNNING).unwrap();
        let after = fs::metadata(&to).unwrap();
        assert!(!from.exists());
        assert_eq!(fs::read_to_string(&to).unwrap(), "content");
        assert_eq!(after.modified().unwrap(), before.modified().unwrap());
        assert_eq!(after.permissions(), before.permissions());
    }

    #[test]
    fn copy_appears_under_its_final_name_only_when_complete() {
        let dir = tempfile::tempdir().unwrap();
        let (from, to) = (dir.path().join("from"), dir.path().join("to"));
        // A named pipe lets the test hold the copy halfway.
        assert!(Command::new("mkfifo").arg(&from).status().unwrap().success());

        thread::scope(|scope| {
            let copy = scope.spawn(|| copy_then_remove(&from, &to, &RUNNING));
            let mut pipe = OpenOptions::new().write(true).open(&from).unwrap();
            pipe.write_all(b"first,").unwrap();

            let deadline = Instant::now() + Duration::from_secs(5);
            while fs::read(partial_path(&to)).unwrap_or_default() != b"first," {
                assert!(Instant::now() < deadline, "no partial copy");
                thread::sleep(Duration::from_millis(5));
            }
            assert!(!to.exists());

            pipe.write_all(b"second").unwrap();
            drop(pipe);
            copy.join().unwrap().unwrap();
        });
        assert_eq!(fs::read_to_string(&to).unwrap(), "first,second");
        assert!(!partial_path(&to).exists());
    }

    #[test]
    fn stopping_abandons_a_copy_without_leftovers() {
        let dir = tempfile::tempdir().unwrap();
        let (from, to) = (dir.path().join("from"), dir.path().join("to"));
        fs::write(&from, "content").unwrap();

        assert!(copy_then_remove(&from, &to, &STOPPED).is_err());
        assert_eq!(fs::read_to_string(&from).unwrap(), "content");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn retry_replaces_a_stale_partial_copy() {
        let dir = tempfile::tempdir().unwrap();
        let (from, to) = (dir.path().join("from"), dir.path().join("to"));
        fs::write(&from, "content").unwrap();
        fs::write(partial_path(&to), "stale and longer than the content").unwrap();

        copy_then_remove(&from, &to, &RUNNING).unwrap();
        assert_eq!(fs::read_to_string(&to).unwrap(), "content");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn partial_copies_are_not_linked() {
        let (dir, config) = directories();
        fs::write(config.source_directory.join("a.mkv"), "a").unwrap();
        fs::write(partial_path(&config.source_directory.join("b.mkv")), "b").unwrap();

        Syncer::new(&config, &RUNNING).run().unwrap();
        assert_eq!(fs::read_dir(dir.path().join("target")).unwrap().count(), 1);
    }

    #[test]
    fn stopping_ends_a_sync_early() {
        let (dir, config) = directories();
        fs::write(config.source_directory.join("a.mkv"), "a").unwrap();

        Syncer::new(&config, &STOPPED).run().unwrap();
        assert_eq!(fs::read_dir(dir.path().join("target")).unwrap().count(), 0);
    }

    #[test]
    fn renaming_refuses_an_existing_destination() {
        for rename in [rename_without_replacing, check_then_rename] {
            let dir = tempfile::tempdir().unwrap();
            let (from, to) = (dir.path().join("from"), dir.path().join("to"));
            fs::write(&from, "new").unwrap();
            fs::write(&to, "old").unwrap();

            assert_eq!(
                rename(&from, &to).unwrap_err().kind(),
                io::ErrorKind::AlreadyExists
            );
            assert_eq!(fs::read_to_string(&from).unwrap(), "new");
            assert_eq!(fs::read_to_string(&to).unwrap(), "old");

            fs::remove_file(&to).unwrap();
            rename(&from, &to).unwrap();
            assert_eq!(fs::read_to_string(&to).unwrap(), "new");
            assert!(!from.exists());
        }
    }

    fn directories() -> (tempfile::TempDir, Config) {
        let dir = tempfile::tempdir().unwrap();
        let config = Config {
            source_directory: dir.path().join("source"),
            target_directory: dir.path().join("target"),
            single_execution: true,
            avoid_valid_overwrite: true,
            skip_extensions: Vec::new(),
        };
        fs::create_dir(&config.source_directory).unwrap();
        fs::create_dir(&config.target_directory).unwrap();
        (dir, config)
    }
}
