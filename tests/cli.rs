//! Runs the real binary against temporary directories.

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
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
        for directory in ["config", "source", "target", "bin"] {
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
        let path = format!(
            "{}:{}",
            self.path("bin").display(),
            std::env::var("PATH").unwrap()
        );
        command
            .env("PATH", path)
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

    bot.sync();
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

    bot.sync();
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
fn asks_filebot_once_and_skips_failures() {
    let bot = Bot::new("filebot.rename.enable=true\nfilebot.rename.format={ plex.id }\n");
    bot.write("source/known.mkv", "k");
    bot.write("source/unknown.mkv", "u");
    let script = format!(
        r#"#!/bin/sh
echo "$@" >> '{0}/calls'
[ "$1" = --license ] && exit 0
case "$2 ${{10}}" in
  *"/known.mkv TheMovieDB") echo "[TEST] from [$2] to [$6/Known (2020)/Known.mkv]" ;;
esac
"#,
        bot.root.path().display()
    );
    let filebot = bot.write("bin/filebot", &script);
    fs::set_permissions(&filebot, fs::Permissions::from_mode(0o755)).unwrap();

    let calls = |file: &str| {
        fs::read_to_string(bot.path("calls"))
            .unwrap()
            .lines()
            .filter(|line| line.contains(file))
            .count()
    };

    let log = bot.sync();
    assert_eq!(bot.target_files(), ["Known (2020)/Known.mkv"]);
    assert!(log.contains("Could not rename"), "{log}");
    assert_eq!((calls("/known.mkv"), calls("/unknown.mkv")), (2, 4));

    bot.sync();
    assert_eq!(calls("/known.mkv"), 2, "second run should use the database");
}

#[test]
fn stops_promptly_on_sigterm() {
    let bot = Bot::new("single.execution=false\n");
    bot.write("source/a.mkv", "a");
    let mut child = bot.command().stdout(Stdio::null()).spawn().unwrap();

    let deadline = Instant::now() + Duration::from_secs(5);
    while !bot.path("target/a.mkv").is_symlink() {
        assert!(Instant::now() < deadline, "first sync did not finish");
        sleep(Duration::from_millis(20));
    }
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
