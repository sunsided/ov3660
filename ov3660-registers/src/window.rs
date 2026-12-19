//! Window and output size: 16-bit values in two consecutive registers, high byte first.
//!
//! Each constant is the address of the high byte; the low byte follows at the next address.
//! The X value of a pair comes first, the Y value two addresses later.
//!
//! ```
//! use ov3660_registers::window;
//!
//! assert_eq!(window::OUTPUT_SIZE, 0x3808);
//! assert_eq!(window::y(window::OUTPUT_SIZE), 0x380A);
//! ```

/// `X_ADDR_ST`, `Y_ADDR_ST` (0x3800): the first sensor column and row of the window.
pub const ADDR_START: u16 = 0x3800;

/// `X_ADDR_END`, `Y_ADDR_END` (0x3804): the last sensor column and row of the window.
pub const ADDR_END: u16 = 0x3804;

/// `X_OUTPUT_SIZE`, `Y_OUTPUT_SIZE` (0x3808): the width and height of the image.
pub const OUTPUT_SIZE: u16 = 0x3808;

/// `X_TOTAL_SIZE`, `Y_TOTAL_SIZE` (0x380C): the line length and frame length, blanking
/// included. They set the frame rate.
pub const TOTAL_SIZE: u16 = 0x380C;

/// `X_OFFSET`, `Y_OFFSET` (0x3810): the ISP offset inside the window.
pub const OFFSET: u16 = 0x3810;

/// Returns the address of the Y value of the pair at `x`, one of the constants above.
#[must_use]
pub const fn y(x: u16) -> u16 {
    x.wrapping_add(2)
}
