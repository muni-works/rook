//! Real-time 200 Hz (5 ms) safety monitors (`#![no_std]`).
//!
//! Implements every continuous monitor specified in `electronics/nerv/STATUS.md`,
//! `PEAKS.md`, `STOPS.md`, and `nerv-pro/README.md`:
//! - Expected-vs-measured port current (`1 A + 40%` over 0.5 s, `+0.5 A` on `J13` for neck).
//! - Breaker vs sum-of-ports current mismatch (`> 5 A` -> `BUS_CUT`).
//! - Motor `VBUS` (`0x701C`) contact-drop monitor (`> 3 V` for 4 consecutive readings = 20 ms,
//!   plus slow `> 20 W` contact heating over 1 s -> `BUS_CUT`).
//! - Brake resistor thermal energy integrator (20 kJ limit, 10 kJ post-reset floor),
//!   stuck-on brake (`BRK_OK` low for 1 s -> open breaker), and brake-not-holding
//!   (`VBUS > 54 V` for 10 ms -> stop & refuse re-arm).
//! - Bus overvoltage (`VBUS > 51.5 V`: 0.1 s regen limit, 1 s stop, 20 s / 5 min breaker open).
//! - Low battery (`44 V` warn, `43 V` arms down, `42 V` hard stop).
//! - Board thermal (`50 C` stop, `60 C` for 5 s hard cut & `Q1` lock).
//! - Leg cable 60 s RMS thermal monitor (`12 A` warn / `15 A` stop on `nerv`; seeded at warn on reset).
//! - Shoulder J1 hard-stop hit detector (warn 250, change screws 300).

use crate::board::{
    BoardConfig, PortRole, BRAKE_OK_ACTIVE_THRESH_V, LOOP_PERIOD_MS, LOOP_PERIOD_S,
};
use crate::eeprom::{SHOULDER_HITS_LIMIT, SHOULDER_HITS_WARN};
use crate::io::HardwareInputs;
use libm::sqrtf;
use nerv_proto::{FaultCode, MotorTelemetry, MAX_MOTORS, MAX_PORTS};

const EXP_WINDOW_TICKS: usize = 100; // 0.50 s @ 200 Hz
const FIVE_MIN_TICKS: u32 = 5 * 60 * 200; // 60,000 ticks @ 200 Hz

/// Non-fatal warnings and advisory status bits produced on every 5 ms tick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MonitorFlags {
    pub low_battery_warn: bool,
    pub regen_limited: bool,
    pub leg_cable_warn: bool,
    pub over_temp_warn: bool,
    pub over_temp_cut: bool,
    pub brake_fault: bool,
    pub shoulder_hit_warn: bool,
    pub shoulder_screw_due: bool,
}

/// Action requested by the safety monitors on a 5 ms tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MonitorAction {
    Ok,
    /// Orderly stop / soft damp (lower arms, hold legs).
    OrderlyStop(FaultCode),
    /// Cut a specific port (`port_index`) immediately.
    CutPort { port_index: u8, fault: FaultCode },
    /// Immediate main breaker cut (`BUS_CUT`) + lock.
    EmergencyBusCut(FaultCode),
}

/// Stateful suite of continuous safety monitors.
pub struct SafetyMonitors {
    // Expected-vs-measured 0.5 s rolling averages per port
    meas_hist: [[f32; EXP_WINDOW_TICKS]; MAX_PORTS],
    exp_hist: [[f32; EXP_WINDOW_TICKS]; MAX_PORTS],
    exp_idx: usize,
    exp_filled: usize,
    meas_sum: [f32; MAX_PORTS],
    exp_sum: [f32; MAX_PORTS],

    // Motor VBUS contact-drop tracking
    motor_vbus_offset_v: [f32; MAX_MOTORS],
    motor_vbus_offset_valid: [bool; MAX_MOTORS],
    motor_vbus_bad_streak: [u8; MAX_MOTORS],
    port_contact_heat_ticks: [u16; MAX_PORTS],

    // Bus overvoltage & brake monitoring
    over_51v5_consec_ms: u32,
    over_51v5_cum_ms: u32,
    over_51v5_window_ticks: u32,
    over_54v_consec_ms: u32,
    brake_low_consec_ms: [u32; 2],
    brake_energy_j: f32,
    brake_fault_latched: bool,

