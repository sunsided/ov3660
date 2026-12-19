# Changelog

All notable changes to this project will be documented in this file.
This project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-19

### Added

- Blocking driver on `embedded-hal` and async driver on `embedded-hal-async` (`async` feature),
  generated from one source.
- Bring-up with identity check, software reset, the vendor defaults and `Config`.
- Pixel format, frame size, PLL, orientation, JPEG quality and test pattern setters; typed
  `read`, `write` and `modify`, and untyped `read_register` and `write_register`.
- `Error` implements `Display` and `core::error::Error`, and is `#[non_exhaustive]`.
