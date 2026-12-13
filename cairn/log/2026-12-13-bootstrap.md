---
cairn: log
change: bootstrap
landed: 2026-12-13
---

# Bootstrap

Carved out of io-free-hosts' process module (io-free-hosts 94a82b2, master), whose history holds this code's past. io-free's change the-core-knows-no-request (rulings of 2026-12-13) leaves the core naming no request: each domain becomes a crate of its own, `io-<id>`, and each host one more, `io-<id>-<host>`, `io-<id>-std` being the blocking one and the base of the others. This is the process domain's std host, answering io-process.

The host came over unchanged in behaviour. What changed is the shape around it:

- paths: `io_free_hosts::process::std` became the crate root, `io_process_std`, exporting `Module<'a>` and `Slot`; the request is io-process's (`io_process::*` for `io_free::process::*`);
- `Slot` names io-process's `ProcessSlot`, where it named `io_free::slot::Process`;
- no cargo feature: the `process` and `std` features of io-free-hosts are the crate itself.

io-free-hosts' tests/process.rs came over (3 tests, Unix only, running /bin/sh and a missing program).

Capabilities recorded: process.
