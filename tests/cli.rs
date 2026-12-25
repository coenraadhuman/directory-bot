//! Runs the real binary against temporary directories.

use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use tempfile::TempDir;

struct Bot {
    root: TempDir,
}

impl Bot {
    fn new(properties: &str) -> Self {
        let bot = Self {
            root: tempfile::tempdir().unwrap(),
        };
        for directory in ["config", "source", "target"] {
            fs::create_dir(bot.path(directory)).unwrap();
        }
        let base = format!(
            "source.directory={}\ntarget.directory={}\n",
            bot.path("source").display(),
            bot.path("target").display()
        );
        fs::write(bot.path("config/directory-bot.properties"), base + properties).unwrap();
        bot
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.root.path().join(relative)
    }

    fn write(&self, relative: &str, content: &str) -> PathBuf {
        let path = self.path(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, content).unwrap();
        path
    }

    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_directory-bot"));
        command
            .env("DIRECTORY_BOT_CONFIGURATION_DIRECTORY", self.path("config"))
            .env("DIRECTORY_BOT_SINGLE_EXECUTION", "true");
        command
    }

    fn sync(&self) -> String {
        let output = self.command().output().unwrap();
        let log = String::from_utf8(output.stdout).unwrap();
        assert!(
            output.status.success(),
            "{log}{}",
            String::from_utf8_lossy(&output.stderr)
        );
        log
    }

    /// Runs a sync that has to report failure, and returns everything it printed.
    fn failing_sync(&self) -> String {
        let output = self.command().output().unwrap();
        let log = [output.stdout, output.stderr].concat();
        let log = String::from_utf8(log).unwrap();
        assert_eq!(output.status.code(), Some(1), "{log}");
        log
    }

    /// Everything in the target directory, except directories.
    fn target_files(&self) -> Vec<String> {
        fn collect(directory: &Path, files: &mut Vec<PathBuf>) {
            for entry in fs::read_dir(directory).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    collect(&path, files)
                } else {
                    files.push(path)
                }
            }
        }
        let mut files = Vec::new();
        collect(&self.path("target"), &mut files);
        let root = self.path("target");
        let mut names: Vec<_> = files
            .iter()
            .map(|file| file.strip_prefix(&root).unwrap().to_str().unwrap().to_owned())
            .collect();
        names.sort();
        names
    }
}

#[test]
fn links_files_and_is_idempotent() {
    let bot = Bot::new("skip.file.extensions=.txt,.nfo\n");
    let file = bot.write("source/show/a.mkv", "a");
    bot.write("source/show/a.nfo", "skipped");

    bot.sync();
    assert_eq!(bot.target_files(), ["show/a.mkv"]);
    assert_eq!(fs::read_link(bot.path("target/show/a.mkv")).unwrap(), file);

    let log = bot.sync();
    assert!(!log.contains("a.mkv") && !log.contains("a.nfo"), "{log}");

    let output = bot.command().env("RUST_LOG", "debug").output().unwrap();
    let log = String::from_utf8(output.stdout).unwrap();
    assert!(log.contains("already exists") && !log.contains("ERROR"), "{log}");
}

#[test]
fn moves_real_files_back_and_links_them_on_the_next_run() {
    let bot = Bot::new("");
    bot.write("target/new/b.mkv", "b");

    bot.sync();
    assert_eq!(fs::read_to_string(bot.path("source/new/b.mkv")).unwrap(), "b");
    assert!(bot.target_files().is_empty());

    bot.sync();
    assert_eq!(bot.target_files(), ["new/b.mkv"]);
}

#[test]
fn never_overwrites_a_source_file() {
    let bot = Bot::new("");
    bot.write("source/a.mkv", "source");
    bot.write("target/a.mkv", "target");

    let log = bot.failing_sync();
    assert!(log.contains("destination already exists"), "{log}");
    assert_eq!(fs::read_to_string(bot.path("source/a.mkv")).unwrap(), "source");
    assert_eq!(fs::read_to_string(bot.path("target/a.mkv")).unwrap(), "target");
}

