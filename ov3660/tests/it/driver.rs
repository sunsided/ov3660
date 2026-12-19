//! Driver tests against the behavioral model.
//!
//! Every test in [`driver_tests!`] runs against the blocking driver and, with the `async`
//! feature, against the async driver. Test bodies call the driver through `aw!(…)`, which
//! awaits the call in the async variant.

use core::cell::RefCell;
use ov3660::{Config, Error, FrameSize, Pll};
use ov3660_sim::{FakeDelay, FakeI2c, Ov3660Model};

/// `SYSTEM_CTRL0` with the software reset bit set, the first write of `init`.
const SOFTWARE_RESET: (u16, u8) = (0x3008, 0x82);

/// The first entries of the vendor defaults, written right after the reset.
const FIRST_DEFAULTS: [(u16, u8); 3] = [(0x3103, 0x13), (0x3008, 0x42), (0x3017, 0xFF)];

/// `PRE_ISP_TEST_SETTING_1`: bit 7 enables the color bars, bit 6 lets them roll.
const PRE_ISP_TEST: u16 = 0x503D;

/// Returns a model and a driver on it.
macro_rules! camera {
    ($model:ident, $camera:ident) => {
        let $model = RefCell::new(Ov3660Model::new());
        let mut $camera = Driver::new(FakeI2c::new(&$model));
    };
}

/// Defines each test once per driver API.
macro_rules! driver_tests {
    ($($(#[doc = $doc:literal])* $name:ident $body:block)*) => {
        /// The tests against the blocking driver.
        mod blocking {
            use super::*;
            use ov3660::Ov3660 as Driver;

            /// Calls the driver as is.
            macro_rules! aw {
                ($call:expr) => {
                    $call
                };
            }

            $(
                $(#[doc = $doc])*
                #[test]
                fn $name() $body
            )*
        }

        /// The tests against the async driver.
        #[cfg(feature = "async")]
        mod asynchronous {
            use super::*;
            use ov3660::asynch::Ov3660 as Driver;

            /// Awaits the driver call.
            macro_rules! aw {
                ($call:expr) => {
                    $call.await
                };
            }

            $(
                $(#[doc = $doc])*
                #[test]
                fn $name() {
                    embassy_futures::block_on(async $body)
                }
            )*
        }
    };
}

driver_tests! {
    /// Checks that `init` resets the sensor first and then loads the vendor defaults.
    init_writes_the_reset_then_the_defaults {
        camera!(model, camera);

        aw!(camera.init(&Config::default(), &mut FakeDelay::new(&model))).unwrap();

        let model = model.borrow();
        let writes = model.writes();
        assert_eq!(writes[0], SOFTWARE_RESET);
        assert_eq!(writes[1..=FIRST_DEFAULTS.len()], FIRST_DEFAULTS);
    }

    /// Checks that `init` stops before any write if the chip ID is wrong.
    init_rejects_another_device {
        camera!(model, camera);
        model.borrow_mut().set_register(0x300B, 0x40);

        let result = aw!(camera.init(&Config::default(), &mut FakeDelay::new(&model)));

        assert_eq!(result, Err(Error::UnexpectedDevice(0x3640)));
        assert_eq!(model.borrow().writes(), []);
    }

    /// Checks that the chip ID reads back as 0x3660.
    chip_id_reads_the_product_id {
        camera!(model, camera);

        assert_eq!(aw!(camera.chip_id()), Ok(0x3660));
        assert_eq!(model.borrow().writes(), []);
    }

    /// Checks that QVGA writes 320 × 240 to the output size registers.
    set_frame_size_writes_the_output_size {
        camera!(model, camera);
        aw!(camera.init(&Config::default(), &mut FakeDelay::new(&model))).unwrap();

        aw!(camera.set_frame_size(FrameSize::Qvga)).unwrap();

        let model = model.borrow();
        let size = [0x3808, 0x3809, 0x380A, 0x380B].map(|register| model.register(register));
        assert_eq!(size, [0x01, 0x40, 0x00, 0xF0], "320 × 240");
        assert_eq!(camera.config().frame_size, FrameSize::Qvga);
    }

    /// Checks that a JPEG quality above 63 is rejected without a write.
    jpeg_quality_above_63_is_invalid {
        camera!(model, camera);

        assert_eq!(aw!(camera.set_jpeg_quality(64)), Err(Error::InvalidConfig));
        assert_eq!(model.borrow().writes(), []);
        assert_eq!(aw!(camera.set_jpeg_quality(63)), Ok(()));
    }

    /// Checks that a JPEG quality above 63 in the configuration fails `init` before any write.
    init_rejects_an_invalid_jpeg_quality {
        camera!(model, camera);
        let config = Config { jpeg_quality: 64, ..Config::default() };

        let result = aw!(camera.init(&config, &mut FakeDelay::new(&model)));

        assert_eq!(result, Err(Error::InvalidConfig));
        assert_eq!(model.borrow().writes(), [], "rejected before the reset");
    }

    /// Checks that a PLL field wider than its register field is rejected without a write.
    set_pll_rejects_a_wide_field {
        camera!(model, camera);
        let pll = Pll { multiplier: 32, ..Pll::JPEG_20MHZ };

        assert_eq!(aw!(camera.set_pll(pll)), Err(Error::InvalidConfig));
        assert_eq!(model.borrow().writes(), []);
    }

    /// Checks that the test pattern sets and clears bits 7 and 6 of 0x503D.
    test_pattern_sets_the_enable_bits {
        camera!(model, camera);
        model.borrow_mut().set_register(PRE_ISP_TEST, 0x01);

        aw!(camera.set_test_pattern(true)).unwrap();
        assert_eq!(model.borrow().register(PRE_ISP_TEST), 0xC1);

        aw!(camera.set_test_pattern(false)).unwrap();
        assert_eq!(model.borrow().register(PRE_ISP_TEST), 0x01);
    }

    /// Checks that the automatic controls clear and set the manual bits and AWB.
    automatic_controls_toggle_their_bits {
        camera!(model, camera);
        model.borrow_mut().set_register(0x3503, 0x00);
        model.borrow_mut().set_register(0x5001, 0x83);

        aw!(camera.set_auto_exposure(false)).unwrap();
        aw!(camera.set_auto_gain(false)).unwrap();
        aw!(camera.set_auto_white_balance(false)).unwrap();
        assert_eq!(model.borrow().register(0x3503), 0x03, "AEC and AGC manual");
        assert_eq!(model.borrow().register(0x5001), 0x82, "AWB off, rest kept");

        aw!(camera.set_auto_exposure(true)).unwrap();
        assert_eq!(model.borrow().register(0x3503), 0x02, "AEC automatic again");
    }

    /// Checks that a driver at another address does not reach the sensor at 0x3C.
    another_address_is_not_acknowledged {
        let model = RefCell::new(Ov3660Model::new());
        let mut camera = Driver::with_address(FakeI2c::new(&model), 0x3D);

        assert!(matches!(aw!(camera.chip_id()), Err(Error::Bus(_))));
    }
}
