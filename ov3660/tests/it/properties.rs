//! Property tests of the driver against the behavioral model.
//!
//! The setters share registers: format, frame size and orientation all write the timing
//! registers, and the frame size also writes the PLL. These tests check that the setters
//! leave the sensor in the same state as a fresh `init` with the final configuration, in any
//! order.

use core::cell::RefCell;
use ov3660::{Config, FrameSize, Orientation, Ov3660, PixelFormat};
use ov3660_sim::{FakeDelay, FakeI2c, Ov3660Model};
use proptest::prelude::*;

/// One setter call of the driver.
#[derive(Debug, Clone, Copy)]
enum Setter {
    /// [`Ov3660::set_pixel_format`].
    PixelFormat(PixelFormat),
    /// [`Ov3660::set_frame_size`].
    FrameSize(FrameSize),
    /// [`Ov3660::set_orientation`].
    Orientation(Orientation),
    /// [`Ov3660::set_jpeg_quality`], 0 to 63.
    JpegQuality(u8),
}

/// Returns any frame size.
fn frame_size() -> impl Strategy<Value = FrameSize> {
    proptest::sample::select(FrameSize::ALL.to_vec())
}

/// Returns any pixel format.
fn pixel_format() -> impl Strategy<Value = PixelFormat> {
    proptest::sample::select(PixelFormat::ALL.to_vec())
}

/// Returns any orientation.
fn orientation() -> impl Strategy<Value = Orientation> {
    (any::<bool>(), any::<bool>()).prop_map(|(hmirror, vflip)| Orientation { hmirror, vflip })
}

/// Returns any setter call with a valid argument.
fn setter() -> impl Strategy<Value = Setter> {
    prop_oneof![
        pixel_format().prop_map(Setter::PixelFormat),
        frame_size().prop_map(Setter::FrameSize),
        orientation().prop_map(Setter::Orientation),
        (0..=63_u8).prop_map(Setter::JpegQuality),
    ]
}

/// Returns any valid configuration.
fn config() -> impl Strategy<Value = Config> {
    (pixel_format(), frame_size(), 0..=63_u8, orientation()).prop_map(
        |(format, frame_size, jpeg_quality, orientation)| Config {
            format,
            frame_size,
            jpeg_quality,
            orientation,
            ..Config::default()
        },
    )
}

/// Runs `init` with `config` on a new model, then the `setters` in order. Returns the model
/// and the configuration that the driver reports at the end.
///
/// # Errors
///
/// Fails the test case if the driver returns an error.
fn configure(config: &Config, setters: &[Setter]) -> Result<(Ov3660Model, Config), TestCaseError> {
    let model = RefCell::new(Ov3660Model::new());
    let final_config = {
        let mut camera = Ov3660::new(FakeI2c::new(&model));
        camera
            .init(config, &mut FakeDelay::new(&model))
            .map_err(fail)?;
        for &setter in setters {
            let result = match setter {
                Setter::PixelFormat(format) => camera.set_pixel_format(format),
                Setter::FrameSize(size) => camera.set_frame_size(size),
                Setter::Orientation(orientation) => camera.set_orientation(orientation),
                Setter::JpegQuality(quality) => camera.set_jpeg_quality(quality),
            };
            result.map_err(fail)?;
        }

        *camera.config()
    };

    Ok((model.into_inner(), final_config))
}

/// Turns a driver error into a failed test case.
fn fail(error: impl core::fmt::Debug) -> TestCaseError {
    TestCaseError::fail(format!("the driver failed: {error:?}"))
}

/// Returns every register address that either model has written, in ascending order.
fn written_addresses(a: &Ov3660Model, b: &Ov3660Model) -> Vec<u16> {
    let mut addresses: Vec<u16> = a
        .writes()
        .iter()
        .chain(b.writes())
        .map(|&(address, _)| address)
        .collect();
    addresses.sort_unstable();
    addresses.dedup();
    addresses
}

proptest! {
    /// Checks that any setter sequence leaves the same registers as a fresh `init` with
    /// the configuration that the driver reports.
    #[test]
    fn setters_match_a_fresh_init(
        start in config(),
        setters in proptest::collection::vec(setter(), 0..8),
    ) {
        let (changed, final_config) = configure(&start, &setters)?;
        let (fresh, _) = configure(&final_config, &[])?;

        for address in written_addresses(&changed, &fresh) {
            prop_assert_eq!(
                changed.register(address),
                fresh.register(address),
                "register {:#06x} after {:?}",
                address,
                setters
            );
        }
    }
}
