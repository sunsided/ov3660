//! Timing control: flip, mirror, binning and subsampling.

use bitfield_struct::bitfield;

/// `TIMING_TC_REG20` (0x3820): vertical flip and vertical binning.
#[bitfield(u8)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct TimingTc20 {
    /// Vertical binning: two rows become one.
    pub vertical_binning: bool,
    /// Vertical flip, two bits that are set or cleared together: 0b11 flips the image.
    #[bits(2)]
    pub vflip: u8,
    /// Reserved.
    #[bits(3)]
    __: u8,
    /// Set without binning, as the vendor settings do; the effect is not documented.
    pub no_binning: bool,
    /// Reserved.
    __: bool,
}

writable_register!(TimingTc20, 0x3820);

/// `TIMING_TC_REG21` (0x3821): horizontal mirror, horizontal binning and JPEG mode.
#[bitfield(u8)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct TimingTc21 {
    /// Horizontal binning: two columns become one.
    pub horizontal_binning: bool,
    /// Horizontal mirror, two bits that are set or cleared together: 0b11 mirrors the image.
    #[bits(2)]
    pub hmirror: u8,
    /// Reserved.
    #[bits(2)]
    __: u8,
    /// JPEG output: the compression engine encodes the image.
    pub jpeg: bool,
    /// Reserved.
    #[bits(2)]
    __: u8,
}

writable_register!(TimingTc21, 0x3821);

byte_register!(
    /// `X_INC` (0x3814): horizontal subsample increment, odd lines in bits 7:4, even lines
    /// in bits 3:0. 0x11 reads every column pair, 0x31 every second (binning), 0x71 every
    /// fourth.
    XIncrement,
    0x3814,
    writable_register
);

byte_register!(
    /// `Y_INC` (0x3815): vertical subsample increment, odd lines in bits 7:4, even lines in
    /// bits 3:0. 0x11 reads every row pair, 0x31 every second (binning), 0x71 every fourth.
    YIncrement,
    0x3815,
    writable_register
);
