//! RobStride Classic CAN 2.0B (29-bit extended ID, 1 Mbit/s) codec.
//!
//! Matches RobStride private protocol communication types 1, 2, 3, 4, 6, 17, 18
//! verified against `mini/arm/build/measure/robstride.py`, `MOTOR-TIMEOUT.md`,
//! `MINI-POWER.md`, `PEAKS.md`, and `electronics/nerv/STATUS.md`.

use core::f32::consts::PI;

/// Default host CAN ID used in RobStride extended arbitration IDs.
pub const HOST_CAN_ID: u8 = 0xFD;

/// Position range for MIT operation control: ±4π rad.
pub const P_MAX_RAD: f32 = 4.0 * PI;

/// RobStride parameter index: torque limit (`f32`, N·m). Write & read back before enable!
pub const PARAM_LIMIT_TORQUE: u16 = 0x700B;
/// RobStride parameter index: speed limit (`f32`, rad/s). Write & read back before enable!
pub const PARAM_LIMIT_SPD: u16 = 0x7017;
/// RobStride parameter index: motor's own bus voltage (`f32`, V, read-only).
pub const PARAM_VBUS: u16 = 0x701C;
/// RobStride parameter index: CAN watchdog timeout (`u32`, 20000 = 1 s; 400 = 20 ms, 2000 = 100 ms).
pub const PARAM_CAN_TIMEOUT: u16 = 0x7028;
/// RobStride parameter index: factory unpowered damper (`u8`/`u32`; `0` = enabled, `1` = disabled).
pub const PARAM_DAMPER: u16 = 0x702A;

/// Communication types (bits 28..24 of 29-bit extended CAN ID).
pub const COMM_TYPE_MIT_CMD: u8 = 0x01;
pub const COMM_TYPE_FEEDBACK: u8 = 0x02;
pub const COMM_TYPE_ENABLE: u8 = 0x03;
pub const COMM_TYPE_STOP: u8 = 0x04;
pub const COMM_TYPE_SET_ZERO: u8 = 0x06;
pub const COMM_TYPE_READ_PARAM: u8 = 0x11;
pub const COMM_TYPE_WRITE_PARAM: u8 = 0x12;

/// RobStride feedback mode bits (bits 23..22 of type-2 feedback ID).
pub const MODE_RESET: u8 = 0;
pub const MODE_CALIBRATION: u8 = 1;
pub const MODE_RUN: u8 = 2;

/// Zero-dependency Classic CAN 2.0B extended-ID frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CanFrame {
    /// 29-bit extended arbitration ID.
    pub id: u32,
    pub len: u8,
    pub data: [u8; 8],
}

impl CanFrame {
    pub const fn extended(id: u32, data: [u8; 8]) -> Self {
        Self {
            id: id & 0x1FFF_FFFF,
            len: 8,
            data,
        }
    }

    #[inline]
    pub const fn comm_type(&self) -> u8 {
        ((self.id >> 24) & 0x1F) as u8
    }
}

/// Supported RobStride actuator models on rook mini and rook full.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotorModel {
    Rs00,
    Rs02,
    Rs03,
    Rs04,
    Rs05,
    Rs06,
    El05,
}

/// Electrical & scaling parameters for a [`MotorModel`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModelSpec {
    /// MIT torque range ±t_max (N·m).
    pub t_max: f32,
    /// MIT velocity range ±v_max (rad/s).
    pub v_max: f32,
    /// MIT position gain range 0..kp_max.
    pub kp_max: f32,
    /// MIT velocity gain range 0..kd_max.
    pub kd_max: f32,
    /// Winding copper-loss coefficient `k_w` (W / (N·m)²), so `P_cu = k_w * tau^2`.
    /// Formula from `full/size.ts:16` & `mini/power/split.ts:3`:
    /// `k_w = 1.5 * R_phase / Kt^2 * 1.3` (hot winding ×1.3).
    pub winding_loss_w_per_nm2: f32,
    /// Approximate idle electronics power per motor (W), from RobStride 18 mA standby spec (~0.9 W).
    pub idle_power_w: f32,
}

