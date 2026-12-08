use std::ffi::OsString;
use std::path::Path;
use std::thread;
use std::time::Duration;

use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};

use crate::db_actor::DbActor;

/// Default debounce window for coalescing bursts of SQLite WAL filesystem events.
pub const DEFAULT_WATCH_DEBOUNCE: Duration = Duration::from_millis(180);

/// Debounced filesystem watcher on the SQLite database directory/WAL files.
/// Signals the `flume` DB actor thread to check `PRAGMA data_version` so self-writes
/// and unrelated filesystem noise never trigger unnecessary reloads.
///
/// On macOS, FSEvents may not fire immediately for in-place `pwrite()` commits to an
/// already-open `-wal` file under `PRAGMA synchronous = NORMAL`, so the watcher thread
/// also performs a lightweight periodic `PRAGMA data_version` check while idle.
pub struct DbWatcher {
    _watcher: RecommendedWatcher,
}

impl DbWatcher {
    pub fn start(
        db_path: &Path,
        actor: DbActor,
        debounce: Duration,
    ) -> Result<Self, notify::Error> {
        let watch_dir = db_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let db_file_name: Option<OsString> = db_path.file_name().map(std::ffi::OsStr::to_os_string);
        let canonical_dir = std::fs::canonicalize(watch_dir).ok();
        let watch_dir_owned = watch_dir.to_path_buf();

        // Scale the fallback check interval from the debounce window (e.g. 180ms -> 720ms
        // in production; 50ms -> 200ms in fast tests).
        let fallback_interval = debounce.saturating_mul(4).max(Duration::from_millis(100));

        let (ping_tx, ping_rx) = flume::unbounded::<()>();

        thread::Builder::new()
            .name("fieldnotes-db-watcher".to_owned())
            .spawn(move || {
                loop {
                    match ping_rx.recv_timeout(fallback_interval) {
                        Ok(()) => {
                            // Coalesce bursts of filesystem events until `debounce` of quiet passes.
                            loop {
                                match ping_rx.recv_timeout(debounce) {
                                    Ok(()) => continue,
                                    Err(flume::RecvTimeoutError::Timeout) => break,
                                    Err(flume::RecvTimeoutError::Disconnected) => return,
                                }
                            }
                            actor.trigger_external_change_check();
                        }
                        Err(flume::RecvTimeoutError::Timeout) => {
                            // Lightweight fallback for macOS FSEvents silence on open WAL writes.
                            actor.trigger_external_change_check();
                        }
                        Err(flume::RecvTimeoutError::Disconnected) => return,
                    }
                }
            })
            .map_err(notify::Error::io)?;

        let mut watcher = notify::recommended_watcher(move |res: Result<Event, notify::Error>| {
            if let Ok(event) = res
                && is_relevant_db_event(
                    &event,
                    db_file_name.as_deref(),
                    &watch_dir_owned,
                    canonical_dir.as_deref(),
                )
            {
                let _ = ping_tx.send(());
            }
        })?;

        watcher.watch(watch_dir, RecursiveMode::NonRecursive)?;
        Ok(Self { _watcher: watcher })
    }
}

fn is_relevant_db_event(
    event: &Event,
    db_file_name: Option<&std::ffi::OsStr>,
    watch_dir: &Path,
    canonical_dir: Option<&Path>,
) -> bool {
    let Some(expected) = db_file_name.and_then(|s| s.to_str()) else {
        return true;
    };
    if event.paths.is_empty() {
        return true;
    }
    event.paths.iter().any(|path| {
        if path == watch_dir || canonical_dir.is_some_and(|dir| path == dir) {
            return true;
        }
        path.file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| {
                name == expected
                    || name
                        .strip_prefix(expected)
                        .is_some_and(|suffix| matches!(suffix, "-wal" | "-shm" | "-journal"))
            })
    })
}
