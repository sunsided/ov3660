//! Output format, frame size and clock configuration, and the register values they imply.
//!
//! Everything here is pure: the driver turns a [`Config`] into register writes with the
//! plans in this module, so the plans are tested without a bus.

use ov3660_registers::{TimingTc20, TimingTc21};

/// The pixel format on the DVP bus.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum PixelFormat {
    /// JPEG images, compressed on the chip. The only format that fits a slow link.
    #[default]
    Jpeg,
    /// YUV 4:2:2, two bytes per pixel, in the order Y U Y V.
    Yuv422,
    /// Luma only, one byte per pixel.
    Grayscale,
    /// RGB565, two bytes per pixel, high byte first: red in bits 15:11, green in 10:5,
    /// blue in 4:0.
    Rgb565,
    /// Raw Bayer data from the sensor, one byte per pixel: the top 8 of 10 bits, after
    /// black level, defect and lens correction. The order is BGGR in every orientation: the
    /// first row is B G B G, the second G R G R.
    ///
    /// The ISP scaler works only on processed data, so raw cannot be scaled. The sensor
    /// instead skips to a half or a quarter of its window, binning the pixels it reads,
    /// and the image is cut from the center of that. Below XGA, raw therefore shows less of
    /// the scene than the other formats at the same size:
    ///
    /// | Size | Read | Part of the sensor |
    /// |---|---|---|
    /// | QQVGA | a quarter | 640 × 480 of 2048 × 1536 |
    /// | QVGA | a quarter | 1280 × 960 |
    /// | CIF | a quarter | 1600 × 1184 |
    /// | HVGA | a quarter | 1920 × 1280, the whole 3:2 window |
    /// | VGA, SVGA | a half | 1280 × 960, 1600 × 1200 |
    /// | XGA | a half | the whole 4:3 window |
    /// | larger | all | the size itself |
    ///
    /// Each line has to leave the sensor within one line time: at the 50 MHz system clock of
    /// [`Pll::JPEG_20MHZ`] the bus moves about 540 bytes per line: HVGA and below.
    Raw,
}

impl PixelFormat {
    /// Every pixel format, JPEG first.
    pub const ALL: [Self; 5] = [
        Self::Jpeg,
        Self::Yuv422,
        Self::Grayscale,
        Self::Rgb565,
        Self::Raw,
    ];

    /// Returns the bytes per pixel on the DVP bus, or `None` for JPEG, whose image size
    /// varies.
    #[must_use]
    pub const fn bytes_per_pixel(self) -> Option<u8> {
        match self {
            Self::Jpeg => None,
            Self::Yuv422 | Self::Rgb565 => Some(2),
            Self::Grayscale | Self::Raw => Some(1),
        }
    }
}

/// The sensor window an image size is cut from, by aspect ratio.
///
/// Values from the OpenMV and Espressif `esp32-camera` driver.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Window {
    /// The largest image of this aspect ratio, in pixels.
    pub max: (u16, u16),
    /// The first sensor column and row.
    pub start: (u16, u16),
    /// The last sensor column and row.
    pub end: (u16, u16),
    /// The ISP offset inside the window, without binning.
    pub offset: (u16, u16),
    /// Line length and frame length with blanking, without binning.
    pub total: (u16, u16),
}

/// The 4:3 sensor window, 2048 × 1536.
const WINDOW_4X3: Window = Window {
    max: (2048, 1536),
    start: (0, 0),
    end: (2079, 1547),
    offset: (16, 6),
    total: (2300, 1564),
};

/// The 16:9 sensor window, 1920 × 1080.
const WINDOW_16X9: Window = Window {
    max: (1920, 1080),
    start: (64, 242),
    end: (2015, 1333),
    offset: (16, 6),
    total: (2172, 1322),
};

/// The 5:4 sensor window, 1920 × 1536.
const WINDOW_5X4: Window = Window {
    max: (1920, 1536),
    start: (64, 0),
    end: (2015, 1547),
    offset: (16, 6),
    total: (2172, 1564),
};

/// The 3:2 sensor window, 1920 × 1280.
const WINDOW_3X2: Window = Window {
    max: (1920, 1280),
    start: (64, 128),
    end: (2015, 1419),
    offset: (16, 6),
    total: (2172, 1436),
};