impl MotorModel {
    pub const fn spec(self) -> ModelSpec {
        match self {
            Self::Rs00 => ModelSpec {
                t_max: 14.0,
                v_max: 33.0,
                kp_max: 500.0,
                kd_max: 5.0,
                // Source: `full/size.ts:19` & `mini/power/split.ts:3` (`R = 1.5 Ω, Kt = 1.48` -> 1.33537);
                // rounded to `1.335` in `electronics/nerv/PEAKS.md:107`.
                winding_loss_w_per_nm2: 1.33537,
                idle_power_w: 0.9,
            },
            Self::Rs02 => ModelSpec {
                t_max: 17.0,
                v_max: 44.0,
                kp_max: 500.0,
                kd_max: 5.0,
                // Source: `mini/power/split.ts:3` (`R = 0.55 Ω, Kt = 1.22` -> 0.72057);
                // rounded to `0.721` in `electronics/nerv/PEAKS.md:107`.
                winding_loss_w_per_nm2: 0.72057,
                idle_power_w: 0.9,
            },
            Self::Rs03 => ModelSpec {
                t_max: 60.0,
                v_max: 20.0,
                kp_max: 5000.0,
                kd_max: 100.0,
                // Source: `full/size.ts:18` & `mini/power/split.ts:3` (`R = 0.39 Ω, Kt = 2.36` -> 0.13654).
                winding_loss_w_per_nm2: 0.13654,
                idle_power_w: 1.2,
            },
            Self::Rs04 => ModelSpec {
                t_max: 120.0,
                v_max: 15.0,
                kp_max: 5000.0,
                kd_max: 100.0,
                // Source: `full/size.ts:18` & `mini/power/split.ts:3` (`R = 0.16 Ω, Kt = 2.1` -> 0.07075);
                // matches `0.0708` in `full/heat/pelvis.ts:2` & `full/heat/cycle.ts:6`.
                winding_loss_w_per_nm2: 0.07075,
                idle_power_w: 1.5,
            },
            Self::Rs05 => ModelSpec {
                t_max: 5.5,
                v_max: 50.0,
                kp_max: 500.0,
                kd_max: 5.0,
                // Source: `mini/head/neck/PLUS-WIRE.md:86,105,107` (`R_LL = 2.72 Ω` EL05 proxy ->
                // `R_phase = 1.36 Ω`, `Kt ≈ 0.67` from 1.5 A phase ≈ 1.0 N·m -> 5.908; unconfirmed,
                // neck motors run on head USB-CAN rather than nerv CAN).
                winding_loss_w_per_nm2: 5.908,
                idle_power_w: 0.8,
            },
            Self::Rs06 => ModelSpec {
                t_max: 36.0,
                v_max: 50.0,
                kp_max: 500.0,
                kd_max: 5.0,
                // Source: `full/size.ts:19` & `mini/power/split.ts:3` (`R = 0.23 Ω, Kt = 1.09` -> 0.37749);
                // rounded to `0.377` in `electronics/nerv/PEAKS.md:107`.
                winding_loss_w_per_nm2: 0.37749,
                idle_power_w: 1.0,
            },
            Self::El05 => ModelSpec {
                t_max: 6.0,
                v_max: 50.0,
                kp_max: 500.0,
                kd_max: 5.0,
                // Source: `mini/arm/study/layout/SHEET.md:720` & `mini/head/neck/PLUS-WIRE.md:86,107`
                // (`R_LL = 2.72 Ω` -> `R_phase = 1.36 Ω`, `Kt = 0.94` -> 3.0007; unmeasured).
                winding_loss_w_per_nm2: 3.0007,
                idle_power_w: 0.8,
            },
        }
    }

    /// Estimate electrical power drawn from `VBUS48` by this motor (positive = drawing,
    /// negative = regenerating back into bus).
    pub fn estimated_bus_power_w(self, tau_nm: f32, dq_rad_s: f32) -> f32 {
        let s = self.spec();
        let mech = tau_nm * dq_rad_s;
        let copper = s.winding_loss_w_per_nm2 * tau_nm * tau_nm;
        // Driver/gearbox efficiency ~90% when regenerating (PEAKS.md) and ~85% driving
        if mech >= 0.0 {
            mech / 0.85 + copper + s.idle_power_w
        } else {
            mech * 0.90 + copper + s.idle_power_w
        }
    }
}

