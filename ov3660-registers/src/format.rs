//! Output format and JPEG compression registers.

use bitfield_struct::bitfield;

byte_register!(
    /// `FORMAT_CONTROL_00` (0x4300): the byte order of the output format that
    /// [`FormatMux`] selects. 0x30 is YUYV, 0x10 is Y8 (grayscale), 0x61 is RGB565 with
    /// the high byte first, 0x00 is raw.
    FormatCtrl00,
    0x4300,
    writable_register
);

/// The output path that [`FormatMux`] selects.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum OutputFormat {
    /// YUV 4:2:2; also the input of the JPEG engine.
    Yuv422 = 0,
    /// RGB.
    Rgb = 1,
    /// A value without a documented meaning.
    Other = 7,
}

impl OutputFormat {
    /// Converts the 3-bit field value.
    #[must_use]
    pub const fn from_bits(value: u8) -> Self {
        match value {
            0 => Self::Yuv422,
            1 => Self::Rgb,
            _ => Self::Other,
        }
    }

    /// Returns the 3-bit field value.
    #[must_use]
    pub const fn into_bits(self) -> u8 {
        match self {
            Self::Yuv422 => 0,
            Self::Rgb => 1,
            Self::Other => 7,
        }
    }
}

/// `FORMAT_MUX_CONTROL` (0x501F): the ISP output format.
#[bitfield(u8)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct FormatMux {
    /// The output path.
    #[bits(3)]
    pub format: OutputFormat,
    /// Reserved.
    #[bits(5)]
    __: u8,
}

writable_register!(FormatMux, 0x501F);

/// `COMPRESSION_CTRL07` (0x4407): the JPEG quantization scale.
#[bitfield(u8)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct CompressionCtrl07 {
    /// Quantization scale, 0 to 63. Lower values give larger, finer images.
    #[bits(6)]
    pub quantization_scale: u8,
    /// Reserved.
    #[bits(2)]
    __: u8,
}

writable_register!(CompressionCtrl07, 0x4407);
