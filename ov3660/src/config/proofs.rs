//! Kani proof harnesses for the configuration plans.
//!
//! Each harness checks a property for every input, not for samples. Run them with
//! `task kani`.

use super::{FrameSize, ImageOptions, Orientation, Pll};
use ov3660_registers::{PclkRatio, PllCtrl1, PllCtrl2, PllCtrl3};

/// Returns a PLL setting with arbitrary field values.
fn any_pll() -> Pll {
    Pll {
        multiplier: kani::any(),
        sys_divider: kani::any(),
        pre_divider: kani::any(),
        seld5: kani::any(),
        pclk_divider: kani::any(),
    }
}

/// Returns an arbitrary frame size.
fn any_frame_size() -> FrameSize {
    let index: usize = kani::any();
    kani::assume(index < FrameSize::ALL.len());
    FrameSize::ALL.get(index).copied().unwrap_or_default()
}

/// Checks that the pixel clock calculation does not overflow or panic for any setting and
/// any `XCLK`.
#[kani::proof]
fn pclk_hz_is_total() {
    core::hint::black_box(any_pll().pclk_hz(kani::any()));
}

/// Checks that every setting that passes the range check fits its register fields, so the
/// register setters in `set_pll` keep every bit of the value.
#[kani::proof]
fn valid_pll_fits_the_registers() {
    let pll = any_pll();
    kani::assume(pll.fits_registers());

    assert_eq!(
        PllCtrl1::new().with_multiplier(pll.multiplier).multiplier(),
        pll.multiplier,
        "the multiplier fits"
    );
    assert_eq!(
        PllCtrl2::new()
            .with_sys_divider(pll.sys_divider)
            .sys_divider(),
        pll.sys_divider,
        "the system divider fits"
    );
    let ctrl3 = PllCtrl3::new()
        .with_pre_divider(pll.pre_divider)
        .with_seld5(pll.seld5);
    assert_eq!(ctrl3.pre_divider(), pll.pre_divider, "the pre-divider fits");
    assert_eq!(ctrl3.seld5(), pll.seld5, "the seld5 divider fits");
    assert_eq!(
        PclkRatio::new().with_ratio(pll.pclk_divider).ratio(),
        pll.pclk_divider,
        "the pixel clock divider fits"
    );
}

/// Checks that every frame size fits its window, and that binning halves the image only
/// when the image fits half the window.
#[kani::proof]
fn frame_size_fits_its_window() {
    let size = any_frame_size();
    let (width, height) = size.dimensions();
    let window = size.window();

    assert!(
        width <= window.max.0 && height <= window.max.1,
        "the image fits the window"
    );
    assert!(window.start.0 < window.end.0, "the window has columns");
    assert!(window.start.1 < window.end.1, "the window has rows");
    if size.binning() {
        assert!(
            width <= window.max.0 / 2 && height <= window.max.1 / 2,
            "a binned image fits half the window"
        );
    }
}

/// Checks that the image options agree on binning in every register, that flip, mirror and
/// JPEG follow their inputs, and that flip and mirror always set both of their bits together.
#[kani::proof]
fn image_options_are_consistent() {
    let jpeg: bool = kani::any();
    let subsampling: u8 = kani::any();
    kani::assume(matches!(subsampling, 1 | 2 | 4));
    let binning = subsampling > 1;
    let orientation = Orientation {
        hmirror: kani::any(),
        vflip: kani::any(),
    };
    let options = ImageOptions::plan(jpeg, subsampling, orientation);

    assert_eq!(options.tc20.vertical_binning(), binning, "vertical binning");
    assert_eq!(options.tc20.no_binning(), !binning, "the no-binning bit");
    assert_eq!(
        options.tc21.horizontal_binning(),
        binning,
        "horizontal binning"
    );
    assert!(
        matches!(options.tc20.vflip(), 0 | 0b11),
        "both flip bits change together"
    );
    assert!(
        matches!(options.tc21.hmirror(), 0 | 0b11),
        "both mirror bits change together"
    );
    assert_eq!(
        options.tc20.vflip() != 0,
        orientation.vflip,
        "the flip bits follow the orientation"
    );
    assert_eq!(
        options.tc21.hmirror() != 0,
        orientation.hmirror,
        "the mirror bits follow the orientation"
    );
    assert_eq!(options.tc21.jpeg(), jpeg, "the JPEG bit follows the format");
    assert!(
        matches!(options.r4514, 0x88 | 0xAA | 0xBB),
        "0x4514 holds a vendor value"
    );
    assert_eq!(
        options.increment,
        match subsampling {
            1 => 0x11,
            2 => 0x31,
            _ => 0x71,
        },
        "the subsample increment follows the subsampling"
    );
}
