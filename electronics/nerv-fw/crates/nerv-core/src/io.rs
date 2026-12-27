//! Hardware I/O boundary structs connecting `nerv-core` to `nerv-stm32` (or host tests).

use nerv_proto::{CanFrame, MAX_PORTS};

/// Maximum queued outbound CAN frames emitted in a single 5 ms tick across all buses.
pub const MAX_TX_FRAMES_PER_TICK: usize = 96;

/// Snapshot of all physical sensors & digital inputs sampled for one tick.
#[derive(Clone, Copy, Debug)]
pub struct HardwareInputs {
    /// Monotonic millisecond clock.
    pub now_ms: u64,
    /// Pack input voltage `VIN` (V) via `VIN_ADM` (1:18 divider).
    pub v_in_v: f32,
    /// Main motor bus voltage `VBUS48` (V) via `VBUS_ADM` (1:18 divider).
    pub v_bus_v: f32,
    /// Total breaker current `HS_IMA` (A).
    pub i_total_a: f32,
    /// Per-port measured current `P1_IMA..P5_IMA` (A).
    pub port_i_a: [f32; MAX_PORTS],
    /// Brake drain monitor `BRK_OK` (and `BRK2_OK` on `nerv-pro`), Volts at MCU ADC pin.
    /// Rest ≈ 2.68 V at 50.4 V; < 0.8 V when brake is conducting or fuse/resistor is open.
    pub brk_ok_v: [f32; 2],
    /// Brake 12 V supply monitor `BRK_VS` (and `BRK2_VS` on `nerv-pro`), scaled back to Volts (×6).
    /// Valid range: 10.0 to 16.0 V.
    pub brk_vs_v: [f32; 2],
    /// Comparator outputs `P1_NCH..P5_NCH`: `true` = NOT charged (HIGH), `false` = charged (LOW).
    pub port_nch: [bool; MAX_PORTS],
    /// Port fault/off lines `P1_OFF..P5_OFF`: `true` = OK (HIGH), `false` = tripped/off (LOW).
    pub port_off: [bool; MAX_PORTS],
    /// Hardware `U4` STOP latch Q output (`STOP_Q`, PC8): `true` = armed, `false` = stopped.
    pub stop_q: bool,
    /// Hardware E-stop clear line (`STOP_CLR`, PA10): `true` = released/OK, `false` = pressed/open/charging.
    pub stop_clr: bool,
    /// Operator momentary switch-on button (`BTN_PWR`, PA15): `true` = pressed (pin LOW).
    pub btn_pwr_pressed: bool,
    /// `nerv-pro` LM5013 charger power-good (`CHG_PG`, PE15).
    pub chg_pg: bool,
    /// Higher of `U7` (STM32 die) and `U26` (`ISM330DHCX`) board temperature (°C).
    pub board_temp_c: f32,
    /// Body-frame IMU gyro (`ISM330DHCX`, rad/s).
    pub imu_gyro_rad_s: [f32; 3],
    /// Body-frame IMU accelerometer (`ISM330DHCX`, m/s²).
    pub imu_accel_m_s2: [f32; 3],
}

impl Default for HardwareInputs {
    fn default() -> Self {
        Self {
            now_ms: 0,
            v_in_v: 0.0,
            v_bus_v: 0.0,
            i_total_a: 0.0,
            port_i_a: [0.0; MAX_PORTS],
            brk_ok_v: [0.0; 2],
            brk_vs_v: [0.0; 2],
            port_nch: [true; MAX_PORTS],
            port_off: [false; MAX_PORTS],
            stop_q: false,
            stop_clr: false,
            btn_pwr_pressed: false,
            chg_pg: false,
            board_temp_c: 25.0,
            imu_gyro_rad_s: [0.0; 3],
            imu_accel_m_s2: [0.0; 3],
        }
    }
}

/// Desired state of all physical control outputs driven by `nerv-stm32`.
///
/// Default is completely safe/off: breaker open, `BUS_CUT` high or `HS_INPM` low,
/// all ports off, pre-charge off, thigh fans off!
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HardwareOutputs {
    /// `BUS_CUT` (`PE8`): `true` pulls main breaker `HS_EN` low via `Q10`.
    pub bus_cut: bool,
    /// `HS_PCH` (`PD6`): rising edge pulses main bus pre-charge through `C57`/`Q4`/`R10`.
    pub hs_pch: bool,
    /// `HS_INPM` (`PC13`): `true` closes main breaker FETs `Q2`/`Q3` (`Q71`).
    pub hs_inpm: bool,
    /// `STOP_PRE` (`PC9`): active-low pulse ONLY when local hardware button requests arming
    /// while `STOP_CLR` is high. Never triggered by USB!
    pub stop_pre_pulse: bool,
    /// `P1_ENM..P5_ENM`: per-port enable outputs.
    pub port_enm: [bool; MAX_PORTS],
    /// `PP_GO` (`PE5`): port pre-charge pulse (`nerv`) or LM5013 charger enable (`nerv-pro`).
    pub pp_go: bool,
    /// `PP_CLK` (`PB2`): rising edge clocks hardware lock flip-flops `U31–U34` (`U35`).
    pub pp_clk_pulse: bool,
    /// `nerv-pro` thigh-fan gate (`U43 GPIO0`, pin 9): `false` by default and ALWAYS `false` on stop!
    pub fans_on: bool,
    /// `CAN_STBY` (`PD15`): `false` = normal mode, `true` = standby.
    pub can_stby: bool,
}

impl Default for HardwareOutputs {
    fn default() -> Self {
        Self::safe_off()
    }
}

impl HardwareOutputs {
    pub const fn safe_off() -> Self {
        Self {
            bus_cut: false,
            hs_pch: false,
            hs_inpm: false,
            stop_pre_pulse: false,
            port_enm: [false; MAX_PORTS],
            pp_go: false,
            pp_clk_pulse: false,
            fans_on: false,
            can_stby: false,
        }
    }

    pub const fn emergency_cut() -> Self {
        Self {
            bus_cut: true,
            hs_pch: false,
            hs_inpm: false,
            stop_pre_pulse: false,
            port_enm: [false; MAX_PORTS],
            pp_go: false,
            pp_clk_pulse: false,
            fans_on: false,
            can_stby: false,
        }
    }
}

/// Outbound CAN frame tagged with its bus index (`0..num_ports`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CanTxFrame {
    pub bus: u8,
    pub frame: CanFrame,
}

/// Fixed-capacity `#![no_std]` queue of CAN frames emitted by one controller tick.
pub struct CanBusTx {
    frames: [CanTxFrame; MAX_TX_FRAMES_PER_TICK],
    len: usize,
}

impl Default for CanBusTx {
    fn default() -> Self {
        Self::new()
    }
}

impl CanBusTx {
    pub const fn new() -> Self {
        Self {
            frames: [CanTxFrame {
                bus: 0,
                frame: CanFrame::extended(0, [0; 8]),
            }; MAX_TX_FRAMES_PER_TICK],
            len: 0,
        }
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }

    pub fn push(&mut self, bus: u8, frame: CanFrame) -> bool {
        if self.len < MAX_TX_FRAMES_PER_TICK {
            self.frames[self.len] = CanTxFrame { bus, frame };
            self.len += 1;
            true
        } else {
            false
        }
    }

    pub fn as_slice(&self) -> &[CanTxFrame] {
        &self.frames[..self.len]
    }
}
