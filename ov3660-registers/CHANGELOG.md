# Changelog

All notable changes to this project will be documented in this file.
This project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed

- [**breaking**] `OutputFormat::Other` keeps the value it was read from, so a read and write of
  `FormatMux` no longer turns 2 to 6 into 7.

## [0.1.0] - 2026-12-19

### Added

- Typed registers for identity, reset, PLL, timing, format and ISP control, on
  `hardware-registers` 0.5 with 16-bit register addresses, and the window and size pairs.