/// The image size, ordered from small to large.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Default)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FrameSize {
    /// 160 × 120.
    Qqvga,
    /// 320 × 240.
    Qvga,
    /// 400 × 296.
    Cif,
    /// 480 × 320.
    Hvga,
    /// 640 × 480.
    #[default]
    Vga,
    /// 800 × 600.
    Svga,
    /// 1024 × 768.
    Xga,
    /// 1280 × 720.
    Hd,
    /// 1280 × 1024.
    Sxga,
    /// 1600 × 1200.
    Uxga,
    /// 1920 × 1080.
    Fhd,
    /// 2048 × 1536, the full sensor.
    Qxga,
}

impl FrameSize {
    /// Every frame size, smallest first.
    pub const ALL: [Self; 12] = [
        Self::Qqvga,
        Self::Qvga,
        Self::Cif,
        Self::Hvga,
        Self::Vga,
        Self::Svga,
        Self::Xga,
        Self::Hd,
        Self::Sxga,
        Self::Uxga,
        Self::Fhd,
        Self::Qxga,
    ];

    /// Returns the width and height in pixels.
    #[must_use]
    pub const fn dimensions(self) -> (u16, u16) {
        match self {
            Self::Qqvga => (160, 120),
            Self::Qvga => (320, 240),
            Self::Cif => (400, 296),
            Self::Hvga => (480, 320),
            Self::Vga => (640, 480),
            Self::Svga => (800, 600),
            Self::Xga => (1024, 768),
            Self::Hd => (1280, 720),
            Self::Sxga => (1280, 1024),
            Self::Uxga => (1600, 1200),
            Self::Fhd => (1920, 1080),
            Self::Qxga => (2048, 1536),
        }
    }

    /// Returns the sensor window this size is cut from.
    #[must_use]
    pub const fn window(self) -> Window {
        match self {
            Self::Hvga => WINDOW_3X2,
            Self::Hd | Self::Fhd => WINDOW_16X9,
            Self::Sxga => WINDOW_5X4,
            _ => WINDOW_4X3,
        }
    }

    /// Returns `true` if the image is at most half the window in both directions, so the
    /// sensor bins two by two pixels into one.
    #[must_use]
    pub const fn binning(self) -> bool {
        let (w, h) = self.dimensions();
        let window = self.window();
        w <= window.max.0 / 2 && h <= window.max.1 / 2
    }

    /// Returns the largest subsampling of 1, 2 or 4 at which the window still covers the
    /// image: the raw plan, which cannot scale.
    #[must_use]
    pub(crate) const fn raw_subsampling(self) -> u8 {
        let (w, h) = self.dimensions();
        let (mw, mh) = self.window().max;
        if w <= mw / 4 && h <= mh / 4 {
            4
        } else if w <= mw / 2 && h <= mh / 2 {
            2
        } else {
            1
        }
    }

    /// Returns `true` if the ISP scales: the image is neither the full window nor exactly
    /// half of it.
    #[must_use]
    pub const fn scaling(self) -> bool {
        let (w, h) = self.dimensions();
        let (mw, mh) = self.window().max;
        let full = w == mw && h == mh;
        let half = w == mw / 2 && h == mh / 2;
        !(full || half)
    }
}

/// How the sensor reads its window and how the ISP turns it into the output image, for one
/// format and size.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) struct Geometry {
    /// Line length and frame length with blanking.
    pub total: (u16, u16),
    /// The ISP offset inside the read-out window, in read-out pixels.
    pub offset: (u16, u16),
    /// The sensor reads every first, second or fourth pixel pair: 1, 2 or 4.
    pub subsampling: u8,
    /// The ISP scales the read-out window to the output size.
    pub scaling: bool,
}

