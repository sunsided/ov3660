# Changelog

All notable changes to this project will be documented in this file.
This project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.2](https://github.com/sunsided/ov3660/compare/ov3660-v0.2.1...ov3660-v0.2.2) - 2026-12-19

### Changed

- Make raw output a real Bayer mosaic ([#9](https://github.com/sunsided/ov3660/pull/9))

## [0.2.1](https://github.com/sunsided/ov3660/compare/ov3660-v0.2.0...ov3660-v0.2.1) - 2026-12-19

### Changed

- Make format switches leave the same state as init ([#7](https://github.com/sunsided/ov3660/pull/7))

### Fixed

- `PixelFormat::Raw` sends a Bayer mosaic. The vendor table left the format mux on YUV, so
  the data was luma and chroma. Raw now uses the ISP raw path, which the scaler cannot
  reach: the sensor skips and bins to the image size and the image comes from the center
  of the window, so smaller raw sizes show less of the scene (see `PixelFormat::Raw`).
  The order is BGGR, also when flipped.
- `set_pixel_format` leaves the same registers as `init` with that format. RGB565 to raw
  kept the RGB path of the format mux, and leaving JPEG kept the JPEG clock and FIFO settings.
- `set_pll` rejects a pixel clock divider of 0, as the `Pll` documentation states.

## [0.2.0](https://github.com/sunsided/ov3660/compare/ov3660-v0.1.0...ov3660-v0.2.0) - 2026-12-19

### Added

- Exposure controls: `set_ae_level`, `set_manual_exposure`, `set_manual_gain`,
  `set_gain_ceiling` and `set_night_mode`.
- Color controls: `set_white_balance_preset`, `set_advanced_awb`, `set_brightness`,
  `set_contrast`, `set_saturation` and `set_special_effect`.
- Detail controls: `set_sharpness`, `set_denoise` and `set_correction_blocks`.
- The types `SpecialEffect`, `WhiteBalancePreset` and `CorrectionBlocks`, and the constant
  `MAX_GAIN`.

### Changed

- [**breaking**] `Ov3660` holds the bus directly. `Interface` and `I2cInterface` are gone.
- [**breaking**] `registers::OutputFormat::Other` carries its value; see the `ov3660-registers`
  changelog.
- `Error::InvalidConfig` also reports a control value out of range.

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
