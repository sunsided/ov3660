//! The driver body, shared by the blocking and the async driver.
//!
//! [`define_driver!`] expands once with plain functions and once with `async` functions, and
//! inserts `.await` after every bus access and delay.

/// Defines the bus interface trait, its implementation, and the driver struct with its
/// methods.
///
/// `$i2c` and `$delay` are the bus and delay traits, `$doc` is the struct documentation,
/// `$trait_attr` are attributes of the interface trait, `$($async)?` is empty or `async`,
/// and `$($await)*` is empty or `.await`.
macro_rules! define_driver {
    (
        $i2c:path,
        $delay:path,
        $doc:literal,
        [$(#[$trait_attr:meta])*],
        [$($async:tt)?],
        [$($await:tt)*]
    ) => {
        use $crate::config::{Config, FrameSize, ImageOptions, Orientation, PixelFormat, Pll};
        use $crate::interface::{I2cInterface, sealed::Sealed};
        use $crate::{Error, RESET_MS, SETTLE_MS, settings};
        use ov3660_registers::{
            AecPkManual, ChipIdHigh, ChipIdLow, CompressionCtrl07, DEFAULT_DEVICE_ADDRESS, IspControl01,
            OV3660_CHIP_ID, PclkRatio, PllCtrl0, PllCtrl1, PllCtrl2, PllCtrl3, PreIspTest,
            Register, SystemCtrl0, VfifoCtrl0c, WritableRegister, XIncrement, YIncrement, window,
        };

        /// Register access over a bus: [`I2cInterface`].
        ///
        /// The trait is sealed. Use it as a bound, to write code for any adapter.
        $(#[$trait_attr])*
        pub trait Interface: Sealed {
            /// The error type of the bus.
            type Error;

            /// Reads one register.
            ///
            /// # Errors
            ///
            /// Returns the bus error if the transfer fails.
            $($async)? fn read_register(&mut self, register: u16) -> Result<u8, Self::Error>;

            /// Writes one register.
            ///
            /// # Errors
            ///
            /// Returns the bus error if the transfer fails.
            $($async)? fn write_register(&mut self, register: u16, value: u8) -> Result<(), Self::Error>;
        }

        impl<I: $i2c> Interface for I2cInterface<I> {
            type Error = I::Error;

            $($async)? fn read_register(&mut self, register: u16) -> Result<u8, Self::Error> {
                let mut value = [0];
                // SCCB has no repeated start: write the address, stop, then read.
                self.i2c.write(self.address, &register.to_be_bytes()) $($await)* ?;
                self.i2c.read(self.address, &mut value) $($await)* ?;
                let [byte] = value;
                Ok(byte)
            }

            $($async)? fn write_register(&mut self, register: u16, value: u8) -> Result<(), Self::Error> {
                let [high, low] = register.to_be_bytes();
                self.i2c.write(self.address, &[high, low, value]) $($await)*
            }
        }

        #[doc = $doc]
        ///
        /// The driver remembers the format, frame size, orientation and `XCLK` of the last
        /// configuration, because several registers combine them.
        #[derive(Debug)]
        pub struct Ov3660<B> {
            /// The bus adapter.
            bus: B,
            /// The current configuration, as written to the sensor.
            config: Config,
        }

        impl<I: $i2c> Ov3660<I2cInterface<I>> {
            /// Creates a driver for the sensor at [`DEFAULT_DEVICE_ADDRESS`]. Does not access
            /// the bus.
            #[must_use]
            pub fn new(i2c: I) -> Self {
                Self::with_address(i2c, DEFAULT_DEVICE_ADDRESS)
            }

            /// Creates a driver for a sensor at another 7-bit `address`, for a bus
            /// translator. Does not access the bus.
            #[must_use]
            pub fn with_address(i2c: I, address: u8) -> Self {
                Self { bus: I2cInterface { i2c, address }, config: Config::default() }
            }

            /// Returns the bus.
            #[must_use]
            pub fn release(self) -> I {
                self.bus.i2c
            }
        }

        impl<B: Interface> Ov3660<B> {
            /// Returns the configuration last written by [`init`](Self::init) or a setter.
            #[must_use]
            pub const fn config(&self) -> &Config {
                &self.config
            }

            /// Reads the product ID, 0x3660 for an OV3660.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if a transfer fails.
            pub $($async)? fn chip_id(&mut self) -> Result<u16, Error<B::Error>> {
                let high = self.read::<ChipIdHigh>() $($await)* ?;
                let low = self.read::<ChipIdLow>() $($await)* ?;
                Ok(u16::from_be_bytes([high.0, low.0]))
            }

            /// Checks the identity, resets the sensor, loads the vendor defaults and applies
            /// `config`. Takes about 120 ms.
            ///
            /// The host must drive `XCLK` at [`Config::xclk_hz`] and release `PWDN` before.
            ///
            /// # Errors
            ///
            /// Returns [`Error::UnexpectedDevice`] if the chip is not an OV3660, before any
            /// write. Returns [`Error::InvalidConfig`] for a JPEG quality above 63, and
            /// [`Error::Bus`] if a transfer fails.
            pub $($async)? fn init<D: $delay>(&mut self, config: &Config, delay: &mut D) -> Result<(), Error<B::Error>> {
                let id = self.chip_id() $($await)* ?;
                if id != OV3660_CHIP_ID {
                    return Err(Error::UnexpectedDevice(id));
                }

                self.reset(delay) $($await)* ?;
                self.config.xclk_hz = config.xclk_hz;
                self.config.orientation = config.orientation;
                self.config.frame_size = config.frame_size;
                self.set_pixel_format(config.format) $($await)* ?;
                self.set_jpeg_quality(config.jpeg_quality) $($await)* ?;
                delay.delay_ms(SETTLE_MS) $($await)*;
                Ok(())
            }

            /// Resets every register and loads the vendor defaults. The format and size are
            /// undefined afterwards: call [`init`](Self::init) instead, unless you configure
            /// the sensor yourself.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if a transfer fails.
            pub $($async)? fn reset<D: $delay>(&mut self, delay: &mut D) -> Result<(), Error<B::Error>> {
                self.write(SystemCtrl0::DEFAULT.with_software_reset(true)) $($await)* ?;
                delay.delay_ms(RESET_MS) $($await)*;
                self.write_table(settings::DEFAULTS) $($await)*
            }

            /// Selects the pixel format, and reprograms size and clocks to match it.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_pixel_format(&mut self, format: PixelFormat) -> Result<(), Error<B::Error>> {
                self.write_table(settings::format(format)) $($await)* ?;
                self.config.format = format;
                self.set_frame_size(self.config.frame_size) $($await)*
            }

            /// Selects the image size: the sensor window, binning, scaling and the PLL that
            /// the vendor driver uses for it.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_frame_size(&mut self, size: FrameSize) -> Result<(), Error<B::Error>> {
                let win = size.window();
                let binning = size.binning();
                let (total, offset) = if binning {
                    ((win.total.0, (win.total.1 / 2).saturating_add(1)), (8, 2))
                } else {
                    (win.total, win.offset)
                };

                self.write_pair(window::ADDR_START, win.start) $($await)* ?;
                self.write_pair(window::ADDR_END, win.end) $($await)* ?;
                self.write_pair(window::OUTPUT_SIZE, size.dimensions()) $($await)* ?;
                self.write_pair(window::TOTAL_SIZE, total) $($await)* ?;
                self.write_pair(window::OFFSET, offset) $($await)* ?;
                self.modify::<IspControl01>(|r| r.with_scale(size.scaling())) $($await)* ?;
                self.config.frame_size = size;
                self.write_image_options() $($await)* ?;
                self.set_pll(Pll::for_mode(self.config.format, size, self.config.xclk_hz)) $($await)*
            }

            /// Mirrors and flips the image.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_orientation(&mut self, orientation: Orientation) -> Result<(), Error<B::Error>> {
                self.config.orientation = orientation;
                self.write_image_options() $($await)*
            }

            /// Sets the JPEG quantization scale, 0 to 63. Lower values give finer, larger
            /// images; 10 to 15 suits a slow link.
            ///
            /// # Errors
            ///
            /// Returns [`Error::InvalidConfig`] for a value above 63, and [`Error::Bus`] if
            /// the transfer fails.
            pub $($async)? fn set_jpeg_quality(&mut self, quality: u8) -> Result<(), Error<B::Error>> {
                if quality > 63 {
                    return Err(Error::InvalidConfig);
                }

                self.write(CompressionCtrl07::new().with_quantization_scale(quality)) $($await)* ?;
                self.config.jpeg_quality = quality;
                Ok(())
            }

            /// Replaces the image with eight color bars, or brings the image back.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_test_pattern(&mut self, enable: bool) -> Result<(), Error<B::Error>> {
                self.modify::<PreIspTest>(|r| r.with_enable(enable).with_rolling(enable)) $($await)*
            }

            /// Turns automatic exposure control on or off. Off keeps the last exposure.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_auto_exposure(&mut self, enable: bool) -> Result<(), Error<B::Error>> {
                self.modify::<AecPkManual>(|r| r.with_aec_manual(!enable)) $($await)*
            }

            /// Turns automatic gain control on or off. Off keeps the last gain.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_auto_gain(&mut self, enable: bool) -> Result<(), Error<B::Error>> {
                self.modify::<AecPkManual>(|r| r.with_agc_manual(!enable)) $($await)*
            }

            /// Turns automatic white balance on or off.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_auto_white_balance(&mut self, enable: bool) -> Result<(), Error<B::Error>> {
                self.modify::<IspControl01>(|r| r.with_awb(enable)) $($await)*
            }

            /// Programs the system PLL and the pixel clock divider.
            ///
            /// # Errors
            ///
            /// Returns [`Error::InvalidConfig`] if a field is wider than its register field,
            /// and [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_pll(&mut self, pll: Pll) -> Result<(), Error<B::Error>> {
                if pll.multiplier > 31 || pll.sys_divider > 15 || pll.pre_divider > 3
                    || pll.seld5 > 3 || pll.pclk_divider > 31
                {
                    return Err(Error::InvalidConfig);
                }

                self.write(PllCtrl0::new()) $($await)* ?;
                self.write(PllCtrl1::new().with_multiplier(pll.multiplier)) $($await)* ?;
                self.write(PllCtrl2::new().with_sys_divider(pll.sys_divider)) $($await)* ?;
                self.write(PllCtrl3::new().with_pre_divider(pll.pre_divider).with_seld5(pll.seld5)) $($await)* ?;
                self.write(PclkRatio::new().with_ratio(pll.pclk_divider)) $($await)* ?;
                self.write(VfifoCtrl0c::new().with_pclk_manual(true)) $($await)*
            }

            /// Reads a typed register.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if the transfer fails.
            pub $($async)? fn read<R: Register>(&mut self) -> Result<R, Error<B::Error>> {
                Ok(R::from(self.bus.read_register(R::ADDRESS) $($await)* ?))
            }

            /// Writes a typed register.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if the transfer fails.
            pub $($async)? fn write<R: WritableRegister>(&mut self, value: R) -> Result<(), Error<B::Error>> {
                Ok(self.bus.write_register(R::ADDRESS, value.into()) $($await)* ?)
            }

            /// Reads a typed register, changes it with `f`, and writes it back.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if a transfer fails.
            pub $($async)? fn modify<R: WritableRegister>(&mut self, f: impl FnOnce(R) -> R) -> Result<(), Error<B::Error>> {
                let value = self.read::<R>() $($await)* ?;
                self.write(f(value)) $($await)*
            }

            /// Reads any register by address, for the many registers without a type.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if the transfer fails.
            pub $($async)? fn read_register(&mut self, register: u16) -> Result<u8, Error<B::Error>> {
                Ok(self.bus.read_register(register) $($await)* ?)
            }

            /// Writes any register by address. Writing the registers of the configuration
            /// makes [`config`](Self::config) stale.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if the transfer fails.
            pub $($async)? fn write_register(&mut self, register: u16, value: u8) -> Result<(), Error<B::Error>> {
                Ok(self.bus.write_register(register, value) $($await)* ?)
            }

            /// Writes the registers that format, binning and orientation share.
            $($async)? fn write_image_options(&mut self) -> Result<(), Error<B::Error>> {
                let options = ImageOptions::plan(
                    self.config.format == PixelFormat::Jpeg,
                    self.config.frame_size.binning(),
                    self.config.orientation,
                );
                self.write(options.tc20) $($await)* ?;
                self.write(options.tc21) $($await)* ?;
                self.write_register(0x4514, options.r4514) $($await)* ?;
                self.write_register(0x4520, options.r4520) $($await)* ?;
                self.write(XIncrement(options.increment)) $($await)* ?;
                self.write(YIncrement(options.increment)) $($await)*
            }

            /// Writes an X and Y pair of 16-bit values, high bytes first, from `x_address`.
            $($async)? fn write_pair(&mut self, x_address: u16, (x, y): (u16, u16)) -> Result<(), Error<B::Error>> {
                self.write_wide(x_address, x) $($await)* ?;
                self.write_wide(window::y(x_address), y) $($await)*
            }

            /// Writes a 16-bit value to two consecutive registers, high byte first.
            $($async)? fn write_wide(&mut self, address: u16, value: u16) -> Result<(), Error<B::Error>> {
                let [high, low] = value.to_be_bytes();
                self.write_register(address, high) $($await)* ?;
                self.write_register(address.wrapping_add(1), low) $($await)*
            }

            /// Writes a table of address and value pairs, in order.
            $($async)? fn write_table(&mut self, table: &[(u16, u8)]) -> Result<(), Error<B::Error>> {
                for &(register, value) in table {
                    self.write_register(register, value) $($await)* ?;
                }

                Ok(())
            }
        }
    };
}

pub(crate) use define_driver;
