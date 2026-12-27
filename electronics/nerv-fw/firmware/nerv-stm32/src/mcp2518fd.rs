//! `#![no_std]` SPI driver for Microchip `MCP2518FD` (`U18` Port 4 on `nerv` & `nerv-pro`,
//! plus `U43` Port 5 on `nerv-pro`).
//!
//! Hardware facts verified from `nerv.loon` & `nerv-pro.loon`:
//! - 40 MHz crystal (`Y4` on `U18`, `Y5` on `U43`).
//! - Classic CAN 2.0B at 1 Mbit/s, 29-bit extended IDs.
//! - `INT` pin configured **open-drain** (`IOCON.INTOD = 1`) because `U18` and `U43` share
//!   wired-OR `CANX_INT` (`PD2`, 10 kΩ pull-up `R32`).
//! - `GPIO0` and `GPIO1` configured as **push-pull outputs initialized LOW** (`STATUS.md` &
//!   `nerv-pro/README.md`): on `nerv-pro`, `U43` pin 9 (`GPIO0`) drives `FAN_ON` -> `Q46`
//!   (`DMN10H220L-7`) -> `J8` switched 48 V thigh fans!

use embedded_hal::digital::OutputPin;
use embedded_hal::spi::SpiBus;
use nerv_proto::CanFrame;

// MCP2518FD SPI 4-bit instruction opcodes (top 4 bits of 16-bit command word)
const CMD_RESET: u16 = 0x0000;
const CMD_READ: u16 = 0x3000;
const CMD_WRITE: u16 = 0x2000;

// Key MCP2518FD SFR & CiCON registers (DS20006027)
const REG_OSC: u16 = 0x0E00;
const REG_IOCON: u16 = 0x0E04;
const REG_C1CON: u16 = 0x0000;
const REG_C1NBTCFG: u16 = 0x0004;
const REG_C1TXQCON: u16 = 0x0050;
const REG_C1TXQSTA: u16 = 0x0054;
const REG_C1TXQUA: u16 = 0x0058;
const REG_C1FIFOCON1: u16 = 0x005C;
const REG_C1FIFOSTA1: u16 = 0x0060;
const REG_C1FIFOUA1: u16 = 0x0064;
const REG_C1FLTCON0: u16 = 0x01D0;
const REG_C1FLTOBJ0: u16 = 0x01F0;
const REG_C1MASK0: u16 = 0x01F4;
const RAM_BASE: u16 = 0x0400;

// IOCON bit positions
const IOCON_TRIS0: u32 = 1 << 0; // 0 = output, 1 = input (reset default = 1!)
const IOCON_TRIS1: u32 = 1 << 1; // 0 = output, 1 = input
const IOCON_LAT0: u32 = 1 << 8; // GPIO0 output latch (`FAN_ON` on `U43`!)
const IOCON_LAT1: u32 = 1 << 9; // GPIO1 output latch
const IOCON_PM0: u32 = 1 << 24; // 1 = GPIO0 mode (not INT0)
const IOCON_PM1: u32 = 1 << 25; // 1 = GPIO1 mode (not INT1)
const IOCON_INTOD: u32 = 1 << 30; // 1 = open-drain INT pin (wired-OR on CANX_INT!)

// Operating modes (`C1CON.REQOP` bits 26..24)
const OPMODE_NORMAL_CAN20: u32 = 0x06;
const OPMODE_CONFIG: u32 = 0x04;

/// Stateful SPI controller handle for one `MCP2518FD` chip (`U18` or `U43`).
pub struct Mcp2518fd<CS> {
    cs: CS,
    iocon_shadow: u32,
}

impl<CS: OutputPin> Mcp2518fd<CS> {
    pub fn new(cs: CS) -> Self {
        Self {
            cs,
            // Open-drain INT, GPIO0/GPIO1 as outputs, LAT0=0 (fans OFF!), LAT1=0
            iocon_shadow: IOCON_PM0 | IOCON_PM1 | IOCON_INTOD,
        }
    }

