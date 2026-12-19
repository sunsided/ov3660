//! Image signal processor control: scaling, test pattern and exposure mode.

use bitfield_struct::bitfield;

/// `ISP_CONTROL_01` (0x5001): scaling, special effects, color matrix and white balance.
#[bitfield(u8)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct IspControl01 {
    /// Automatic white balance.
    pub awb: bool,
    /// Color matrix.
    pub color_matrix: bool,
    /// Reserved.
    #[bits(3)]
    __: u8,
    /// Scaling: the ISP scales the sensor window to the output size.
    pub scale: bool,
    /// Reserved.
    __: bool,
    /// Special digital effects (saturation, hue, negative).
    pub special_effects: bool,
}

writable_register!(IspControl01, 0x5001);

/// `PRE_ISP_TEST_SETTING_1` (0x503D): the built-in test pattern.
#[bitfield(u8)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct PreIspTest {
    /// Pattern select and options; 0 is eight vertical color bars.
    #[bits(6)]
    pub pattern: u8,
    /// Rolling: the color bars move from frame to frame.
    pub rolling: bool,
    /// Replaces the sensor image with the test pattern.
    pub enable: bool,
}

writable_register!(PreIspTest, 0x503D);

/// `AEC_PK_MANUAL` (0x3503): manual or automatic exposure and gain.
#[bitfield(u8)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct AecPkManual {
    /// Manual exposure; clear for automatic exposure control.
    pub aec_manual: bool,
    /// Manual gain; clear for automatic gain control.
    pub agc_manual: bool,
    /// Reserved.
    #[bits(6)]
    __: u8,
}

writable_register!(AecPkManual, 0x3503);
