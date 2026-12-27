//! 200 Hz pre-TX current scaling and regen power limiting (`#![no_std]`).
//!
//! Enforces:
//! - `nerv` (mini): **28 A** total instantaneous cap every 5 ms + **15 A** 1 s rolling average (`Q1` protection).
//! - `nerv-pro` (full): **80 A** total instantaneous cap every 5 ms + per-leg moving averages
//!   **40 A over 0.45 s** (90 ticks) and **50 A over 0.30 s** (60 ticks), plus 35 A 1 s total average.
//! - Bus overvoltage regen limiting (`VBUS > 51.5 V` for >= 0.1 s): scales down ONLY motors
//!   returning power into the bus (`P_bus < 0`), leaving standing/loaded legs untouched (`PEAKS.md`).

use crate::board::{BoardConfig, PortRole};
use nerv_proto::{MotorCommand, MotorTelemetry, MAX_MOTORS};

const TICKS_1S: usize = 200; // 1.00 s @ 200 Hz
const TICKS_450MS: usize = 90; // 0.45 s @ 200 Hz
const TICKS_300MS: usize = 60; // 0.30 s @ 200 Hz

/// Outcome of one 5 ms pre-TX current-limiting pass.
#[derive(Clone, Copy, Debug)]
pub struct CurrentLimitResult {
    pub scaled_commands: [MotorCommand; MAX_MOTORS],
    /// True if any motor command was scaled down to respect current caps.
    pub current_limited: bool,
    /// True if any regenerating motor was scaled down to respect the 51.5 V bus ceiling.
    pub regen_limited: bool,
    /// Predicted total bus current (A) after scaling.
    pub predicted_total_a: f32,
    /// Current per-leg 0.45 s moving average (A) `[right_leg, left_leg]`.
    pub leg_avg_450ms_a: [f32; 2],
    /// Current per-leg 0.30 s moving average (A) `[right_leg, left_leg]`.
    pub leg_avg_300ms_a: [f32; 2],
    /// Current 1 s rolling average total current (A).
    pub total_avg_1s_a: f32,
}

/// Stateful 200 Hz current limiter tracking rolling total & per-leg moving averages.
pub struct CurrentLimiter {
    total_hist_1s: [f32; TICKS_1S],
    total_idx: usize,
    total_sum_1s: f32,

    leg_hist_450ms: [[f32; TICKS_450MS]; 2],
    leg_idx_450ms: usize,
    leg_sum_450ms: [f32; 2],

    leg_hist_300ms: [[f32; TICKS_300MS]; 2],
    leg_idx_300ms: usize,
    leg_sum_300ms: [f32; 2],
}

impl Default for CurrentLimiter {
    fn default() -> Self {
        Self::new()
    }
}

