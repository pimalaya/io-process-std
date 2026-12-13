---
cairn: spec
capability: process
status: current
---

# Process

The blocking process module of an application's catalogue, answering io-process's `ProcessExec` on std. A coroutine needing a program run (a secret command, a sendmail) asks `ProcessExec`, and `ProcessHostStd` answers it.

### Requirement: A program run for a coroutine

`ProcessHostStd::exec` SHALL run a program to its end and report its exit code, standard output and standard error. A program given input SHALL read it from a pipe; one given none SHALL read the terminal when `terminal` is set and there is one, else nothing. A program failing to start, an empty command included, SHALL be reported with no exit code and the reason on its standard error. `exec` SHALL stay public, so a host of another runtime runs it on its blocking pool.

#### Scenario: A program that does not exist
- GIVEN a command naming no program on the path
- WHEN it is run
- THEN the output has no exit code and says why on its standard error

### Requirement: A catalogue module

The crate root SHALL export `Module<'a>`, naming `ProcessHostStd`, and `Slot`, naming io-process's `ProcessSlot`, so a catalogue reads `process: io_process_std;`. The module SHALL be built from nothing, lending no terminal, and SHALL serve `ProcessExec` with `exec`; an application lending the terminal sets `terminal` on its `App`'s module. The crate SHALL have no cargo feature.

#### Scenario: A catalogue line
- GIVEN an `app!` naming `process: io_process_std;`
- WHEN a coroutine run on its `App` asks `echo hello`
- THEN it gets exit code 0 and `hello` on the standard output
