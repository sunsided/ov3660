# Changelog

All notable changes to this project will be documented in this file.
This project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.1](https://github.com/sunsided/ov3660/compare/ov3660-registers-v0.2.0...ov3660-registers-v0.2.1) - 2026-12-19

### Changed

- Make raw output a real Bayer mosaic ([#9](https://github.com/sunsided/ov3660/pull/9))

## [0.2.0](https://github.com/sunsided/ov3660/compare/ov3660-registers-v0.1.0...ov3660-registers-v0.2.0) - 2026-12-19

### Added

- Registers of the exposure, color and correction controls: `IspControl00`, `AecCtrl00`,
  `AwbManual`, `AwbCtrl83`, `SdeCtrl8` and `SharpenDenoiseCtrl`, and the `control` module
  with the addresses of the value registers.

### Fixed

- [**breaking**] `OutputFormat::Other` keeps the value it was read from, so a read and write of
  `FormatMux` no longer turns 2 to 6 into 7.

## [0.1.0] - 2026-12-19

### Added

- Typed registers for identity, reset, PLL, timing, format and ISP control, on
  `hardware-registers` 0.5 with 16-bit register addresses, and the window and size pairs.