/// Decoded Type-2 feedback frame from a RobStride motor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotorFeedback {
    pub motor_id: u8,
    pub pos_rad: f32,
    pub vel_rad_s: f32,
    pub tau_nm: f32,
    /// Temperature in 0.1 °C (raw big-endian `u16` directly from motor).
    pub temp_deci_c: i16,
    /// Bits 21..16 fault flags (0 = healthy).
    pub fault_bits: u8,
    /// Bits 23..22 operating mode (0 = reset, 1 = cal, 2 = run).
    pub mode: u8,
}

/// Typed RobStride parameter value for Type-17/18 frames.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ParamValue {
    U32(u32),
    F32(f32),
}

/// Decoded Type-17 parameter read reply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamReply {
    pub motor_id: u8,
    pub index: u16,
    /// `true` iff bits 23..16 of the reply CAN ID are `0x00` (success).
    pub ok: bool,
    pub raw_u32: u32,
}

impl ParamReply {
    #[inline]
    pub fn as_f32(&self) -> f32 {
        f32::from_bits(self.raw_u32)
    }
}

#[inline]
fn float_to_u16(x: f32, lo: f32, hi: f32) -> u16 {
    let clamped = if x < lo {
        lo
    } else if x > hi {
        hi
    } else {
        x
    };
    let norm = (clamped - lo) / (hi - lo);
    let scaled = norm * 65535.0;
    if scaled <= 0.0 {
        0
    } else if scaled >= 65535.0 {
        65535
    } else {
        scaled as u16
    }
}

#[inline]
fn u16_to_float(v: u16, lo: f32, hi: f32) -> f32 {
    lo + (v as f32 / 65535.0) * (hi - lo)
}

#[inline]
const fn build_id(comm_type: u8, mid16: u16, motor_id: u8) -> u32 {
    ((comm_type as u32) << 24) | ((mid16 as u32) << 8) | (motor_id as u32)
}

/// Encode a Type-1 MIT operation control command frame.
pub fn encode_mit_cmd(
    motor_id: u8,
    model: MotorModel,
    pos_rad: f32,
    vel_rad_s: f32,
    kp: f32,
    kd: f32,
    tau_ff_nm: f32,
) -> CanFrame {
    let spec = model.spec();
    let tau_u16 = float_to_u16(tau_ff_nm, -spec.t_max, spec.t_max);
    let p_u16 = float_to_u16(pos_rad, -P_MAX_RAD, P_MAX_RAD);
    let v_u16 = float_to_u16(vel_rad_s, -spec.v_max, spec.v_max);
    let kp_u16 = float_to_u16(kp, 0.0, spec.kp_max);
    let kd_u16 = float_to_u16(kd, 0.0, spec.kd_max);

    let mut data = [0u8; 8];
    data[0..2].copy_from_slice(&p_u16.to_be_bytes());
    data[2..4].copy_from_slice(&v_u16.to_be_bytes());
    data[4..6].copy_from_slice(&kp_u16.to_be_bytes());
    data[6..8].copy_from_slice(&kd_u16.to_be_bytes());
    CanFrame::extended(build_id(COMM_TYPE_MIT_CMD, tau_u16, motor_id), data)
}

/// Encode a Type-3 Enable Motor frame.
pub const fn encode_enable(motor_id: u8) -> CanFrame {
    CanFrame::extended(build_id(COMM_TYPE_ENABLE, HOST_CAN_ID as u16, motor_id), [0; 8])
}

/// Encode a Type-4 Stop Motor frame (`clear_fault = true` clears latched motor faults).
pub const fn encode_stop(motor_id: u8, clear_fault: bool) -> CanFrame {
    let mut data = [0u8; 8];
    data[0] = if clear_fault { 1 } else { 0 };
    CanFrame::extended(build_id(COMM_TYPE_STOP, HOST_CAN_ID as u16, motor_id), data)
}

/// Encode a Type-6 Set Mechanical Zero frame (motor must be stopped).
pub const fn encode_set_zero(motor_id: u8) -> CanFrame {
    let mut data = [0u8; 8];
    data[0] = 1;
    CanFrame::extended(build_id(COMM_TYPE_SET_ZERO, HOST_CAN_ID as u16, motor_id), data)
}

