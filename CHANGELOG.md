# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Added the blocking std host of the io-process request, carved out of io-free-hosts' `process` module: `ProcessHostStd` (`exec`, the `terminal` field), serving `ProcessExec` with `std::process`, a program failing to start reported with no exit code and the reason on its standard error.

  Paths `io_free_hosts::process::std` become `io_process_std`: the crate root exports `Module<'a>` and `Slot` (`io_process::ProcessSlot`), so a catalogue reads `process: io_process_std;`. The crate has no cargo feature.
