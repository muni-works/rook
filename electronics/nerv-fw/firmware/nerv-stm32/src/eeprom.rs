//! I2C1 driver for Microchip `24AA02E48T-I/OT` (`U27`, 7-bit address `0x50`).
//!
//! Verified pins from `nerv.loon` & `nerv-pro.loon`:
//! - `I2C1_SCL` = `PB8` (pin 95, 2.2 kΩ pull-up `R29`)
//! - `I2C1_SDA` = `PB9` (pin 96, 2.2 kΩ pull-up `R30`)
//! - Writable user area: `0x00..0x7F` (8-byte page write, 5 ms write cycle).
//! - Read-only EUI-48 board ID: `0xFA..0xFF`.

use embassy_stm32::i2c::{Error, I2c};
use embassy_stm32::mode::Blocking;
use embassy_time::Timer;
use nerv_core::{EepromStorage, EEPROM_IMAGE_BYTES};

const EEPROM_ADDR: u8 = 0x50;
const PAGE_SIZE: usize = 8;
const EUI48_OFFSET: u8 = 0xFA;

/// Read the 64-byte dual-slot [`EepromStorage`] image from `U27`.
/// On I2C NACK/bus error, returns all-`0xFF` bytes which [`EepromStorage::load`]
/// fail-safely treats as corrupt -> locks all ports & flags shoulder screws due!
pub fn load_storage(i2c: &mut I2c<'_, Blocking, embassy_stm32::i2c::Master>) -> EepromStorage {
    let mut raw = [0xFFu8; EEPROM_IMAGE_BYTES];
    if i2c.blocking_write_read(EEPROM_ADDR, &[0x00], &mut raw).is_err() {
        raw.fill(0xFF);
    }
    EepromStorage::from_raw(raw)
}

/// Write the 64-byte dual-slot [`EepromStorage`] image to `U27` in 8-byte pages.
pub async fn save_storage(
    i2c: &mut I2c<'_, Blocking, embassy_stm32::i2c::Master>,
    storage: &EepromStorage,
) -> Result<(), Error> {
    let raw = storage.as_raw();
    let mut offset = 0usize;
    while offset < EEPROM_IMAGE_BYTES {
        let mut page = [0u8; 1 + PAGE_SIZE];
        page[0] = offset as u8;
        page[1..].copy_from_slice(&raw[offset..offset + PAGE_SIZE]);
        i2c.blocking_write(EEPROM_ADDR, &page)?;
        // 24AA02E48 internal write cycle is <= 5 ms
        Timer::after_millis(6).await;
        offset += PAGE_SIZE;
    }
    Ok(())
}

/// Read the factory-programmed 6-byte EUI-48 board ID from `0xFA..0xFF`.
#[allow(dead_code)]
pub fn read_eui48(
    i2c: &mut I2c<'_, Blocking, embassy_stm32::i2c::Master>,
) -> Result<[u8; 6], Error> {
    let mut mac = [0u8; 6];
    i2c.blocking_write_read(EEPROM_ADDR, &[EUI48_OFFSET], &mut mac)?;
    Ok(mac)
}