#[test]
fn removes_dangling_symlinks_only() {
    let bot = Bot::new("");
    let outside = bot.write("outside.mkv", "x");
    symlink(bot.path("gone"), bot.path("target/dangling.mkv")).unwrap();
    symlink(&outside, bot.path("target/valid.mkv")).unwrap();

    bot.sync();
    assert_eq!(bot.target_files(), ["valid.mkv"]);
}

#[test]
fn keeps_the_target_when_the_source_is_missing() {
    let bot = Bot::new("");
    bot.write("source/a.mkv", "a");
    bot.sync();
    fs::rename(bot.path("source"), bot.path("unmounted")).unwrap();

    let log = bot.failing_sync();
    assert!(log.contains("is not readable"), "{log}");
    assert!(bot.path("target/a.mkv").is_symlink());
}

#[test]
fn overwrites_a_valid_symlink_only_when_allowed() {
    for (avoid, expected_files) in [("true", 2), ("false", 1)] {
        let bot = Bot::new(&format!("symlink.creation.avoid.valid.overwrite={avoid}\n"));
        let file = bot.write("source/a.mkv", "a");
        let other = bot.write("other.mkv", "other");
        symlink(&other, bot.path("target/a.mkv")).unwrap();

        bot.sync();
        let log = bot.sync();
        assert!(!log.contains("ERROR"), "{log}");
        assert_eq!(bot.target_files().len(), expected_files);
        let expected_target = if avoid == "true" { &other } else { &file };
        assert_eq!(&fs::read_link(bot.path("target/a.mkv")).unwrap(), expected_target);
    }
}

#[test]
fn nested_target_does_not_feed_on_itself() {
    let bot = Bot::new("");
    let properties = format!(
        "source.directory={0}\ntarget.directory={0}/links\n",
        bot.path("source").display()
    );
    fs::write(bot.path("config/directory-bot.properties"), properties).unwrap();
    bot.write("source/a.mkv", "a");

    bot.sync();
    bot.sync();
    assert!(bot.path("source/links/a.mkv").is_symlink());
    assert!(!bot.path("source/links/links").exists());
}

#[test]
fn needs_only_environment_variables() {
    let bot = Bot::new("");
    fs::remove_dir_all(bot.path("config")).unwrap();
    bot.write("source/a.mkv", "a");

    let output = bot
        .command()
        .env("DIRECTORY_BOT_SOURCE_DIRECTORY", bot.path("source"))
        .env("DIRECTORY_BOT_TARGET_DIRECTORY", bot.path("target"))
        .output()
        .unwrap();
    let log = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success() && !log.contains("ERROR"), "{log}");
    assert_eq!(bot.target_files(), ["a.mkv"]);
    assert!(!bot.path("config").exists());
}

#[test]
fn stops_promptly_on_sigterm() {
    let bot = Bot::new("");
    bot.write("source/a.mkv", "a");
    // Without the setting the bot keeps running, so only the signal can end it.
    let mut child = bot
        .command()
        .env_remove("DIRECTORY_BOT_SINGLE_EXECUTION")
        .stdout(Stdio::null())
        .spawn()
        .unwrap();

    let deadline = Instant::now() + Duration::from_secs(5);
    while !bot.path("target/a.mkv").is_symlink() {
        assert!(Instant::now() < deadline, "first sync did not finish");
        sleep(Duration::from_millis(20));
    }
    sleep(Duration::from_millis(300));
    assert!(child.try_wait().unwrap().is_none(), "stopped by itself");
    assert!(
        Command::new("kill")
            .arg(child.id().to_string())
            .status()
            .unwrap()
            .success()
    );

    while child.try_wait().unwrap().is_none() {
        assert!(Instant::now() < deadline, "did not stop");
        sleep(Duration::from_millis(20));
    }
    assert!(child.wait().unwrap().success());
}

#[test]
fn keeps_the_target_when_the_source_is_an_empty_mount_point() {
    let bot = Bot::new("");
    bot.write("source/a.mkv", "a");
    bot.sync();
    fs::rename(bot.path("source"), bot.path("unmounted")).unwrap();
    fs::create_dir(bot.path("source")).unwrap();
    bot.write("target/new.mkv", "new");

    let log = bot.failing_sync();
    assert_eq!(bot.target_files(), ["a.mkv", "new.mkv"]);
    assert!(!bot.path("source/new.mkv").exists());
    assert!(log.contains("is it mounted?"), "{log}");
}