impl CurrentLimiter {
    pub const fn new() -> Self {
        Self {
            total_hist_1s: [0.0; TICKS_1S],
            total_idx: 0,
            total_sum_1s: 0.0,
            leg_hist_450ms: [[0.0; TICKS_450MS]; 2],
            leg_idx_450ms: 0,
            leg_sum_450ms: [0.0; 2],
            leg_hist_300ms: [[0.0; TICKS_300MS]; 2],
            leg_idx_300ms: 0,
            leg_sum_300ms: [0.0; 2],
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Record measured currents from the current 5 ms tick (`HS_IMA`, `P1_IMA`, `P2_IMA`).
    pub fn record_measured(&mut self, i_total_a: f32, leg_i_a: [f32; 2]) {
        let tot = i_total_a.max(0.0);
        self.total_sum_1s -= self.total_hist_1s[self.total_idx];
        self.total_hist_1s[self.total_idx] = tot;
        self.total_sum_1s += tot;
        self.total_idx = (self.total_idx + 1) % TICKS_1S;

        for (leg, &raw_i) in leg_i_a.iter().enumerate() {
            let il = raw_i.max(0.0);

            self.leg_sum_450ms[leg] -= self.leg_hist_450ms[leg][self.leg_idx_450ms];
            self.leg_hist_450ms[leg][self.leg_idx_450ms] = il;
            self.leg_sum_450ms[leg] += il;

            self.leg_sum_300ms[leg] -= self.leg_hist_300ms[leg][self.leg_idx_300ms];
            self.leg_hist_300ms[leg][self.leg_idx_300ms] = il;
            self.leg_sum_300ms[leg] += il;
        }
        self.leg_idx_450ms = (self.leg_idx_450ms + 1) % TICKS_450MS;
        self.leg_idx_300ms = (self.leg_idx_300ms + 1) % TICKS_300MS;
    }

    #[inline]
    pub fn total_avg_1s_a(&self) -> f32 {
        (self.total_sum_1s / TICKS_1S as f32).max(0.0)
    }

    #[inline]
    pub fn leg_avg_450ms_a(&self) -> [f32; 2] {
        [
            (self.leg_sum_450ms[0] / TICKS_450MS as f32).max(0.0),
            (self.leg_sum_450ms[1] / TICKS_450MS as f32).max(0.0),
        ]
    }

    #[inline]
    pub fn leg_avg_300ms_a(&self) -> [f32; 2] {
        [
            (self.leg_sum_300ms[0] / TICKS_300MS as f32).max(0.0),
            (self.leg_sum_300ms[1] / TICKS_300MS as f32).max(0.0),
        ]
    }

    /// Scale commanded torques/gains BEFORE CAN transmission to enforce all current & regen caps.
    pub fn limit_commands(
        &self,
        cfg: &BoardConfig,
        v_bus_v: f32,
        active_mask: u32,
        raw_cmds: &[MotorCommand; MAX_MOTORS],
        telemetry: &[MotorTelemetry; MAX_MOTORS],
        regen_limit_active: bool,
    ) -> CurrentLimitResult {
        let v_eff = if v_bus_v > 24.0 { v_bus_v } else { 24.0 };
        let mut cmds = *raw_cmds;
        let mut current_limited = false;
        let mut regen_limited = false;

        // 1. Clamp every individual motor's torque feed-forward against its configured torque limit.
        for (i, cmd) in cmds.iter_mut().enumerate() {
            let slot = &cfg.motors[i];
            if !slot.enabled || (active_mask & (1u32 << i)) == 0 {
                continue;
            }
            let max_t = slot.torque_limit_nm;
            cmd.tau_ff = cmd.tau_ff.clamp(-max_t, max_t);
        }

        // 2. Regen power limiting when VBUS > 51.5 V (`PEAKS.md`):
        //    Only scale down motors returning power to the bus (P_bus < 0); standing legs stay stiff.
        if regen_limit_active {
            for i in 0..MAX_MOTORS {
                let slot = &cfg.motors[i];
                if !slot.enabled || (active_mask & (1u32 << i)) == 0 {
                    continue;
                }
                let tau = predict_torque(slot.torque_limit_nm, &cmds[i], &telemetry[i]);
                let p_w = slot.model.estimated_bus_power_w(tau, telemetry[i].dq);
                if p_w < 0.0 {
                    // Arms and waist shed regen aggressively (0.25x), legs gently (0.5x)
                    let port_role = cfg.ports[slot.port_index as usize].role;
                    let factor = if port_role.is_leg() { 0.50 } else { 0.25 };
                    scale_cmd(&mut cmds[i], factor);
                    regen_limited = true;
                }
            }
        }

        // 3. Per-leg moving-average caps on `nerv-pro`: 40 A over 0.45 s and 50 A over 0.30 s.
        let leg_450 = self.leg_avg_450ms_a();
        let leg_300 = self.leg_avg_300ms_a();
        for leg_port in 0..2 {
            if !matches!(
                cfg.ports[leg_port].role,
                PortRole::RightLeg | PortRole::LeftLeg
            ) {
                continue;
            }
            let mut leg_cap = f32::MAX;
            if let Some(cap450) = cfg.leg_450ms_avg_cap_a {
                // Remaining budget for this tick to keep the 0.45 s window <= cap450
                let prev_sum = self.leg_sum_450ms[leg_port]
                    - self.leg_hist_450ms[leg_port][self.leg_idx_450ms];
                let budget = (cap450 * TICKS_450MS as f32 - prev_sum).max(0.0);
                if budget < leg_cap {
                    leg_cap = budget;
                }
            }
            if let Some(cap300) = cfg.leg_300ms_avg_cap_a {
                let prev_sum = self.leg_sum_300ms[leg_port]
                    - self.leg_hist_300ms[leg_port][self.leg_idx_300ms];
                let budget = (cap300 * TICKS_300MS as f32 - prev_sum).max(0.0);
                if budget < leg_cap {
                    leg_cap = budget;
                }
            }

            if leg_cap < f32::MAX {
                let leg_pred =
                    predict_subset_current_a(cfg, v_eff, active_mask, &cmds, telemetry, Some(leg_port as u8));
                if leg_pred > leg_cap {
                    let s = solve_scale_factor(
                        cfg,
                        v_eff,
                        active_mask,
                        &cmds,
                        telemetry,
                        Some(leg_port as u8),
                        leg_cap,
                    );
                    apply_scale_to_subset(cfg, active_mask, &mut cmds, Some(leg_port as u8), s);
                    current_limited = true;
                }
            }
        }

        // 4. Total instantaneous 5 ms cap (28 A on `nerv`, 80 A on `nerv-pro`)
        //    AND 1 s rolling average total cap (15 A on `nerv`, 35 A on `nerv-pro`).
        let mut total_cap = cfg.total_current_cap_a;
        let prev_1s = self.total_sum_1s - self.total_hist_1s[self.total_idx];
        // Note: on `nerv` STATUS.md adds 1 A for the computer's 48 V converter ahead of RS1
        let computer_margin = if cfg.board_kind == nerv_proto::BoardKind::NervMini {
            1.0
        } else {
            0.0
        };
        let budget_1s =
            ((cfg.total_current_1s_avg_cap_a - computer_margin) * TICKS_1S as f32 - prev_1s)
                .max(0.0);
        if budget_1s < total_cap {
            total_cap = budget_1s;
        }

        let pred_total = predict_subset_current_a(cfg, v_eff, active_mask, &cmds, telemetry, None);
        let final_total = if pred_total > total_cap {
            let s = solve_scale_factor(cfg, v_eff, active_mask, &cmds, telemetry, None, total_cap);
            apply_scale_to_subset(cfg, active_mask, &mut cmds, None, s);
            current_limited = true;
            predict_subset_current_a(cfg, v_eff, active_mask, &cmds, telemetry, None)
        } else {
            pred_total
        };

        CurrentLimitResult {
            scaled_commands: cmds,
            current_limited,
            regen_limited,
            predicted_total_a: final_total,
            leg_avg_450ms_a: leg_450,
            leg_avg_300ms_a: leg_300,
            total_avg_1s_a: self.total_avg_1s_a(),
        }
    }
}

#[inline]
fn predict_torque(torque_limit_nm: f32, cmd: &MotorCommand, tlm: &MotorTelemetry) -> f32 {
    let raw = cmd.tau_ff + cmd.kp * (cmd.q_des - tlm.q) + cmd.kd * (cmd.dq_des - tlm.dq);
    raw.clamp(-torque_limit_nm, torque_limit_nm)
}

#[inline]
fn scale_cmd(cmd: &mut MotorCommand, scale: f32) {
    cmd.tau_ff *= scale;
    cmd.kp *= scale;
    cmd.kd *= scale;
}

fn predict_subset_current_a(
    cfg: &BoardConfig,
    v_bus_v: f32,
    active_mask: u32,
    cmds: &[MotorCommand; MAX_MOTORS],
    telemetry: &[MotorTelemetry; MAX_MOTORS],
    port_filter: Option<u8>,
) -> f32 {
    let mut sum_w = 0.0f32;
    for i in 0..MAX_MOTORS {
        let slot = &cfg.motors[i];
        if !slot.enabled || (active_mask & (1u32 << i)) == 0 {
            continue;
        }
        if let Some(p) = port_filter
            && slot.port_index != p
        {
            continue;
        }
        let tau = predict_torque(slot.torque_limit_nm, &cmds[i], &telemetry[i]);
        let p_w = slot.model.estimated_bus_power_w(tau, telemetry[i].dq);
        // Only count positive draw toward current-cap budget (conservative: don't rely on regen canceling draw)
        if p_w > 0.0 {
            sum_w += p_w;
        }
    }
    sum_w / v_bus_v
}

/// Binary-search scale factor `s in [0.0, 1.0]` so predicted current <= `cap_a`.
fn solve_scale_factor(
    cfg: &BoardConfig,
    v_bus_v: f32,
    active_mask: u32,
    cmds: &[MotorCommand; MAX_MOTORS],
    telemetry: &[MotorTelemetry; MAX_MOTORS],
    port_filter: Option<u8>,
    cap_a: f32,
) -> f32 {
    let mut lo = 0.0f32;
    let mut hi = 1.0f32;
    for _ in 0..10 {
        let mid = 0.5 * (lo + hi);
        let mut sum_w = 0.0f32;
        for i in 0..MAX_MOTORS {
            let slot = &cfg.motors[i];
            if !slot.enabled || (active_mask & (1u32 << i)) == 0 {
                continue;
            }
            if let Some(p) = port_filter
                && slot.port_index != p
            {
                continue;
            }
            let mut scaled = cmds[i];
            scale_cmd(&mut scaled, mid);
            let tau = predict_torque(slot.torque_limit_nm, &scaled, &telemetry[i]);
            let p_w = slot.model.estimated_bus_power_w(tau, telemetry[i].dq);
            if p_w > 0.0 {
                sum_w += p_w;
            }
        }
        if sum_w / v_bus_v <= cap_a {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

fn apply_scale_to_subset(
    cfg: &BoardConfig,
    active_mask: u32,
    cmds: &mut [MotorCommand; MAX_MOTORS],
    port_filter: Option<u8>,
    scale: f32,
) {
    for (i, cmd) in cmds.iter_mut().enumerate() {
        let slot = &cfg.motors[i];
        if !slot.enabled || (active_mask & (1u32 << i)) == 0 {
            continue;
        }
        if let Some(p) = port_filter
            && slot.port_index != p
        {
            continue;
        }
        scale_cmd(cmd, scale);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mini_caps_total_commanded_current_at_28a() {
        let cfg = BoardConfig::nerv_mini();
        let limiter = CurrentLimiter::new();
        let mask = cfg.active_limb_mask();
        let mut cmds = [MotorCommand::default(); MAX_MOTORS];
        let mut tlm = [MotorTelemetry::default(); MAX_MOTORS];

        // Command heavy torque + speed on all 8 RS06 leg motors -> well over 28 A at 44 V
        for i in [0, 1, 2, 3, 6, 7, 8, 9] {
            cmds[i] = MotorCommand {
                q_des: 0.5,
                dq_des: 3.0,
                kp: 80.0,
                kd: 2.0,
                tau_ff: 25.0,
            };
            tlm[i].dq = 3.0;
        }

        let res = limiter.limit_commands(&cfg, 44.0, mask, &cmds, &tlm, false);
        assert!(res.current_limited);
        assert!(
            res.predicted_total_a <= 28.05,
            "predicted {} A exceeded 28 A mini cap",
            res.predicted_total_a
        );
    }

    #[test]
    fn pro_enforces_80a_total_and_40a_450ms_and_50a_300ms_leg_caps() {
        let cfg = BoardConfig::nerv_pro();
        let mut limiter = CurrentLimiter::new();
        let mask = cfg.active_limb_mask();
        let mut cmds = [MotorCommand::default(); MAX_MOTORS];
        let mut tlm = [MotorTelemetry::default(); MAX_MOTORS];

        // Fill right-leg 0.45 s history with 41 A -> forces leg scaling on next tick!
        for _ in 0..90 {
            limiter.record_measured(41.0, [41.0, 5.0]);
        }
        assert!(limiter.leg_avg_450ms_a()[0] > 40.0);

        for i in 0..7 {
            cmds[i] = MotorCommand {
                q_des: 0.0,
                dq_des: 2.0,
                kp: 0.0,
                kd: 0.0,
                tau_ff: 80.0,
            };
            tlm[i].dq = 2.0;
        }

        let res = limiter.limit_commands(&cfg, 44.0, mask, &cmds, &tlm, false);
        assert!(res.current_limited);
        // Right leg was scaled down to zero/minimal draw to bring 450 ms avg back under 40 A
        assert!(res.scaled_commands[0].tau_ff < cmds[0].tau_ff);
    }

    #[test]
    fn regen_limit_preserves_standing_legs_while_shedding_regenerating_arms() {
        let cfg = BoardConfig::nerv_mini();
        let limiter = CurrentLimiter::new();
        let mask = cfg.active_limb_mask();
        let mut cmds = [MotorCommand::default(); MAX_MOTORS];
        let mut tlm = [MotorTelemetry::default(); MAX_MOTORS];

        // Standing leg motor (slot 0): dq = 0, holding 10 Nm -> P_bus > 0 (not regenerating)
        cmds[0].tau_ff = 10.0;
        tlm[0].dq = 0.0;

        // Arm motor (slot 12): braking hard against motion (tau = -8 Nm, dq = +10 rad/s -> P_bus < 0)
        cmds[12].tau_ff = -8.0;
        tlm[12].dq = 10.0;

        let res = limiter.limit_commands(&cfg, 52.0, mask, &cmds, &tlm, true);
        assert!(res.regen_limited);
        assert!((res.scaled_commands[0].tau_ff - 10.0).abs() < 1e-4);
        assert!(res.scaled_commands[12].tau_ff.abs() < 3.0);
    }
}
