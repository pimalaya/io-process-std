//! # Process
//!
//! `ProcessHostStd` running real programs: their input, output and exit code,
//! and a program failing to start.

#![cfg(unix)]

use std::{sync::mpsc, thread, time::Duration};

use io_process::{ProcessCommand, ProcessOutput};
use io_process_std::ProcessHostStd;

fn command(argv: &[&str], stdin: &[u8]) -> ProcessCommand {
    ProcessCommand {
        argv: argv.iter().map(|arg| String::from(*arg)).collect(),
        stdin: stdin.to_vec(),
    }
}

#[test]
fn a_program_reads_its_input_and_reports_its_output() {
    let host = ProcessHostStd::default();
    let script = "cat; echo oops >&2; exit 3";

    let output = host.exec(command(&["/bin/sh", "-c", script], b"hello"));

    assert_eq!(output.status, Some(3));
    assert_eq!(output.stdout, b"hello");
    assert_eq!(output.stderr, b"oops\n");
}

#[test]
fn a_program_given_nothing_reads_nothing() {
    let host = ProcessHostStd { terminal: false };

    let output = host.exec(command(&["/bin/sh", "-c", "cat; echo done"], b""));

    assert_eq!(output.status, Some(0));
    assert_eq!(output.stdout, b"done\n");
}

/// Runs `command` on a thread of its own, failing the test past `limit`
/// rather than hanging the suite.
fn exec_within(command: ProcessCommand, limit: Duration) -> ProcessOutput {
    let (sender, receiver) = mpsc::channel();

    thread::spawn(move || {
        let output = ProcessHostStd::default().exec(command);
        let _ = sender.send(output);
    });

    match receiver.recv_timeout(limit) {
        Ok(output) => output,
        Err(_) => panic!("the program did not end within {limit:?}"),
    }
}

#[test]
#[ignore = "exec deadlocks: it writes the whole input before reading any \
            output, so cat blocks on a full output pipe while exec blocks \
            on a full input pipe (bug reported 2026-12-14)"]
fn a_large_input_echoed_as_it_is_read_comes_back_whole() {
    let input = vec![b'x'; 1024 * 1024];

    let output = exec_within(command(&["cat"], &input), Duration::from_secs(10));

    assert_eq!(output.status, Some(0));
    assert_eq!(output.stdout.len(), input.len());
    assert!(output.stdout == input);
}

#[test]
fn a_program_exiting_without_reading_its_input_reports_its_code() {
    let input = vec![b'x'; 1024 * 1024];
    let argv = ["/bin/sh", "-c", "exit 0"];

    let output = exec_within(command(&argv, &input), Duration::from_secs(10));

    assert_eq!(output.status, Some(0));
    assert!(output.stdout.is_empty());
}

#[test]
fn a_program_failing_to_start_says_why() {
    let host = ProcessHostStd::default();

    let output = host.exec(command(&["/nonexistent/program"], b""));
    assert_eq!(output.status, None);
    assert!(!output.stderr.is_empty());

    let output = host.exec(command(&[], b""));
    assert_eq!(output.status, None);
    assert_eq!(output.stderr, b"Empty command");
}

mod catalogue {
    use io_free::{app, io::Io, run::Run, vocab::Yields};
    use io_process::{ProcessAsk, ProcessExec};

    use crate::command;

    async fn hello<V: Yields<ProcessExec>>(io: Io<V>) -> Vec<u8> {
        io.exec(command(&["echo", "hello"], b"")).await.stdout
    }

    app! {
        process: io_process_std;
    }

    /// The crate root's `Module` and `Slot` make a catalogue line: a
    /// coroutine asking a program is answered by the host.
    #[test]
    fn a_catalogue_line_runs_a_program() {
        let mut app = App::new(&());

        assert_eq!(app.run(hello), b"hello\n");
    }
}
