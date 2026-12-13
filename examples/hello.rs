//! # Hello
//!
//! A coroutine asking a program to say hello, run on an application whose
//! process module is io-process-std's. README.md shows this file as is.

use io_free::{app, io::Io, run::Run, vocab::Yields};
use io_process::{ProcessAsk, ProcessCommand, ProcessExec};

/// The protocol: no process of its own, only requests.
async fn hello<V: Yields<ProcessExec>>(io: Io<V>) -> Result<String, String> {
    let command = ProcessCommand {
        argv: vec!["echo".into(), "hello".into()],
        stdin: Vec::new(),
    };

    let output = io.exec(command).await;

    match output.status {
        Some(0) => Ok(String::from_utf8_lossy(&output.stdout).into_owned()),
        _ => Err(String::from_utf8_lossy(&output.stderr).into_owned()),
    }
}

app! {
    process: io_process_std;
}

fn main() {
    let mut app = App::new(&());
    print!("{}", app.run(hello).unwrap());
}
