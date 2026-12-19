//! Async driver on `embedded-hal-async`, for Embassy and other async executors.
//!
//! Mirrors the blocking [`Ov3660`](crate::Ov3660). Both are generated from the same source.
//!
//! ```
//! # use core::cell::RefCell;
//! # use ov3660_sim::{FakeDelay, FakeI2c, Ov3660Model};
//! use ov3660_ng::asynch::Ov3660;
//! use ov3660_ng::Config;
//! # let model = RefCell::new(Ov3660Model::new());
//! # let (i2c, mut delay) = (FakeI2c::new(&model), FakeDelay::new(&model));
//! # embassy_futures::block_on(async {
//!
//! let mut camera = Ov3660::new(i2c);
//! camera.init(&Config::default(), &mut delay).await?;
//! # Ok::<(), ov3660_ng::Error<embedded_hal::i2c::ErrorKind>>(())
//! # }).unwrap();
//! ```
//!
//! ## Cancellation
//!
//! Every method is safe to drop between bus transfers. A dropped [`Ov3660::init`] leaves
//! the sensor partly configured: call it again.

crate::driver::define_driver!(
    embedded_hal_async::i2c::I2c,
    embedded_hal_async::delay::DelayNs,
    "Async OV3660 driver on an [`embedded_hal_async::i2c::I2c`] bus.",
    [#[expect(
        async_fn_in_trait,
        reason = "the trait is sealed, and the driver futures are Send when the bus is"
    )]],
    [async],
    [.await]
);
