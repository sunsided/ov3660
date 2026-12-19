//! Image signal processor control: scaling, correction blocks, test pattern, exposure and gain
//! modes, white balance, special effects, sharpening and denoise.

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

/// `ISP_CONTROL_00` (0x5000): the correction blocks of the image signal processor.
///
/// The vendor defaults write 0xA7: every block below is on.
#[bitfield(u8)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct IspControl00 {
    /// Reserved; the vendor defaults set it.
    #[bits(default = true)]
    pub reserved: bool,
    /// White pixel correction: replaces stuck bright pixels.
    pub wpc: bool,
    /// Black pixel correction: replaces stuck dark pixels.
    pub bpc: bool,
    /// Reserved.
    #[bits(2)]
    __: u8,
    /// Gamma correction of the raw data.
    pub raw_gamma: bool,
    /// Reserved.
    __: bool,
    /// Lens correction: evens out the shading towards the image corners.
    pub lenc: bool,
}

writable_register!(IspControl00, 0x5000);

/// `AEC_CTRL00` (0x3A00): automatic exposure control modes.
///
/// The vendor defaults write 0x3A, with night mode off.
#[bitfield(u8)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct AecCtrl00 {
    /// Reserved.
    #[bits(2)]
    __: u8,
    /// Night mode: the exposure can grow past one frame, which lowers the frame rate in dark
    /// scenes. The vendor driver calls it `aec2`.
    pub night_mode: bool,
    /// Reserved.
    #[bits(5)]
    __: u8,
}

writable_register!(AecCtrl00, 0x3A00);

/// `AWB_MANUAL` (0x3406): manual white balance gains.
#[bitfield(u8)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct AwbManual {
    /// Uses the gains in [`control::AWB_GAIN_RED`](crate::control::AWB_GAIN_RED) and the
    /// two registers after it, instead of the automatic white balance gains.
    pub manual_gains: bool,
    /// Reserved.
    #[bits(7)]
    __: u8,
}

writable_register!(AwbManual, 0x3406);

/// `AWB_CTRL_83` (0x5183): the white balance algorithm.
///
/// The vendor defaults write 0x14: the advanced algorithm.
#[bitfield(u8)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct AwbCtrl83 {
    /// Reserved.
    #[bits(7)]
    __: u8,
    /// Uses the simple white balance algorithm. Clear for the advanced one. The vendor driver
    /// calls the inverted bit `dcw`.
    pub simple: bool,
}

writable_register!(AwbCtrl83, 0x5183);

/// `SDE_CTRL8` (0x5588): signs of the special digital effects.
#[bitfield(u8)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct SdeCtrl8 {
    /// Reserved.
    #[bits(3)]
    __: u8,
    /// Subtracts the brightness offset in [`control::BRIGHTNESS`](crate::control::BRIGHTNESS)
    /// instead of adding it.
    pub brightness_negative: bool,
    /// Reserved.
    #[bits(4)]
    __: u8,
}

writable_register!(SdeCtrl8, 0x5588);

/// Register 0x5308: the sharpening and denoise modes. It has no public name; the bit meanings
/// come from the vendor driver.
#[bitfield(u8)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct SharpenDenoiseCtrl {
    /// Reserved.
    #[bits(4)]
    __: u8,
    /// Uses the denoise level in [`control::DENOISE`](crate::control::DENOISE).
    pub denoise_manual: bool,
    /// Reserved.
    __: bool,
    /// Sharpens automatically. Clear to use the sharpening values in
    /// [`control::SHARPEN`](crate::control::SHARPEN).
    pub sharpen_auto: bool,
    /// Reserved.
    __: bool,
}

writable_register!(SharpenDenoiseCtrl, 0x5308);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vendor_defaults_decode_as_documented() {
        let isp = IspControl00::from(0xA7);
        assert!(
            isp.lenc() && isp.raw_gamma() && isp.bpc() && isp.wpc() && isp.reserved(),
            "0xA7 turns every correction block on"
        );
        assert_eq!(u8::from(IspControl00::new()), 0x01, "only the reserved bit");
        assert!(
            !AecCtrl00::from(0x3A).night_mode(),
            "0x3A has night mode off"
        );
        assert!(
            !AwbCtrl83::from(0x14).simple(),
            "0x14 is the advanced algorithm"
        );
        assert!(
            SharpenDenoiseCtrl::from(0x40).sharpen_auto(),
            "the vendor driver calls bit 6 auto"
        );
    }
}
