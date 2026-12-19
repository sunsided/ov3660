# OmniVision OV3660 Driver

[![Crates.io][crates-image]][crates-link]
[![Docs][docs-image]][docs-link]
[![Build Status][build-image]][build-link]
[![Safety Dance][safety-image]][safety-link]
[![MSRV][msrv-image]][crates-link]
[![EUPL 1.2 licensed][license-eupl-image]][license-eupl-link]
[![Apache 2.0 licensed][license-apache-image]][license-apache-link]
[![MIT licensed][license-mit-image]][license-mit-link]

> A platform-agnostic `no_std` driver for the control bus of the OmniVision OV3660
> 3-megapixel image sensor, blocking and async.

> **Status:** tested on the host against a behavioral model of the control bus, and on an
> AI-Thinker ESP32-CAM: JPEG at several frame sizes and quantization values, and YUV422,
> grayscale and RGB565 at QQVGA against the color-bar test pattern. Raw Bayer: BGGR order in
> every orientation, from QQVGA to HVGA at 50 MHz and at VGA, XGA and QXGA at the vendor
> clock, against an RGB565 frame of the same scene.

With `i2c` and `delay` from your HAL (not runnable here, as it needs the hardware):

```rust,ignore
use ov3660::{Config, FrameSize, Ov3660, PixelFormat};

// XCLK runs and PWDN is low.
let mut camera = Ov3660::new(i2c);
let config = Config { format: PixelFormat::Jpeg, frame_size: FrameSize::Svga, ..Config::default() };
camera.init(&config, &mut delay)?;   // identity check, reset, vendor defaults, format, size
camera.set_jpeg_quality(10)?;
```

The `async` feature adds the same API on `embedded-hal-async` in `ov3660::asynch`.
`read`, `write` and `modify` give typed access to the registers in `ov3660::registers`;
`read_register` and `write_register` reach every other address.

## What it does

- **Bring-up**: identity check, software reset, the vendor defaults, then format, size,
  clocks and JPEG quality from one `Config`.
- **Formats**: JPEG, YUV 4:2:2, grayscale, RGB565 and raw Bayer.
- **Frame sizes** from QQVGA (160 × 120) to QXGA (2048 × 1536), with the sensor window,
  binning, scaling and PLL that the vendor driver uses for each.
- **Orientation**: mirror and flip.
- **Test pattern**: eight color bars instead of the image.
- **Exposure and gain**: automatic or manual, the exposure target, the gain ceiling and
  night mode.
- **Color**: white balance presets and algorithm, brightness, contrast, saturation and seven
  special effects.
- **Detail**: sharpening, denoise, and the lens, gamma and pixel corrections.

The control levels and presets are the ones of the vendor driver. They are tested against
the bus model only, not yet on a sensor.

The driver does not capture images. The image leaves the sensor on the parallel DVP bus
(eight data lines plus `PCLK`, `HREF` and `VSYNC`), which needs a camera peripheral and DMA
of the host, such as the I2S camera mode of the ESP32 or `LCD_CAM` of the ESP32-S3.

## Platforms

The driver needs only the `embedded-hal` 1.0 `I2c` trait and `DelayNs`. It does not allocate
and does not use atomics.

CI builds the driver for Cortex-M0+ (`thumbv6m-none-eabi`), Cortex-M4F
(`thumbv7em-none-eabihf`) and RISC-V (`riscv32imc-unknown-none-elf`). `task build:xtensa`
builds it for the Xtensa ESP32.

## Wiring

Connect `SIOD` (SDA) and `SIOC` (SCL) to the I²C bus; the address is `0x3C`. Before
`init`, drive `XCLK` with the frequency in `Config::xclk_hz` (6 to 27 MHz, 20 MHz by
default), and pull `PWDN` low. SCCB has no repeated start: the driver writes the register
address, stops, then reads.

## Sources

| Fact | Source |
|------|--------|
| Register names, tables, window, PLL and orientation values | Espressif [`esp32-camera`](https://github.com/espressif/esp32-camera), `sensors/ov3660.c` and `sensors/private_include/ov3660_*.h`, after the OpenMV driver |

## Features

| Feature | Default | Effect |
|---------|---------|--------|
| `async` | off | Adds the async driver in `ov3660::asynch`, on `embedded-hal-async` |
| `defmt` | off | Implements `defmt::Format` for all public types |

## MSRV

Rust 1.85. Raising it is not a breaking change; the changelog names it.

## License

Copyright © 2026 Markus Mayer

Triple licensed under your choice of either of:

- European Union Public Licence, Version 1.2, ([LICENSE-EUPL](https://github.com/sunsided/ov3660/blob/main/LICENSE-EUPL)
  or https://joinup.ec.europa.eu/collection/eupl/eupl-text-eupl-12)
- Apache License, Version 2.0, ([LICENSE-APACHE](https://github.com/sunsided/ov3660/blob/main/LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](https://github.com/sunsided/ov3660/blob/main/LICENSE-MIT) or http://opensource.org/licenses/MIT)

The vendor register tables in `src/settings.rs` are copyright 2013-2014 Ibrahim Abdelkader
(OpenMV) and 2010-2020 Espressif Systems (Shanghai) PTE LTD, under the Apache License,
Version 2.0 only.

## Contributing

See [CONTRIBUTING.md](https://github.com/sunsided/ov3660/blob/main/CONTRIBUTING.md). Unless you explicitly state otherwise, any
contribution intentionally submitted for inclusion in this work by you shall be triple
licensed as above, without any additional terms or conditions.

[crates-image]: https://img.shields.io/crates/v/ov3660
[crates-link]: https://crates.io/crates/ov3660
[docs-image]: https://docs.rs/ov3660/badge.svg
[docs-link]: https://docs.rs/ov3660/
[build-image]: https://github.com/sunsided/ov3660/actions/workflows/ci.yml/badge.svg
[build-link]: https://github.com/sunsided/ov3660/actions/workflows/ci.yml
[safety-image]: https://img.shields.io/badge/unsafe-forbidden-success.svg
[safety-link]: https://github.com/rust-secure-code/safety-dance/
[msrv-image]: https://img.shields.io/crates/msrv/ov3660
[license-eupl-image]: https://img.shields.io/badge/license-EUPL_1.2-blue.svg
[license-eupl-link]: https://joinup.ec.europa.eu/collection/eupl/eupl-text-eupl-12
[license-apache-image]: https://img.shields.io/badge/license-Apache_2.0-blue.svg
[license-apache-link]: https://www.apache.org/licenses/LICENSE-2.0
[license-mit-image]: https://img.shields.io/badge/license-MIT-blue.svg
[license-mit-link]: https://opensource.org/licenses/MIT
