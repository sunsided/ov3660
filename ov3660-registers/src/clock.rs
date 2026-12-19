//! System PLL and pixel clock registers.
//!
//! The PLL turns the external clock `XCLK` into the system clock and the pixel clock:
//!
//! ```text
//! VCO    = XCLK × multiplier × (root_2x ? 2 : 1) / pre_divider
//! PLLCLK = VCO / sys_divider / seld5_divider
//! SYSCLK = PLLCLK / 4
//! PCLK   = PLLCLK / 2 / (manual ? pclk_ratio : 1)
//! ```

use bitfield_struct::bitfield;

/// `SC_PLLS_CTRL0` (0x303A): PLL bypass.
#[bitfield(u8)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct PllCtrl0 {
    /// Reserved.
    #[bits(7)]
    __: u8,
    /// Bypasses the PLL: `PLLCLK` is `XCLK`.
    pub bypass: bool,
}

writable_register!(PllCtrl0, 0x303A);

/// `SC_PLLS_CTRL1` (0x303B): PLL multiplier.
#[bitfield(u8)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct PllCtrl1 {
    /// Multiplier, 0 to 31.
    #[bits(5)]
    pub multiplier: u8,
    /// Reserved.
    #[bits(3)]
    __: u8,
}

writable_register!(PllCtrl1, 0x303B);

/// `SC_PLLS_CTRL2` (0x303C): charge pump and system divider.
#[bitfield(u8)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct PllCtrl2 {
    /// System divider, 0 to 15; 0 divides by 1.
    #[bits(4)]
    pub sys_divider: u8,
    /// Charge pump current; the vendor settings use 1.
    #[bits(3, default = 1)]
    pub charge_pump: u8,
    /// Reserved.
    __: bool,
}

writable_register!(PllCtrl2, 0x303C);

/// `SC_PLLS_CTRL3` (0x303D): pre-divider, root divider and `seld5` divider.
#[bitfield(u8)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct PllCtrl3 {
    /// `seld5` divider select: 0 and 1 divide by 1, 2 by 2, 3 by 2.5.
    #[bits(2)]
    pub seld5: u8,
    /// Reserved.
    #[bits(2)]
    __: u8,
    /// Pre-divider select: 0 divides by 1, 1 by 1.5, 2 by 2, 3 by 3.
    #[bits(2)]
    pub pre_divider: u8,
    /// Doubles the VCO input.
    pub root_2x: bool,
    /// Reserved.
    __: bool,
}

writable_register!(PllCtrl3, 0x303D);

/// `PCLK_RATIO` (0x3824): the manual pixel clock divider.
#[bitfield(u8)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct PclkRatio {
    /// Divider, 0 to 31, used when [`VfifoCtrl0c::pclk_manual`] is set.
    #[bits(5)]
    pub ratio: u8,
    /// Reserved.
    #[bits(3)]
    __: u8,
}

writable_register!(PclkRatio, 0x3824);

/// `VFIFO_CTRL0C` (0x460C): video FIFO control.
#[bitfield(u8)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct VfifoCtrl0c {
    /// Reserved.
    __: bool,
    /// Divides the pixel clock by [`PclkRatio`] instead of automatically.
    pub pclk_manual: bool,
    /// Reserved; the vendor settings set bit 5.
    #[bits(6, default = 0x08)]
    pub reserved: u8,
}

writable_register!(VfifoCtrl0c, 0x460C);
