//! Starting a program that was copied a moment ago.

use std::io;
use std::time::{Duration, Instant};

/// Longest wait for a fresh copy to become runnable.
const BUSY_LIMIT: Duration = Duration::from_secs(2);

const BUSY_POLL_INTERVAL: Duration = Duration::from_millis(5);

/// Runs `spawn` again while the system reports the program file as busy. On Linux a process that
/// another thread starts during the copy holds the still writable file for a moment, and the copy
/// cannot run until it lets go.
pub(super) fn spawn_when_not_busy<T>(mut spawn: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    let deadline = Instant::now() + BUSY_LIMIT;
    loop {
        match spawn() {
            Err(err)
                if err.kind() == io::ErrorKind::ExecutableFileBusy && Instant::now() < deadline =>
            {
                std::thread::sleep(BUSY_POLL_INTERVAL);
            }
            outcome => return outcome,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_busy_program_is_started_again_until_it_runs() {
        let mut attempts = 0;
        let started = spawn_when_not_busy(|| {
            attempts += 1;
            if attempts < 3 {
                Err(io::ErrorKind::ExecutableFileBusy.into())
            } else {
                Ok(attempts)
            }
        });
        assert_eq!(started.unwrap(), 3);
    }

    #[test]
    fn any_other_failure_is_reported_at_once() {
        let mut attempts = 0;
        let failed: io::Result<()> = spawn_when_not_busy(|| {
            attempts += 1;
            Err(io::ErrorKind::NotFound.into())
        });
        assert_eq!(failed.unwrap_err().kind(), io::ErrorKind::NotFound);
        assert_eq!(attempts, 1);
    }
}
