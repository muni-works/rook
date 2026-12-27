//! Pre-enable motor parameter write & readback verification gate (`#![no_std]`).
//!
//! Enforces `MOTOR-TIMEOUT.md`, `MINI-POWER.md`, and `electronics/nerv/STATUS.md`:
//! Before ANY motor is enabled, EVERY active motor must sequentially pass:
//! 1. Stop (`Type 4`)
//! 2. Write & read back `limit_torque` (`0x700B`)
//! 3. Write & read back `limit_spd` (`0x7017`)
//! 4. Write & read back `canTimeout` (`0x7028`, e.g. `400` = 20 ms)
//! 5. Write & read back factory `damper` (`0x702A = 0`)
//! 6. Poll initial position (`MIT` zero-gain) so the first active command holds current pose!
//!
//! If ANY single motor fails to answer or mismatches ANY readback, **zero** motors are enabled!

use crate::board::{BoardConfig, REQUIRED_MOTOR_DAMPER_SETTING};
use crate::io::CanBusTx;
use nerv_proto::robstride::{
    can_timeout_ticks_from_ms, encode_enable, encode_mit_cmd, encode_read_param, encode_stop,
    encode_write_param_f32, encode_write_param_u32, MotorFeedback, ParamReply, PARAM_CAN_TIMEOUT,
    PARAM_DAMPER, PARAM_LIMIT_SPD, PARAM_LIMIT_TORQUE,
};
use nerv_proto::MAX_MOTORS;

const PER_STEP_TIMEOUT_MS: u64 = 150;
const FLOAT_READBACK_TOL: f32 = 1e-2;

