//! The driver body, shared by the blocking and the async driver.
//!
//! [`define_driver!`] expands once with plain functions and once with `async` functions, and
//! inserts `.await` after every bus access and delay.

/// Defines the driver struct and its methods.
///
/// `$i2c` and `$delay` are the bus and delay traits, `$doc` is the struct documentation,
/// `$($async)?` is empty or `async`, and `$($await)*` is empty or `.await`.
macro_rules! define_driver {
    (
        $i2c:path,
        $delay:path,
        $doc:literal,
        [$($async:tt)?],
        [$($await:tt)*]
    ) => {
        use $crate::config::{Config, FrameSize, Geometry, ImageOptions, Orientation, PixelFormat, Pll};
        use $crate::controls::{
            self, AeTargets, CorrectionBlocks, MAX_GAIN, SpecialEffect, WhiteBalancePreset,
        };
        use $crate::{Error, RESET_MS, SETTLE_MS, settings};
        use ov3660_registers::{
            AecCtrl00, AecPkManual, AwbCtrl83, AwbManual, ChipIdHigh, ChipIdLow, CompressionCtrl07,
            DEFAULT_DEVICE_ADDRESS, IspControl00, IspControl01, OV3660_CHIP_ID, PclkRatio, PllCtrl0,
            PllCtrl1, PllCtrl2, PllCtrl3, PreIspTest, Register, SdeCtrl8, SharpenDenoiseCtrl,
            SystemCtrl0, VfifoCtrl0c, WritableRegister, XIncrement, YIncrement, control, window,
        };

        #[doc = $doc]
        ///
        /// The driver remembers the format, frame size, orientation and `XCLK` of the last
        /// configuration, because several registers combine them.
        #[derive(Debug)]
        pub struct Ov3660<I> {
            /// The bus.
            i2c: I,
            /// The 7-bit device address.
            address: u8,
            /// The current configuration, as written to the sensor.
            config: Config,
        }

        impl<I: $i2c> Ov3660<I> {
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
                Self { i2c, address, config: Config::default() }
            }

            /// Returns the bus.
            #[must_use]
            pub fn release(self) -> I {
                self.i2c
            }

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
            pub $($async)? fn chip_id(&mut self) -> Result<u16, Error<I::Error>> {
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
            /// Returns [`Error::InvalidConfig`] for a JPEG quality above 63 and
            /// [`Error::UnexpectedDevice`] if the chip is not an OV3660, both before any write.
            /// Returns [`Error::Bus`] if a transfer fails.
            pub $($async)? fn init<D: $delay>(&mut self, config: &Config, delay: &mut D) -> Result<(), Error<I::Error>> {
                if config.jpeg_quality > 63 {
                    return Err(Error::InvalidConfig);
                }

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
            pub $($async)? fn reset<D: $delay>(&mut self, delay: &mut D) -> Result<(), Error<I::Error>> {
                self.write(SystemCtrl0::DEFAULT.with_software_reset(true)) $($await)* ?;
                delay.delay_ms(RESET_MS) $($await)*;
                self.write_table(settings::DEFAULTS) $($await)*
            }

            /// Selects the pixel format, and reprograms size and clocks to match it.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_pixel_format(&mut self, format: PixelFormat) -> Result<(), Error<I::Error>> {
                self.write_table(settings::format(format)) $($await)* ?;
                self.config.format = format;
                self.set_frame_size(self.config.frame_size) $($await)*
            }

            /// Selects the image size: the sensor window, binning, scaling and the PLL that
            /// the vendor driver uses for it. Raw data cannot be scaled: see
            /// [`PixelFormat::Raw`].
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_frame_size(&mut self, size: FrameSize) -> Result<(), Error<I::Error>> {
                let win = size.window();
                let geometry = Geometry::plan(self.config.format, size, self.config.orientation);

                self.write_pair(window::ADDR_START, win.start) $($await)* ?;
                self.write_pair(window::ADDR_END, win.end) $($await)* ?;
                self.write_pair(window::OUTPUT_SIZE, size.dimensions()) $($await)* ?;
                self.write_pair(window::TOTAL_SIZE, geometry.total) $($await)* ?;
                self.modify::<IspControl01>(|r| r.with_scale(geometry.scaling)) $($await)* ?;
                self.config.frame_size = size;
                self.write_image_options() $($await)* ?;
                self.set_pll(Pll::for_mode(self.config.format, size, self.config.xclk_hz)) $($await)*
            }

            /// Mirrors and flips the image.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_orientation(&mut self, orientation: Orientation) -> Result<(), Error<I::Error>> {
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
            pub $($async)? fn set_jpeg_quality(&mut self, quality: u8) -> Result<(), Error<I::Error>> {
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
            pub $($async)? fn set_test_pattern(&mut self, enable: bool) -> Result<(), Error<I::Error>> {
                self.modify::<PreIspTest>(|r| r.with_enable(enable).with_rolling(enable)) $($await)*
            }

            /// Turns automatic exposure control on or off. Off keeps the last exposure.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_auto_exposure(&mut self, enable: bool) -> Result<(), Error<I::Error>> {
                self.modify::<AecPkManual>(|r| r.with_aec_manual(!enable)) $($await)*
            }

            /// Turns automatic gain control on or off. Off keeps the last gain.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_auto_gain(&mut self, enable: bool) -> Result<(), Error<I::Error>> {
                self.modify::<AecPkManual>(|r| r.with_agc_manual(!enable)) $($await)*
            }

            /// Turns automatic white balance on or off.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_auto_white_balance(&mut self, enable: bool) -> Result<(), Error<I::Error>> {
                self.modify::<IspControl01>(|r| r.with_awb(enable)) $($await)*
            }

            /// Sets the target of the automatic exposure, from -5 (dark) to 5 (bright). The
            /// vendor defaults are darker than level 0.
            ///
            /// # Errors
            ///
            /// Returns [`Error::InvalidConfig`] for a level out of range, before any write,
            /// and [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_ae_level(&mut self, level: i8) -> Result<(), Error<I::Error>> {
                let targets = AeTargets::for_level(level).ok_or(Error::InvalidConfig)?;
                self.write_register(control::AE_STABLE_HIGH, targets.stable_high) $($await)* ?;
                self.write_register(control::AE_STABLE_LOW, targets.stable_low) $($await)* ?;
                self.write_register(control::AE_UNSTABLE_HIGH, targets.stable_high) $($await)* ?;
                self.write_register(control::AE_UNSTABLE_LOW, targets.stable_low) $($await)* ?;
                self.write_register(control::AE_FAST_HIGH, targets.fast_high) $($await)* ?;
                self.write_register(control::AE_FAST_LOW, targets.fast_low) $($await)*
            }

            /// Sets the exposure in lines. It applies only while automatic exposure is off:
            /// see [`set_auto_exposure`](Self::set_auto_exposure).
            ///
            /// # Errors
            ///
            /// Returns [`Error::InvalidConfig`] if `lines` is more than the frame length in
            /// `Y_TOTAL_SIZE`, which the driver reads first. Returns [`Error::Bus`] if a
            /// transfer fails.
            pub $($async)? fn set_manual_exposure(&mut self, lines: u16) -> Result<(), Error<I::Error>> {
                let frame_length = self.read_wide(window::y(window::TOTAL_SIZE)) $($await)* ?;
                if lines > frame_length {
                    return Err(Error::InvalidConfig);
                }

                let [high, middle, low] = controls::exposure_bytes(lines);
                self.write_register(control::EXPOSURE, high) $($await)* ?;
                self.write_register(control::EXPOSURE.wrapping_add(1), middle) $($await)* ?;
                self.write_register(control::EXPOSURE.wrapping_add(2), low) $($await)*
            }

            /// Sets the gain in 1/16 steps, up to [`MAX_GAIN`]: 16 is one time. It applies
            /// only while automatic gain is off: see [`set_auto_gain`](Self::set_auto_gain).
            ///
            /// # Errors
            ///
            /// Returns [`Error::InvalidConfig`] above [`MAX_GAIN`], before any write, and
            /// [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_manual_gain(&mut self, sixteenths: u16) -> Result<(), Error<I::Error>> {
                if sixteenths > MAX_GAIN {
                    return Err(Error::InvalidConfig);
                }

                self.write_wide(control::GAIN, sixteenths) $($await)*
            }

            /// Sets the largest gain of the automatic gain control in 1/16 steps, up to
            /// [`MAX_GAIN`]. The vendor defaults set 248, 15.5 times.
            ///
            /// # Errors
            ///
            /// Returns [`Error::InvalidConfig`] above [`MAX_GAIN`], before any write, and
            /// [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_gain_ceiling(&mut self, sixteenths: u16) -> Result<(), Error<I::Error>> {
                if sixteenths > MAX_GAIN {
                    return Err(Error::InvalidConfig);
                }

                self.write_wide(control::GAIN_CEILING, sixteenths) $($await)*
            }

            /// Turns night mode on or off: the exposure can grow past one frame, which lowers
            /// the frame rate in dark scenes.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_night_mode(&mut self, enable: bool) -> Result<(), Error<I::Error>> {
                self.modify::<AecCtrl00>(|r| r.with_night_mode(enable)) $($await)*
            }

            /// Selects fixed white balance gains, or the automatic gains again.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_white_balance_preset(&mut self, preset: WhiteBalancePreset) -> Result<(), Error<I::Error>> {
                let gains = preset.gains();
                self.write(AwbManual::new().with_manual_gains(gains.is_some())) $($await)* ?;
                if let Some([red, green, blue]) = gains {
                    self.write_wide(control::AWB_GAIN_RED, red) $($await)* ?;
                    self.write_wide(control::AWB_GAIN_GREEN, green) $($await)* ?;
                    self.write_wide(control::AWB_GAIN_BLUE, blue) $($await)* ?;
                }

                Ok(())
            }

            /// Selects the advanced white balance algorithm, the vendor default, or the simple
            /// one.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_advanced_awb(&mut self, enable: bool) -> Result<(), Error<I::Error>> {
                self.modify::<AwbCtrl83>(|r| r.with_simple(!enable)) $($await)*
            }

            /// Turns the correction blocks of the image signal processor on or off.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_correction_blocks(&mut self, blocks: CorrectionBlocks) -> Result<(), Error<I::Error>> {
                self.modify::<IspControl00>(|r| {
                    r.with_lenc(blocks.lens_correction)
                        .with_raw_gamma(blocks.raw_gamma)
                        .with_bpc(blocks.black_pixels)
                        .with_wpc(blocks.white_pixels)
                }) $($await)*
            }

            /// Sets the brightness, from -3 to 3. Level 0 is the vendor default.
            ///
            /// # Errors
            ///
            /// Returns [`Error::InvalidConfig`] for a level out of range, before any write,
            /// and [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_brightness(&mut self, level: i8) -> Result<(), Error<I::Error>> {
                let (offset, negative) = controls::brightness(level).ok_or(Error::InvalidConfig)?;
                self.write_register(control::BRIGHTNESS, offset) $($await)* ?;
                self.modify::<SdeCtrl8>(|r| r.with_brightness_negative(negative)) $($await)*
            }

            /// Sets the contrast, from -3 to 3.
            ///
            /// # Errors
            ///
            /// Returns [`Error::InvalidConfig`] for a level out of range, before any write,
            /// and [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_contrast(&mut self, level: i8) -> Result<(), Error<I::Error>> {
                let gain = controls::contrast(level).ok_or(Error::InvalidConfig)?;
                self.write_register(control::CONTRAST, gain) $($await)*
            }

            /// Sets the color saturation, from -4 to 4. Level 0 is the vendor default.
            ///
            /// # Errors
            ///
            /// Returns [`Error::InvalidConfig`] for a level out of range, before any write,
            /// and [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_saturation(&mut self, level: i8) -> Result<(), Error<I::Error>> {
                let matrix = controls::saturation(level).ok_or(Error::InvalidConfig)?;
                let mut address = control::COLOR_MATRIX;
                for &value in matrix {
                    self.write_register(address, value) $($await)* ?;
                    address = address.wrapping_add(1);
                }

                Ok(())
            }

            /// Sets a manual sharpening level, from -3 to 3. This turns automatic sharpening
            /// off.
            ///
            /// # Errors
            ///
            /// Returns [`Error::InvalidConfig`] for a level out of range, before any write,
            /// and [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_sharpness(&mut self, level: i8) -> Result<(), Error<I::Error>> {
                let offset = controls::sharpness(level).ok_or(Error::InvalidConfig)?;
                self.modify::<SharpenDenoiseCtrl>(|r| r.with_sharpen_auto(false)) $($await)* ?;
                self.write_table(&[
                    (control::SHARPEN, 0x10),
                    (control::SHARPEN.wrapping_add(1), 0x10),
                    (control::SHARPEN.wrapping_add(2), offset.saturating_add(1)),
                    (control::SHARPEN.wrapping_add(3), offset),
                    (control::SHARPEN.wrapping_add(9), 0x10),
                    (control::SHARPEN.wrapping_add(10), 0x10),
                    (control::SHARPEN.wrapping_add(11), 0x04),
                    (control::SHARPEN.wrapping_add(12), 0x06),
                ]) $($await)*
            }

            /// Sets the denoise level, from 0 to 8. Levels 1 to 8 select a manual level.
            /// Level 0 clears the manual denoise bit, as the vendor driver does.
            ///
            /// # Errors
            ///
            /// Returns [`Error::InvalidConfig`] above 8, before any write, and
            /// [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_denoise(&mut self, level: u8) -> Result<(), Error<I::Error>> {
                if level > controls::MAX_DENOISE {
                    return Err(Error::InvalidConfig);
                }

                let value = controls::denoise(level);
                self.modify::<SharpenDenoiseCtrl>(|r| r.with_denoise_manual(value.is_some())) $($await)* ?;
                if let Some(value) = value {
                    self.write_register(control::DENOISE, value) $($await)* ?;
                }

                Ok(())
            }

            /// Selects a special digital effect.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_special_effect(&mut self, effect: SpecialEffect) -> Result<(), Error<I::Error>> {
                let [sde0, sde3, sde4, isp3] = effect.registers();
                self.write_table(&[
                    (control::SDE_CTRL0, sde0),
                    (control::SDE_CTRL3, sde3),
                    (control::SDE_CTRL4, sde4),
                    (control::ISP_CONTROL_03, isp3),
                ]) $($await)*
            }

            /// Programs the system PLL and the pixel clock divider.
            ///
            /// # Errors
            ///
            /// Returns [`Error::InvalidConfig`] if a field is wider than its register field or
            /// the pixel clock divider is 0, and [`Error::Bus`] if a transfer fails.
            pub $($async)? fn set_pll(&mut self, pll: Pll) -> Result<(), Error<I::Error>> {
                if !pll.fits_registers() {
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
            pub $($async)? fn read<R: Register>(&mut self) -> Result<R, Error<I::Error>> {
                Ok(R::from(self.read_register(R::ADDRESS) $($await)* ?))
            }

            /// Writes a typed register.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if the transfer fails.
            pub $($async)? fn write<R: WritableRegister>(&mut self, value: R) -> Result<(), Error<I::Error>> {
                self.write_register(R::ADDRESS, value.into()) $($await)*
            }

            /// Reads a typed register, changes it with `f`, and writes it back.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if a transfer fails.
            pub $($async)? fn modify<R: WritableRegister>(&mut self, f: impl FnOnce(R) -> R) -> Result<(), Error<I::Error>> {
                let value = self.read::<R>() $($await)* ?;
                self.write(f(value)) $($await)*
            }

            /// Reads any register by address, for the many registers without a type.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if the transfer fails.
            pub $($async)? fn read_register(&mut self, register: u16) -> Result<u8, Error<I::Error>> {
                let mut value = [0];
                // SCCB has no repeated start: write the address, stop, then read.
                self.i2c.write(self.address, &register.to_be_bytes()) $($await)* ?;
                self.i2c.read(self.address, &mut value) $($await)* ?;
                let [byte] = value;
                Ok(byte)
            }

            /// Writes any register by address. Writing the registers of the configuration
            /// makes [`config`](Self::config) stale.
            ///
            /// # Errors
            ///
            /// Returns [`Error::Bus`] if the transfer fails.
            pub $($async)? fn write_register(&mut self, register: u16, value: u8) -> Result<(), Error<I::Error>> {
                let [high, low] = register.to_be_bytes();
                Ok(self.i2c.write(self.address, &[high, low, value]) $($await)* ?)
            }

            /// Writes the registers that format, size and orientation share: binning,
            /// subsampling, flip, mirror and the ISP offset.
            $($async)? fn write_image_options(&mut self) -> Result<(), Error<I::Error>> {
                let geometry = Geometry::plan(self.config.format, self.config.frame_size, self.config.orientation);
                let options = ImageOptions::plan(
                    self.config.format == PixelFormat::Jpeg,
                    geometry.subsampling,
                    self.config.orientation,
                );
                self.write_pair(window::OFFSET, geometry.offset) $($await)* ?;
                self.write(options.tc20) $($await)* ?;
                self.write(options.tc21) $($await)* ?;
                self.write_register(0x4514, options.r4514) $($await)* ?;
                self.write_register(0x4520, options.r4520) $($await)* ?;
                self.write(XIncrement(options.increment)) $($await)* ?;
                self.write(YIncrement(options.increment)) $($await)*
            }

            /// Writes an X and Y pair of 16-bit values, high bytes first, from `x_address`.
            $($async)? fn write_pair(&mut self, x_address: u16, (x, y): (u16, u16)) -> Result<(), Error<I::Error>> {
                self.write_wide(x_address, x) $($await)* ?;
                self.write_wide(window::y(x_address), y) $($await)*
            }

            /// Reads a 16-bit value from two consecutive registers, high byte first.
            $($async)? fn read_wide(&mut self, address: u16) -> Result<u16, Error<I::Error>> {
                let high = self.read_register(address) $($await)* ?;
                let low = self.read_register(address.wrapping_add(1)) $($await)* ?;
                Ok(u16::from_be_bytes([high, low]))
            }

            /// Writes a 16-bit value to two consecutive registers, high byte first.
            $($async)? fn write_wide(&mut self, address: u16, value: u16) -> Result<(), Error<I::Error>> {
                let [high, low] = value.to_be_bytes();
                self.write_register(address, high) $($await)* ?;
                self.write_register(address.wrapping_add(1), low) $($await)*
            }

            /// Writes a table of address and value pairs, in order.
            $($async)? fn write_table(&mut self, table: &[(u16, u8)]) -> Result<(), Error<I::Error>> {
                for &(register, value) in table {
                    self.write_register(register, value) $($await)* ?;
                }

                Ok(())
            }
        }
    };
}

pub(crate) use define_driver;
