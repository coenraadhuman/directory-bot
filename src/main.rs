mod config;
mod properties;
mod sync;

use std::io::Write;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::Result;
use log::{error, info};

use crate::config::Config;
use crate::sync::Syncer;

const MINIMUM_PAUSE: Duration = Duration::from_secs(10);

fn main() -> Result<()> {
    init_logging();

    let config = Config::load()?;
    let stop = install_signal_handlers()?;

    let syncer = Syncer::new(&config, &stop);
    run_repeatedly(config.single_execution, MINIMUM_PAUSE, &stop, || syncer.run())?;

    if stop.load(Ordering::Relaxed) {
        info!("Received stop signal, shutting down");
    }
    Ok(())
}

/// Only a single execution returns the failure of a sync; otherwise the next run tries again.
fn run_repeatedly(
    once: bool,
    minimum_pause: Duration,
    stop: &AtomicBool,
    mut sync: impl FnMut() -> Result<()>,
) -> Result<()> {
    loop {
        info!("Executing sync");
        let start = Instant::now();
        let result = sync();
        let elapsed = start.elapsed();
        info!("Sync took: {} ms", elapsed.as_millis());

        if once {
            return result;
        }
        if let Err(e) = result {
            error!("{e:#}");
        }
        if stop.load(Ordering::Relaxed) {
            return Ok(());
        }

        // Back off for as long as the sync took, so slow disks get some rest.
        let pause = elapsed.max(minimum_pause);
        info!("Next execution in: {} s", pause.as_secs());
        if !sleep_unless_stopped(pause, stop) {
            return Ok(());
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn count_runs(once: bool, stop_at: u32) -> u32 {
        let stop = AtomicBool::new(false);
        let mut runs = 0;
        run_repeatedly(once, Duration::ZERO, &stop, || {
            runs += 1;
            stop.store(runs == stop_at, Ordering::Relaxed);
            Ok(())
        })
        .unwrap();
        runs
    }

    #[test]
    fn repeats_until_stopped() {
        assert_eq!(count_runs(false, 3), 3);
    }

    #[test]
    fn single_execution_runs_once() {
        assert_eq!(count_runs(true, 3), 1);
    }

    #[test]
    fn a_failed_single_execution_is_reported() {
        let stop = AtomicBool::new(false);
        assert!(run_repeatedly(true, Duration::ZERO, &stop, || anyhow::bail!("failed")).is_err());
    }

    #[test]
    fn continues_after_a_failed_sync() {
        let stop = AtomicBool::new(false);
        let mut runs = 0;
        let result = run_repeatedly(false, Duration::ZERO, &stop, || {
            runs += 1;
            stop.store(runs == 3, Ordering::Relaxed);
            anyhow::bail!("failed")
        });
        assert!(result.is_ok());
        assert_eq!(runs, 3);
    }
}
