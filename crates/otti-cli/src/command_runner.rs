//! Shared bounded system-command runner for probes and host discovery.

use std::io::{self, Read};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use crate::constant::{
    COMMAND_FAILED_EMPTY_STDERR_MESSAGE, COMMAND_FAILED_MESSAGE_PREFIX,
    COMMAND_FAILED_MESSAGE_SEPARATOR, COMMAND_IO_ERROR_PREFIX, COMMAND_PIPE_MISSING_MESSAGE,
    COMMAND_PIPE_READER_DISCONNECTED_MESSAGE, COMMAND_PROCESS_POLL_INTERVAL_MILLISECONDS,
    COMMAND_TIMEOUT_MESSAGE_PREFIX, COMMAND_TIMEOUT_SECONDS,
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

fn run_bounded_command(
    program: &str,
    arguments: &[String],
    timeout: Duration,
) -> Result<CommandOutput, CommandError> {
    let deadline = Instant::now() + timeout;
    let mut child = Command::new(program)
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let stdout_receiver = spawn_pipe_reader(child.stdout.take())?;
    let stderr_receiver = spawn_pipe_reader(child.stderr.take())?;
    let status = wait_for_child(&mut child, program, deadline)?;
    let stdout = receive_pipe_output(stdout_receiver, program, deadline)?;
    let stderr = receive_pipe_output(stderr_receiver, program, deadline)?;
    Ok(CommandOutput {
        success: status.success(),
        stdout: String::from_utf8_lossy(&stdout).into_owned(),
        stderr: String::from_utf8_lossy(&stderr).into_owned(),
    })
}

fn spawn_pipe_reader<T: Read + Send + 'static>(
    pipe: Option<T>,
) -> Result<Receiver<io::Result<Vec<u8>>>, CommandError> {
    let mut pipe =
        pipe.ok_or_else(|| CommandError::Io(io::Error::other(COMMAND_PIPE_MISSING_MESSAGE)))?;
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut contents = Vec::new();
        let result = pipe.read_to_end(&mut contents).map(|_| contents);
        let _ = sender.send(result);
    });
    Ok(receiver)
}

fn wait_for_child(
    child: &mut Child,
    program: &str,
    deadline: Instant,
) -> Result<ExitStatus, CommandError> {
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(status);
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err(build_timeout_error(program));
        }
        thread::sleep(Duration::from_millis(
            COMMAND_PROCESS_POLL_INTERVAL_MILLISECONDS,
        ));
    }
}

fn receive_pipe_output(
    receiver: Receiver<io::Result<Vec<u8>>>,
    program: &str,
    deadline: Instant,
) -> Result<Vec<u8>, CommandError> {
    let remaining = deadline.saturating_duration_since(Instant::now());
    match receiver.recv_timeout(remaining) {
        Ok(Ok(contents)) => Ok(contents),
        Ok(Err(source)) => Err(CommandError::Io(source)),
        Err(RecvTimeoutError::Timeout) => Err(build_timeout_error(program)),
        Err(RecvTimeoutError::Disconnected) => Err(CommandError::Io(io::Error::other(
            COMMAND_PIPE_READER_DISCONNECTED_MESSAGE,
        ))),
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

fn build_timeout_error(program: &str) -> CommandError {
    CommandError::Failed {
        program: program.to_owned(),
        message: COMMAND_TIMEOUT_MESSAGE_PREFIX.to_owned(),
    }
}
