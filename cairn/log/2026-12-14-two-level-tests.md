---
cairn: log
change: two-level-tests
landed: 2026-12-14
---

# Tests on two levels: the pipe gaps filled, a deadlock found

The inventory of cairn/changes/two-level-tests met the owner's rulings of 2026-12-14 (io-free cairn/changes/family-two-level-tests). The four tests of tests/process.rs run real programs and stay. Two integration gaps are filled on real programs, each under a timeout of the test's own (`exec_within`, a thread and a channel, 10 s) so a hang fails rather than stalls the suite:

- a_program_exiting_without_reading_its_input_reports_its_code: `/bin/sh -c 'exit 0'` given 1 MiB reports exit 0, the dropped `EPIPE` pinned.
- a_large_input_echoed_as_it_is_read_comes_back_whole: `cat` given 1 MiB. It hangs: `exec` writes the whole input (`write_all`) before reading any output (`wait_with_output`), so once the output pipe fills `cat` blocks writing it while `exec` blocks writing the input. Against the spec's "SHALL run a program to its end". The test is `#[ignore]` with the reason until a change fixes `exec` (write the input on a thread, or read the outputs while writing); production is untouched here.

`mod catalogue` imports `crate::command` instead of `super::command`, and the doc example of src/lib.rs imports `app` (crate-004).

Left for the owner, the change staying `active`: Q1 (tests/readme.rs, family-wide), Q2 (a program killed by a signal reads as one that never started), Q3 (the terminal under a pseudo-terminal).

Counts per binary: before lib 0, process 4, readme 1; after lib 0, process 6 (1 ignored), readme 1.
