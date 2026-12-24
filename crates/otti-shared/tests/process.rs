//! Bounded system-command runner behavior.

use std::io::{self, Cursor, Read};
use std::path::Path;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use otti_shared::constant::{
    COMMAND_FAILED_MESSAGE_PREFIX, COMMAND_FAILED_MESSAGE_SEPARATOR, COMMAND_IO_ERROR_PREFIX,
    COMMAND_PIPE_READER_DISCONNECTED_MESSAGE, COMMAND_TIMEOUT_MESSAGE_PREFIX,
};
use otti_shared::process::{
    CommandError, CommandOutput, build_timeout_error, receive_pipe_output, run_bounded_command,
    spawn_pipe_reader,
};
use otti_test_support::build_shell_script_arguments;
use otti_test_support::constant::{
    COMMAND_TEST_COMPLETION_TIMEOUT_MILLISECONDS, COMMAND_TEST_DESCENDANT_SCRIPT,
    COMMAND_TEST_FAILURE_SCRIPT, COMMAND_TEST_FAILURE_STDERR, COMMAND_TEST_HUNG_SCRIPT,
    COMMAND_TEST_INVALID_UTF8_BYTE, COMMAND_TEST_INVALID_UTF8_SCRIPT,
    COMMAND_TEST_IO_ERROR_MESSAGE, COMMAND_TEST_MISSING_PROGRAM_PATH,
    COMMAND_TEST_PROMPT_RETURN_MILLISECONDS, COMMAND_TEST_SHELL_PROGRAM,
    COMMAND_TEST_STDOUT_AND_STDERR_SCRIPT, COMMAND_TEST_SUCCESS_OUTPUT,
    COMMAND_TEST_TIMEOUT_MILLISECONDS,
};

struct FailingPipeReader;

impl Read for FailingPipeReader {
    fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::other(COMMAND_TEST_IO_ERROR_MESSAGE))
    }
}

fn run_test_script(script: &str, timeout: Duration) -> Result<CommandOutput, CommandError> {
    run_bounded_command(
        COMMAND_TEST_SHELL_PROGRAM,
        &build_shell_script_arguments(script),
        timeout,
    )
}

fn build_future_deadline() -> Instant {
    Instant::now() + Duration::from_millis(COMMAND_TEST_COMPLETION_TIMEOUT_MILLISECONDS)
}

fn assert_timeout_promptly(script: &str, description: &str) {
    let timeout = Duration::from_millis(COMMAND_TEST_TIMEOUT_MILLISECONDS);
    let started = Instant::now();
    let error = run_test_script(script, timeout).expect_err("timeout");
    let elapsed = started.elapsed();
    assert!(
        matches!(
            &error,
            CommandError::Timeout {
                program,
                timeout: error_timeout,
            } if program == COMMAND_TEST_SHELL_PROGRAM && *error_timeout == timeout
        ),
        "unexpected error: {error:?}"
    );
    assert!(
        elapsed.as_millis() < COMMAND_TEST_PROMPT_RETURN_MILLISECONDS,
        "{description} returned after {elapsed:?}"
    );
}

#[test]
fn run_bounded_command_captures_success_output_bytes() {
    let timeout = Duration::from_millis(COMMAND_TEST_COMPLETION_TIMEOUT_MILLISECONDS);
    let output =
        run_test_script(COMMAND_TEST_STDOUT_AND_STDERR_SCRIPT, timeout).expect("bounded output");
    assert!(output.status.success());
    assert_eq!(output.stdout, COMMAND_TEST_SUCCESS_OUTPUT.as_bytes());
    assert_eq!(output.stderr, COMMAND_TEST_FAILURE_STDERR.as_bytes());
}

#[test]
fn run_bounded_command_returns_unsuccessful_output_on_nonzero_exit() {
    let timeout = Duration::from_millis(COMMAND_TEST_COMPLETION_TIMEOUT_MILLISECONDS);
    let output =
        run_test_script(COMMAND_TEST_FAILURE_SCRIPT, timeout).expect("unsuccessful output");
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert_eq!(output.stderr, COMMAND_TEST_FAILURE_STDERR.as_bytes());
}

#[test]
fn run_bounded_command_times_out_hung_command() {
    assert_timeout_promptly(COMMAND_TEST_HUNG_SCRIPT, "hung command");
}

#[test]
fn run_bounded_command_times_out_when_descendant_holds_pipe() {
    assert_timeout_promptly(
        COMMAND_TEST_DESCENDANT_SCRIPT,
        "command with open descendant pipe",
    );
}

