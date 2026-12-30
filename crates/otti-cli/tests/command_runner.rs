//! Bounded system command runner and shared command error behavior.

mod common;

use std::io;
use std::time::Duration;

use common::fake_probe::{
    FakeCommandResponse, FakeCommandRunner, build_failure_output, build_success_output,
};
use otti_cli::command_runner::{
    CommandError, CommandOutput, CommandRunner, ProbeCommand, SystemCommandRunner,
    run_checked_command,
};
use otti_shared::constant::{
    COMMAND_FAILED_EMPTY_STDERR_MESSAGE, COMMAND_FAILED_MESSAGE_PREFIX,
    COMMAND_FAILED_MESSAGE_SEPARATOR, COMMAND_IO_ERROR_PREFIX, COMMAND_TIMEOUT_MESSAGE_PREFIX,
};
use otti_test_support::build_shell_script_arguments;
use otti_test_support::constant::{
    COMMAND_TEST_COMPLETION_TIMEOUT_MILLISECONDS, COMMAND_TEST_EMPTY_FAILURE_SCRIPT,
    COMMAND_TEST_FAILURE_SCRIPT, COMMAND_TEST_FAILURE_STDERR, COMMAND_TEST_HUNG_SCRIPT,
    COMMAND_TEST_IO_ERROR_MESSAGE, COMMAND_TEST_MISSING_PROGRAM_PATH, COMMAND_TEST_SHELL_PROGRAM,
    COMMAND_TEST_SUCCESS_OUTPUT, COMMAND_TEST_SUCCESS_SCRIPT, COMMAND_TEST_TIMEOUT_MILLISECONDS,
};

fn run_test_script(script: &str, timeout: Duration) -> Result<CommandOutput, CommandError> {
    let command = build_test_script_command(script);
    SystemCommandRunner::with_timeout(timeout).run(&command.program, &command.arguments)
}

fn build_test_script_command(script: &str) -> ProbeCommand {
    ProbeCommand::new(
        COMMAND_TEST_SHELL_PROGRAM,
        build_shell_script_arguments(script),
    )
}

fn build_test_command() -> ProbeCommand {
    ProbeCommand::new(COMMAND_TEST_SHELL_PROGRAM, Vec::<&str>::new())
}

fn assert_timeout_failure(error: &CommandError) {
    assert!(matches!(
        error,
        CommandError::Timeout { program, .. } if program == COMMAND_TEST_SHELL_PROGRAM
    ));
    let expected_prefix = [
        COMMAND_FAILED_MESSAGE_PREFIX,
        COMMAND_TEST_SHELL_PROGRAM,
        COMMAND_FAILED_MESSAGE_SEPARATOR,
        COMMAND_TIMEOUT_MESSAGE_PREFIX,
    ]
    .concat();
    assert!(error.to_string().starts_with(&expected_prefix));
}

#[test]
fn bounded_command_returns_stdout_on_success() {
    let timeout = Duration::from_millis(COMMAND_TEST_COMPLETION_TIMEOUT_MILLISECONDS);
    let output = run_test_script(COMMAND_TEST_SUCCESS_SCRIPT, timeout).expect("bounded output");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        COMMAND_TEST_SUCCESS_OUTPUT
    );
    assert!(output.stderr.is_empty());
}

#[test]
fn bounded_command_times_out_hung_command() {
    let timeout = Duration::from_millis(COMMAND_TEST_TIMEOUT_MILLISECONDS);
    let error = run_test_script(COMMAND_TEST_HUNG_SCRIPT, timeout).expect_err("timeout");
    assert_timeout_failure(&error);
}

#[test]
fn bounded_command_returns_unsuccessful_output_on_nonzero_exit() {
    let output = run_test_script(
        COMMAND_TEST_FAILURE_SCRIPT,
        Duration::from_millis(COMMAND_TEST_COMPLETION_TIMEOUT_MILLISECONDS),
    )
    .expect("unsuccessful output");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert_eq!(stderr, COMMAND_TEST_FAILURE_STDERR);
}