#[test]
fn keeps_symlinks_whose_target_cannot_be_checked() {
    let bot = Bot::new("");
    bot.write("source/locked/a.mkv", "a");
    bot.sync();
    let locked = bot.path("source/locked");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();

    bot.sync();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(bot.target_files(), ["locked/a.mkv"]);
}

#[test]
fn keeps_a_valid_symlink_by_default() {
    let bot = Bot::new("");
    bot.write("source/a.mkv", "a");
    let other = bot.write("other.mkv", "other");
    symlink(&other, bot.path("target/a.mkv")).unwrap();

    bot.sync();
    assert_eq!(fs::read_link(bot.path("target/a.mkv")).unwrap(), other);
}

#[test]
fn leaves_symlinked_directories_and_dangling_source_symlinks_alone() {
    let bot = Bot::new("");
    bot.write("outside/a.mkv", "a");
    symlink(bot.path("outside"), bot.path("source/directory")).unwrap();
    symlink(bot.path("gone"), bot.path("source/dangling.mkv")).unwrap();

    let log = bot.sync();
    assert!(!log.contains("Created symlink"), "{log}");
    assert!(!bot.path("target/directory").exists());
}

#[test]
fn moves_files_between_file_systems() {
    let bot = Bot::new("");
    let other = tempfile::tempdir_in("/dev/shm").unwrap();
    assert_ne!(
        fs::metadata(other.path()).unwrap().dev(),
        fs::metadata(bot.path("source")).unwrap().dev(),
        "this test needs two file systems"
    );
    let properties = format!(
        "source.directory={}\ntarget.directory={}\n",
        bot.path("source").display(),
        other.path().display()
    );
    fs::write(bot.path("config/directory-bot.properties"), properties).unwrap();
    fs::write(other.path().join("a.mkv"), "a").unwrap();

    bot.sync();
    assert_eq!(fs::read_to_string(bot.path("source/a.mkv")).unwrap(), "a");
    bot.sync();
    assert!(other.path().join("a.mkv").is_symlink());
}

#[test]
fn refuses_to_run_with_an_unreadable_configuration_file() {
    let bot = Bot::new("");
    bot.write("source/a.mkv", "a");
    let file = bot.path("config/directory-bot.properties");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();

    let output = bot
        .command()
        .env("DIRECTORY_BOT_SOURCE_DIRECTORY", bot.path("source"))
        .env("DIRECTORY_BOT_TARGET_DIRECTORY", bot.path("target"))
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(bot.target_files().is_empty());
}

#[test]
fn refuses_to_run_with_a_malformed_configuration_file() {
    let bot = Bot::new("a=\\u12\n");
    bot.write("source/a.mkv", "a");

    let output = bot.command().output().unwrap();
    let message = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success());
    assert!(message.contains("Invalid configuration file"), "{message}");
}

#[test]
fn reports_symlinks_that_cannot_be_removed() {
    let bot = Bot::new("");
    let locked = bot.path("target/locked");
    fs::create_dir(&locked).unwrap();
    symlink(bot.path("gone"), locked.join("dangling.mkv")).unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o500)).unwrap();

    let log = bot.failing_sync();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o700)).unwrap();
    assert!(log.contains("Could not remove invalid symlink"), "{log}");
}

#[test]
fn one_failure_does_not_stop_the_other_files() {
    let bot = Bot::new("");
    bot.write("source/a.mkv", "source");
    bot.write("target/a.mkv", "target");
    bot.write("source/b.mkv", "b");

    bot.failing_sync();
    assert!(bot.path("target/b.mkv").is_symlink());
}

#[test]
fn warns_about_unknown_settings_in_the_configuration_file() {
    let bot = Bot::new("skip.file.extension=.nfo\nsingle.execution=true\n");

    let log = bot.sync();
    let warnings: Vec<_> = log.lines().filter(|line| line.contains("WARN")).collect();
    assert_eq!(warnings.len(), 1, "{log}");
    assert!(warnings[0].contains("skip.file.extension"), "{log}");
}
