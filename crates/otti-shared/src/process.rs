//! Bounded system-command runner shared by probes, discovery and CLI commands.

use std::ffi::OsStr;
use std::io::{self, Read};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use crate::constant::{
    COMMAND_FAILED_MESSAGE_PREFIX, COMMAND_FAILED_MESSAGE_SEPARATOR, COMMAND_IO_ERROR_PREFIX,
    COMMAND_PIPE_MISSING_MESSAGE, COMMAND_PIPE_READER_DISCONNECTED_MESSAGE,
    COMMAND_PROCESS_POLL_INTERVAL_MILLISECONDS, COMMAND_TIMEOUT_MESSAGE_PREFIX,
};

/// Captured output of one bounded command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandOutput {
    /// Exit status of the process.
    pub status: ExitStatus,
    /// Captured standard output bytes.
    pub stdout: Vec<u8>,
    /// Captured standard error bytes.
    pub stderr: Vec<u8>,
}

/// Errors running a bounded system command.
#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    /// A command exited unsuccessfully or could not finish.
    #[error(
        "{}{program}{}{message}",
        COMMAND_FAILED_MESSAGE_PREFIX,
        COMMAND_FAILED_MESSAGE_SEPARATOR
    )]
    Failed {
        /// Program that failed.
        program: String,
        /// Failure details from stderr, the runner or the timeout.
        message: String,
    },
    /// Starting the command process failed.
    #[error("{prefix}{source}", prefix = COMMAND_IO_ERROR_PREFIX)]
    Spawn {
        /// Program that failed to spawn.
        program: String,
        /// Underlying spawn error.
        #[source]
        source: io::Error,
    },
    /// Waiting for the command process failed.
    #[error("{prefix}{source}", prefix = COMMAND_IO_ERROR_PREFIX)]
    Wait {
        /// Program whose wait failed.
        program: String,
        /// Underlying wait error.
        #[source]
        source: io::Error,
    },
    /// The command did not finish before its timeout elapsed.
    #[error(
        "{}{program}{}{message}",
        COMMAND_FAILED_MESSAGE_PREFIX,
        COMMAND_FAILED_MESSAGE_SEPARATOR,
        message = COMMAND_TIMEOUT_MESSAGE_PREFIX
    )]
    Timeout {
        /// Program that timed out.
        program: String,
        /// Timeout that elapsed.
        timeout: Duration,
    },
    /// Spawning a command or reading its output pipe failed.
    #[error("{prefix}{0}", prefix = COMMAND_IO_ERROR_PREFIX)]
    Io(#[from] io::Error),
}

/// Runs `program` with `arguments` and null stdin under `timeout`, capturing
/// stdout and stderr.
pub fn run_bounded_command<Program, Argument>(
    program: &Program,
    arguments: &[Argument],
    timeout: Duration,
) -> Result<CommandOutput, CommandError>
where
    Program: AsRef<OsStr> + ?Sized,
    Argument: AsRef<OsStr>,
{
    let deadline = Instant::now() + timeout;
    let program_name = program.as_ref().to_string_lossy().into_owned();
    let mut child = Command::new(program)
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|source| CommandError::Spawn {
            program: program_name.clone(),
            source,
        })?;
    let stdout_pipe = child.stdout.take();
    let stdout_receiver = spawn_child_pipe_reader(&mut child, stdout_pipe)?;
    let stderr_pipe = child.stderr.take();
    let stderr_receiver = spawn_child_pipe_reader(&mut child, stderr_pipe)?;
    let status = wait_for_child(&mut child, &program_name, deadline, timeout)?;
    let stdout =
        receive_pipe_output_with_timeout(stdout_receiver, &program_name, deadline, timeout)?;
    let stderr =
        receive_pipe_output_with_timeout(stderr_receiver, &program_name, deadline, timeout)?;
    Ok(CommandOutput {
        status,
        stdout,
        stderr,
    })
}

/// Starts a detached thread reading `pipe` to end and returns its output
/// channel.
pub fn spawn_pipe_reader<R: Read + Send + 'static>(mut pipe: R) -> Receiver<io::Result<Vec<u8>>> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut contents = Vec::new();
        let result = pipe.read_to_end(&mut contents).map(|_| contents);
        let _ = sender.send(result);
    });
    receiver
}

/// Waits for one captured pipe reader until `deadline`, failing with a
/// timeout error naming `program`. Direct callers cannot supply the original
/// timeout, so the timeout error reports the remaining deadline duration.
pub fn receive_pipe_output(
    receiver: Receiver<io::Result<Vec<u8>>>,
    program: &str,
    deadline: Instant,
) -> Result<Vec<u8>, CommandError> {
    let timeout = deadline.saturating_duration_since(Instant::now());
    receive_pipe_output_with_timeout(receiver, program, deadline, timeout)
}

/// Builds the neutral timeout error of `program` after `timeout`.
pub fn build_timeout_error(program: &str, timeout: Duration) -> CommandError {
    CommandError::Timeout {
        program: program.to_owned(),
        timeout,
    }
}

fn spawn_child_pipe_reader<R: Read + Send + 'static>(
    child: &mut Child,
    pipe: Option<R>,
) -> Result<Receiver<io::Result<Vec<u8>>>, CommandError> {
    let Some(pipe) = pipe else {
        let _ = child.kill();
        let _ = child.wait();
        return Err(CommandError::Io(io::Error::other(
            COMMAND_PIPE_MISSING_MESSAGE,
        )));
    };
    Ok(spawn_pipe_reader(pipe))
}

fn wait_for_child(
    child: &mut Child,
    program: &str,
    deadline: Instant,
    timeout: Duration,
) -> Result<ExitStatus, CommandError> {
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(build_timeout_error(program, timeout));
            }
            Ok(None) => {
                thread::sleep(Duration::from_millis(
                    COMMAND_PROCESS_POLL_INTERVAL_MILLISECONDS,
                ));
            }
            Err(source) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(CommandError::Wait {
                    program: program.to_owned(),
                    source,
                });
            }
        }
    }
}

fn receive_pipe_output_with_timeout(
    receiver: Receiver<io::Result<Vec<u8>>>,
    program: &str,
    deadline: Instant,
    timeout: Duration,
) -> Result<Vec<u8>, CommandError> {
    let remaining = deadline.saturating_duration_since(Instant::now());
    match receiver.recv_timeout(remaining) {
        Ok(Ok(contents)) => Ok(contents),
        Ok(Err(source)) => Err(CommandError::Io(source)),
        Err(RecvTimeoutError::Timeout) => Err(build_timeout_error(program, timeout)),
        Err(RecvTimeoutError::Disconnected) => Err(CommandError::Io(io::Error::other(
            COMMAND_PIPE_READER_DISCONNECTED_MESSAGE,
        ))),
    }
}
