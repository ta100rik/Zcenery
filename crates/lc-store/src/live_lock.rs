//! One Zcenery Live at a time in a data folder. Live holds a lock on `live.lock` while it
//! runs; the system lets go of it when Live ends, also after a crash. Studio looks at it so
//! the two never save the same show or use the same DMX interface at once.

use std::fs::{File, TryLockError};
use std::path::Path;
use std::time::Duration;

const FILE: &str = "live.lock";
/// Studio's look holds the lock for a moment, so Live tries more than once.
const TRIES: u32 = 10;
const BETWEEN_TRIES: Duration = Duration::from_millis(50);

/// Held for as long as Live runs.
#[derive(Debug)]
pub struct LiveLock {
    _file: File,
}

impl LiveLock {
    /// Takes the lock; None when another Live has it.
    ///
    /// # Errors
    /// The data folder can't be written, or its disk knows no locks.
    pub fn take(root: &Path) -> std::io::Result<Option<Self>> {
        std::fs::create_dir_all(root)?;
        let file = File::create(root.join(FILE))?;
        for _ in 0..TRIES {
            match file.try_lock() {
                Ok(()) => return Ok(Some(Self { _file: file })),
                Err(TryLockError::WouldBlock) => std::thread::sleep(BETWEEN_TRIES),
                Err(TryLockError::Error(err)) => return Err(err),
            }
        }
        Ok(None)
    }
}

/// Whether Live runs in this data folder.
#[must_use]
pub fn is_live_running(root: &Path) -> bool {
    File::open(root.join(FILE))
        .is_ok_and(|file| matches!(file.try_lock_shared(), Err(TryLockError::WouldBlock)))
}

#[cfg(test)]
#[path = "../tests/live_lock.rs"]
mod tests;
