//! The bus adapter between the driver and the camera control bus.
//!
//! The OV3660 has SCCB only, which is I²C with 16-bit register addresses. The driver
//! accesses registers through [`I2cInterface`]; the blocking and the async `Interface`
//! traits implement the transfers.

/// Seals the interface traits: only the adapters of this crate implement them.
pub(crate) mod sealed {
    /// Implemented by the bus adapters of this crate only.
    pub trait Sealed {}
}

/// The sensor on an I²C bus, at a 7-bit address.
#[derive(Debug)]
pub struct I2cInterface<I> {
    /// The bus.
    pub(crate) i2c: I,
    /// The 7-bit device address.
    pub(crate) address: u8,
}

impl<I> sealed::Sealed for I2cInterface<I> {}
