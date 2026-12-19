//! # OV3660 registers
//!
//! A typed map of the OmniVision OV3660 registers that a driver needs to bring the image
//! sensor up, choose an output format and size, and set the JPEG quality. Each register is a
//! type with its address and its fields. Registers with fields use [`bitfield_struct`].
//! Registers that hold one byte of a larger value wrap a `u8`.
//!
//! The OV3660 has several hundred registers, most of them tuning values for the image signal
//! processor without public documentation. Those are not types here; a driver writes them as
//! address and value pairs.
//!
//! ## Wire format
//!
//! The camera control bus (SCCB) is I²C at up to 400 kHz with 16-bit register addresses,
//! big endian, and 8-bit values. A write sends the address, then the value. A read writes
//! the address, then reads one byte with a new start condition. Values wider than 8 bits
//! span consecutive addresses, high byte first, as in [`window`].
//!
//! ```
//! use ov3660_registers::{Register, SystemCtrl0};
//!
//! // Software reset: write 0x82 to SYSTEM_CTRL0 (0x3008).
//! let reset = SystemCtrl0::DEFAULT.with_software_reset(true);
//! assert_eq!((SystemCtrl0::ADDRESS, u8::from(reset)), (0x3008, 0x82));
//! ```

#![no_std]
#![forbid(unsafe_code)]
// Enables the `doc_cfg` feature when the `docsrs` configuration attribute is defined.
#![cfg_attr(docsrs, feature(doc_cfg))]

/// Exports commonly used traits.
pub mod prelude {
    pub use crate::{Register, WritableRegister};
    pub use hardware_registers::i2c::*;
    pub use hardware_registers::register_address::RegisterAddress16;
    pub use hardware_registers::sizes::R1;
    pub use hardware_registers::{FromBits, HardwareRegister, ToBits, WritableHardwareRegister};
}

/// Implements the `hardware-registers` bit conversions for a type that converts from and to `u8`.
macro_rules! bit_conversions {
    ($type:ident) => {
        impl $crate::prelude::ToBits for $type {
            type Target = u8;

            #[inline]
            fn to_bits(&self) -> Self::Target {
                (*self).into()
            }
        }

        impl $crate::prelude::FromBits<u8> for $type {
            #[inline]
            fn from_bits(value: u8) -> Self {
                value.into()
            }

            #[inline]
            fn from_bits_ref(value: &u8) -> Self {
                (*value).into()
            }
        }
    };
}

/// Implements [`Register`] and the `hardware-registers` I²C traits for a readable register.
macro_rules! readable_register {
    ($type:ident, $addr:expr) => {
        impl $crate::Register for $type {
            const ADDRESS: u16 = $addr;
        }

        impl $crate::prelude::HardwareRegister<$crate::prelude::R1> for $type {}

        impl ::hardware_registers::Register<$crate::prelude::RegisterAddress16, $crate::prelude::R1>
            for $type
        {
            type Backing = u8;

            const REGISTER_ADDRESS: $crate::prelude::RegisterAddress16 =
                $crate::prelude::RegisterAddress16::new($addr);
        }

        impl
            $crate::prelude::I2CRegister<
                $crate::prelude::DeviceAddress7,
                $crate::prelude::RegisterAddress16,
                $crate::prelude::R1,
            > for $type
        {
            const DEFAULT_DEVICE_ADDRESS: $crate::prelude::DeviceAddress7 =
                $crate::prelude::DeviceAddress7::new($crate::DEFAULT_DEVICE_ADDRESS);
        }

        bit_conversions!($type);
    };
}

/// Implements [`WritableRegister`] and the readable traits for a read/write register.
macro_rules! writable_register {
    ($type:ident, $addr:expr) => {
        readable_register!($type, $addr);
        impl $crate::prelude::WritableHardwareRegister<$crate::prelude::R1> for $type {}
        impl $crate::WritableRegister for $type {}
    };
}

/// Declares a register that holds one byte without fields, and makes it readable or writable.
macro_rules! byte_register {
    ($(#[$meta:meta])* $type:ident, $addr:expr, $access:ident) => {
        $(#[$meta])*
        #[derive(Debug, Default, Copy, Clone, PartialEq, Eq)]
        #[cfg_attr(feature = "defmt", derive(defmt::Format))]
        pub struct $type(pub u8);

        impl From<u8> for $type {
            #[inline]
            fn from(value: u8) -> Self {
                Self(value)
            }
        }

        impl From<$type> for u8 {
            #[inline]
            fn from(value: $type) -> Self {
                value.0
            }
        }

        $access!($type, $addr);
    };
}

mod clock;
pub mod control;
mod format;
mod isp;
mod system;
mod timing;
pub mod window;

pub use clock::{PclkRatio, PllCtrl0, PllCtrl1, PllCtrl2, PllCtrl3, VfifoCtrl0c};
pub use format::{CompressionCtrl07, FormatCtrl00, FormatMux, OutputFormat};
pub use isp::{
    AecCtrl00, AecPkManual, AwbCtrl83, AwbManual, IspControl00, IspControl01, PreIspTest, SdeCtrl8,
    SharpenDenoiseCtrl,
};
pub use system::{ChipIdHigh, ChipIdLow, ClockPolarity, SystemCtrl0};
pub use timing::{TimingTc20, TimingTc21, XIncrement, YIncrement};

/// Doctests for the code examples in README.md (not part of the API).
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme_doctests {}

/// The 7-bit SCCB device address of the OV3660. It is fixed.
pub const DEFAULT_DEVICE_ADDRESS: u8 = 0x3C;

/// The product ID in [`ChipIdHigh`] and [`ChipIdLow`].
pub const OV3660_CHIP_ID: u16 = 0x3660;

/// A register of the OV3660: its 16-bit address.
pub trait Register: Copy + From<u8> + Into<u8> {
    /// The register address.
    const ADDRESS: u16;
}

/// A register that the host may write. Read-only registers do not implement it.
pub trait WritableRegister: Register {}