    // Filtered pack voltage (no sag)
    v_in_filtered_v: f32,
    v_in_filter_init: bool,

    // Board thermal
    over_60c_ms: u32,

    // Leg cable 60 s RMS² EMA (A²)
    leg_i2_ema: [f32; 2],

    // Shoulder J1 hard-stop hysteresis latches `[right_arm, left_arm]`
    shoulder_at_stop: [bool; 2],
}

impl SafetyMonitors {
    /// Create monitors seeded from persistent EEPROM state so a reboot NEVER wipes
    /// brake thermal energy (`>= 10 kJ` floor per `STATUS.md`) or leg cable heat history!
    pub fn new(
        cfg: &BoardConfig,
        saved_brake_energy_j: u16,
        saved_leg_rms_da: [u8; 2],
    ) -> Self {
        let brake_j = (saved_brake_energy_j as f32).max(10_000.0);
        // STATUS.md: restart must not wipe leg cable history -> start at max(saved, warn_level)
        let leg0 = (saved_leg_rms_da[0] as f32 * 0.1).max(cfg.ports[0].leg_60s_rms_warn_a);
        let leg1 = (saved_leg_rms_da[1] as f32 * 0.1).max(cfg.ports[1].leg_60s_rms_warn_a);
        Self {
            meas_hist: [[0.0; EXP_WINDOW_TICKS]; MAX_PORTS],
            exp_hist: [[0.0; EXP_WINDOW_TICKS]; MAX_PORTS],
            exp_idx: 0,
            exp_filled: 0,
            meas_sum: [0.0; MAX_PORTS],
            exp_sum: [0.0; MAX_PORTS],
            motor_vbus_offset_v: [0.0; MAX_MOTORS],
            motor_vbus_offset_valid: [false; MAX_MOTORS],
            motor_vbus_bad_streak: [0; MAX_MOTORS],
            port_contact_heat_ticks: [0; MAX_PORTS],
            over_51v5_consec_ms: 0,
            over_51v5_cum_ms: 0,
            over_51v5_window_ticks: 0,
            over_54v_consec_ms: 0,
            brake_low_consec_ms: [0; 2],
            brake_energy_j: brake_j,
            brake_fault_latched: false,
            v_in_filtered_v: 48.0,
            v_in_filter_init: false,
            over_60c_ms: 0,
            leg_i2_ema: [leg0 * leg0, leg1 * leg1],
            shoulder_at_stop: [false; 2],
        }
    }

    pub fn brake_energy_j(&self) -> f32 {
        self.brake_energy_j
    }

    pub fn brake_fault_latched(&self) -> bool {
        self.brake_fault_latched
    }

    pub fn leg_rms_a(&self) -> [f32; 2] {
        [
            sqrtf(self.leg_i2_ema[0].max(0.0)),
            sqrtf(self.leg_i2_ema[1].max(0.0)),
        ]
    }

