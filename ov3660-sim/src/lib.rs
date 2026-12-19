//! # OV3660 control bus model
//!
//! A behavioral model of the OV3660 on its camera control bus, for host tests of the
//! `ov3660-ng` driver. It keeps a register file with 16-bit addresses, answers with the
//! product ID, resets on a software reset, and refuses traffic while the sensor is still in
//! reset. It does not produce images.
//!
//! ```
//! use core::cell::RefCell;
//! use embedded_hal::i2c::I2c;
//! use ov3660_sim::{FakeI2c, Ov3660Model};
//!
//! let model = RefCell::new(Ov3660Model::new());
//! let mut i2c = FakeI2c::new(&model);
//! let mut id = [0];
//! i2c.write(0x3C, &[0x30, 0x0A])?;
//! i2c.read(0x3C, &mut id)?;
//! assert_eq!(id, [0x36]);
//! # Ok::<(), embedded_hal::i2c::ErrorKind>(())
//! ```

#![forbid(unsafe_code)]

use core::cell::RefCell;
use fake_bus::{Clock, I2cTarget};
use ov3660_registers::{DEFAULT_DEVICE_ADDRESS, OV3660_CHIP_ID, Register, SystemCtrl0};

/// A fake I²C bus with one OV3660 model on it. Blocking and async.
pub type FakeI2c<'a> = fake_bus::FakeI2c<&'a RefCell<Ov3660Model>>;

/// A delay provider that advances the time of an [`Ov3660Model`] instead of waiting.
/// Blocking and async.
pub type FakeDelay<'a> = fake_bus::FakeDelay<'a, Ov3660Model>;

/// The number of addresses in the 16-bit register space.
const REGISTER_SPACE: usize = 0x1_0000;

/// How long the model stays in reset after a software reset, in nanoseconds: 1 ms.
const RESET_NS: u64 = 1_000_000;

/// The model of one OV3660.
#[derive(Debug, Clone)]
pub struct Ov3660Model {
    /// Every register, by address. Writable everywhere; the ID registers are restored by a
    /// reset.
    registers: Vec<u8>,
    /// Address bytes and the value of the current write, in order.
    pending: Vec<u8>,
    /// The register that the next read returns, set by a two-byte write.
    pointer: u16,
    /// Time since the model was created, in nanoseconds.
    now_ns: u64,
    /// The time until which the sensor is in reset and does not acknowledge, in
    /// nanoseconds.
    reset_until_ns: u64,
    /// Every register write, in order, as address and value.
    writes: Vec<(u16, u8)>,
}

impl Default for Ov3660Model {
    fn default() -> Self {
        Self::new()
    }
}

impl Ov3660Model {
    /// Creates a sensor with power-on defaults.
    #[must_use]
    pub fn new() -> Self {
        let mut model = Self {
            registers: vec![0; REGISTER_SPACE],
            pending: Vec::new(),
            pointer: 0,
            now_ns: 0,
            reset_until_ns: 0,
            writes: Vec::new(),
        };
        model.load_defaults();
        model
    }

    /// Returns the value of `register`.
    #[must_use]
    pub fn register(&self, register: u16) -> u8 {
        self.registers
            .get(usize::from(register))
            .copied()
            .unwrap_or(0)
    }

    /// Sets `register` to `value`, as if another part had written it.
    pub fn set_register(&mut self, register: u16, value: u8) {
        if let Some(cell) = self.registers.get_mut(usize::from(register)) {
            *cell = value;
        }
    }

    /// Returns every register write so far, in order.
    #[must_use]
    pub fn writes(&self) -> &[(u16, u8)] {
        &self.writes
    }

    /// Restores the power-on defaults the model knows.
    fn load_defaults(&mut self) {
        self.registers.fill(0);
        let [high, low] = OV3660_CHIP_ID.to_be_bytes();
        self.set_register(0x300A, high);
        self.set_register(0x300B, low);
        self.set_register(SystemCtrl0::ADDRESS, SystemCtrl0::DEFAULT.into());
    }

    /// Returns `true` while the sensor is in reset.
    fn in_reset(&self) -> bool {
        self.now_ns < self.reset_until_ns
    }

    /// Applies a complete write of `value` to `register`.
    fn commit(&mut self, register: u16, value: u8) {
        self.writes.push((register, value));
        if register == SystemCtrl0::ADDRESS && SystemCtrl0::from(value).software_reset() {
            self.load_defaults();
            self.reset_until_ns = self.now_ns.saturating_add(RESET_NS);
            return;
        }

        self.set_register(register, value);
    }
}

impl I2cTarget for Ov3660Model {
    fn address(&self) -> u8 {
        DEFAULT_DEVICE_ADDRESS
    }

    fn start(&mut self, _is_read: bool) -> bool {
        self.pending.clear();
        !self.in_reset()
    }

    fn write(&mut self, byte: u8) -> bool {
        self.pending.push(byte);
        match *self.pending.as_slice() {
            [high, low] => self.pointer = u16::from_be_bytes([high, low]),
            [high, low, value] => self.commit(u16::from_be_bytes([high, low]), value),
            // SCCB writes one register per transfer; longer writes are NACKed.
            _ => return self.pending.len() < 2,
        }

        true
    }

    fn read(&mut self) -> u8 {
        self.register(self.pointer)
    }
}

impl Clock for Ov3660Model {
    fn advance_ns(&mut self, ns: u64) {
        self.now_ns = self.now_ns.saturating_add(ns);
    }
}
