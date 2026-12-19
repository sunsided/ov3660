# OmniVision OV3660 Image Sensor

[![CI](https://github.com/sunsided/ov3660/actions/workflows/ci.yml/badge.svg)](https://github.com/sunsided/ov3660/actions/workflows/ci.yml)
[![codecov](https://codecov.io/gh/sunsided/ov3660/graph/badge.svg)](https://codecov.io/gh/sunsided/ov3660)
[![License](https://img.shields.io/badge/license-EUPL--1.2%20OR%20MIT%20OR%20Apache--2.0-blue)](#license)
[![Safety Dance](https://img.shields.io/badge/unsafe-forbidden-success.svg)](https://github.com/rust-secure-code/safety-dance/)

> Platform-agnostic Rust support for the control bus of the OmniVision OV3660 image sensor.

> **Status:** tested on the host against a behavioral model of the control bus, and on an
> AI-Thinker ESP32-CAM: JPEG at several frame sizes and quantization values, and YUV422,
> grayscale and RGB565 at QQVGA against the color-bar test pattern. Raw Bayer: BGGR order in
> every orientation, from QQVGA to HVGA at 50 MHz and at VGA, XGA and QXGA at the vendor
> clock, against an RGB565 frame of the same scene.

| Crate | Version | Description |
|-------|---------|-------------|
| [`ov3660-registers`](https://github.com/sunsided/ov3660/tree/main/ov3660-registers) | [![crates.io](https://img.shields.io/crates/v/ov3660-registers.svg)](https://crates.io/crates/ov3660-registers) | A typed map of the OV3660's registers. |
| [`ov3660`](https://github.com/sunsided/ov3660/tree/main/ov3660) | [![crates.io](https://img.shields.io/crates/v/ov3660.svg)](https://crates.io/crates/ov3660) | A blocking and async `embedded-hal` driver for the SCCB control bus. |
| [`ov3660-sim`](https://github.com/sunsided/ov3660/tree/main/ov3660-sim) | not published | A behavioral model of the control bus for host tests. |

```mermaid
flowchart LR
    hal[embedded-hal /<br/>embedded-hal-async] --> ng[ov3660]
    regs[ov3660-registers] --> ng
    regs --> sim[ov3660-sim]
    fake[fake-bus] --> sim
    sim -. tests, doctests .-> ng
```

The driver configures the sensor only. The image leaves the sensor on the parallel DVP bus,
which needs a camera peripheral and DMA of the host, such as the I2S camera mode of the ESP32
or `LCD_CAM` of the ESP32-S3.

```sh
task ci            # all checks, tests, embedded builds and MSRV
task build:xtensa  # the Xtensa ESP32 build; needs the esp toolchain
```

## License

Copyright © 2026 Markus Mayer

Triple licensed under your choice of either of:

- European Union Public Licence, Version 1.2, ([LICENSE-EUPL](https://github.com/sunsided/ov3660/blob/main/LICENSE-EUPL)
  or https://joinup.ec.europa.eu/collection/eupl/eupl-text-eupl-12)
- Apache License, Version 2.0, ([LICENSE-APACHE](https://github.com/sunsided/ov3660/blob/main/LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](https://github.com/sunsided/ov3660/blob/main/LICENSE-MIT) or http://opensource.org/licenses/MIT)

The vendor register tables in
[`ov3660/src/settings.rs`](https://github.com/sunsided/ov3660/blob/main/ov3660/src/settings.rs)
come from Espressif's [`esp32-camera`](https://github.com/espressif/esp32-camera), which took
them from OpenMV. They are under the Apache License, Version 2.0 only.

## Contributing

See [CONTRIBUTING.md](https://github.com/sunsided/ov3660/blob/main/CONTRIBUTING.md). Unless you explicitly state otherwise, any
contribution intentionally submitted for inclusion in this work by you shall be triple
licensed as above, without any additional terms or conditions.