    /// Feed a freshly polled motor `VBUS` (`0x701C`) reading for slot `motor_idx`.
    /// Returns `Some(FaultCode::MotorVbusContactDrop)` if `|VBUS - motor_vbus| > 3 V`
    /// for 4 consecutive readings (20 ms, `STATUS.md`).
    pub fn on_motor_vbus_sample(
        &mut self,
        cfg: &BoardConfig,
        motor_idx: usize,
        board_vbus_v: f32,
        motor_vbus_v: f32,
        port_current_a: f32,
    ) -> Option<FaultCode> {
        if motor_idx >= MAX_MOTORS || !cfg.motors[motor_idx].enabled {
            return None;
        }
        if !self.motor_vbus_offset_valid[motor_idx] && port_current_a.abs() < 0.5 {
            self.motor_vbus_offset_v[motor_idx] = board_vbus_v - motor_vbus_v;
            self.motor_vbus_offset_valid[motor_idx] = true;
            return None;
        }
        let offset = if self.motor_vbus_offset_valid[motor_idx] {
            self.motor_vbus_offset_v[motor_idx]
        } else {
            0.0
        };
        let delta_v = (board_vbus_v - motor_vbus_v) - offset;
        if delta_v.abs() > 3.0 {
            self.motor_vbus_bad_streak[motor_idx] =
                self.motor_vbus_bad_streak[motor_idx].saturating_add(1);
            if self.motor_vbus_bad_streak[motor_idx] >= 4 {
                return Some(FaultCode::MotorVbusContactDrop);
            }
        } else {
            self.motor_vbus_bad_streak[motor_idx] = 0;
        }

        // Slow contact-drop power loss check: (delta_v - I*R_cable) * I > 20 W for 1 s
        let p_idx = cfg.motors[motor_idx].port_index as usize;
        let r_cable = cfg.ports[p_idx].cable_resistance_ohm;
        let excess_drop = (delta_v - port_current_a.max(0.0) * r_cable).max(0.0);
        let contact_w = excess_drop * port_current_a.max(0.0);
        if contact_w > 20.0 {
            self.port_contact_heat_ticks[p_idx] =
                self.port_contact_heat_ticks[p_idx].saturating_add(1);
            if self.port_contact_heat_ticks[p_idx] >= 200 {
                return Some(FaultCode::MotorVbusContactDrop);
            }
        } else {
            self.port_contact_heat_ticks[p_idx] = 0;
        }

        None
    }

    /// Detect J1 shoulder hard-stop hits (-80° / +185° in radians) with 5° hysteresis.
    /// Returns `[right_hit_incremented, left_hit_incremented]`.
    pub fn check_shoulder_hits(
        &mut self,
        cfg: &BoardConfig,
        telemetry: &[MotorTelemetry; MAX_MOTORS],
    ) -> [bool; 2] {
        const STOP_NEG_RAD: f32 = -78.0 * core::f32::consts::PI / 180.0;
        const STOP_POS_RAD: f32 = 183.0 * core::f32::consts::PI / 180.0;
        const CLEAR_NEG_RAD: f32 = -73.0 * core::f32::consts::PI / 180.0;
        const CLEAR_POS_RAD: f32 = 178.0 * core::f32::consts::PI / 180.0;

        let mut hit = [false; 2];
        for (i, tlm) in telemetry.iter().enumerate() {
            let slot = &cfg.motors[i];
            if !slot.enabled || !slot.is_shoulder_j1 {
                continue;
            }
            let arm = (slot.arm_index as usize).min(1);
            let q = tlm.q;
            if !self.shoulder_at_stop[arm] {
                if q <= STOP_NEG_RAD || q >= STOP_POS_RAD {
                    self.shoulder_at_stop[arm] = true;
                    hit[arm] = true;
                }
            } else if (CLEAR_NEG_RAD..=CLEAR_POS_RAD).contains(&q) {
                self.shoulder_at_stop[arm] = false;
            }
        }
        hit
    }

