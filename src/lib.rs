#![cfg_attr(docsrs, feature(doc_cfg))]

//! # io-process-std
//!
//! The blocking std host of the [io-process] request: [`ProcessHostStd`],
//! the process module of an [io-free] application's catalogue, running the
//! programs [`ProcessExec`] asks for with `std::process`.
//!
//! The crate root is the module an application names in its catalogue: it
//! exports [`Module`] and [`Slot`], so a line reads
//!
//! ```rust,ignore
//! use io_free::app;
//!
//! app! {
//!     process: io_process_std;
//! }
//! ```
//!
//! ## A program, to its end
//!
//! [`ProcessHostStd::exec`] runs a program to its end, its input piped, and
//! reports its exit code, standard output and standard error. A program
//! given no input reads nothing, or the terminal when the application lends
//! it ([`ProcessHostStd::terminal`], set on its `App`'s module) so that it
//! can prompt. A program that could not start ends with no exit code, the
//! reason on its standard error.
//!
//! ## Other hosts
//!
//! A host of another runtime runs [`ProcessHostStd::exec`] on its blocking
//! pool.
//!
//! [io-free]: https://docs.rs/io-free
//! [io-process]: https://docs.rs/io-process

use std::{
    io::{IsTerminal, Write, stdin},
    process::{Command, Stdio},
};

use io_free::{
    app::{self, Serve},
    buffer::HostBuffers,
    pump::Answer,
    vocab::Yields,
};
use io_process::{ProcessCommand, ProcessExec, ProcessOutput, ProcessSlot};
use log::{debug, trace};

/// Runs the programs an application's coroutines ask for.
#[derive(Clone, Copy, Debug, Default)]
pub struct ProcessHostStd {
    /// Lends the terminal, when there is one, to a program given no input,
    /// so that it can prompt.
    pub terminal: bool,
}

impl ProcessHostStd {
    /// Runs `command` to its end, its input piped.
    ///
    /// A program failing to start gives no exit code and the reason on its
    /// standard error.
    pub fn exec(&self, command: ProcessCommand) -> ProcessOutput {
        let Some((program, args)) = command.argv.split_first() else {
            return failed("Empty command");
        };

        let stdin_mode = match (command.stdin.is_empty(), self.terminal) {
            (false, _) => Stdio::piped(),
            (true, true) if stdin().is_terminal() => Stdio::inherit(),
            (true, _) => Stdio::null(),
        };

        debug!("run program");
        trace!("program: {program}");

        let spawned = Command::new(program)
            .args(args)
            .stdin(stdin_mode)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();

        let mut child = match spawned {
            Ok(child) => child,
            Err(err) => return failed(&err.to_string()),
        };

        if let Some(mut input) = child.stdin.take() {
            let _ = input.write_all(&command.stdin);
        }

        match child.wait_with_output() {
            Ok(output) => ProcessOutput {
                status: output.status.code(),
                stdout: output.stdout,
                stderr: output.stderr,
            },
            Err(err) => failed(&err.to_string()),
        }
    }
}

/// Built from nothing, lending no terminal.
impl app::Module<'_> for ProcessHostStd {
    type Vocab = ProcessExec;
    type View = ();

    fn new((): ()) -> Self {
        Self::default()
    }
}

/// Serves [`ProcessExec`] with [`ProcessHostStd::exec`].
impl<V: Yields<ProcessExec>> Serve<ProcessExec, V> for ProcessHostStd {
    fn serve<B: HostBuffers>(&mut self, command: ProcessCommand, answer: Answer<'_, V, B>) {
        answer.reply(V::reply(self.exec(command)));
    }
}

/// The module `app!` reads.
pub type Module<'a> = ProcessHostStd;

/// Its slot.
pub type Slot = ProcessSlot;

/// The output of a program that could not run, saying why.
fn failed(reason: &str) -> ProcessOutput {
    ProcessOutput {
        status: None,
        stdout: Vec::new(),
        stderr: reason.as_bytes().to_vec(),
    }
}
