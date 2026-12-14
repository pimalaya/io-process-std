---
cairn: change
id: two-level-tests
status: active
created: 2026-12-14
---

# Tests on two levels (GUIDELINES tests-002)

## Why

GUIDELINES tests-002 and the owner's rulings of 2026-12-14 (io-free cairn/changes/family-two-level-tests) leave a crate two levels of tests: unit tests in src/, no network, a coroutine driven by hand; integration tests in tests/, production code through the public interface against real implementations, the OS included. This proposal is the inventory; it changes no code.

io-process-std is a host over `std::process`. Every test of tests/process.rs runs real programs (`/bin/sh`, `echo`, a missing path), through `ProcessHostStd::exec` or the crate's module in an `app!` catalogue: integration on the OS, kept as is. Only the README check moves; three behaviours of `exec` have no test yet.

## Summary

Pure unit tests in src/: 0.

Classified: 5 tests, all in tests/.

| Category | Count | Where |
| --- | --- | --- |
| D, duplicate | 0 | |
| U, unit | 1 | readme.rs 1 |
| H, F, C, O, P, G | 0 | |
| I, integration (real programs) | 4 | process.rs 4 |
| K, keep otherwise | 0 | |

Per test binary today (test attributes counted, no build): lib 0, process 4 (Unix only), readme 1. After: lib 1, process 4 plus the gaps filled (up to 7), readme gone.

## Tables

### tests/process.rs (the OS, Unix only)

| Test | Cat. | Reason | Target |
| --- | --- | --- | --- |
| a_program_reads_its_input_and_reports_its_output | I | `/bin/sh` reading a piped input, writing both outputs, exiting 3. | keep |
| a_program_given_nothing_reads_nothing | I | No input and no terminal: a null stdin, `cat` ends at once. | keep |
| a_program_failing_to_start_says_why | I | A missing program and an empty command: no code, the reason on stderr. | keep |
| catalogue::a_catalogue_line_runs_a_program | I | The crate's own module in `app!`, `echo` through `Run`. | keep |

### tests/readme.rs

| Test | Cat. | Reason | Target |
| --- | --- | --- | --- |
| readme_shows_the_hello_example | U | A text check of README.md against examples/hello.rs, no I/O. | src/lib.rs test module; question Q1 |

## Test-only code

Production code: none. No `#[cfg(test)]` item, no test-only constructor or constant in src/lib.rs.

Fakes in tests/: none. The `app!` catalogue of tests/process.rs (lines 53-75) names the crate's own module. Style, to fix while there: `mod catalogue` imports `use super::command;` (line 57), which the family's rules write `use crate::command;`.

## Integration gaps

All three run real programs on the CI runner (Ubuntu), Unix only like the rest of the file.

| Behaviour | Real thing | Note |
| --- | --- | --- |
| A large input to a program echoing it as it reads (`cat` given 1 MiB) comes back whole | `/bin/cat` | `exec` writes the whole input (`write_all`) before reading any output (`wait_with_output`): once the output pipe fills, `cat` blocks writing it while `exec` blocks writing the input. Read from the code, not run: the test would show whether it hangs, and needs a timeout of its own (a thread and a channel) so a hang fails rather than stalls CI. |
| A program exiting without reading its input still reports its code | `/bin/sh -c 'exit 0'` given 1 MiB | The write error (`EPIPE`) is dropped on purpose (`let _ =`); nothing pins it. |
| A program killed by a signal | `/bin/sh -c 'kill -9 $$'` | `status.code()` is `None`, the same as a program that never started; question Q2. |

The terminal lent to a program given no input (`terminal: true` with a tty on stdin) has no test: it needs a pseudo-terminal around the test binary (`script -qc`, util-linux, on the runner), the child re-run trick of io-env-std. Question Q3.

## Questions for the owner

- Q1 (family-wide, the 12 io-free crates): tests/readme.rs becomes a unit test closing src/lib.rs, or is deleted as a lint rather than a test.
- Q2: a program killed by a signal answers no exit code and whatever it wrote on stderr, which reads as "failed to start" under the spec; is that the wanted contract, or does io-process need a way to tell them apart? A test pins whichever is ruled.
- Q3: the terminal lending path is worth an integration test under a pseudo-terminal, or left to manual checks?