#[test]
fn run_bounded_command_returns_invalid_utf8_stdout_bytes() {
    let timeout = Duration::from_millis(COMMAND_TEST_COMPLETION_TIMEOUT_MILLISECONDS);
    let output =
        run_test_script(COMMAND_TEST_INVALID_UTF8_SCRIPT, timeout).expect("raw output bytes");
    assert!(output.status.success());
    assert_eq!(output.stdout, vec![COMMAND_TEST_INVALID_UTF8_BYTE]);
    assert!(output.stderr.is_empty());
}

#[test]
fn run_bounded_command_reports_spawn_failure() {
    let timeout = Duration::from_millis(COMMAND_TEST_COMPLETION_TIMEOUT_MILLISECONDS);
    let arguments: [&str; 0] = [];
    let error = run_bounded_command(
        Path::new(COMMAND_TEST_MISSING_PROGRAM_PATH),
        &arguments,
        timeout,
    )
    .expect_err("missing program");
    let display = error.to_string();
    let (program, source) = match error {
        CommandError::Spawn { program, source } => (program, source),
        other => panic!("expected spawn error, got {other:?}"),
    };
    assert_eq!(program, COMMAND_TEST_MISSING_PROGRAM_PATH);
    let expected_display = [COMMAND_IO_ERROR_PREFIX, source.to_string().as_str()].concat();
    assert_eq!(display, expected_display);
}

#[test]
fn build_timeout_error_reports_program_timeout_and_display() {
    let timeout = Duration::from_millis(COMMAND_TEST_TIMEOUT_MILLISECONDS);
    let error = build_timeout_error(COMMAND_TEST_SHELL_PROGRAM, timeout);
    assert!(matches!(
        &error,
        CommandError::Timeout {
            program,
            timeout: error_timeout,
        } if program == COMMAND_TEST_SHELL_PROGRAM && *error_timeout == timeout
    ));
    let expected_display = [
        COMMAND_FAILED_MESSAGE_PREFIX,
        COMMAND_TEST_SHELL_PROGRAM,
        COMMAND_FAILED_MESSAGE_SEPARATOR,
        COMMAND_TIMEOUT_MESSAGE_PREFIX,
    ]
    .concat();
    assert_eq!(error.to_string(), expected_display);
}

#[test]
fn spawn_pipe_reader_and_receive_pipe_output_return_bytes() {
    let contents = COMMAND_TEST_SUCCESS_OUTPUT.as_bytes().to_vec();
    let receiver = spawn_pipe_reader(Cursor::new(contents.clone()));
    let output = receive_pipe_output(
        receiver,
        COMMAND_TEST_SHELL_PROGRAM,
        build_future_deadline(),
    )
    .expect("pipe output");
    assert_eq!(output, contents);
}

#[test]
fn receive_pipe_output_reports_pipe_read_error() {
    let receiver = spawn_pipe_reader(FailingPipeReader);
    let error = receive_pipe_output(
        receiver,
        COMMAND_TEST_SHELL_PROGRAM,
        build_future_deadline(),
    )
    .expect_err("pipe read error");
    assert!(matches!(
        error,
        CommandError::Io(source) if source.to_string() == COMMAND_TEST_IO_ERROR_MESSAGE
    ));
}

#[test]
fn receive_pipe_output_reports_disconnected_reader() {
    let (sender, receiver) = mpsc::channel::<io::Result<Vec<u8>>>();
    drop(sender);
    let error = receive_pipe_output(
        receiver,
        COMMAND_TEST_SHELL_PROGRAM,
        build_future_deadline(),
    )
    .expect_err("disconnected reader");
    assert!(matches!(
        error,
        CommandError::Io(source)
            if source.to_string() == COMMAND_PIPE_READER_DISCONNECTED_MESSAGE
    ));
}

#[test]
fn receive_pipe_output_times_out_at_deadline() {
    let (_sender, receiver) = mpsc::channel::<io::Result<Vec<u8>>>();
    let requested = Duration::from_millis(COMMAND_TEST_TIMEOUT_MILLISECONDS);
    let deadline = Instant::now() + requested;
    let error = receive_pipe_output(receiver, COMMAND_TEST_SHELL_PROGRAM, deadline)
        .expect_err("pipe timeout");
    let display = error.to_string();
    let CommandError::Timeout { program, timeout } = error else {
        panic!("expected timeout error");
    };
    assert_eq!(program, COMMAND_TEST_SHELL_PROGRAM);
    assert!(timeout <= requested);
    let expected_display = [
        COMMAND_FAILED_MESSAGE_PREFIX,
        COMMAND_TEST_SHELL_PROGRAM,
        COMMAND_FAILED_MESSAGE_SEPARATOR,
        COMMAND_TIMEOUT_MESSAGE_PREFIX,
    ]
    .concat();
    assert_eq!(display, expected_display);
}
