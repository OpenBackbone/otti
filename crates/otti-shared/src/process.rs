//! Bounded system-command runner shared by probes, discovery and CLI commands.

use std::ffi::OsStr;
use std::io::{self, Read};
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

/// Captured output of one bounded command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandOutput {
    /// Whether the process exited successfully.
    pub success: bool,
    /// Captured standard output bytes.
    pub stdout: Vec<u8>,
    /// Captured standard error bytes.
    pub stderr: Vec<u8>,
}

/// Errors running a bounded system command.
#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    /// A command exited unsuccessfully or could not finish.
    #[error("command {program} failed: {message}")]
    Failed {
        /// Program that failed.
        program: String,
        /// Failure details from stderr, the runner or the timeout.
        message: String,
    },
    /// Spawning a command or reading its output pipe failed.
    #[error("command I/O error: {0}")]
    Io(#[from] io::Error),
}

/// Runs `program` with `arguments` and null stdin under `timeout`, capturing
/// stdout and stderr.
pub fn run_bounded_command(
    _program: &OsStr,
    _arguments: &[&OsStr],
    _timeout: Duration,
) -> Result<CommandOutput, CommandError> {
    todo!()
}

/// Starts a detached thread reading `pipe` to end and returns its output
/// channel.
pub fn spawn_pipe_reader<R: Read + Send + 'static>(_pipe: R) -> Receiver<io::Result<Vec<u8>>> {
    todo!()
}

/// Waits for one captured pipe reader until `deadline`, failing with a
/// timeout error naming `program`.
pub fn receive_pipe_output(
    _receiver: Receiver<io::Result<Vec<u8>>>,
    _program: &str,
    _deadline: Instant,
) -> Result<Vec<u8>, CommandError> {
    todo!()
}

/// Builds the neutral timeout error of `program` after `timeout`.
pub fn build_timeout_error(_program: &str, _timeout: Duration) -> CommandError {
    todo!()
}
