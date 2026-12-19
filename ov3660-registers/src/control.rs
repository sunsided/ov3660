//! Value registers of the image controls: exposure, gain, white balance gains, special
//! digital effects, sharpening and denoise.
//!
//! Each constant is the address of a value without fields. Values wider than 8 bits span
//! consecutive addresses, high byte first, as in [`window`](crate::window). The bit meanings
//! come from the Espressif `esp32-camera` driver; most of them have no public documentation.
//!
//! ```
//! use ov3660_registers::control;
//!
//! assert_eq!(control::EXPOSURE, 0x3500);
//! assert_eq!(control::AWB_GAIN_BLUE, 0x3404);
//! ```

/// `AEC_PK_EXPOSURE` (0x3500 to 0x3502): the manual exposure, 20 bits in lines with 4
/// fractional bits. It applies while [`AecPkManual`](crate::AecPkManual) selects manual
/// exposure.
pub const EXPOSURE: u16 = 0x3500;

/// `AEC_PK_REAL_GAIN` (0x350A and 0x350B): the manual gain, 10 bits in 1/16 steps. It applies
/// while [`AecPkManual`](crate::AecPkManual) selects manual gain.
pub const GAIN: u16 = 0x350A;

/// `AEC_GAIN_CEILING` (0x3A18 and 0x3A19): the largest gain of the automatic gain control,
/// 10 bits in 1/16 steps. The vendor defaults write 0x00F8, 15.5 times.
pub const GAIN_CEILING: u16 = 0x3A18;

/// `AEC_CTRL0F` (0x3A0F): the upper bound of the stable exposure range, entering it.
pub const AE_STABLE_HIGH: u16 = 0x3A0F;

/// `AEC_CTRL10` (0x3A10): the lower bound of the stable exposure range, entering it.
pub const AE_STABLE_LOW: u16 = 0x3A10;

/// `AEC_CTRL11` (0x3A11): above this level, the exposure control takes fast steps down.
pub const AE_FAST_HIGH: u16 = 0x3A11;

/// `AEC_CTRL1B` (0x3A1B): the upper bound of the stable exposure range, leaving it.
pub const AE_UNSTABLE_HIGH: u16 = 0x3A1B;

/// `AEC_CTRL1E` (0x3A1E): the lower bound of the stable exposure range, leaving it.
pub const AE_UNSTABLE_LOW: u16 = 0x3A1E;

/// `AEC_CTRL1F` (0x3A1F): below this level, the exposure control takes fast steps up.
pub const AE_FAST_LOW: u16 = 0x3A1F;

/// `AWB_R_GAIN` (0x3400 and 0x3401): the manual red gain, 12 bits. It applies while
/// [`AwbManual`](crate::AwbManual) selects manual gains.
pub const AWB_GAIN_RED: u16 = 0x3400;

/// `AWB_G_GAIN` (0x3402 and 0x3403): the manual green gain, 12 bits.
pub const AWB_GAIN_GREEN: u16 = 0x3402;

/// `AWB_B_GAIN` (0x3404 and 0x3405): the manual blue gain, 12 bits.
pub const AWB_GAIN_BLUE: u16 = 0x3404;

/// `CMX1` to `CMX9`, `CMXSIGN` (0x5381 to 0x538B): the 11 bytes of the color matrix. The
/// saturation levels of the vendor driver are whole tables for these addresses.
pub const COLOR_MATRIX: u16 = 0x5381;

/// The number of color matrix registers from [`COLOR_MATRIX`].
pub const COLOR_MATRIX_LEN: u16 = 11;

/// `SDE_CTRL0` (0x5580): the special digital effect enables.
pub const SDE_CTRL0: u16 = 0x5580;

/// `SDE_CTRL3` (0x5583): the fixed U value or the U saturation of a special effect.
pub const SDE_CTRL3: u16 = 0x5583;

/// `SDE_CTRL4` (0x5584): the fixed V value or the V saturation of a special effect.
pub const SDE_CTRL4: u16 = 0x5584;

/// `ISP_CONTROL_03` (0x5003): ISP options that the special effects of the vendor driver set.
pub const ISP_CONTROL_03: u16 = 0x5003;

/// `SDE_CTRL6` (0x5586): the contrast gain.
pub const CONTRAST: u16 = 0x5586;

/// `SDE_CTRL7` (0x5587): the brightness offset. [`SdeCtrl8`](crate::SdeCtrl8) gives its sign.
pub const BRIGHTNESS: u16 = 0x5587;

/// Registers 0x5300 to 0x530C: the sharpening thresholds and offsets. They apply while
/// [`SharpenDenoiseCtrl`](crate::SharpenDenoiseCtrl) selects manual sharpening.
pub const SHARPEN: u16 = 0x5300;

/// Register 0x5306: the denoise level. It applies while
/// [`SharpenDenoiseCtrl`](crate::SharpenDenoiseCtrl) selects manual denoise.
pub const DENOISE: u16 = 0x5306;
