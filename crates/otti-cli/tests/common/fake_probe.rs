#![allow(
    dead_code,
    reason = "each test binary uses a different subset of shared test helpers"
)]

//! Scripted fake command runner for probe and flow tests.

use std::collections::VecDeque;
use std::sync::Mutex;

use otti_cli::command_runner::{CommandError, CommandOutput, CommandRunner, ProbeCommand};

/// One scripted response of the fake command runner.
pub enum FakeCommandResponse {
    /// The command succeeds with this output.
    Output(CommandOutput),
    /// The command fails with this error.
    Failure(CommandError),
}

/// Fake command runner that records every command and answers from a scripted
/// queue.
pub struct FakeCommandRunner {
    responses: Mutex<VecDeque<FakeCommandResponse>>,
    commands: Mutex<Vec<ProbeCommand>>,
}

impl FakeCommandRunner {
    /// Builds a runner that answers each command with the next response.
    pub fn new(responses: Vec<FakeCommandResponse>) -> Self {
        Self {
            responses: Mutex::new(responses.into()),
            commands: Mutex::new(Vec::new()),
        }
    }

    /// Returns every command the runner has received.
    pub fn get_commands(&self) -> Vec<ProbeCommand> {
        self.commands.lock().expect("commands lock").clone()
    }
}

impl CommandRunner for FakeCommandRunner {
    fn run(&self, program: &str, arguments: &[String]) -> Result<CommandOutput, CommandError> {
        let command = ProbeCommand::new(program, arguments.to_vec());
        self.commands.lock().expect("commands lock").push(command);
        match self.responses.lock().expect("responses lock").pop_front() {
            Some(FakeCommandResponse::Output(output)) => Ok(output),
            Some(FakeCommandResponse::Failure(error)) => Err(error),
            None => Err(CommandError::Failed {
                program: program.to_owned(),
                message: "no scripted response".to_owned(),
            }),
        }
    }
}

/// Builds a successful command output with `stdout`.
pub fn build_success_output(stdout: &str) -> CommandOutput {
    CommandOutput {
        success: true,
        stdout: stdout.to_owned(),
        stderr: String::new(),
    }
}

/// Builds an unsuccessful command output with `stderr`.
pub fn build_failure_output(stderr: &str) -> CommandOutput {
    CommandOutput {
        success: false,
        stdout: String::new(),
        stderr: stderr.to_owned(),
    }
}
