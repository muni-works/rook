//! STM32H723 ADC1 & ADC3 sampling with exact resistor divider & TPS48111 IMON scaling
//! verified from `electronics/nerv/nerv.loon` and `electronics/nerv-pro/nerv-pro.loon`.
//!
//! - `VBUS_ADM` (`PA1`, pin 23): 187 kΩ / 11 kΩ -> ×18.0 V/V
//! - `VIN_ADM`  (`PA2`, pin 24): 187 kΩ / 11 kΩ -> ×18.0 V/V
//! - `HS_IMA`   (`PA3`, pin 25): `22.41 mV/A` (`nerv`), `22.455 mV/A` (`nerv-pro`)
//! - `BRK_OK`   (`PC1`, pin 16): raw pin volts (2.68 V @ 50.4 V rest; < 0.8 V active/fault)
//! - `BRK_VS`   (`PB0`, pin 34): 100 kΩ / 20 kΩ -> ×6.0 V/V (valid 10..16 V)
//! - `P1_IMA`   (`PB1`, pin 35): `89.82 mV/A` (`nerv`), `22.41 mV/A` (`nerv-pro`)
//! - `P2_IMA`   (`PC2_C`, pin 17): `89.82 mV/A` (`nerv`), `22.41 mV/A` (`nerv-pro`)
//! - `P3_IMA`   (`PC3_C`, pin 18): `89.82 mV/A` (both boards)
//! - `P4_IMA`   (`PA0`, pin 22): `89.82 mV/A` (both boards)
//! - [`nerv-pro`] `P5_IMA`  (`PA7`, pin 31): `89.82 mV/A`
//! - [`nerv-pro`] `BRK2_OK` (`PC4`, pin 32): raw pin volts
//! - [`nerv-pro`] `BRK2_VS` (`PC5`, pin 33): ×6.0 V/V
//!
//! Sampling time is set >= 1 µs (`CYCLES64_5` at 40 MHz = 1.6 µs) per `STATUS.md`
//! to keep error across the 10 kΩ protection series resistors below 0.1%.

use embassy_stm32::adc::{Adc, AdcConfig, Resolution, SampleTime, Temperature, VrefInt};
use embassy_stm32::pac;
use embassy_stm32::peripherals::{ADC1, ADC3, PA0, PA1, PA2, PA3, PB0, PB1, PC1, PC2, PC3};
#[cfg(feature = "nerv-pro")]
use embassy_stm32::peripherals::{PA7, PC4, PC5};
use nerv_core::BoardConfig;
use nerv_proto::MAX_PORTS;

/// Bus & input divider scale: `(187k + 11k) / 11k = 18.0`.
const VBUS_DIVIDER_SCALE: f32 = 18.0;
/// Brake 12 V supply divider scale: `(100k + 20k) / 20k = 6.0`.
const BRK_VS_DIVIDER_SCALE: f32 = 6.0;
/// Explicit 12-bit ADC full-scale code on both ADC1 and ADC3.
const ADC_12BIT_MAX: f32 = 4095.0;
/// >= 1 µs sampling time (`CYCLES64_5` @ 40 MHz = 1.6 µs, `STATUS.md`).
const SAMPLE_TIME: SampleTime = SampleTime::CYCLES64_5;

// STM32H723 factory calibration addresses in System Memory (DS13313)
const VREFINT_CAL_ADDR: *const u16 = 0x1FF1_E860 as *const u16;
const TS_CAL1_ADDR: *const u16 = 0x1FF1_E820 as *const u16; // 30 C at 3.3 V
const TS_CAL2_ADDR: *const u16 = 0x1FF1_E840 as *const u16; // 110 C at 3.3 V

/// Calibrated analog measurements for one 5 ms control tick.
#[derive(Clone, Copy, Debug, Default)]
pub struct AnalogSample {
    pub v_in_v: f32,
    pub v_bus_v: f32,
    pub i_total_a: f32,
    pub port_i_a: [f32; MAX_PORTS],
    pub brk_ok_v: [f32; 2],
    pub brk_vs_v: [f32; 2],
    pub mcu_temp_c: f32,
    #[allow(dead_code)]
    pub vdda_v: f32,
}

