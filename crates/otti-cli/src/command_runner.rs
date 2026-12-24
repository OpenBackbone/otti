//! Shared bounded system-command runner for probes and host discovery.

use std::io;
use std::time::Duration;

use otti_shared::constant::{
    COMMAND_FAILED_EMPTY_STDERR_MESSAGE, COMMAND_FAILED_MESSAGE_PREFIX,
    COMMAND_FAILED_MESSAGE_SEPARATOR, COMMAND_IO_ERROR_PREFIX, COMMAND_TIMEOUT_MESSAGE_PREFIX,
    COMMAND_TIMEOUT_SECONDS,
};
use otti_shared::process::{
    CommandError as SharedCommandError, CommandOutput as SharedCommandOutput, run_bounded_command,
};

/// Command line passed to a system binary used by a probe or discovery
/// command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbeCommand {
    /// Program name, e.g. `ssh`, `adb`, `ping` or a discovery command.
    pub program: String,
    /// Arguments passed to the program.
    pub arguments: Vec<String>,
}

impl ProbeCommand {
    /// Builds a command for `program` with `arguments`.
    pub fn new<I, S>(program: &str, arguments: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self {
            program: program.to_owned(),
            arguments: arguments.into_iter().map(Into::into).collect(),
        }
    }
}

/// Captured output of one bounded command.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CommandOutput {
    /// Whether the process exited successfully.
    pub success: bool,
    /// Captured standard output.
    pub stdout: String,
    /// Captured standard error.
    pub stderr: String,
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
    /// Spawning a command or reading its output pipe failed.
    #[error("{prefix}{0}", prefix = COMMAND_IO_ERROR_PREFIX)]
    Io(#[from] io::Error),
}

/// Runner seam that executes bounded probe and discovery commands without
/// exposing command logic.
pub trait CommandRunner: Send + Sync {
    /// Runs `program` with `arguments` and returns its captured output.
    fn run(&self, program: &str, arguments: &[String]) -> Result<CommandOutput, CommandError>;
}

/// Command runner that executes system binaries with null stdin under a
/// bounded timeout.
#[derive(Debug, Clone, Copy)]
pub struct SystemCommandRunner {
    timeout: Duration,
}

impl Default for SystemCommandRunner {
    fn default() -> Self {
        Self::with_timeout(Duration::from_secs(COMMAND_TIMEOUT_SECONDS))
    }
}

impl SystemCommandRunner {
    /// Builds a runner that bounds every command by `timeout`.
    pub fn with_timeout(timeout: Duration) -> Self {
        Self { timeout }
    }
}

impl CommandRunner for SystemCommandRunner {
    fn run(&self, program: &str, arguments: &[String]) -> Result<CommandOutput, CommandError> {
        run_bounded_command(program, arguments, self.timeout)
            .map(convert_command_output)
            .map_err(convert_command_error)
    }
}

/// Runs `command` through `runner` and returns its standard output when it
/// exits successfully.
pub fn run_checked_command(
    runner: &dyn CommandRunner,
    command: &ProbeCommand,
) -> Result<String, CommandError> {
    let output = runner.run(&command.program, &command.arguments)?;
    if !output.success {
        return Err(build_command_failure_error(
            &command.program,
            &output.stderr,
        ));
    }
    Ok(output.stdout)
}

fn convert_command_output(output: SharedCommandOutput) -> CommandOutput {
    CommandOutput {
        success: output.status.success(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

fn convert_command_error(error: SharedCommandError) -> CommandError {
    match error {
        SharedCommandError::Failed { program, message } => {
            CommandError::Failed { program, message }
        }
        SharedCommandError::Spawn { source, .. }
        | SharedCommandError::Wait { source, .. }
        | SharedCommandError::Io(source) => CommandError::Io(source),
        SharedCommandError::Timeout { program, .. } => CommandError::Failed {
            program,
            message: COMMAND_TIMEOUT_MESSAGE_PREFIX.to_owned(),
        },
    }
}

fn build_command_failure_error(program: &str, stderr: &str) -> CommandError {
    CommandError::Failed {
        program: program.to_owned(),
        message: build_command_failure_message(stderr),
    }
}

fn build_command_failure_message(stderr: &str) -> String {
    let trimmed_stderr = stderr.trim();
    if trimmed_stderr.is_empty() {
        return COMMAND_FAILED_EMPTY_STDERR_MESSAGE.to_owned();
    }
    trimmed_stderr.to_owned()
}
