//! Blocking driver on `embedded-hal`.

crate::driver::define_driver!(
    embedded_hal::i2c::I2c,
    embedded_hal::delay::DelayNs,
    "Blocking OV3660 driver on an [`embedded_hal::i2c::I2c`] bus.",
    [],
    [],
    []
);