pub struct BoardAdc<'d> {
    adc1: Adc<'d, ADC1>,
    adc3: Adc<'d, ADC3>,
    pa0_p4_ima: embassy_stm32::Peri<'d, PA0>,
    pa1_vbus: embassy_stm32::Peri<'d, PA1>,
    pa2_vin: embassy_stm32::Peri<'d, PA2>,
    pa3_hs_ima: embassy_stm32::Peri<'d, PA3>,
    pb0_brk_vs: embassy_stm32::Peri<'d, PB0>,
    pb1_p1_ima: embassy_stm32::Peri<'d, PB1>,
    pc1_brk_ok: embassy_stm32::Peri<'d, PC1>,
    _pc2_p2_ima: embassy_stm32::Peri<'d, PC2>,
    _pc3_p3_ima: embassy_stm32::Peri<'d, PC3>,
    #[cfg(feature = "nerv-pro")]
    pa7_p5_ima: embassy_stm32::Peri<'d, PA7>,
    #[cfg(feature = "nerv-pro")]
    pc4_brk2_ok: embassy_stm32::Peri<'d, PC4>,
    #[cfg(feature = "nerv-pro")]
    pc5_brk2_vs: embassy_stm32::Peri<'d, PC5>,
    vrefint: VrefInt,
    temp_sensor: Temperature,
}