    /// Reset and configure the `MCP2518FD` for 1 Mbit/s Classic CAN 2.0B (40 MHz crystal),
    /// open-drain `INT`, and `GPIO0`/`GPIO1` as push-pull outputs driven LOW.
    pub fn init<SPI: SpiBus<u8>>(&mut self, spi: &mut SPI) -> Result<(), ()> {
        // 1. Software reset into Configuration mode
        self.send_reset(spi)?;

        // 2. Oscillator: 40 MHz direct (no PLL, no divider, wake from sleep)
        self.write_reg32(spi, REG_OSC, 0x0000_0000)?;

        // 3. Configure IOCON: open-drain INT, GPIO0/GPIO1 outputs LOW (TRIS0=0, TRIS1=0, LAT0=0)
        self.iocon_shadow = (IOCON_PM0 | IOCON_PM1 | IOCON_INTOD)
            & !(IOCON_TRIS0 | IOCON_TRIS1 | IOCON_LAT0 | IOCON_LAT1);
        self.write_reg32(spi, REG_IOCON, self.iocon_shadow)?;

        // 4. Nominal bit timing: 40 MHz -> 1 Mbit/s (40 TQ/bit, 80% sample point)
        //    BRP = 0 (div 1), TSEG1 = 30 (31 TQ), TSEG2 = 7 (8 TQ), SJW = 7 (8 TQ) -> 1 + 31 + 8 = 40 TQ
        let nbtcfg: u32 = (30u32 << 16) | (7u32 << 8) | 7u32;
        self.write_reg32(spi, REG_C1NBTCFG, nbtcfg)?;

        // 5. Configure TXQ: 8 messages, 8-byte payload (PLSIZE=0), enable TXQ
        //    FSIZE=7 (8 slots) at bits 28..24, TXAT=3 (unlimited retransmit) at bits 22..21
        let txqcon: u32 = (7u32 << 24) | (3u32 << 21);
        self.write_reg32(spi, REG_C1TXQCON, txqcon)?;

        // 6. Configure FIFO1 as RX FIFO: 16 messages, 8-byte payload, RXNIE interrupt
        let fifocon1: u32 = (15u32 << 24) | (1u32 << 0);
        self.write_reg32(spi, REG_C1FIFOCON1, fifocon1)?;

        // 7. Filter 0 -> FIFO1, accept all 29-bit extended IDs (EXIDE=1, mask=0)
        self.write_reg32(spi, REG_C1FLTOBJ0, 1u32 << 30)?;
        self.write_reg32(spi, REG_C1MASK0, 1u32 << 30)?; // Match EXIDE=1, ignore all 29 ID bits
        self.write_reg32(spi, REG_C1FLTCON0, (1u32 << 7) | 1u32)?; // FLTEN0=1, FBP0=1 (FIFO1)

        // 8. Enter Normal Classic CAN 2.0 mode (REQOP = 0x06, TXQEN = 1 bit 20)
        let c1con: u32 = (OPMODE_NORMAL_CAN20 << 24) | (1u32 << 20);
        self.write_reg32(spi, REG_C1CON, c1con)?;
        Ok(())
    }

    /// Drive `GPIO0` (pin 9 = `FAN_ON` on `nerv-pro` `U43`).
    /// Safe no-op if the desired level already matches the shadow register.
    #[allow(dead_code)]
    pub fn set_gpio0<SPI: SpiBus<u8>>(&mut self, spi: &mut SPI, high: bool) -> Result<(), ()> {
        let next = if high {
            self.iocon_shadow | IOCON_LAT0
        } else {
            self.iocon_shadow & !IOCON_LAT0
        };
        if next != self.iocon_shadow {
            self.iocon_shadow = next;
            self.write_reg32(spi, REG_IOCON, self.iocon_shadow)?;
        }
        Ok(())
    }

    /// Queue one Classic CAN 2.0B 29-bit extended-ID frame into TXQ.
    pub fn transmit<SPI: SpiBus<u8>>(&mut self, spi: &mut SPI, frame: &CanFrame) -> Result<bool, ()> {
        let sta = self.read_reg32(spi, REG_C1TXQSTA)?;
        if (sta & 1) == 0 {
            // TFNRFNIF == 0 -> TXQ full
            return Ok(false);
        }
        let ua = (self.read_reg32(spi, REG_C1TXQUA)? & 0x0FFF) as u16;
        let addr = RAM_BASE.wrapping_add(ua);

        // MCP2518FD TX message object (16 bytes for 8-byte payload):
        // Word 0: SID[10:0] = id[28:18], EID[17:0] = id[17:0] at bits 28..11
        let sid = (frame.id >> 18) & 0x7FF;
        let eid = frame.id & 0x3FFFF;
        let w0: u32 = sid | (eid << 11);
        // Word 1: DLC = frame.len (bits 3..0), IDE = 1 (bit 4), FDF = 0 (Classic CAN)
        let w1: u32 = ((frame.len & 0x0F) as u32) | (1u32 << 4);

        let mut obj = [0u8; 16];
        obj[0..4].copy_from_slice(&w0.to_le_bytes());
        obj[4..8].copy_from_slice(&w1.to_le_bytes());
        obj[8..16].copy_from_slice(&frame.data);

        self.write_bytes(spi, addr, &obj)?;
        // Set UINC (bit 8) and TXREQ (bit 9) in C1TXQCON
        let con = self.read_reg32(spi, REG_C1TXQCON)?;
        self.write_reg32(spi, REG_C1TXQCON, con | (1u32 << 8) | (1u32 << 9))?;
        Ok(true)
    }