/// Encode a Type-17 Read Parameter frame (`0x700B`, `0x7017`, `0x701C`, `0x7028`, `0x702A`, ...).
pub fn encode_read_param(motor_id: u8, index: u16) -> CanFrame {
    let mut data = [0u8; 8];
    data[0..2].copy_from_slice(&index.to_le_bytes());
    CanFrame::extended(build_id(COMM_TYPE_READ_PARAM, HOST_CAN_ID as u16, motor_id), data)
}

/// Encode a Type-18 Write Parameter (`u32`) frame.
pub fn encode_write_param_u32(motor_id: u8, index: u16, value: u32) -> CanFrame {
    let mut data = [0u8; 8];
    data[0..2].copy_from_slice(&index.to_le_bytes());
    data[4..8].copy_from_slice(&value.to_le_bytes());
    CanFrame::extended(build_id(COMM_TYPE_WRITE_PARAM, HOST_CAN_ID as u16, motor_id), data)
}

/// Encode a Type-18 Write Parameter (`f32`) frame.
pub fn encode_write_param_f32(motor_id: u8, index: u16, value: f32) -> CanFrame {
    encode_write_param_u32(motor_id, index, value.to_bits())
}

/// Convert a CAN timeout duration in milliseconds to RobStride `0x7028` ticks (20000 ticks = 1 s).
#[inline]
pub const fn can_timeout_ticks_from_ms(ms: u32) -> u32 {
    ms * 20
}

/// Decode a Type-2 Motor Feedback frame for a known [`MotorModel`].
pub fn decode_feedback(frame: &CanFrame, model: MotorModel) -> Option<MotorFeedback> {
    if frame.comm_type() != COMM_TYPE_FEEDBACK || frame.len != 8 {
        return None;
    }
    let spec = model.spec();
    let motor_id = ((frame.id >> 8) & 0xFF) as u8;
    let fault_bits = ((frame.id >> 16) & 0x3F) as u8;
    let mode = ((frame.id >> 22) & 0x03) as u8;

    let p_raw = u16::from_be_bytes([frame.data[0], frame.data[1]]);
    let v_raw = u16::from_be_bytes([frame.data[2], frame.data[3]]);
    let t_raw = u16::from_be_bytes([frame.data[4], frame.data[5]]);
    let tc_raw = u16::from_be_bytes([frame.data[6], frame.data[7]]);

    Some(MotorFeedback {
        motor_id,
        pos_rad: u16_to_float(p_raw, -P_MAX_RAD, P_MAX_RAD),
        vel_rad_s: u16_to_float(v_raw, -spec.v_max, spec.v_max),
        tau_nm: u16_to_float(t_raw, -spec.t_max, spec.t_max),
        temp_deci_c: tc_raw.min(i16::MAX as u16) as i16,
        fault_bits,
        mode,
    })
}

