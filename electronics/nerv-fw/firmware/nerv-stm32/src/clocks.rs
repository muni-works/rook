//! STM32H723VGT6 clock tree configuration (`Y1` = 25 MHz HSE crystal on `PH0`/`PH1`).
//!
//! - `SYSCLK`: 400 MHz via PLL1 (`25 MHz / 5 * 160 / 2 = 400 MHz`)
//! - `FDCAN` kernel clock: 80 MHz via PLL1Q (`25 MHz / 5 * 160 / 10 = 80 MHz`)
//!   -> clean integer 1 Mbit/s Classic CAN bit timing!
//! - `USB`: 48 MHz from internal `HSI48` + CRS (USB Full-Speed 12 Mbit/s on `PA11`/`PA12`)
//! - `ADC`: PLL2P (`25 MHz / 5 * 32 / 4 = 40 MHz`)

use embassy_stm32::rcc::{
    mux, AHBPrescaler, APBPrescaler, Hse, HseMode, Pll, PllDiv, PllMul, PllPreDiv, PllSource,
    Sysclk, VoltageScale,
};
use embassy_stm32::time::Hertz;
use embassy_stm32::Config;

/// Build the verified [`embassy_stm32::Config`] for `nerv` and `nerv-pro`.
pub fn stm32h723_config() -> Config {
    let mut cfg = Config::default();

    cfg.rcc.hse = Some(Hse {
        freq: Hertz(25_000_000),
        mode: HseMode::Oscillator,
    });
    cfg.rcc.hsi48 = Some(Default::default());

    // PLL1: 25 MHz / 5 = 5 MHz ref -> VCO = 5 * 160 = 800 MHz
    //   P = 400 MHz (SYSCLK), Q = 80 MHz (FDCAN & SPI1/2), R = 80 MHz
    cfg.rcc.pll1 = Some(Pll {
        source: PllSource::HSE,
        prediv: PllPreDiv::DIV5,
        mul: PllMul::MUL160,
        divp: Some(PllDiv::DIV2),
        divq: Some(PllDiv::DIV10),
        divr: Some(PllDiv::DIV10),
    });

    // PLL2: 25 MHz / 5 = 5 MHz ref -> VCO = 5 * 32 = 160 MHz -> P = 40 MHz (ADC)
    cfg.rcc.pll2 = Some(Pll {
        source: PllSource::HSE,
        prediv: PllPreDiv::DIV5,
        mul: PllMul::MUL32,
        divp: Some(PllDiv::DIV4),
        divq: Some(PllDiv::DIV4),
        divr: Some(PllDiv::DIV4),
    });

    cfg.rcc.sys = Sysclk::PLL1_P;
    cfg.rcc.ahb_pre = AHBPrescaler::DIV2; // 200 MHz AHB
    cfg.rcc.apb1_pre = APBPrescaler::DIV2; // 100 MHz APB1
    cfg.rcc.apb2_pre = APBPrescaler::DIV2; // 100 MHz APB2
    cfg.rcc.apb3_pre = APBPrescaler::DIV2;
    cfg.rcc.apb4_pre = APBPrescaler::DIV2;
    cfg.rcc.voltage_scale = VoltageScale::Scale1;

    cfg.rcc.mux.fdcansel = mux::Fdcansel::PLL1_Q;
    cfg.rcc.mux.usbsel = mux::Usbsel::HSI48;
    cfg.rcc.mux.adcsel = mux::Adcsel::PLL2_P;
    cfg.rcc.mux.spi123sel = mux::Saisel::PLL1_Q;

    cfg
}