    /// Pop one received Classic CAN 2.0B frame from RX FIFO1, if available.
    pub fn receive<SPI: SpiBus<u8>>(&mut self, spi: &mut SPI) -> Result<Option<CanFrame>, ()> {
        let sta = self.read_reg32(spi, REG_C1FIFOSTA1)?;
        if (sta & 1) == 0 {
            // TFNRFNIF == 0 -> RX FIFO1 empty
            return Ok(None);
        }
        let ua = (self.read_reg32(spi, REG_C1FIFOUA1)? & 0x0FFF) as u16;
        let addr = RAM_BASE.wrapping_add(ua);

        let mut obj = [0u8; 16];
        self.read_bytes(spi, addr, &mut obj)?;

        // Advance RX FIFO1 tail (UINC bit 8)
        let con = self.read_reg32(spi, REG_C1FIFOCON1)?;
        self.write_reg32(spi, REG_C1FIFOCON1, con | (1u32 << 8))?;

        let w0 = u32::from_le_bytes([obj[0], obj[1], obj[2], obj[3]]);
        let w1 = u32::from_le_bytes([obj[4], obj[5], obj[6], obj[7]]);
        let sid = w0 & 0x7FF;
        let eid = (w0 >> 11) & 0x3FFFF;
        let id = (sid << 18) | eid;
        let len = (w1 & 0x0F).min(8) as u8;
        let mut data = [0u8; 8];
        data.copy_from_slice(&obj[8..16]);

        Ok(Some(CanFrame { id, len, data }))
    }

    /// Put chip back into Configuration mode (unused helper kept for diagnostics).
    #[allow(dead_code)]
    pub fn enter_config_mode<SPI: SpiBus<u8>>(&mut self, spi: &mut SPI) -> Result<(), ()> {
        self.write_reg32(spi, REG_C1CON, OPMODE_CONFIG << 24)
    }

    fn send_reset<SPI: SpiBus<u8>>(&mut self, spi: &mut SPI) -> Result<(), ()> {
        let cmd = CMD_RESET.to_be_bytes();
        self.cs.set_low().map_err(|_| ())?;
        let r = spi.write(&cmd);
        let _ = self.cs.set_high();
        r.map_err(|_| ())
    }

    fn read_reg32<SPI: SpiBus<u8>>(&mut self, spi: &mut SPI, addr: u16) -> Result<u32, ()> {
        let mut buf = [0u8; 4];
        self.read_bytes(spi, addr, &mut buf)?;
        Ok(u32::from_le_bytes(buf))
    }

    fn write_reg32<SPI: SpiBus<u8>>(&mut self, spi: &mut SPI, addr: u16, val: u32) -> Result<(), ()> {
        self.write_bytes(spi, addr, &val.to_le_bytes())
    }

    fn read_bytes<SPI: SpiBus<u8>>(&mut self, spi: &mut SPI, addr: u16, dst: &mut [u8]) -> Result<(), ()> {
        let hdr = (CMD_READ | (addr & 0x0FFF)).to_be_bytes();
        self.cs.set_low().map_err(|_| ())?;
        let r = spi.write(&hdr).and_then(|_| spi.read(dst));
        let _ = self.cs.set_high();
        r.map_err(|_| ())
    }

    fn write_bytes<SPI: SpiBus<u8>>(&mut self, spi: &mut SPI, addr: u16, src: &[u8]) -> Result<(), ()> {
        let hdr = (CMD_WRITE | (addr & 0x0FFF)).to_be_bytes();
        self.cs.set_low().map_err(|_| ())?;
        let r = spi.write(&hdr).and_then(|_| spi.write(src));
        let _ = self.cs.set_high();
        r.map_err(|_| ())
    }
}