/// Overall status of [`MotorSetupGate`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetupStatus {
    InProgress,
    AllVerifiedAndEnabled,
    Failed { slot: u8 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MotorStage {
    Pending,
    WaitTorqueReadback,
    WaitSpeedReadback,
    WaitTimeoutReadback,
    WaitDamperReadback,
    WaitInitialPos,
    Verified,
    Failed,
}

/// Deterministic state machine verifying all active motors before issuing Type-3 Enable.
pub struct MotorSetupGate {
    stages: [MotorStage; MAX_MOTORS],
    stage_started_ms: [u64; MAX_MOTORS],
    initial_pos_rad: [f32; MAX_MOTORS],
    enables_sent: bool,
}

impl Default for MotorSetupGate {
    fn default() -> Self {
        Self::new()
    }
}

impl MotorSetupGate {
    pub const fn new() -> Self {
        Self {
            stages: [MotorStage::Pending; MAX_MOTORS],
            stage_started_ms: [0; MAX_MOTORS],
            initial_pos_rad: [0.0; MAX_MOTORS],
            enables_sent: false,
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }

    pub fn initial_positions(&self) -> &[f32; MAX_MOTORS] {
        &self.initial_pos_rad
    }

    /// Feed a decoded Type-17 parameter read reply from CAN bus `bus`.
    pub fn on_param_reply(&mut self, cfg: &BoardConfig, bus: u8, reply: ParamReply, now_ms: u64, tx: &mut CanBusTx) {
        let Some(slot_idx) = find_slot(cfg, bus, reply.motor_id) else {
            return;
        };
        let slot = &cfg.motors[slot_idx];
        match self.stages[slot_idx] {
            MotorStage::WaitTorqueReadback if reply.index == PARAM_LIMIT_TORQUE => {
                if reply.ok && (reply.as_f32() - slot.torque_limit_nm).abs() <= FLOAT_READBACK_TOL {
                    tx.push(bus, encode_write_param_f32(slot.can_id, PARAM_LIMIT_SPD, slot.speed_limit_rad_s));
                    tx.push(bus, encode_read_param(slot.can_id, PARAM_LIMIT_SPD));
                    self.stages[slot_idx] = MotorStage::WaitSpeedReadback;
                    self.stage_started_ms[slot_idx] = now_ms;
                } else {
                    self.stages[slot_idx] = MotorStage::Failed;
                }
            }
            MotorStage::WaitSpeedReadback if reply.index == PARAM_LIMIT_SPD => {
                if reply.ok && (reply.as_f32() - slot.speed_limit_rad_s).abs() <= FLOAT_READBACK_TOL {
                    let ticks = can_timeout_ticks_from_ms(slot.can_timeout_ms);
                    tx.push(bus, encode_write_param_u32(slot.can_id, PARAM_CAN_TIMEOUT, ticks));
                    tx.push(bus, encode_read_param(slot.can_id, PARAM_CAN_TIMEOUT));
                    self.stages[slot_idx] = MotorStage::WaitTimeoutReadback;
                    self.stage_started_ms[slot_idx] = now_ms;
                } else {
                    self.stages[slot_idx] = MotorStage::Failed;
                }
            }
            MotorStage::WaitTimeoutReadback if reply.index == PARAM_CAN_TIMEOUT => {
                let expected = can_timeout_ticks_from_ms(slot.can_timeout_ms);
                if reply.ok && reply.raw_u32 == expected {
                    tx.push(
                        bus,
                        encode_write_param_u32(slot.can_id, PARAM_DAMPER, REQUIRED_MOTOR_DAMPER_SETTING),
                    );
                    tx.push(bus, encode_read_param(slot.can_id, PARAM_DAMPER));
                    self.stages[slot_idx] = MotorStage::WaitDamperReadback;
                    self.stage_started_ms[slot_idx] = now_ms;
                } else {
                    self.stages[slot_idx] = MotorStage::Failed;
                }
            }
            MotorStage::WaitDamperReadback if reply.index == PARAM_DAMPER => {
                if reply.ok && reply.raw_u32 == REQUIRED_MOTOR_DAMPER_SETTING {
                    // Poll current position with zero-gain MIT frame
                    tx.push(
                        bus,
                        encode_mit_cmd(slot.can_id, slot.model, 0.0, 0.0, 0.0, 0.0, 0.0),
                    );
                    self.stages[slot_idx] = MotorStage::WaitInitialPos;
                    self.stage_started_ms[slot_idx] = now_ms;
                } else {
                    self.stages[slot_idx] = MotorStage::Failed;
                }
            }
            _ => {}
        }
    }

    /// Feed a decoded Type-2 feedback frame from CAN bus `bus` during setup.
    pub fn on_feedback(&mut self, cfg: &BoardConfig, bus: u8, fb: MotorFeedback) {
        let Some(slot_idx) = find_slot(cfg, bus, fb.motor_id) else {
            return;
        };
        if self.stages[slot_idx] == MotorStage::WaitInitialPos {
            if fb.fault_bits != 0 {
                self.stages[slot_idx] = MotorStage::Failed;
            } else {
                self.initial_pos_rad[slot_idx] = fb.pos_rad;
                self.stages[slot_idx] = MotorStage::Verified;
            }
        }
    }

    /// Advance the setup gate by one tick. Emits Stop + parameter writes for pending motors,
    /// checks timeouts, and emits Type-3 Enable ONLY once 100% of active motors are [`MotorStage::Verified`].
    pub fn tick(&mut self, cfg: &BoardConfig, now_ms: u64, tx: &mut CanBusTx) -> SetupStatus {
        let mut all_verified = true;

        // Kick off up to 1 pending motor per bus per tick so CAN TX queues never overflow!
        let mut bus_started = [false; 5];

        for i in 0..MAX_MOTORS {
            let slot = &cfg.motors[i];
            if !slot.enabled {
                continue;
            }
            let bus = slot.port_index as usize;
            match self.stages[i] {
                MotorStage::Pending => {
                    all_verified = false;
                    if !bus_started[bus] {
                        bus_started[bus] = true;
                        tx.push(slot.port_index, encode_stop(slot.can_id, false));
                        tx.push(
                            slot.port_index,
                            encode_write_param_f32(slot.can_id, PARAM_LIMIT_TORQUE, slot.torque_limit_nm),
                        );
                        tx.push(
                            slot.port_index,
                            encode_read_param(slot.can_id, PARAM_LIMIT_TORQUE),
                        );
                        self.stages[i] = MotorStage::WaitTorqueReadback;
                        self.stage_started_ms[i] = now_ms;
                    }
                }
                MotorStage::WaitTorqueReadback
                | MotorStage::WaitSpeedReadback
                | MotorStage::WaitTimeoutReadback
                | MotorStage::WaitDamperReadback
                | MotorStage::WaitInitialPos => {
                    all_verified = false;
                    if now_ms.saturating_sub(self.stage_started_ms[i]) > PER_STEP_TIMEOUT_MS {
                        self.stages[i] = MotorStage::Failed;
                        return SetupStatus::Failed { slot: i as u8 };
                    }
                }
                MotorStage::Verified => {}
                MotorStage::Failed => {
                    return SetupStatus::Failed { slot: i as u8 };
                }
            }
        }

        if all_verified {
            if !self.enables_sent {
                for i in 0..MAX_MOTORS {
                    let slot = &cfg.motors[i];
                    if slot.enabled {
                        tx.push(slot.port_index, encode_enable(slot.can_id));
                    }
                }
                self.enables_sent = true;
            }
            SetupStatus::AllVerifiedAndEnabled
        } else {
            SetupStatus::InProgress
        }
    }
}

fn find_slot(cfg: &BoardConfig, bus: u8, can_id: u8) -> Option<usize> {
    for i in 0..MAX_MOTORS {
        let s = &cfg.motors[i];
        if s.enabled && s.port_index == bus && s.can_id == can_id {
            return Some(i);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use nerv_proto::robstride::COMM_TYPE_ENABLE;

    #[test]
    fn mismatch_on_any_single_motor_prevents_enabling_any_motor() {
        let mut cfg = BoardConfig::nerv_mini();
        // Keep only 2 motors active for a tight test
        for i in 2..MAX_MOTORS {
            cfg.motors[i].enabled = false;
        }
        let mut gate = MotorSetupGate::new();
        let mut tx = CanBusTx::new();

        assert_eq!(gate.tick(&cfg, 0, &mut tx), SetupStatus::InProgress);
        // Motor 0 answers wrong torque limit (99.0 instead of 26.0)
        tx.clear();
        gate.on_param_reply(
            &cfg,
            0,
            ParamReply {
                motor_id: 1,
                index: PARAM_LIMIT_TORQUE,
                ok: true,
                raw_u32: 99.0f32.to_bits(),
            },
            5,
            &mut tx,
        );
        assert_eq!(gate.tick(&cfg, 5, &mut tx), SetupStatus::Failed { slot: 0 });
        // Verify ZERO Enable frames were emitted!
        assert!(!tx.as_slice().iter().any(|f| f.frame.comm_type() == COMM_TYPE_ENABLE));
    }

    #[test]
    fn all_four_param_readbacks_and_initial_pos_required_before_enable() {
        let mut cfg = BoardConfig::nerv_mini();
        for i in 1..MAX_MOTORS {
            cfg.motors[i].enabled = false;
        }
        let slot = cfg.motors[0];
        let mut gate = MotorSetupGate::new();
        let mut tx = CanBusTx::new();

        assert_eq!(gate.tick(&cfg, 0, &mut tx), SetupStatus::InProgress);
        assert!(!tx.as_slice().iter().any(|f| f.frame.comm_type() == COMM_TYPE_ENABLE));

        // 1. Torque limit readback
        tx.clear();
        gate.on_param_reply(
            &cfg,
            0,
            ParamReply {
                motor_id: slot.can_id,
                index: PARAM_LIMIT_TORQUE,
                ok: true,
                raw_u32: slot.torque_limit_nm.to_bits(),
            },
            5,
            &mut tx,
        );
        // 2. Speed limit readback
        gate.on_param_reply(
            &cfg,
            0,
            ParamReply {
                motor_id: slot.can_id,
                index: PARAM_LIMIT_SPD,
                ok: true,
                raw_u32: slot.speed_limit_rad_s.to_bits(),
            },
            10,
            &mut tx,
        );
        // 3. CAN timeout readback
        gate.on_param_reply(
            &cfg,
            0,
            ParamReply {
                motor_id: slot.can_id,
                index: PARAM_CAN_TIMEOUT,
                ok: true,
                raw_u32: can_timeout_ticks_from_ms(slot.can_timeout_ms),
            },
            15,
            &mut tx,
        );
        // 4. Factory damper readback (0x702A == 0)
        gate.on_param_reply(
            &cfg,
            0,
            ParamReply {
                motor_id: slot.can_id,
                index: PARAM_DAMPER,
                ok: true,
                raw_u32: 0,
            },
            20,
            &mut tx,
        );
        assert_eq!(gate.tick(&cfg, 20, &mut tx), SetupStatus::InProgress);

        // 5. Initial position feedback
        gate.on_feedback(
            &cfg,
            0,
            MotorFeedback {
                motor_id: slot.can_id,
                pos_rad: 0.42,
                vel_rad_s: 0.0,
                tau_nm: 0.0,
                temp_deci_c: 250,
                fault_bits: 0,
                mode: 0,
            },
        );
        tx.clear();
        assert_eq!(gate.tick(&cfg, 25, &mut tx), SetupStatus::AllVerifiedAndEnabled);
        assert!(tx.as_slice().iter().any(|f| f.frame.comm_type() == COMM_TYPE_ENABLE));
        assert!((gate.initial_positions()[0] - 0.42).abs() < 1e-6);
    }
}
