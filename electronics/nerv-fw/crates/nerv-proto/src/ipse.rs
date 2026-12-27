//! Host-side projection helpers for seamless integration with Ipse (`ipse-pons`).
//!
//! `ipse-pons::body::BodyState` represents every robot morphology using flat
//! 32-slot arrays (`q`, `dq`, `tau`, `temp`), body-frame IMU (`gyro`, `acc`),
//! bus voltage (`voltage`), and a `schema` + active joint count (`joints`).
//!
//! [`IpseBodySnapshot`] projects a [`NervToHead`] frame into that exact shape
//! without pulling any host/OS dependencies into this `#![no_std]` crate.

use crate::wire::{
    BoardKind, HeadToNerv, MotorCommand, NervToHead, SafetyStateWire, MAX_MOTORS, head_flags,
};

/// Stable Ipse morphology schema IDs for rook mini and rook full.
pub const SCHEMA_ROOK_MINI_V1: u32 = u32::from_le_bytes(*b"RKM1");
pub const SCHEMA_ROOK_FULL_V1: u32 = u32::from_le_bytes(*b"RKF1");

/// Morphology-neutral snapshot matching `ipse-pons::body::BodyState` layout (`MAX_JOINTS = 32`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IpseBodySnapshot {
    pub stamp_us: u64,
    pub schema: u32,
    pub joints: u16,
    pub q: [f32; MAX_MOTORS],
    pub dq: [f32; MAX_MOTORS],
    pub tau: [f32; MAX_MOTORS],
    pub temp_c: [f32; MAX_MOTORS],
    pub gyro: [f32; 3],
    pub acc: [f32; 3],
    pub bus_voltage_v: f32,
    pub board_temp_c: f32,
    pub bus_up: bool,
}

impl IpseBodySnapshot {
    /// Convert a decoded [`NervToHead`] telemetry frame into an Ipse-compatible body snapshot.
    pub fn from_telemetry(tlm: &NervToHead) -> Self {
        let mut q = [0.0f32; MAX_MOTORS];
        let mut dq = [0.0f32; MAX_MOTORS];
        let mut tau = [0.0f32; MAX_MOTORS];
        let mut temp_c = [0.0f32; MAX_MOTORS];
        for i in 0..MAX_MOTORS {
            q[i] = tlm.motors[i].q;
            dq[i] = tlm.motors[i].dq;
            tau[i] = tlm.motors[i].tau;
            temp_c[i] = tlm.motors[i].temp_deci_c as f32 * 0.1;
        }
        let schema = match tlm.board_kind {
            BoardKind::NervMini => SCHEMA_ROOK_MINI_V1,
            BoardKind::NervPro => SCHEMA_ROOK_FULL_V1,
        };
        let joints = tlm.active_limb_mask.count_ones() as u16;
        let bus_up = tlm.safety_state == SafetyStateWire::Running;

        Self {
            stamp_us: tlm.nerv_timestamp_us,
            schema,
            joints,
            q,
            dq,
            tau,
            temp_c,
            gyro: tlm.imu_gyro_rad_s,
            acc: tlm.imu_accel_m_s2,
            bus_voltage_v: tlm.v_bus_mv as f32 * 0.001,
            board_temp_c: tlm.board_temp_deci_c as f32 * 0.1,
            bus_up,
        }
    }
}

/// Build a [`HeadToNerv`] frame from an Ipse-style sparse `(joint_idx, q_des)` target list
/// (mirroring `ipse-pons::joint_cmd::JointTargets`) plus safe-direction [`crate::head_flags`].
pub fn head_command_from_joint_targets(
    seq: u32,
    host_timestamp_us: u64,
    targets: &[(u8, f32)],
    kp: f32,
    kd: f32,
    cmd_flags: u32,
) -> HeadToNerv {
    let mut cmd = HeadToNerv {
        seq,
        host_timestamp_us,
        active_limb_mask: 0,
        cmd_flags: cmd_flags & head_flags::VALID_MASK,
        motors: [MotorCommand::default(); MAX_MOTORS],
    };
    for &(idx, q_des) in targets {
        let i = idx as usize;
        if i < MAX_MOTORS {
            cmd.active_limb_mask |= 1u32 << i;
            cmd.motors[i] = MotorCommand {
                q_des,
                dq_des: 0.0,
                kp,
                kd,
                tau_ff: 0.0,
            };
        }
    }
    cmd
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipse_projection_maps_31_full_joints_and_imu() {
        let mut tlm = NervToHead {
            nerv_timestamp_us: 123_456,
            board_kind: BoardKind::NervPro,
            safety_state: SafetyStateWire::Running,
            active_limb_mask: (1u32 << 31) - 1,
            v_bus_mv: 48_500,
            board_temp_deci_c: 365,
            imu_gyro_rad_s: [0.1, 0.2, 0.3],
            imu_accel_m_s2: [0.0, 0.0, -9.81],
            ..NervToHead::default()
        };
        tlm.motors[4].q = 1.25;
        tlm.motors[4].temp_deci_c = 550;

        let snap = IpseBodySnapshot::from_telemetry(&tlm);
        assert_eq!(snap.schema, SCHEMA_ROOK_FULL_V1);
        assert_eq!(snap.joints, 31);
        assert!(snap.bus_up);
        assert!((snap.q[4] - 1.25).abs() < 1e-6);
        assert!((snap.temp_c[4] - 55.0).abs() < 1e-4);
        assert!((snap.bus_voltage_v - 48.5).abs() < 1e-4);
        assert!((snap.board_temp_c - 36.5).abs() < 1e-4);
    }

    #[test]
    fn sparse_joint_targets_build_valid_head_command() {
        let cmd = head_command_from_joint_targets(
            7,
            5000,
            &[(2, -1.2), (3, 0.4)],
            20.0,
            1.0,
            head_flags::FAN_ADVISORY_ON,
        );
        assert_eq!(cmd.active_limb_mask, (1 << 2) | (1 << 3));
        assert_eq!(cmd.cmd_flags, head_flags::FAN_ADVISORY_ON);
        assert!((cmd.motors[2].q_des - (-1.2)).abs() < 1e-6);
        assert!((cmd.motors[3].kp - 20.0).abs() < 1e-6);
    }
}