impl Geometry {
    /// Plans the geometry of `size` in `format` and `orientation`.
    ///
    /// The processed formats follow the vendor driver: binning to half the window if the
    /// image fits, then the ISP scaler. The scaler works only on YUV, so raw data bypasses it,
    /// and the vendor plan would send the whole read-out line. Raw therefore reads the window
    /// at the largest subsampling of 1, 2 or 4 that still covers the image, and crops the
    /// image from the center of that. Binning and subsampling keep the Bayer pattern; see
    /// [`flip_row_shift`] for the vertical flip.
    pub(crate) fn plan(format: PixelFormat, size: FrameSize, orientation: Orientation) -> Self {
        let window = size.window();
        let (width, height) = size.dimensions();
        let subsampling = match format {
            PixelFormat::Raw => size.raw_subsampling(),
            _ if size.binning() => 2,
            _ => 1,
        };
        let total = if subsampling > 1 {
            (window.total.0, (window.total.1 / 2).saturating_add(1))
        } else {
            window.total
        };

        match format {
            PixelFormat::Raw => Self {
                total,
                offset: (
                    raw_offset(window.start.0, window.end.0, subsampling, width),
                    raw_offset(window.start.1, window.end.1, subsampling, height)
                        .saturating_sub(flip_row_shift(orientation.vflip, subsampling)),
                ),
                subsampling,
                scaling: false,
            },
            _ => Self {
                total,
                offset: if subsampling > 1 {
                    (8, 2)
                } else {
                    window.offset
                },
                subsampling,
                scaling: size.scaling(),
            },
        }
    }
}

/// Returns the rows by which a vertical flip must move the raw crop up to keep BGGR: 1 at a
/// subsampling of 1 or 4, where the flipped image starts on a green row, else 0. Measured on
/// an AI-Thinker ESP32-CAM; no datasheet documents it.
const fn flip_row_shift(vflip: bool, subsampling: u8) -> u16 {
    if vflip && subsampling != 2 { 1 } else { 0 }
}

/// Returns the even offset that centers `length` output pixels in the window from `start` to
/// `end` read at `subsampling`. An even offset keeps the Bayer order. The offset is at least
/// 2: at 0, the sensor sent one line more than the output height.
fn raw_offset(start: u16, end: u16, subsampling: u8, length: u16) -> u16 {
    let read = end
        .saturating_sub(start)
        .saturating_add(1)
        .checked_div(u16::from(subsampling))
        .unwrap_or(0);
    let centered = (read.saturating_sub(length) / 2) & !1;
    centered.max(2)
}

/// Orientation of the image.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Orientation {
    /// Mirrors the image left to right.
    pub hmirror: bool,
    /// Flips the image upside down.
    pub vflip: bool,
}

/// The register values for format, binning and orientation, which share registers.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) struct ImageOptions {
    /// `TIMING_TC_REG20`: vertical flip and binning.
    pub tc20: TimingTc20,
    /// `TIMING_TC_REG21`: horizontal mirror, binning and JPEG.
    pub tc21: TimingTc21,
    /// Register 0x4514; undocumented, its value depends on binning and orientation.
    pub r4514: u8,
    /// Register 0x4520; undocumented, its value depends on binning.
    pub r4520: u8,
    /// `X_INC` and `Y_INC`: 0x11 reads every pixel pair, 0x31 every second (binning), 0x71
    /// every fourth.
    pub increment: u8,
}

impl ImageOptions {
    /// Plans the register values for a format, a [`Geometry::subsampling`] of 1, 2 or 4 and
    /// an orientation. Subsampling bins.
    pub(crate) fn plan(jpeg: bool, subsampling: u8, orientation: Orientation) -> Self {
        let binning = subsampling > 1;
        let both_bits = |on: bool| if on { 0b11 } else { 0 };
        let tc20 = TimingTc20::new()
            .with_vertical_binning(binning)
            .with_no_binning(!binning)
            .with_vflip(both_bits(orientation.vflip));
        let tc21 = TimingTc21::new()
            .with_horizontal_binning(binning)
            .with_hmirror(both_bits(orientation.hmirror))
            .with_jpeg(jpeg);
        let r4514 = match (binning, orientation.hmirror, orientation.vflip) {
            (false, false, _) => 0x88,
            (true, false, false) | (true, true, true) => 0xAA,
            _ => 0xBB,
        };
        let r4520 = if binning { 0x0B } else { 0xB0 };
        let increment = match subsampling {
            1 => 0x11,
            2 => 0x31,
            _ => 0x71,
        };

        Self {
            tc20,
            tc21,
            r4514,
            r4520,
            increment,
        }
    }
}

