//! System control, identity and DVP pin polarity registers.

use bitfield_struct::bitfield;

/// `SYSTEM_CTRL0` (0x3008): software reset and software power down.
///
/// Bit 1 is reserved and reads back as 1; keep it set, as [`SystemCtrl0::DEFAULT`] does.
#[bitfield(u8)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct SystemCtrl0 {
    /// Reserved bits; bit 1 is 1 after reset.
    #[bits(6, default = 0x02)]
    pub reserved: u8,
    /// Software power down: stops the sensor and keeps the register values.
    pub software_power_down: bool,
    /// Software reset: resets every register to its power-on default. Clears itself.
    pub software_reset: bool,
}

impl SystemCtrl0 {
    /// The power-on default, 0x02: running, no reset.
    pub const DEFAULT: Self = Self::new();
}

writable_register!(SystemCtrl0, 0x3008);

byte_register!(
    /// `CHIP_ID_HIGH` (0x300A): high byte of the product ID, 0x36.
    ChipIdHigh,
    0x300A,
    readable_register
);

byte_register!(
    /// `CHIP_ID_LOW` (0x300B): low byte of the product ID, 0x60.
    ChipIdLow,
    0x300B,
    readable_register
);

/// `POLARITY_CTRL` (0x4740): the active levels of the DVP clock and sync outputs.
#[bitfield(u8)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct ClockPolarity {
    /// `VSYNC` is active high when set, active low when clear.
    pub vsync_active_high: bool,
    /// `HREF` is active high when set, active low when clear.
    pub href_active_high: bool,
    /// Reserved.
    #[bits(3)]
    __: u8,
    /// `PCLK` is active high when set: data is valid on the rising edge.
    pub pclk_active_high: bool,
    /// Reserved.
    #[bits(2)]
    __: u8,
}

writable_register!(ClockPolarity, 0x4740);
