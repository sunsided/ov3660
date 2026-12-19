//! Driver errors.

use core::fmt;
use ov3660_registers::OV3660_CHIP_ID;

/// An error of the driver. `E` is the error type of the I²C bus.
///
/// New variants are not a breaking change: the enum is `#[non_exhaustive]`.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[non_exhaustive]
pub enum Error<E> {
    /// The bus transfer failed. A NACK of the address usually means the sensor has no
    /// `XCLK`, is powered down through `PWDN`, or is wired to other pins.
    Bus(E),
    /// The chip ID registers hold this value instead of [`OV3660_CHIP_ID`]: the sensor is
    /// another OmniVision part, such as an OV2640 or OV5640.
    UnexpectedDevice(u16),
    /// A configuration value is out of range: the JPEG quality above 63, a PLL field wider
    /// than its register field, a control level out of its range, a gain above
    /// [`MAX_GAIN`](crate::MAX_GAIN), or an exposure longer than the frame.
    InvalidConfig,
}

impl<E> From<E> for Error<E> {
    fn from(error: E) -> Self {
        Self::Bus(error)
    }
}

impl<E: fmt::Debug> fmt::Display for Error<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bus(error) => write!(f, "the bus transfer failed: {error:?}"),
            Self::UnexpectedDevice(id) => {
                write!(
                    f,
                    "the chip ID is {id:#06x}, not {OV3660_CHIP_ID:#06x}: not an OV3660"
                )
            }
            Self::InvalidConfig => write!(f, "a configuration value is out of range"),
        }
    }
}

impl<E: fmt::Debug> core::error::Error for Error<E> {}