/// The settings of the system PLL and the pixel clock divider. See
/// [`ov3660_registers::PllCtrl0`] for the clock tree.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Pll {
    /// Multiplier, 0 to 31.
    pub multiplier: u8,
    /// System divider, 0 to 15; 0 divides by 1.
    pub sys_divider: u8,
    /// Pre-divider select, 0 to 3: divides by 1, 1.5, 2 or 3.
    pub pre_divider: u8,
    /// `seld5` divider select, 0 to 3: divides by 1, 1, 2 or 2.5.
    pub seld5: u8,
    /// Manual pixel clock divider, 1 to 31.
    pub pclk_divider: u8,
}

impl Pll {
    /// JPEG from a 20 MHz `XCLK`: 50 MHz system clock, 10 MHz pixel clock.
    pub const JPEG_20MHZ: Self = Self {
        multiplier: 30,
        sys_divider: 1,
        pre_divider: 3,
        seld5: 0,
        pclk_divider: 10,
    };

    /// JPEG from a 16 MHz `XCLK`, or at full size: 40 MHz system clock, 10 MHz pixel clock
    /// from 20 MHz.
    pub const JPEG_SLOW: Self = Self {
        multiplier: 24,
        sys_divider: 1,
        pre_divider: 3,
        seld5: 0,
        pclk_divider: 8,
    };

    /// Uncompressed formats below QVGA from a 16 MHz `XCLK`: 8 MHz pixel clock.
    pub const RAW_SMALL: Self = Self {
        multiplier: 8,
        sys_divider: 1,
        pre_divider: 0,
        seld5: 0,
        pclk_divider: 8,
    };

    /// Uncompressed formats from QVGA to HVGA from a 16 MHz `XCLK`: 8 MHz pixel clock.
    pub const RAW_MEDIUM: Self = Self {
        multiplier: 8,
        sys_divider: 1,
        pre_divider: 0,
        seld5: 2,
        pclk_divider: 4,
    };

    /// Uncompressed formats above HVGA from a 16 MHz `XCLK`: 8 MHz pixel clock.
    pub const RAW_LARGE: Self = Self {
        multiplier: 4,
        sys_divider: 1,
        pre_divider: 0,
        seld5: 2,
        pclk_divider: 2,
    };

    /// Returns the PLL settings the vendor driver uses for a format and size.
    #[must_use]
    pub fn for_mode(format: PixelFormat, size: FrameSize, xclk_hz: u32) -> Self {
        match format {
            PixelFormat::Jpeg if size == FrameSize::Qxga || xclk_hz == 16_000_000 => {
                Self::JPEG_SLOW
            }
            PixelFormat::Jpeg => Self::JPEG_20MHZ,
            _ if size > FrameSize::Hvga => Self::RAW_LARGE,
            _ if size >= FrameSize::Qvga => Self::RAW_MEDIUM,
            _ => Self::RAW_SMALL,
        }
    }

    /// Returns `true` if every field fits its register field and the pixel clock divider is
    /// not 0. [`Ov3660::set_pll`](crate::Ov3660::set_pll) writes only such settings.
    #[must_use]
    pub(crate) const fn fits_registers(self) -> bool {
        self.multiplier <= 31
            && self.sys_divider <= 15
            && self.pre_divider <= 3
            && self.seld5 <= 3
            && self.pclk_divider >= 1
            && self.pclk_divider <= 31
    }

    /// Returns the pixel clock in Hz for an `XCLK` of `xclk_hz`.
    #[must_use]
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "a u32 times a u8 times 4 fits a u64, and every divisor is at least 1"
    )]
    pub fn pclk_hz(self, xclk_hz: u32) -> u32 {
        // Pre-divider and seld5 divider, doubled to stay in integers.
        let pre_x2 = [2, 3, 4, 6]
            .get(usize::from(self.pre_divider))
            .copied()
            .unwrap_or(2);
        let seld5_x2 = [2, 2, 4, 5]
            .get(usize::from(self.seld5))
            .copied()
            .unwrap_or(2);
        let vco = u64::from(xclk_hz) * u64::from(self.multiplier) * 2 / pre_x2;
        let pll = vco * 2 / u64::from(self.sys_divider.max(1)) / seld5_x2;
        let pclk = pll / 2 / u64::from(self.pclk_divider.max(1));

        u32::try_from(pclk).unwrap_or(u32::MAX)
    }
}

