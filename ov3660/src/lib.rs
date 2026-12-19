//! # OV3660 driver
//!
//! A `no_std` driver for the OmniVision OV3660 3-megapixel image sensor, built on
//! [`embedded-hal`] 1.0. It talks to the camera control bus (SCCB, an I²C variant) only:
//! identity, reset, output format, frame size, clocks, JPEG quality, orientation, the test
//! pattern, and the exposure, color and detail controls. Enable the `async` feature for the
//! same driver on [`embedded-hal-async`] in [`asynch`].
//!
//! The image itself leaves the sensor on the parallel DVP bus: eight data lines plus
//! `PCLK`, `HREF` and `VSYNC`. Capturing it needs a camera peripheral and DMA of the host,
//! such as the I2S camera mode of the ESP32 or `LCD_CAM` of the ESP32-S3, so it is not part
//! of a platform-agnostic driver.
//!
//! ## Example
//!
//! ```
//! # use core::cell::RefCell;
//! # use ov3660_sim::{FakeDelay, FakeI2c, Ov3660Model};
//! use ov3660::{Config, FrameSize, Ov3660, PixelFormat};
//! # let model = RefCell::new(Ov3660Model::new());
//! # let (i2c, mut delay) = (FakeI2c::new(&model), FakeDelay::new(&model));
//!
//! // XCLK runs and PWDN is low.
//! let mut camera = Ov3660::new(i2c);
//! let config = Config { format: PixelFormat::Jpeg, frame_size: FrameSize::Qvga, ..Config::default() };
//! camera.init(&config, &mut delay)?;
//! camera.set_jpeg_quality(10)?;
//! # assert_eq!(model.borrow().register(0x3808), 0x01, "width high byte: 320");
//! # Ok::<(), ov3660::Error<embedded_hal::i2c::ErrorKind>>(())
//! ```
//!
//! ## Bring-up
//!
//! [`Ov3660::init`] checks the identity before it writes anything:
//!
//! ```mermaid
//! flowchart LR
//!     id[read chip ID] -->|0x3660| reset[software reset<br/>wait 10 ms]
//!     id -->|other| err[Error::UnexpectedDevice]
//!     reset --> defaults[vendor defaults]
//!     defaults --> format[format table]
//!     format --> size[window, binning,<br/>scaling, PLL]
//!     size --> quality[JPEG quality<br/>wait 100 ms]
//! ```
//!
//! The vendor tables in this crate come from Espressif's `esp32-camera` and OpenMV, under
//! the Apache License 2.0.
//!
//! [`embedded-hal`]: https://docs.rs/embedded-hal
//! [`embedded-hal-async`]: https://docs.rs/embedded-hal-async

#![no_std]
#![forbid(unsafe_code)]
#![cfg_attr(docsrs, feature(doc_cfg))]

mod config;
mod controls;
mod driver;
mod error;
mod settings;

/// Doctests for the code examples in README.md (not part of the API).
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme_doctests {}

#[cfg(feature = "async")]
#[cfg_attr(docsrs, doc(cfg(feature = "async")))]
pub mod asynch;
mod blocking;

pub use blocking::Ov3660;
pub use config::{Config, FrameSize, Orientation, PixelFormat, Pll, Window};
pub use controls::{CorrectionBlocks, MAX_GAIN, SpecialEffect, WhiteBalancePreset};
pub use error::Error;
pub use ov3660_registers as registers;

/// Time the sensor needs after a software reset, in milliseconds.
pub const RESET_MS: u32 = 10;

/// Time the sensor needs after a new configuration before the image is stable, in
/// milliseconds.
pub const SETTLE_MS: u32 = 100;
