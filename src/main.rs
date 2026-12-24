mod config;
mod filebot;
mod persistence;
mod properties;
mod sync;

use std::io::Write;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use log::info;

use crate::config::Config;
use crate::filebot::Filebot;
use crate::persistence::RenameStore;
use crate::sync::Syncer;

const MINIMUM_PAUSE: Duration = Duration::from_secs(10);

fn main() -> Result<()> {
    init_logging();

    let config = Config::load()?;
    let stop = install_signal_handlers()?;

    let store = RenameStore::open(&config.database_path)
        .with_context(|| format!("Could not open database {}", config.database_path.display()))?;

    let filebot = config
        .filebot_rename
        .then(|| Filebot::new(config.filebot_format.clone(), store));
    if let Some(filebot) = &filebot {
        filebot.activate(&config.configuration_directory);
    }

    let syncer = Syncer::new(&config, filebot.as_ref(), &stop);

    loop {
        info!("Executing sync");
        let start = Instant::now();
        syncer.run();
        let elapsed = start.elapsed();
        info!("Sync took: {} ms", elapsed.as_millis());

        if config.single_execution || stop.load(Ordering::Relaxed) {
            break;
        }

        // Back off for as long as the sync took, so slow disks get some rest.
        let pause = elapsed.max(MINIMUM_PAUSE);
        info!("Next execution in: {} s", pause.as_secs());
        if !sleep_unless_stopped(pause, &stop) {
            break;
        }
    }

    if stop.load(Ordering::Relaxed) {
        info!("Received stop signal, shutting down");
    }
    Ok(())
}

fn init_logging() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .target(env_logger::Target::Stdout)
        .format(|out, record| {
            writeln!(
                out,
                "{} [{}] {} : {}",
                chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
                record.target(),
                record.level(),
                record.args()
            )
        })
        .init();
}

/// The bot runs as PID 1 in its container, where the kernel ignores SIGTERM unless a handler is
/// installed; without this `docker stop` would hang until it resorts to SIGKILL.
fn install_signal_handlers() -> Result<Arc<AtomicBool>> {
    use signal_hook::consts::{SIGINT, SIGTERM};

    let stop = Arc::new(AtomicBool::new(false));
    for signal in [SIGINT, SIGTERM] {
        // Order matters: a second signal finds the flag already set and exits immediately.
        signal_hook::flag::register_conditional_shutdown(signal, 1, Arc::clone(&stop))?;
        signal_hook::flag::register(signal, Arc::clone(&stop))?;
    }
    Ok(stop)
}

/// Returns false when interrupted by a stop signal.
fn sleep_unless_stopped(duration: Duration, stop: &AtomicBool) -> bool {
    let deadline = Instant::now() + duration;
    while !stop.load(Ordering::Relaxed) {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return true;
        }
        thread::sleep(remaining.min(Duration::from_millis(250)));
    }
    false
}
