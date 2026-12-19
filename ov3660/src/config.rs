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
    /// Raw Bayer data from the sensor, one byte per pixel.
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
    /// `X_INC` and `Y_INC`: 0x31 with binning, 0x11 without.
    pub increment: u8,
}

impl ImageOptions {
    /// Plans the register values for a format, a binning state and an orientation.
    pub(crate) fn plan(jpeg: bool, binning: bool, orientation: Orientation) -> Self {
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
        let (r4520, increment) = if binning { (0x0B, 0x31) } else { (0xB0, 0x11) };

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
        let plain = ImageOptions::plan(true, true, Orientation::default());
        assert_eq!(u8::from(plain.tc20), 0x01, "binning only");
        assert_eq!(u8::from(plain.tc21), 0x21, "JPEG and binning");
        assert_eq!(
            (plain.r4514, plain.r4520, plain.increment),
            (0xAA, 0x0B, 0x31),
            "binning"
        );

        let flipped = ImageOptions::plan(
            false,
            false,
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
            ImageOptions::plan(false, binning, Orientation { hmirror, vflip }).r4514
        };
        assert_eq!(r4514(false, false, true), 0x88, "no binning, flipped only");
        assert_eq!(r4514(true, true, false), 0xBB, "binning, mirrored only");
        assert_eq!(r4514(true, false, true), 0xBB, "binning, flipped only");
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
