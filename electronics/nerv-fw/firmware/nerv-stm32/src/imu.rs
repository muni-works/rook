//! SPI1 driver for ST `ISM330DHCX` (`U26`) 6-axis IMU + board temperature sensor.
//!
//! Verified pins from `nerv.loon` & `nerv-pro.loon`:
//! - `SPI1`: `PA5` (`SCK`), `PA6` (`MISO`), `PD7` (`MOSI`), `PD5` (`IMU_CS`), `PD4` (`IMU_INT`).
//! - Board temperature reading is combined as `max(imu_temp, mcu_die_temp)` per `STATUS.md`.

use embedded_hal::digital::OutputPin;
use embedded_hal::spi::SpiBus;

const REG_WHO_AM_I: u8 = 0x0F;
const WHO_AM_I_EXPECTED: u8 = 0x6B;
const REG_CTRL1_XL: u8 = 0x10;
const REG_CTRL2_G: u8 = 0x11;
const REG_CTRL3_C: u8 = 0x12;
const REG_OUT_TEMP_L: u8 = 0x20; // 14 contiguous bytes: TEMP(2) + G(6) + XL(6)

const READ_BIT: u8 = 0x80;

// Sensitivities: ±2000 dps -> 70 mdps/LSB; ±16 g -> 0.488 mg/LSB
const GYRO_RAD_S_PER_LSB: f32 = 0.070 * core::f32::consts::PI / 180.0;
const ACCEL_M_S2_PER_LSB: f32 = 0.000_488 * 9.80665;

/// Sample read from `U26` (`ISM330DHCX`).
#[derive(Clone, Copy, Debug, Default)]
pub struct ImuSample {
    pub temp_c: f32,
    pub gyro_rad_s: [f32; 3],
    pub accel_m_s2: [f32; 3],
}

pub struct Ism330dhcx<CS> {
    cs: CS,
    temp_offset_c: f32,
}

impl<CS: OutputPin> Ism330dhcx<CS> {
    pub fn new(cs: CS) -> Self {
        Self {
            cs,
            temp_offset_c: 0.0,
        }
    }

    /// Verify `WHO_AM_I == 0x6B` and configure 416 Hz gyro (±2000 dps) & accel (±16 g) with BDU + IF_INC.
    pub fn init<SPI: SpiBus<u8>>(&mut self, spi: &mut SPI) -> Result<bool, ()> {
        let who = self.read_reg(spi, REG_WHO_AM_I)?;
        if who != WHO_AM_I_EXPECTED {
            return Ok(false);
        }
        // CTRL3_C: BDU = 1 (bit 6), IF_INC = 1 (bit 2)
        self.write_reg(spi, REG_CTRL3_C, 0x44)?;
        // CTRL1_XL: ODR = 416 Hz (0b0110 << 4), FS = ±16g (0b01 << 2)
        self.write_reg(spi, REG_CTRL1_XL, 0x64)?;
        // CTRL2_G: ODR = 416 Hz (0b0110 << 4), FS = ±2000 dps (0b11 << 2)
        self.write_reg(spi, REG_CTRL2_G, 0x6C)?;
        Ok(true)
    }

    /// Burst-read temperature, 3-axis gyro, and 3-axis accel in one SPI transaction.
    pub fn read_sample<SPI: SpiBus<u8>>(&mut self, spi: &mut SPI) -> Result<ImuSample, ()> {
        let mut raw = [0u8; 14];
        self.cs.set_low().map_err(|_| ())?;
        let r = spi
            .write(&[REG_OUT_TEMP_L | READ_BIT])
            .and_then(|_| spi.read(&mut raw));
        let _ = self.cs.set_high();
        r.map_err(|_| ())?;

        let t_raw = i16::from_le_bytes([raw[0], raw[1]]);
        let gx = i16::from_le_bytes([raw[2], raw[3]]);
        let gy = i16::from_le_bytes([raw[4], raw[5]]);
        let gz = i16::from_le_bytes([raw[6], raw[7]]);
        let ax = i16::from_le_bytes([raw[8], raw[9]]);
        let ay = i16::from_le_bytes([raw[10], raw[11]]);
        let az = i16::from_le_bytes([raw[12], raw[13]]);

        Ok(ImuSample {
            temp_c: 25.0 + (t_raw as f32 / 256.0) + self.temp_offset_c,
            gyro_rad_s: [
                gx as f32 * GYRO_RAD_S_PER_LSB,
                gy as f32 * GYRO_RAD_S_PER_LSB,
                gz as f32 * GYRO_RAD_S_PER_LSB,
            ],
            accel_m_s2: [
                ax as f32 * ACCEL_M_S2_PER_LSB,
                ay as f32 * ACCEL_M_S2_PER_LSB,
                az as f32 * ACCEL_M_S2_PER_LSB,
            ],
        })
    }

    fn read_reg<SPI: SpiBus<u8>>(&mut self, spi: &mut SPI, reg: u8) -> Result<u8, ()> {
        let mut val = [0u8; 1];
        self.cs.set_low().map_err(|_| ())?;
        let r = spi.write(&[reg | READ_BIT]).and_then(|_| spi.read(&mut val));
        let _ = self.cs.set_high();
        r.map_err(|_| ())?;
        Ok(val[0])
    }

    fn write_reg<SPI: SpiBus<u8>>(&mut self, spi: &mut SPI, reg: u8, val: u8) -> Result<(), ()> {
        self.cs.set_low().map_err(|_| ())?;
        let r = spi.write(&[reg & !READ_BIT, val]);
        let _ = self.cs.set_high();
        r.map_err(|_| ())
    }
}