impl<'d> BoardAdc<'d> {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        adc1_peri: embassy_stm32::Peri<'d, ADC1>,
        adc3_peri: embassy_stm32::Peri<'d, ADC3>,
        pa0_p4_ima: embassy_stm32::Peri<'d, PA0>,
        pa1_vbus: embassy_stm32::Peri<'d, PA1>,
        pa2_vin: embassy_stm32::Peri<'d, PA2>,
        pa3_hs_ima: embassy_stm32::Peri<'d, PA3>,
        pb0_brk_vs: embassy_stm32::Peri<'d, PB0>,
        pb1_p1_ima: embassy_stm32::Peri<'d, PB1>,
        pc1_brk_ok: embassy_stm32::Peri<'d, PC1>,
        pc2_p2_ima: embassy_stm32::Peri<'d, PC2>,
        pc3_p3_ima: embassy_stm32::Peri<'d, PC3>,
        #[cfg(feature = "nerv-pro")] pa7_p5_ima: embassy_stm32::Peri<'d, PA7>,
        #[cfg(feature = "nerv-pro")] pc4_brk2_ok: embassy_stm32::Peri<'d, PC4>,
        #[cfg(feature = "nerv-pro")] pc5_brk2_vs: embassy_stm32::Peri<'d, PC5>,
    ) -> Self {
        // STM32H723 LQFP-100 pins 17/18 (`PC2_C`/`PC3_C`) are direct analog inputs to
        // `ADC3_INP0` (`P2_IMA`) and `ADC3_INP1` (`P3_IMA`). Open the SYSCFG analog switches
        // (`PC2SO = 1`, `PC3SO = 1`) for the lowest-impedance direct path (RM0468 §12.3.1).
        pac::SYSCFG.pmcr().modify(|w| {
            w.set_pc2so(true);
            w.set_pc3so(true);
        });

        let adc_cfg1 = AdcConfig {
            resolution: Some(Resolution::BITS12),
            ..Default::default()
        };
        let adc_cfg3 = AdcConfig {
            resolution: Some(Resolution::BITS12),
            ..Default::default()
        };
        let adc1 = Adc::new_with_config(adc1_peri, adc_cfg1);
        let adc3 = Adc::new_with_config(adc3_peri, adc_cfg3);
        let vrefint = adc3.enable_vrefint();
        let temp_sensor = adc3.enable_temperature();

        Self {
            adc1,
            adc3,
            pa0_p4_ima,
            pa1_vbus,
            pa2_vin,
            pa3_hs_ima,
            pb0_brk_vs,
            pb1_p1_ima,
            pc1_brk_ok,
            _pc2_p2_ima: pc2_p2_ima,
            _pc3_p3_ima: pc3_p3_ima,
            #[cfg(feature = "nerv-pro")]
            pa7_p5_ima,
            #[cfg(feature = "nerv-pro")]
            pc4_brk2_ok,
            #[cfg(feature = "nerv-pro")]
            pc5_brk2_vs,
            vrefint,
            temp_sensor,
        }
    }

    /// Direct single-ended 12-bit conversion on `ADC3` dedicated pad channel (`0 = PC2_C`, `1 = PC3_C`).
    fn read_adc3_direct_pad(&mut self, channel: u8) -> u16 {
        let regs = pac::ADC3;
        // Preselect channel in PCSEL and configure 64.5-cycle sample time (>= 1.6 µs @ 40 MHz)
        regs.pcsel()
            .modify(|w| w.set_pcsel(channel as usize, pac::adc::vals::Pcsel::PRESELECTED));
        regs.smpr(0).modify(|w| w.set_smp(channel as usize, pac::adc::vals::SampleTime::CYCLES64_5));
        regs.sqr1().write(|w| {
            w.set_l(0); // 1 conversion
            w.set_sq(0, channel);
        });
        regs.isr().write(|w| w.set_eoc(true));
        regs.cr().modify(|w| w.set_adstart(true));
        while !regs.isr().read().eoc() {}
        regs.dr().read().rdata()
    }

    /// Sample all board analog channels, correcting for actual `VDDA` via `VREFINT`.
    pub fn sample(&mut self, cfg: &BoardConfig) -> AnalogSample {
        // Measure internal VREFINT on ADC3 to compensate +3V3 rail tolerance (`STATUS.md`)
        let vref_raw = self.adc3.blocking_read(&mut self.vrefint, SAMPLE_TIME);
        #[allow(unsafe_code)]
        let vref_cal_16 = unsafe { core::ptr::read_volatile(VREFINT_CAL_ADDR) };
        // STM32H7 VREFINT_CAL is stored as a 16-bit value at 3.3 V; shift >> 4 for 12-bit comparison
        let vref_cal = vref_cal_16 >> 4;
        let vdda_v = if vref_raw > 0 && vref_cal > 0 && vref_cal_16 != 0xFFFF {
            3.3 * (vref_cal as f32) / (vref_raw as f32)
        } else {
            3.3
        };

        let to_v = |raw: u16| (raw as f32 / ADC_12BIT_MAX) * vdda_v;

        let v_bus_v = to_v(self.adc1.blocking_read(&mut self.pa1_vbus, SAMPLE_TIME)) * VBUS_DIVIDER_SCALE;
        let v_in_v = to_v(self.adc1.blocking_read(&mut self.pa2_vin, SAMPLE_TIME)) * VBUS_DIVIDER_SCALE;
        let hs_mv = to_v(self.adc1.blocking_read(&mut self.pa3_hs_ima, SAMPLE_TIME)) * 1000.0;
        let i_total_a = hs_mv / cfg.breaker_imon_mv_per_a;

        let p1_mv = to_v(self.adc1.blocking_read(&mut self.pb1_p1_ima, SAMPLE_TIME)) * 1000.0;
        let p2_mv = to_v(self.read_adc3_direct_pad(0)) * 1000.0; // PC2_C -> ADC3_INP0
        let p3_mv = to_v(self.read_adc3_direct_pad(1)) * 1000.0; // PC3_C -> ADC3_INP1
        let p4_mv = to_v(self.adc1.blocking_read(&mut self.pa0_p4_ima, SAMPLE_TIME)) * 1000.0;

        let mut port_i_a = [0.0f32; MAX_PORTS];
        port_i_a[0] = p1_mv / cfg.ports[0].imon_mv_per_a;
        port_i_a[1] = p2_mv / cfg.ports[1].imon_mv_per_a;
        port_i_a[2] = p3_mv / cfg.ports[2].imon_mv_per_a;
        port_i_a[3] = p4_mv / cfg.ports[3].imon_mv_per_a;

        let mut brk_ok_v = [0.0f32; 2];
        let mut brk_vs_v = [0.0f32; 2];
        brk_ok_v[0] = to_v(self.adc1.blocking_read(&mut self.pc1_brk_ok, SAMPLE_TIME));
        brk_vs_v[0] = to_v(self.adc1.blocking_read(&mut self.pb0_brk_vs, SAMPLE_TIME)) * BRK_VS_DIVIDER_SCALE;

        #[cfg(feature = "nerv-pro")]
        {
            let p5_mv = to_v(self.adc1.blocking_read(&mut self.pa7_p5_ima, SAMPLE_TIME)) * 1000.0;
            port_i_a[4] = p5_mv / cfg.ports[4].imon_mv_per_a;
            brk_ok_v[1] = to_v(self.adc1.blocking_read(&mut self.pc4_brk2_ok, SAMPLE_TIME));
            brk_vs_v[1] =
                to_v(self.adc1.blocking_read(&mut self.pc5_brk2_vs, SAMPLE_TIME)) * BRK_VS_DIVIDER_SCALE;
        }

        // STM32H7 internal die temperature using ST factory calibration (`TS_CAL1`/`TS_CAL2`, 16-bit @ 3.3 V)
        let ts_raw_16 = (self.adc3.blocking_read(&mut self.temp_sensor, SAMPLE_TIME) as f32 * 16.0)
            * (vdda_v / 3.3);
        #[allow(unsafe_code)]
        let (cal1, cal2) = unsafe {
            (
                core::ptr::read_volatile(TS_CAL1_ADDR) as f32,
                core::ptr::read_volatile(TS_CAL2_ADDR) as f32,
            )
        };
        let mcu_temp_c = if cal2 > cal1 && cal2 < 65535.0 {
            30.0 + (ts_raw_16 - cal1) * (110.0 - 30.0) / (cal2 - cal1)
        } else {
            25.0
        };

        AnalogSample {
            v_in_v,
            v_bus_v,
            i_total_a,
            port_i_a,
            brk_ok_v,
            brk_vs_v,
            mcu_temp_c,
            vdda_v,
        }
    }
}
