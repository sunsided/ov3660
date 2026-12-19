//! Image controls: the levels and presets of the vendor driver, and the register values they
//! imply.
//!
//! Everything here is pure: the driver turns a level into register writes with the plans in
//! this module, so the plans are tested without a bus. The levels, ranges and formulas come
//! from `sensors/ov3660.c` of Espressif's `esp32-camera`. None of them is checked on hardware.

use crate::settings;

/// The largest value of a 10-bit gain register: 0x3FF sixteenths, 63.9375 times.
pub const MAX_GAIN: u16 = 0x3FF;

/// The levels of the automatic exposure target, the exposure that the sensor aims for.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) struct AeTargets {
    /// Upper bound of the stable range: 27/25 of the target, rounded down.
    pub stable_high: u8,
    /// Lower bound of the stable range: 23/25 of the target, rounded down.
    pub stable_low: u8,
    /// Above this level, the control takes fast steps: twice `stable_high`, at most 255.
    pub fast_high: u8,
    /// Below this level, the control takes fast steps: half of `stable_low`.
    pub fast_low: u8,
}

impl AeTargets {
    /// Plans the targets for an exposure level from -5 (dark) to 5 (bright). The target is
    /// `(level + 5) × 10 + 5`, from 5 to 105. Returns `None` for a level out of range.
    pub(crate) fn for_level(level: i8) -> Option<Self> {
        let index = u16::from(level_index(level, 5)?);
        let target = index.checked_mul(10)?.checked_add(5)?;
        let stable_low = target.checked_mul(23)?.checked_div(25)?;
        let stable_high = target.checked_mul(27)?.checked_div(25)?;
        let fast_high = stable_high.checked_mul(2)?.min(255);
        let fast_low = stable_low.checked_div(2)?;

        Some(Self {
            stable_high: u8::try_from(stable_high).ok()?,
            stable_low: u8::try_from(stable_low).ok()?,
            fast_high: u8::try_from(fast_high).ok()?,
            fast_low: u8::try_from(fast_low).ok()?,
        })
    }
}

/// A preset of the special digital effects.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum SpecialEffect {
    /// No effect; the vendor defaults.
    #[default]
    Normal,
    /// Inverted colors.
    Negative,
    /// Luma only, on every output format.
    Grayscale,
    /// A red tint.
    RedTint,
    /// A green tint.
    GreenTint,
    /// A blue tint.
    BlueTint,
    /// A brown tint.
    Sepia,
}

impl SpecialEffect {
    /// Returns the values of `SDE_CTRL0`, `SDE_CTRL3`, `SDE_CTRL4` and `ISP_CONTROL_03`, in
    /// that order.
    pub(crate) const fn registers(self) -> [u8; 4] {
        settings::special_effect(self)
    }
}

/// A white balance preset: fixed red, green and blue gains instead of the automatic ones.
///
/// This is the manual gain switch in `AWB_MANUAL` (0x3406). It is not the white balance
/// block that [`Ov3660::set_auto_white_balance`](crate::Ov3660::set_auto_white_balance)
/// turns on and off.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum WhiteBalancePreset {
    /// The automatic white balance gains; the vendor defaults.
    #[default]
    Auto,
    /// Daylight.
    Sunny,
    /// Overcast daylight.
    Cloudy,
    /// Fluorescent light.
    Office,
    /// Incandescent light.
    Home,
}

impl WhiteBalancePreset {
    /// Returns the 12-bit red, green and blue gains, or `None` for the automatic gains.
    pub(crate) const fn gains(self) -> Option<[u16; 3]> {
        match self {
            Self::Auto => None,
            Self::Sunny => Some([0x5E0, 0x410, 0x540]),
            Self::Cloudy => Some([0x650, 0x410, 0x4F0]),
            Self::Office => Some([0x520, 0x410, 0x660]),
            Self::Home => Some([0x420, 0x3F0, 0x710]),
        }
    }
}

/// The correction blocks of the image signal processor. The vendor defaults turn each one on.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each field is one independent enable bit of ISP_CONTROL_00"
)]
pub struct CorrectionBlocks {
    /// Lens correction: evens out the shading towards the image corners.
    pub lens_correction: bool,
    /// Gamma correction of the raw data.
    pub raw_gamma: bool,
    /// Black pixel correction: replaces stuck dark pixels.
    pub black_pixels: bool,
    /// White pixel correction: replaces stuck bright pixels.
    pub white_pixels: bool,
}

impl Default for CorrectionBlocks {
    /// Every block on, as the vendor defaults set them.
    fn default() -> Self {
        Self {
            lens_correction: true,
            raw_gamma: true,
            black_pixels: true,
            white_pixels: true,
        }
    }
}