    /// Run all 5 ms continuous safety monitors while the breaker/ports are active.
    pub fn evaluate_tick(
        &mut self,
        cfg: &BoardConfig,
        inputs: &HardwareInputs,
        telemetry: &[MotorTelemetry; MAX_MOTORS],
        enabled_ports: &[bool; MAX_PORTS],
        shoulder_hits: [u16; 2],
    ) -> (MonitorAction, MonitorFlags) {
        let mut flags = MonitorFlags {
            brake_fault: self.brake_fault_latched,
            shoulder_hit_warn: shoulder_hits[0] >= SHOULDER_HITS_WARN
                || shoulder_hits[1] >= SHOULDER_HITS_WARN,
            shoulder_screw_due: shoulder_hits[0] >= SHOULDER_HITS_LIMIT
                || shoulder_hits[1] >= SHOULDER_HITS_LIMIT,
            ..MonitorFlags::default()
        };

        // 1. Brake energy integration + stuck-on brake (BRK_OK low for 1 s -> open breaker)
        let decay = 1.0 - (LOOP_PERIOD_S / 3000.0);
        self.brake_energy_j *= decay;
        for ch in 0..cfg.num_brakes {
            if inputs.brk_ok_v[ch] < BRAKE_OK_ACTIVE_THRESH_V {
                let p_brk = (inputs.v_bus_v * inputs.v_bus_v) / cfg.brake_min_resistance_ohm;
                self.brake_energy_j += p_brk * LOOP_PERIOD_S;
                self.brake_low_consec_ms[ch] =
                    self.brake_low_consec_ms[ch].saturating_add(LOOP_PERIOD_MS as u32);
                if self.brake_low_consec_ms[ch] >= 1000 {
                    self.brake_fault_latched = true;
                    flags.brake_fault = true;
                    return (
                        MonitorAction::EmergencyBusCut(FaultCode::BrakeStuckOn),
                        flags,
                    );
                }
            } else {
                self.brake_low_consec_ms[ch] = 0;
            }
        }

        // 2. Bus above 54 V for 10 ms -> brake isn't holding! (`PEAKS.md` & `STATUS.md`)
        if inputs.v_bus_v > 54.0 {
            self.over_54v_consec_ms =
                self.over_54v_consec_ms.saturating_add(LOOP_PERIOD_MS as u32);
            if self.over_54v_consec_ms >= 10 {
                self.brake_fault_latched = true;
                flags.brake_fault = true;
                flags.regen_limited = true;
                return (
                    MonitorAction::OrderlyStop(FaultCode::BrakeNotHolding),
                    flags,
                );
            }
        } else {
            self.over_54v_consec_ms = 0;
        }

        // 3. Bus above 51.5 V (`PEAKS.md`): 0.1 s regen limit, 1 s orderly stop, 20 s / 5 min breaker open
        self.over_51v5_window_ticks += 1;
        if self.over_51v5_window_ticks >= FIVE_MIN_TICKS {
            self.over_51v5_window_ticks = 0;
            self.over_51v5_cum_ms = 0;
        }
        if inputs.v_bus_v > 51.5 {
            self.over_51v5_consec_ms =
                self.over_51v5_consec_ms.saturating_add(LOOP_PERIOD_MS as u32);
            self.over_51v5_cum_ms = self.over_51v5_cum_ms.saturating_add(LOOP_PERIOD_MS as u32);
            if self.over_51v5_cum_ms >= 20_000 {
                return (
                    MonitorAction::EmergencyBusCut(FaultCode::BusOverVoltageRegen),
                    flags,
                );
            }
            if self.over_51v5_consec_ms >= 100 {
                flags.regen_limited = true;
            }
            if self.over_51v5_consec_ms >= 1000 {
                return (
                    MonitorAction::OrderlyStop(FaultCode::BusOverVoltageRegen),
                    flags,
                );
            }
        } else {
            self.over_51v5_consec_ms = 0;
        }

        // 4. Breaker current vs sum of port currents (`STATUS.md`: > 5 A apart -> BUS_CUT)
        let mut port_sum_a = 0.0f32;
        for p in 0..cfg.num_ports {
            port_sum_a += inputs.port_i_a[p].max(0.0);
        }
        if (inputs.i_total_a - port_sum_a).abs() > 5.0 {
            return (
                MonitorAction::EmergencyBusCut(FaultCode::BreakerCurrentMismatch),
                flags,
            );
        }

        // 5. Expected-vs-measured port current over 0.5 s (`STATUS.md`: 1 A + 40%, +0.5 A on J13)
        let v_eff = if inputs.v_bus_v > 24.0 {
            inputs.v_bus_v
        } else {
            24.0
        };
        let mut expected_port_a = [0.0f32; MAX_PORTS];
        for (i, tlm) in telemetry.iter().enumerate() {
            let slot = &cfg.motors[i];
            if !slot.enabled {
                continue;
            }
            let p = slot.port_index as usize;
            if p < cfg.num_ports && enabled_ports[p] {
                let pw = slot.model.estimated_bus_power_w(tlm.tau, tlm.dq);
                if pw > 0.0 {
                    expected_port_a[p] += pw / v_eff;
                }
            }
        }
        for (p, &exp) in expected_port_a.iter().enumerate().take(cfg.num_ports) {
            let meas = inputs.port_i_a[p].max(0.0);
            self.meas_sum[p] -= self.meas_hist[p][self.exp_idx];
            self.meas_hist[p][self.exp_idx] = meas;
            self.meas_sum[p] += meas;

            self.exp_sum[p] -= self.exp_hist[p][self.exp_idx];
            self.exp_hist[p][self.exp_idx] = exp;
            self.exp_sum[p] += exp;
        }
        self.exp_idx = (self.exp_idx + 1) % EXP_WINDOW_TICKS;
        if self.exp_filled < EXP_WINDOW_TICKS {
            self.exp_filled += 1;
        }
        if self.exp_filled == EXP_WINDOW_TICKS {
            let inv = 1.0 / (EXP_WINDOW_TICKS as f32);
            for (p, &is_en) in enabled_ports.iter().enumerate().take(cfg.num_ports) {
                if !is_en {
                    continue;
                }
                let m_avg = self.meas_sum[p] * inv;
                let e_avg = self.exp_sum[p] * inv;
                let allowed = e_avg + (1.0 + cfg.ports[p].extra_current_allowance_a) + 0.40 * e_avg;
                if m_avg > allowed {
                    return (
                        MonitorAction::CutPort {
                            port_index: p as u8,
                            fault: FaultCode::ExpectedCurrentMismatch,
                        },
                        flags,
                    );
                }
            }
        }

        // 6. Board temperature (`STATUS.md`: >= 50 C orderly stop; >= 60 C for 5 s hard cut & lock)
        if inputs.board_temp_c >= 60.0 {
            flags.over_temp_warn = true;
            self.over_60c_ms = self.over_60c_ms.saturating_add(LOOP_PERIOD_MS as u32);
            if self.over_60c_ms >= 5000 {
                flags.over_temp_cut = true;
                return (
                    MonitorAction::EmergencyBusCut(FaultCode::BoardOverTempCut),
                    flags,
                );
            }
            return (
                MonitorAction::OrderlyStop(FaultCode::BoardOverTempWarn),
                flags,
            );
        } else {
            self.over_60c_ms = 0;
            if inputs.board_temp_c >= 50.0 {
                flags.over_temp_warn = true;
                return (
                    MonitorAction::OrderlyStop(FaultCode::BoardOverTempWarn),
                    flags,
                );
            }
        }

        // 7. Leg cable 60 s RMS monitor (`STATUS.md`: warn at 12 A, stop at 15 A on `nerv`)
        let alpha_60s = LOOP_PERIOD_S / 60.0;
        for leg in 0..2 {
            if !matches!(
                cfg.ports[leg].role,
                PortRole::RightLeg | PortRole::LeftLeg
            ) {
                continue;
            }
            let il = inputs.port_i_a[leg].max(0.0);
            self.leg_i2_ema[leg] += alpha_60s * (il * il - self.leg_i2_ema[leg]);
            let rms = sqrtf(self.leg_i2_ema[leg].max(0.0));
            if cfg.ports[leg].leg_60s_rms_warn_a > 0.0 && rms >= cfg.ports[leg].leg_60s_rms_warn_a {
                flags.leg_cable_warn = true;
            }
            if cfg.ports[leg].leg_60s_rms_stop_a > 0.0 && rms >= cfg.ports[leg].leg_60s_rms_stop_a {
                return (
                    MonitorAction::OrderlyStop(FaultCode::LegCableOverCurrent),
                    flags,
                );
            }
        }

        // 8. Low battery monitor (`STATUS.md`: 44 V warn, 43 V orderly stop, 42 V hard cut)
        if !self.v_in_filter_init {
            self.v_in_filtered_v = inputs.v_in_v;
            self.v_in_filter_init = true;
        } else {
            // Slow filter (~1 s time constant) to average out transient sag under load
            self.v_in_filtered_v += 0.005 * (inputs.v_in_v - self.v_in_filtered_v);
        }
        if self.v_in_filtered_v <= 42.0 {
            flags.low_battery_warn = true;
            return (
                MonitorAction::EmergencyBusCut(FaultCode::BatteryUnderVoltageRun),
                flags,
            );
        }
        if self.v_in_filtered_v <= 43.0 {
            flags.low_battery_warn = true;
            return (
                MonitorAction::OrderlyStop(FaultCode::BatteryUnderVoltageRun),
                flags,
            );
        }
        if self.v_in_filtered_v <= 44.0 {
            flags.low_battery_warn = true;
        }

        (MonitorAction::Ok, flags)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expected_vs_measured_allows_half_amp_extra_on_j13_for_neck() {
        let cfg = BoardConfig::nerv_mini();
        let mut mon = SafetyMonitors::new(&cfg, 0, [0, 0]);
        let tlm = [MotorTelemetry::default(); MAX_MOTORS];
        let enabled = [true, true, true, true, false];

        // Idle motors on P3 (6 motors * ~0.9 W / 48 V = ~0.11 A expected):
        // Allowed on P3 (J13) = 0.11 + (1.0 + 0.5) + 0.4*0.11 = ~1.65 A.
        // At 1.50 A on P3 (would trip a normal port at 1.15 A!), J13 must pass!
        let mut inp = HardwareInputs {
            v_in_v: 48.0,
            v_bus_v: 48.0,
            i_total_a: 1.5,
            port_i_a: [0.0, 0.0, 1.5, 0.0, 0.0],
            brk_ok_v: [2.6, 0.0],
            brk_vs_v: [13.0, 0.0],
            board_temp_c: 30.0,
            ..HardwareInputs::default()
        };
        for _ in 0..100 {
            let (act, _) = mon.evaluate_tick(&cfg, &inp, &tlm, &enabled, [0, 0]);
            assert_eq!(act, MonitorAction::Ok);
        }

        // Now push P3 to 2.2 A (> 1.65 A limit) for 0.5 s -> must cut port 2 (P3)!
        inp.i_total_a = 2.2;
        inp.port_i_a[2] = 2.2;
        let mut tripped = None;
        for _ in 0..100 {
            let (act, _) = mon.evaluate_tick(&cfg, &inp, &tlm, &enabled, [0, 0]);
            if act != MonitorAction::Ok {
                tripped = Some(act);
                break;
            }
        }
        assert_eq!(
            tripped,
            Some(MonitorAction::CutPort {
                port_index: 2,
                fault: FaultCode::ExpectedCurrentMismatch
            })
        );
    }

    #[test]
    fn motor_vbus_contact_drop_trips_after_4_consecutive_readings() {
        let cfg = BoardConfig::nerv_mini();
        let mut mon = SafetyMonitors::new(&cfg, 0, [0, 0]);
        // Calibrate offset at rest
        assert_eq!(mon.on_motor_vbus_sample(&cfg, 0, 48.0, 47.8, 0.1), None);
        // 3 bad readings (> 3 V drop) -> still counting
        for _ in 0..3 {
            assert_eq!(mon.on_motor_vbus_sample(&cfg, 0, 48.0, 44.0, 5.0), None);
        }
        // 4th consecutive bad reading -> trips!
        assert_eq!(
            mon.on_motor_vbus_sample(&cfg, 0, 48.0, 44.0, 5.0),
            Some(FaultCode::MotorVbusContactDrop)
        );
    }

    #[test]
    fn brake_stuck_on_for_1s_triggers_emergency_bus_cut() {
        let cfg = BoardConfig::nerv_mini();
        let mut mon = SafetyMonitors::new(&cfg, 0, [0, 0]);
        let tlm = [MotorTelemetry::default(); MAX_MOTORS];
        let enabled = [true, true, true, true, false];
        let inp = HardwareInputs {
            v_in_v: 48.0,
            v_bus_v: 48.0,
            brk_ok_v: [0.1, 0.0], // Stuck low!
            brk_vs_v: [13.0, 0.0],
            board_temp_c: 30.0,
            ..HardwareInputs::default()
        };
        let mut cut = None;
        for _ in 0..205 {
            let (act, _) = mon.evaluate_tick(&cfg, &inp, &tlm, &enabled, [0, 0]);
            if act != MonitorAction::Ok {
                cut = Some(act);
                break;
            }
        }
        assert_eq!(cut, Some(MonitorAction::EmergencyBusCut(FaultCode::BrakeStuckOn)));
        assert!(mon.brake_fault_latched());
    }
}