#[test]
fn run_checked_command_converts_unsuccessful_real_output() {
    let timeout = Duration::from_millis(COMMAND_TEST_COMPLETION_TIMEOUT_MILLISECONDS);
    let runner = SystemCommandRunner::with_timeout(timeout);
    let command = build_test_script_command(COMMAND_TEST_FAILURE_SCRIPT);
    let error = run_checked_command(&runner, &command).expect_err("failure");
    assert!(matches!(
        &error,
        CommandError::Failed { program, message }
            if program == COMMAND_TEST_SHELL_PROGRAM && message == COMMAND_TEST_FAILURE_STDERR
    ));
    let expected_display = [
        COMMAND_FAILED_MESSAGE_PREFIX,
        COMMAND_TEST_SHELL_PROGRAM,
        COMMAND_FAILED_MESSAGE_SEPARATOR,
        COMMAND_TEST_FAILURE_STDERR,
    ]
    .concat();
    assert_eq!(error.to_string(), expected_display);
}

#[test]
fn run_checked_command_uses_empty_stderr_message_when_missing() {
    let timeout = Duration::from_millis(COMMAND_TEST_COMPLETION_TIMEOUT_MILLISECONDS);
    let runner = SystemCommandRunner::with_timeout(timeout);
    let command = build_test_script_command(COMMAND_TEST_EMPTY_FAILURE_SCRIPT);
    let error = run_checked_command(&runner, &command).expect_err("failure");
    assert!(matches!(
        &error,
        CommandError::Failed { program, message }
            if program == COMMAND_TEST_SHELL_PROGRAM
                && message == COMMAND_FAILED_EMPTY_STDERR_MESSAGE
    ));
}

#[test]
fn bounded_command_reports_spawn_io_error() {
    let error = SystemCommandRunner::default()
        .run(COMMAND_TEST_MISSING_PROGRAM_PATH, &[])
        .expect_err("missing program");
    assert!(matches!(error, CommandError::Spawn { .. }));
    assert!(error.to_string().starts_with(COMMAND_IO_ERROR_PREFIX));
}

#[test]
fn command_error_io_display_uses_generic_prefix() {
    let error = CommandError::Io(io::Error::other(COMMAND_TEST_IO_ERROR_MESSAGE));
    let expected_display = [COMMAND_IO_ERROR_PREFIX, COMMAND_TEST_IO_ERROR_MESSAGE].concat();
    assert_eq!(error.to_string(), expected_display);
}

#[test]
fn run_checked_command_returns_stdout_on_success() {
    let runner = FakeCommandRunner::new(vec![FakeCommandResponse::Output(build_success_output(
        COMMAND_TEST_SUCCESS_OUTPUT,
    ))]);
    let command = build_test_command();
    let stdout = run_checked_command(&runner, &command).expect("checked output");
    assert_eq!(stdout, COMMAND_TEST_SUCCESS_OUTPUT);
    assert_eq!(runner.get_commands(), vec![command]);
}

#[test]
fn run_checked_command_converts_unsuccessful_output() {
    let runner = FakeCommandRunner::new(vec![FakeCommandResponse::Output(build_failure_output(
        COMMAND_TEST_FAILURE_STDERR,
    ))]);
    let command = build_test_command();
    let error = run_checked_command(&runner, &command).expect_err("failure output");
    assert!(matches!(
        error,
        CommandError::Failed { program, message }
            if program == COMMAND_TEST_SHELL_PROGRAM && message == COMMAND_TEST_FAILURE_STDERR
    ));
}

#[test]
fn run_checked_command_propagates_runner_failure() {
    let runner = FakeCommandRunner::new(vec![FakeCommandResponse::Failure(CommandError::Failed {
        program: COMMAND_TEST_SHELL_PROGRAM.to_owned(),
        message: COMMAND_TEST_FAILURE_STDERR.to_owned(),
    })]);
    let command = build_test_command();
    let error = run_checked_command(&runner, &command).expect_err("runner failure");
    assert!(matches!(
        error,
        CommandError::Failed { program, message }
            if program == COMMAND_TEST_SHELL_PROGRAM && message == COMMAND_TEST_FAILURE_STDERR
    ));
}
