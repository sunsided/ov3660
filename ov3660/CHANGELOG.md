# Changelog

All notable changes to this project will be documented in this file.
This project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0](https://github.com/sunsided/ov3660/compare/ov3660-v0.1.0...ov3660-v0.2.0) - 2026-12-19

### Added

- Add exposure, color and detail controls
- Add property tests for setter order and the pixel clock

### Changed

- Keep the pixel clock property inside the XCLK range
- Tie the image option harness to its inputs
- Prove the configuration plans with Kani
- Mark breaking changelog entries as CONTRIBUTING.md asks
- Validate the config before init, keep unknown format values, drop the bus trait
- Move the changelog entries under 0.1.0

### Dependencies

- Bump both crates to 0.2.0

### Fixed

- Correct the control docs to match the code

### Removed

- Drop an exposure case that did not test the range check

### Changed

- [**breaking**] `Ov3660` holds the bus directly. `Interface` and `I2cInterface` are gone.
- [**breaking**] `registers::OutputFormat::Other` carries its value; see the `ov3660-registers`
  changelog.

### Fixed

- `init` rejects a JPEG quality above 63 before it resets the sensor.

## [0.1.0] - 2026-12-19

### Added

- Blocking driver on `embedded-hal` and async driver on `embedded-hal-async` (`async` feature),
  generated from one source.
- Bring-up with identity check, software reset, the vendor defaults and `Config`.
- Pixel format, frame size, PLL, orientation, JPEG quality and test pattern setters; typed
  `read`, `write` and `modify`, and untyped `read_register` and `write_register`.
- `Error` implements `Display` and `core::error::Error`, and is `#[non_exhaustive]`.
