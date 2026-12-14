//! Runs one cargo step: its output goes to the terminal as it is produced and the last lines are kept.

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Sender};
use std::thread;

use crate::error::XtaskError;

pub const TAIL_LINES: usize = 30;

pub struct Captured {
    pub passed: bool,
    pub code: Option<i32>,
    pub tail: Vec<String>,
}

#[derive(Clone, Copy)]
enum Stream {
    Stdout,
    Stderr,
}

/// Runs one cargo step with the given environment variables.
pub fn run_cargo_with_env(
    cargo: &str,
    root: &Path,
    args: &[&str],
    envs: &[(&str, &Path)],
) -> Result<Captured, XtaskError> {
    let mut command = Command::new(cargo);
    command.args(args).current_dir(root);
    for (name, value) in envs {
        command.env(name, value);
    }
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|source| XtaskError::Spawn {
            program: cargo.to_owned(),
            source,
        })?;
    let (sender, receiver) = mpsc::channel();
    if let Some(stdout) = child.stdout.take() {
        spawn_reader(stdout, Stream::Stdout, sender.clone());
    }
    if let Some(stderr) = child.stderr.take() {
        spawn_reader(stderr, Stream::Stderr, sender.clone());
    }
    drop(sender);
    let mut tail = VecDeque::with_capacity(TAIL_LINES);
    for (stream, line) in receiver {
        match stream {
            Stream::Stdout => println!("{line}"),
            Stream::Stderr => eprintln!("{line}"),
        }
        keep_tail(&mut tail, line);
    }
    let status = child.wait().map_err(|source| XtaskError::Wait {
        program: cargo.to_owned(),
        source,
    })?;
    Ok(Captured {
        passed: status.success(),
        code: status.code(),
        tail: tail.into(),
    })
}

fn keep_tail(tail: &mut VecDeque<String>, line: String) {
    if tail.len() == TAIL_LINES {
        tail.pop_front();
    }
    tail.push_back(line);
}

fn spawn_reader<R: Read + Send + 'static>(
    pipe: R,
    stream: Stream,
    sender: Sender<(Stream, String)>,
) {
    thread::spawn(move || {
        for line in BufReader::new(pipe).lines().map_while(Result::ok) {
            if sender.send((stream, line)).is_err() {
                break;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::io::ErrorKind;

    use super::{TAIL_LINES, keep_tail, run_cargo_with_env};
    use crate::error::XtaskError;
    use crate::test_support::TempDir;

    /// More lines than `TAIL_LINES`, so the tail must drop the earliest ones.
    const PRINTED_LINES: usize = 40;

    #[test]
    fn a_command_that_cannot_start_is_a_spawn_error() {
        let dir = TempDir::new("check-capture-spawn");

        let error =
            run_cargo_with_env("oxysol-no-such-cargo-step", dir.path(), &["--version"], &[])
                .err()
                .expect("the program does not exist");

        match error {
            XtaskError::Spawn { program, source } => {
                assert_eq!(program, "oxysol-no-such-cargo-step");
                assert_eq!(source.kind(), ErrorKind::NotFound);
            }
            other => panic!("expected a spawn error, got {other:?}"),
        }
    }

    #[test]
    fn tail_keeps_the_last_lines_and_drops_the_earlier_ones() {
        let mut tail = VecDeque::new();

        for index in 1..=PRINTED_LINES {
            keep_tail(&mut tail, format!("tail-line-{index:02}"));
        }

        let expected: Vec<String> = (PRINTED_LINES - TAIL_LINES + 1..=PRINTED_LINES)
            .map(|index| format!("tail-line-{index:02}"))
            .collect();
        assert_eq!(Vec::from(tail), expected);
    }
}