/// The configuration that [`Ov3660::init`](crate::Ov3660::init) applies.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Config {
    /// The pixel format.
    pub format: PixelFormat,
    /// The image size.
    pub frame_size: FrameSize,
    /// The JPEG quantization scale, 0 to 63; lower is finer and larger. Ignored for other
    /// formats.
    pub jpeg_quality: u8,
    /// The frequency of the clock the host feeds to `XCLK`, in Hz: 6 to 27 MHz.
    pub xclk_hz: u32,
    /// Mirror and flip.
    pub orientation: Orientation,
}

impl Default for Config {
    /// JPEG at VGA with quality 12, from a 20 MHz `XCLK`.
    fn default() -> Self {
        Self {
            format: PixelFormat::Jpeg,
            frame_size: FrameSize::Vga,
            jpeg_quality: 12,
            xclk_hz: 20_000_000,
            orientation: Orientation::default(),
        }
    }
}

/// Kani proof harnesses for the plans in this module; see `task kani`.
#[cfg(kani)]
mod proofs;

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    /// Returns any PLL setting that fits its registers.
    fn valid_pll() -> impl Strategy<Value = Pll> {
        (0..=31_u8, 0..=15_u8, 0..=3_u8, 0..=3_u8, 1..=31_u8).prop_map(
            |(multiplier, sys_divider, pre_divider, seld5, pclk_divider)| Pll {
                multiplier,
                sys_divider,
                pre_divider,
                seld5,
                pclk_divider,
            },
        )
    }

    proptest! {
        /// Checks that a faster `XCLK` never gives a slower pixel clock, and that the pixel
        /// clock never exceeds the VCO bound `XCLK × multiplier`.
        #[test]
        fn pclk_grows_with_xclk_and_stays_below_the_vco(
            pll in valid_pll(),
            xclk in 6_000_000..=27_000_000_u32,
            step in 0..=21_000_000_u32,
        ) {
            let faster = xclk.saturating_add(step).min(27_000_000);
            prop_assert!(pll.pclk_hz(xclk) <= pll.pclk_hz(faster), "monotonic in XCLK");
            prop_assert!(
                u64::from(pll.pclk_hz(xclk))
                    <= u64::from(xclk).saturating_mul(u64::from(pll.multiplier)),
                "at most the VCO"
            );
        }
    }

    #[test]
    fn vga_bins_and_scales_from_the_4x3_window() {
        assert!(
            FrameSize::Vga.binning(),
            "640 x 480 is below half of 2048 x 1536"
        );
        assert!(FrameSize::Vga.scaling(), "640 x 480 is not exactly half");
        assert!(
            !FrameSize::Qxga.scaling(),
            "the full window needs no scaling"
        );
        assert!(!FrameSize::Xga.scaling(), "1024 x 768 is exactly half");
    }

    #[test]
    fn jpeg_at_20mhz_has_a_10mhz_pixel_clock() {
        let pll = Pll::for_mode(PixelFormat::Jpeg, FrameSize::Vga, 20_000_000);
        assert_eq!(pll, Pll::JPEG_20MHZ, "vendor choice for JPEG");
        assert_eq!(pll.pclk_hz(20_000_000), 10_000_000, "10 MHz PCLK");
    }

    #[test]
    fn image_options_match_the_vendor_values() {
        let plain = ImageOptions::plan(true, 2, Orientation::default());
        assert_eq!(u8::from(plain.tc20), 0x01, "binning only");
        assert_eq!(u8::from(plain.tc21), 0x21, "JPEG and binning");
        assert_eq!(
            (plain.r4514, plain.r4520, plain.increment),
            (0xAA, 0x0B, 0x31),
            "binning"
        );

        let flipped = ImageOptions::plan(
            false,
            1,
            Orientation {
                hmirror: true,
                vflip: true,
            },
        );
        assert_eq!(u8::from(flipped.tc20), 0x46, "no binning, flipped");
        assert_eq!(u8::from(flipped.tc21), 0x06, "mirrored");
        assert_eq!(
            (flipped.r4514, flipped.r4520, flipped.increment),
            (0xBB, 0xB0, 0x11),
            "full"
        );

        let r4514 = |binning, hmirror, vflip| {
            ImageOptions::plan(
                false,
                if binning { 2 } else { 1 },
                Orientation { hmirror, vflip },
            )
            .r4514
        };
        assert_eq!(r4514(false, false, true), 0x88, "no binning, flipped only");
        assert_eq!(r4514(true, true, false), 0xBB, "binning, mirrored only");
        assert_eq!(r4514(true, false, true), 0xBB, "binning, flipped only");
    }

    #[test]
    fn raw_crops_an_even_centered_image_from_the_subsampled_window() {
        for (size, vflip) in FrameSize::ALL
            .into_iter()
            .flat_map(|s| [(s, false), (s, true)])
        {
            let orientation = Orientation {
                hmirror: false,
                vflip,
            };
            let geometry = Geometry::plan(PixelFormat::Raw, size, orientation);
            let window = size.window();
            let n = u16::from(geometry.subsampling);
            let read = (
                (window.end.0 - window.start.0 + 1) / n,
                (window.end.1 - window.start.1 + 1) / n,
            );
            let (w, h) = size.dimensions();
            assert!(!geometry.scaling, "{size:?}: raw never scales");
            assert!(
                geometry.offset.0 + w <= read.0 && geometry.offset.1 + h <= read.1,
                "{size:?}: the image fits the read-out window"
            );
            assert!(
                geometry.offset.1 >= 1,
                "{size:?}: at row offset 0 the sensor sends an extra line"
            );
            assert_eq!(
                (geometry.offset.0 % 2, geometry.offset.1 % 2),
                (0, u16::from(vflip && geometry.subsampling != 2)),
                "{size:?}: BGGR, also when flipped"
            );
        }

        let plain = Orientation::default();
        let hvga = Geometry::plan(PixelFormat::Raw, FrameSize::Hvga, plain);
        assert_eq!(
            (hvga.subsampling, hvga.offset),
            (4, (4, 2)),
            "HVGA: 3:2 window / 4"
        );
        let qvga = Geometry::plan(PixelFormat::Raw, FrameSize::Qvga, plain);
        assert_eq!(
            (qvga.subsampling, qvga.offset),
            (4, (100, 72)),
            "QVGA: center of 520 x 387"
        );
        let full = Geometry::plan(PixelFormat::Raw, FrameSize::Qxga, plain);
        assert_eq!(
            (full.subsampling, full.offset),
            (1, (16, 6)),
            "QXGA: the vendor offset"
        );
    }

    #[test]
    fn processed_formats_keep_the_vendor_geometry() {
        let vga = Geometry::plan(PixelFormat::Yuv422, FrameSize::Vga, Orientation::default());
        assert_eq!(
            vga,
            Geometry {
                total: (2300, 783),
                offset: (8, 2),
                subsampling: 2,
                scaling: true
            },
            "binned and scaled"
        );
        let qxga = Geometry::plan(PixelFormat::Jpeg, FrameSize::Qxga, Orientation::default());
        assert_eq!(
            qxga,
            Geometry {
                total: (2300, 1564),
                offset: (16, 6),
                subsampling: 1,
                scaling: false
            },
            "full window"
        );
    }

    #[test]
    fn pll_follows_the_vendor_choice() {
        let cases = [
            (PixelFormat::Raw, FrameSize::Qqvga, Pll::RAW_SMALL),
            (PixelFormat::Raw, FrameSize::Qvga, Pll::RAW_MEDIUM),
            (PixelFormat::Rgb565, FrameSize::Hvga, Pll::RAW_MEDIUM),
            (PixelFormat::Yuv422, FrameSize::Vga, Pll::RAW_LARGE),
            (PixelFormat::Jpeg, FrameSize::Qxga, Pll::JPEG_SLOW),
            (PixelFormat::Jpeg, FrameSize::Uxga, Pll::JPEG_20MHZ),
        ];
        for (format, size, expected) in cases {
            assert_eq!(
                Pll::for_mode(format, size, 20_000_000),
                expected,
                "{format:?} at {size:?}"
            );
        }

        assert_eq!(
            Pll::for_mode(PixelFormat::Jpeg, FrameSize::Vga, 16_000_000),
            Pll::JPEG_SLOW,
            "JPEG from 16 MHz"
        );
        for pll in [Pll::RAW_SMALL, Pll::RAW_MEDIUM, Pll::RAW_LARGE] {
            assert_eq!(pll.pclk_hz(16_000_000), 8_000_000, "8 MHz PCLK: {pll:?}");
        }
    }
}
