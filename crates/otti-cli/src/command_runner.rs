//! System-command runner types for probes and host discovery.

use std::time::Duration;

use otti_shared::constant::{COMMAND_FAILED_EMPTY_STDERR_MESSAGE, COMMAND_TIMEOUT_SECONDS};
use otti_shared::process::run_bounded_command;

pub use otti_shared::process::{CommandError, CommandOutput};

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
    }
}

/// Runs `command` through `runner` and returns its standard output when it
/// exits successfully.
pub fn run_checked_command(
    runner: &dyn CommandRunner,
    command: &ProbeCommand,
) -> Result<String, CommandError> {
    let output = runner.run(&command.program, &command.arguments)?;
    if !output.status.success() {
        return Err(build_command_failure_error(
            &command.program,
            &output.stderr,
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn build_command_failure_error(program: &str, stderr: &[u8]) -> CommandError {
    CommandError::Failed {
        program: program.to_owned(),
        message: build_command_failure_message(stderr),
    }
}

fn build_command_failure_message(stderr: &[u8]) -> String {
    let stderr = String::from_utf8_lossy(stderr);
    let trimmed_stderr = stderr.trim();
    if trimmed_stderr.is_empty() {
        return COMMAND_FAILED_EMPTY_STDERR_MESSAGE.to_owned();
    }
    trimmed_stderr.to_owned()
}
