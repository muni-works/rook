//! STM32H723 Independent Watchdog (`IWDG1`, 2.00 ms nominal / 2.18 ms worst-case)
//! and direct-register emergency `BUS_CUT` panic/fault handler.
//!
//! Matches `electronics/nerv/STATUS.md`:
//! - Clock: internal 32 kHz LSI (29.4–33.6 kHz tolerance, DS13313 table 38).
//! - Prescaler `/4`, reload `16` -> `16 * 4 / 32000 = 2.00 ms` (max 2.18 ms, min 1.90 ms).
//! - Started BEFORE the main breaker closes; once started cannot be stopped by firmware.
//! - On any panic or HardFault: immediately assert `BUS_CUT` (`PE8` HIGH) and de-assert
//!   `HS_INPM` (`PC13` LOW) + all `Px_ENM` LOW (`PE2`, `PE3`, `PE6`, `PC0`, `PA4`) via raw
//!   GPIO BSRR writes, then wait for IWDG reset!

use core::panic::PanicInfo;
use embassy_stm32::pac;

const IWDG_KEY_RELOAD: u16 = 0xAAAA;
const IWDG_KEY_ENABLE: u16 = 0xCCCC;
const IWDG_KEY_WRITE_ACCESS: u16 = 0x5555;

/// Start STM32H7 `IWDG1` with a 2.00 ms nominal (2.18 ms max) timeout.
///
/// **Call BEFORE closing the main breaker (`HS_INPM`).**
/// Must be petted at least every 0.5 ms (2 kHz) by the high-priority supervisor.
pub fn start_iwdg_2ms() {
    let iwdg = pac::IWDG1;
    iwdg.kr().write(|w| w.set_key(pac::iwdg::vals::Key::from_bits(IWDG_KEY_ENABLE)));
    iwdg.kr().write(|w| w.set_key(pac::iwdg::vals::Key::from_bits(IWDG_KEY_WRITE_ACCESS)));
    // Prescaler /4 (PR = 0)
    iwdg.pr().write(|w| w.set_pr(pac::iwdg::vals::Pr::DIVIDE_BY4));
    // Reload = 16 -> 16 * (4 / 32000 Hz) = 2.00 ms nominal (2.18 ms worst-case LSI)
    iwdg.rlr().write(|w| w.set_rl(16));
    while iwdg.sr().read().pvu() || iwdg.sr().read().rvu() {}
    iwdg.kr().write(|w| w.set_key(pac::iwdg::vals::Key::from_bits(IWDG_KEY_RELOAD)));
}

/// Pet `IWDG1` after completing the 0.5 ms safety verification step.
#[inline]
pub fn pet_iwdg() {
    pac::IWDG1
        .kr()
        .write(|w| w.set_key(pac::iwdg::vals::Key::from_bits(IWDG_KEY_RELOAD)));
}

/// Direct PAC register emergency power cut (`STATUS.md`: "Crash, clock failure -> BUS_CUT as first instruction").
///
/// Drives:
/// - `PE8` (`BUS_CUT`) HIGH
/// - `PC13` (`HS_INPM`) LOW
/// - `PD6` (`HS_PCH`) LOW
/// - `PE5` (`PP_GO`), `PB2` (`PP_CLK`) LOW
/// - `PE2` (`P1_ENM`), `PE6` (`P2_ENM`), `PC0` (`P3_ENM`), `PA4` (`P4_ENM`), `PE3` (`P5_ENM`) LOW
#[inline]
pub fn emergency_hardware_bus_cut() {
    // Set PE8 HIGH (BUS_CUT), reset PE2 (P1_ENM), PE3 (P5_ENM), PE5 (PP_GO), PE6 (P2_ENM)
    pac::GPIOE.bsrr().write(|w| {
        w.set_bs(8, true);
        w.set_br(2, true);
        w.set_br(3, true);
        w.set_br(5, true);
        w.set_br(6, true);
    });
    // Reset PC13 (HS_INPM) and PC0 (P3_ENM)
    pac::GPIOC.bsrr().write(|w| {
        w.set_br(13, true);
        w.set_br(0, true);
    });
    // Reset PA4 (P4_ENM)
    pac::GPIOA.bsrr().write(|w| {
        w.set_br(4, true);
    });
    // Reset PD6 (HS_PCH)
    pac::GPIOD.bsrr().write(|w| {
        w.set_br(6, true);
    });
    // Reset PB2 (PP_CLK)
    pac::GPIOB.bsrr().write(|w| {
        w.set_br(2, true);
    });
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    cortex_m::interrupt::disable();
    emergency_hardware_bus_cut();
    loop {
        // Wait for 2 ms IWDG hardware reset
        cortex_m::asm::nop();
    }
}