/// Plans the brightness for a level from -3 to 3: the offset in `SDE_CTRL7` and whether it
/// is subtracted. Returns `None` for a level out of range.
pub(crate) fn brightness(level: i8) -> Option<(u8, bool)> {
    level_index(level, 3)?;
    let offset = level.unsigned_abs().checked_mul(0x10)?;

    Some((offset, level < 0))
}

/// Plans the contrast gain in `SDE_CTRL6` for a level from -3 to 3: `(level + 4) × 8`.
/// Returns `None` for a level out of range.
pub(crate) fn contrast(level: i8) -> Option<u8> {
    level_index(level, 3)?.checked_add(1)?.checked_mul(8)
}

/// Returns the 11 color matrix values for a saturation level from -4 to 4, or `None` for a
/// level out of range.
pub(crate) fn saturation(level: i8) -> Option<&'static [u8; 11]> {
    settings::saturation(level_index(level, 4)?)
}

/// Plans the sharpening offset for a level from -3 to 3: `(level + 3) × 8`. Returns `None` for
/// a level out of range.
///
/// The driver writes 0x10 to 0x5300 and 0x5301, `offset + 1` to 0x5302 and `offset` to
/// 0x5303, as `set_sharpness` of `esp32-camera` does. The vendor defaults use other values
/// for 0x5302 and 0x5303 (0x28 and 0x20), which no level reproduces.
pub(crate) fn sharpness(level: i8) -> Option<u8> {
    level_index(level, 3)?.checked_mul(8)
}

/// The highest denoise level.
pub(crate) const MAX_DENOISE: u8 = 8;

/// Returns the value of register 0x5306 for a manual denoise level from 1 to 8:
/// `(level - 1) × 4`. Returns `None` for level 0, which selects no manual level, and above
/// [`MAX_DENOISE`].
pub(crate) fn denoise(level: u8) -> Option<u8> {
    if level > MAX_DENOISE {
        return None;
    }

    level.checked_sub(1)?.checked_mul(4)
}

/// Returns the three bytes of `AEC_PK_EXPOSURE` for an exposure in lines: the lines with 4
/// fractional bits, as a 20-bit value, high byte first.
pub(crate) fn exposure_bytes(lines: u16) -> [u8; 3] {
    // At most 0xFFFF0: the multiplication never wraps, and the top byte is always zero.
    let [_, high, middle, low] = u32::from(lines).wrapping_mul(16).to_be_bytes();

    [high, middle, low]
}

/// Returns `level + max` for a level from `-max` to `max`, or `None` outside of that range.
fn level_index(level: i8, max: i8) -> Option<u8> {
    if level.unsigned_abs() > max.unsigned_abs() {
        return None;
    }

    u8::try_from(level.checked_add(max)?).ok()
}

/// Kani proof harnesses for the plans in this module; see `task kani`.
#[cfg(kani)]
mod proofs;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ae_targets_match_the_vendor_formula() {
        let cases = [
            (-5, [5, 4, 10, 2]),
            (0, [59, 50, 118, 25]),
            (5, [113, 96, 226, 48]),
        ];
        for (level, [stable_high, stable_low, fast_high, fast_low]) in cases {
            let expected = AeTargets {
                stable_high,
                stable_low,
                fast_high,
                fast_low,
            };
            assert_eq!(AeTargets::for_level(level), Some(expected), "level {level}");
        }

        assert_eq!(AeTargets::for_level(6), None, "above the range");
        assert_eq!(AeTargets::for_level(-6), None, "below the range");
    }

    #[test]
    fn levels_match_the_vendor_formulas() {
        assert_eq!(brightness(-3), Some((0x30, true)), "darkest");
        assert_eq!(brightness(0), Some((0x00, false)), "neutral");
        assert_eq!(brightness(4), None, "out of range");
        assert_eq!(contrast(-3), Some(8), "lowest contrast");
        assert_eq!(contrast(3), Some(56), "highest contrast");
        assert_eq!(sharpness(-3), Some(0), "softest");
        assert_eq!(sharpness(3), Some(48), "sharpest");
        assert_eq!(saturation(5), None, "out of range");
        assert_eq!(denoise(0), None, "vendor level 0 has no manual value");
        assert_eq!(denoise(1), Some(0), "weakest");
        assert_eq!(denoise(8), Some(28), "strongest");
        assert_eq!(denoise(9), None, "out of range");
        assert_eq!(
            level_index(i8::MIN, 3),
            None,
            "i8::MIN has no positive counterpart"
        );
    }

    #[test]
    fn exposure_bytes_hold_lines_with_four_fractional_bits() {
        assert_eq!(exposure_bytes(0x1234), [0x01, 0x23, 0x40], "0x12340");
        assert_eq!(exposure_bytes(u16::MAX), [0x0F, 0xFF, 0xF0], "0xFFFF0");
    }
}
