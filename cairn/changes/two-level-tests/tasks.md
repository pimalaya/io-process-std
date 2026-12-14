---
cairn: tasks
change: two-level-tests
---

# Tasks

- [ ] Owner rulings on Q1, Q2 and Q3 of the proposal.
- [ ] Move readme_shows_the_hello_example as ruled in Q1; delete tests/readme.rs.
- [x] Keep the 4 I tests of tests/process.rs; write `use crate::command;` in `mod catalogue`.
- [x] Integration: `cat` given 1 MiB returns it whole, under a timeout of the test's own (`exec_within`, 10 s). It hangs: a_large_input_echoed_as_it_is_read_comes_back_whole is `#[ignore]` with the reason. The fix (write the input on a thread, or read the outputs while writing) is a separate change, never a test adjusted to it.
- [x] Integration: a program exiting without reading 1 MiB of input reports exit 0 (a_program_exiting_without_reading_its_input_reports_its_code).
- [ ] Integration: a program killed by a signal, its output as ruled in Q2.
- [ ] Integration: the terminal lent under a pseudo-terminal, if ruled in Q3.
- [x] The doc example of src/lib.rs imports `app` instead of writing `io_free::app!` (crate-004).
- [x] Gate: `cargo fmt --check`, `cargo clippy --all-targets` default and all features with `-D warnings`, `cargo test` default and all features, `cargo deny check`, cairn/verify.sh; counts per binary before (lib 0, process 4, readme 1) and after (lib 0, process 6 with 1 ignored, readme 1).
- [x] Log 2026-12-14-two-level-tests.md.
- [ ] Archive the change once Q1 to Q3 are ruled and carried out, and the `exec` deadlock fixed in its own change (the ignored test then runs).