/// Decode a Type-17 Parameter Read reply frame.
pub fn decode_param_reply(frame: &CanFrame) -> Option<ParamReply> {
    if frame.comm_type() != COMM_TYPE_READ_PARAM || frame.len != 8 {
        return None;
    }
    let motor_id = ((frame.id >> 8) & 0xFF) as u8;
    let status = ((frame.id >> 16) & 0xFF) as u8;
    let index = u16::from_le_bytes([frame.data[0], frame.data[1]]);
    let raw_u32 = u32::from_le_bytes([frame.data[4], frame.data[5], frame.data[6], frame.data[7]]);
    Some(ParamReply {
        motor_id,
        index,
        ok: status == 0,
        raw_u32,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timeout_write_and_read_match_motor_timeout_md_exact_bytes() {
        // Verified against mini/arm/build/MOTOR-TIMEOUT.md:
        // write 2000 (100 ms): ID 0x1200FD00 + id, data 28 70 00 00 D0 07 00 00
        let f = encode_write_param_u32(5, PARAM_CAN_TIMEOUT, can_timeout_ticks_from_ms(100));
        assert_eq!(f.id, 0x1200_FD05);
        assert_eq!(f.data, [0x28, 0x70, 0x00, 0x00, 0xD0, 0x07, 0x00, 0x00]);

        // read: ID 0x1100FD00 + id, data 28 70 00 00 00 00 00 00
        let r = encode_read_param(5, PARAM_CAN_TIMEOUT);
        assert_eq!(r.id, 0x1100_FD05);
        assert_eq!(r.data, [0x28, 0x70, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);

        // 20 ms timeout = 400 counts (STATUS.md)
        assert_eq!(can_timeout_ticks_from_ms(20), 400);
    }

    #[test]
    fn torque_limit_write_matches_mini_power_md_exact_bytes() {
        // Verified against mini/arm/build/MINI-POWER.md:
        // 10 N·m on 0x700B -> 0B 70 00 00 00 00 20 41
        let f = encode_write_param_f32(3, PARAM_LIMIT_TORQUE, 10.0);
        assert_eq!(f.id, 0x1200_FD03);
        assert_eq!(f.data, [0x0B, 0x70, 0x00, 0x00, 0x00, 0x00, 0x20, 0x41]);
    }

    #[test]
    fn mit_encode_and_feedback_decode_round_trip() {
        let cmd = encode_mit_cmd(2, MotorModel::Rs06, 0.0, 0.0, 100.0, 2.5, 0.0);
        assert_eq!(cmd.comm_type(), COMM_TYPE_MIT_CMD);
        assert_eq!(cmd.id & 0xFF, 2);

        // Construct a Type-2 feedback frame from motor 2 in MODE_RUN, zero faults, 42.5 C
        let p_mid = 32768u16.to_be_bytes();
        let v_mid = 32768u16.to_be_bytes();
        let t_mid = 32768u16.to_be_bytes();
        let temp = 425u16.to_be_bytes();
        let fb_id = ((COMM_TYPE_FEEDBACK as u32) << 24)
            | ((MODE_RUN as u32) << 22)
            | (2u32 << 8)
            | (HOST_CAN_ID as u32);
        let fb_frame = CanFrame::extended(
            fb_id,
            [p_mid[0], p_mid[1], v_mid[0], v_mid[1], t_mid[0], t_mid[1], temp[0], temp[1]],
        );
        let fb = decode_feedback(&fb_frame, MotorModel::Rs06).unwrap();
        assert_eq!(fb.motor_id, 2);
        assert_eq!(fb.mode, MODE_RUN);
        assert_eq!(fb.fault_bits, 0);
        assert_eq!(fb.temp_deci_c, 425);
        assert!(fb.pos_rad.abs() < 0.01);
        assert!(fb.vel_rad_s.abs() < 0.01);
        assert!(fb.tau_nm.abs() < 0.01);
    }

    #[test]
    fn param_reply_checks_status_byte() {
        let ok_frame = CanFrame::extended(
            0x1100_05FD,
            [0x1C, 0x70, 0x00, 0x00, 0x00, 0x00, 0x40, 0x42], // 48.0f32 V
        );
        let rep = decode_param_reply(&ok_frame).unwrap();
        assert!(rep.ok);
        assert_eq!(rep.motor_id, 5);
        assert_eq!(rep.index, PARAM_VBUS);
        assert!((rep.as_f32() - 48.0).abs() < 1e-4);

        let err_frame = CanFrame::extended(0x1101_05FD, ok_frame.data);
        let rep_err = decode_param_reply(&err_frame).unwrap();
        assert!(!rep_err.ok);
    }

    #[test]
    fn winding_loss_constants_match_repo_specs() {
        // Formula from `full/size.ts:16` & `mini/power/split.ts:3`: k = 1.5 * R_phase / Kt^2 * 1.3
        let k = |r_phase: f32, kt: f32| 1.5 * r_phase / (kt * kt) * 1.3;
        let cases = [
            (MotorModel::Rs00, k(1.5, 1.48)),
            (MotorModel::Rs02, k(0.55, 1.22)),
            (MotorModel::Rs03, k(0.39, 2.36)),
            (MotorModel::Rs04, k(0.16, 2.1)),
            (MotorModel::Rs06, k(0.23, 1.09)),
            (MotorModel::El05, k(1.36, 0.94)),
            (MotorModel::Rs05, k(1.36, 0.67)),
        ];
        for (model, expected) in cases {
            let got = model.spec().winding_loss_w_per_nm2;
            assert!(
                (got - expected).abs() < 1e-3,
                "{model:?}: got {got}, expected {expected}"
            );
        }
    }
}
