//! Driver tests against the behavioral model.
//!
//! Every test in [`driver_tests!`] runs against the blocking driver and, with the `async`
//! feature, against the async driver. Test bodies call the driver through `aw!(…)`, which
//! awaits the call in the async variant.

use core::cell::RefCell;
use ov3660::{
    Config, CorrectionBlocks, Error, FrameSize, MAX_GAIN, Orientation, PixelFormat, Pll,
    SpecialEffect, WhiteBalancePreset,
};
use ov3660_sim::{FakeDelay, FakeI2c, Ov3660Model};

/// `SYSTEM_CTRL0` with the software reset bit set, the first write of `init`.
const SOFTWARE_RESET: (u16, u8) = (0x3008, 0x82);

/// The first entries of the vendor defaults, written right after the reset.
const FIRST_DEFAULTS: [(u16, u8); 3] = [(0x3103, 0x13), (0x3008, 0x42), (0x3017, 0xFF)];

/// `PRE_ISP_TEST_SETTING_1`: bit 7 enables the color bars, bit 6 lets them roll.
const PRE_ISP_TEST: u16 = 0x503D;

/// Returns the values of `N` consecutive registers from `first`.
fn registers<const N: usize>(model: &RefCell<Ov3660Model>, first: u16) -> [u8; N] {
    let model = model.borrow();
    let mut address = first;
    [(); N].map(|()| {
        let value = model.register(address);
        address = address.wrapping_add(1);
        value
    })
}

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

    /// Checks that raw QVGA uses the ISP raw path without the scaler, reads every fourth
    /// pixel pair, and crops the image from the center; a flip moves the crop by one row,
    /// which keeps BGGR.
    raw_reads_a_quarter_and_crops_the_center {
        camera!(model, camera);
        let config = Config { format: PixelFormat::Raw, frame_size: FrameSize::Qvga, ..Config::default() };
        aw!(camera.init(&config, &mut FakeDelay::new(&model))).unwrap();

        assert_eq!(registers::<1>(&model, 0x501F), [0x03], "ISP raw");
        assert_eq!(registers::<1>(&model, 0x5001)[0] & 0x20, 0, "no scaler");
        assert_eq!(registers::<2>(&model, 0x3814), [0x71, 0x71], "every fourth pair");
        assert_eq!(registers::<4>(&model, 0x3808), [0x01, 0x40, 0x00, 0xF0], "320 × 240");
        assert_eq!(registers::<4>(&model, 0x3810), [0, 100, 0, 72], "center of 520 × 387");

        aw!(camera.set_orientation(Orientation { hmirror: false, vflip: true })).unwrap();
        assert_eq!(registers::<4>(&model, 0x3810), [0, 100, 0, 71], "one row up");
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

    /// Checks that a PLL field wider than its register field, or a pixel clock divider of 0,
    /// is rejected without a write.
    set_pll_rejects_a_wide_field {
        camera!(model, camera);
        let wide = Pll { multiplier: 32, ..Pll::JPEG_20MHZ };
        let zero = Pll { pclk_divider: 0, ..Pll::JPEG_20MHZ };

        assert_eq!(aw!(camera.set_pll(wide)), Err(Error::InvalidConfig));
        assert_eq!(aw!(camera.set_pll(zero)), Err(Error::InvalidConfig));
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

    /// Checks that every control rejects a value out of range without a bus write.
    out_of_range_controls_write_nothing {
        camera!(model, camera);

        assert_eq!(aw!(camera.set_ae_level(6)), Err(Error::InvalidConfig));
        assert_eq!(aw!(camera.set_ae_level(-6)), Err(Error::InvalidConfig));
        assert_eq!(aw!(camera.set_manual_gain(MAX_GAIN + 1)), Err(Error::InvalidConfig));
        assert_eq!(aw!(camera.set_gain_ceiling(MAX_GAIN + 1)), Err(Error::InvalidConfig));
        assert_eq!(aw!(camera.set_brightness(4)), Err(Error::InvalidConfig));
        assert_eq!(aw!(camera.set_contrast(-4)), Err(Error::InvalidConfig));
        assert_eq!(aw!(camera.set_saturation(5)), Err(Error::InvalidConfig));
        assert_eq!(aw!(camera.set_sharpness(4)), Err(Error::InvalidConfig));
        assert_eq!(aw!(camera.set_denoise(9)), Err(Error::InvalidConfig));
        assert_eq!(model.borrow().writes(), [], "no control wrote a register");
    }

    /// Checks that AE level 0 writes the vendor targets to all six AEC registers.
    ae_level_writes_the_vendor_targets {
        camera!(model, camera);

        aw!(camera.set_ae_level(0)).unwrap();

        let model = model.borrow();
        let values = [0x3A0F, 0x3A10, 0x3A1B, 0x3A1E, 0x3A11, 0x3A1F].map(|r| model.register(r));
        assert_eq!(values, [0x3B, 0x32, 0x3B, 0x32, 0x76, 0x19]);
    }

    /// Checks that the manual exposure takes lines with 4 fractional bits, up to the frame
    /// length of 783 lines at VGA with binning.
    manual_exposure_is_limited_by_the_frame_length {
        camera!(model, camera);
        aw!(camera.init(&Config::default(), &mut FakeDelay::new(&model))).unwrap();

        aw!(camera.set_manual_exposure(0x0123)).unwrap();
        assert_eq!(registers::<3>(&model, 0x3500), [0x00, 0x12, 0x30], "0x01230");

        aw!(camera.set_manual_exposure(783)).unwrap();
        let writes = model.borrow().writes().len();
        assert_eq!(aw!(camera.set_manual_exposure(784)), Err(Error::InvalidConfig));
        assert_eq!(model.borrow().writes().len(), writes, "no write above the frame length");
    }

    /// Checks that the manual gain and the gain ceiling take 10-bit values in 1/16 steps.
    gains_take_sixteenths {
        camera!(model, camera);

        aw!(camera.set_manual_gain(MAX_GAIN)).unwrap();
        aw!(camera.set_gain_ceiling(0xF8)).unwrap();

        assert_eq!(registers::<2>(&model, 0x350A), [0x03, 0xFF], "63.9375 times");
        assert_eq!(registers::<2>(&model, 0x3A18), [0x00, 0xF8], "15.5 times");
    }

    /// Checks that night mode and the AWB algorithm change only their own bits.
    night_mode_and_awb_algorithm_toggle_their_bits {
        camera!(model, camera);
        model.borrow_mut().set_register(0x3A00, 0x3A);
        model.borrow_mut().set_register(0x5183, 0x14);

        aw!(camera.set_night_mode(true)).unwrap();
        aw!(camera.set_advanced_awb(false)).unwrap();

        assert_eq!(model.borrow().register(0x3A00), 0x3E, "bit 2 set");
        assert_eq!(model.borrow().register(0x5183), 0x94, "simple algorithm");
    }

    /// Checks that a white balance preset writes its gains, and that Auto clears the switch.
    white_balance_preset_writes_fixed_gains {
        camera!(model, camera);

        aw!(camera.set_white_balance_preset(WhiteBalancePreset::Sunny)).unwrap();
        assert_eq!(model.borrow().register(0x3406), 0x01, "manual gains");
        assert_eq!(registers::<6>(&model, 0x3400), [0x05, 0xE0, 0x04, 0x10, 0x05, 0x40]);

        aw!(camera.set_white_balance_preset(WhiteBalancePreset::Auto)).unwrap();
        assert_eq!(model.borrow().register(0x3406), 0x00, "automatic gains");
    }

    /// Checks that the correction blocks keep the reserved bit of `ISP_CONTROL_00`.
    correction_blocks_keep_the_reserved_bit {
        camera!(model, camera);
        model.borrow_mut().set_register(0x5000, 0xA7);

        let off = CorrectionBlocks {
            lens_correction: false,
            raw_gamma: false,
            black_pixels: false,
            white_pixels: false,
        };
        aw!(camera.set_correction_blocks(off)).unwrap();
        assert_eq!(model.borrow().register(0x5000), 0x01, "only the reserved bit");

        aw!(camera.set_correction_blocks(CorrectionBlocks::default())).unwrap();
        assert_eq!(model.borrow().register(0x5000), 0xA7, "the vendor default");
    }

    /// Checks that brightness writes the offset and its sign, and contrast its gain.
    brightness_and_contrast_write_offset_sign_and_gain {
        camera!(model, camera);

        aw!(camera.set_brightness(-2)).unwrap();
        assert_eq!(registers::<2>(&model, 0x5587), [0x20, 0x08], "subtract 0x20");
        aw!(camera.set_brightness(2)).unwrap();
        assert_eq!(registers::<2>(&model, 0x5587), [0x20, 0x00], "add 0x20");

        aw!(camera.set_contrast(3)).unwrap();
        assert_eq!(model.borrow().register(0x5586), 56, "(3 + 4) × 8");
    }

    /// Checks that saturation writes the whole color matrix of its level.
    saturation_writes_the_color_matrix {
        camera!(model, camera);

        aw!(camera.set_saturation(-4)).unwrap();

        let matrix = [0x1D, 0x60, 0x03, 0x07, 0x48, 0x4F, 0x4B, 0x40, 0x0B, 0x01, 0x98];
        assert_eq!(registers::<11>(&model, 0x5381), matrix);
    }

    /// Checks that sharpness turns automatic sharpening off, and denoise sets the manual bit.
    sharpness_and_denoise_share_their_mode_register {
        camera!(model, camera);
        model.borrow_mut().set_register(0x5308, 0x40);

        aw!(camera.set_sharpness(-3)).unwrap();
        aw!(camera.set_denoise(3)).unwrap();
        assert_eq!(registers::<2>(&model, 0x5302), [0x01, 0x00], "offsets for level -3");
        assert_eq!(model.borrow().register(0x5306), 8, "(3 - 1) × 4");
        assert_eq!(model.borrow().register(0x5308), 0x10, "manual sharpening and denoise");

        aw!(camera.set_denoise(0)).unwrap();
        assert_eq!(model.borrow().register(0x5308), 0x00, "manual denoise bit cleared");
    }

    /// Checks that a special effect writes its four registers.
    special_effect_writes_its_registers {
        camera!(model, camera);

        aw!(camera.set_special_effect(SpecialEffect::Sepia)).unwrap();

        let model = model.borrow();
        let values = [0x5580, 0x5583, 0x5584, 0x5003].map(|r| model.register(r));
        assert_eq!(values, [0x1E, 0x40, 0xA0, 0x08]);
    }
}
