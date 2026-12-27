//! Verified board hardware configurations for `nerv` (rook mini) and `nerv-pro` (rook full).
//!
//! Every electrical scaling constant, trip threshold, motor assignment, and limit
//! matches `electronics/nerv/nerv.loon`, `electronics/nerv/STATUS.md`,
//! `electronics/nerv-pro/nerv-pro.loon`, `electronics/nerv-pro/README.md`,
//! `mini/PARTS.md`, `mini/arm/build/MINI-POWER.md`, and `full/BOM.md`.

use nerv_proto::{BoardKind, MotorModel, MAX_MOTORS, MAX_PORTS};

/// Control loop period: 200 Hz = 5 ms.
pub const LOOP_PERIOD_MS: u64 = 5;
pub const LOOP_PERIOD_S: f32 = 0.005;

/// Minimum battery/supply voltage required to start (`STATUS.md` & `PRE_SESSION.md`).
pub const START_MIN_BATTERY_V: f32 = 44.0;
/// Maximum allowed `VBUS48` before main pre-charge (proves breaker FETs are not stuck on).
pub const START_MAX_RESIDUAL_VBUS_V: f32 = 5.0;
/// Maximum allowed board temperature to energize a port (`STATUS.md`: <= 45 C).
pub const START_MAX_BOARD_TEMP_C: f32 = 45.0;
/// Maximum `VIN - VBUS` allowed after 25 ms of main bus pre-charge through `R10`.
pub const PRECHARGE_MAX_DELTA_V: f32 = 3.0;
/// Minimum bus voltage in last 8 ms of short-test pulses (`STATUS.md`: < 2 V = short).
pub const SHORT_TEST_MIN_VBUS_V: f32 = 2.0;
/// Cooldown between `R10` short-test pulses per TE CRGP2512F120R pulse curve (`STATUS.md`: 10 s).
pub const R10_COOLDOWN_MS: u64 = 10_000;

/// Brake supply `BRK_VS` valid window (`STATUS.md`: 10 to 16 V).
pub const BRAKE_VS_MIN_V: f32 = 10.0;
pub const BRAKE_VS_MAX_V: f32 = 16.0;
/// Minimum `BRK_OK` voltage at rest (2.68 V nominal at 50.4 V; < 0.8 V means active/open fault).
pub const BRAKE_OK_REST_MIN_V: f32 = 1.5;
pub const BRAKE_OK_ACTIVE_THRESH_V: f32 = 0.8;

/// Default CAN timeout written to `0x7028` (`STATUS.md`: 20 ms = 400 counts).
pub const DEFAULT_MOTOR_CAN_TIMEOUT_MS: u32 = 20;
/// Default speed limit written to `0x7017` (rad/s).
pub const DEFAULT_MOTOR_SPEED_LIMIT_RAD_S: f32 = 7.6;
/// Stricter shoulder J1/J2 speed limit (`MINI-POWER.md`: 2.5 rad/s).
pub const SHOULDER_SPEED_LIMIT_RAD_S: f32 = 2.5;
/// RobStride factory damper register `0x702A` value (`0` = factory damping enabled).
pub const REQUIRED_MOTOR_DAMPER_SETTING: u32 = 0;

/// Dual-stage watchdog thresholds on BOTH CAN motors and head USB (`STATUS.md`).
pub const WATCHDOG_STOP_MS: u64 = 20;
pub const WATCHDOG_PORT_OFF_MS: u64 = 100;

/// Functional role of an actuator port.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PortRole {
    Unused,
    RightLeg,
    LeftLeg,
    RightArmWithNeckPower,
    LeftArmWithWaist,
    LeftArm,
    Waist,
}

impl PortRole {
    pub const fn is_leg(self) -> bool {
        matches!(self, Self::RightLeg | Self::LeftLeg)
    }

    pub const fn is_arm(self) -> bool {
        matches!(
            self,
            Self::RightArmWithNeckPower | Self::LeftArmWithWaist | Self::LeftArm
        )
    }
}

/// Port capacitor pre-charge hardware mechanism.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrechargeMode {
    /// `nerv` (mini): 150 ms ON / 20 ms OFF pulses on `PP_GO` through 120 Ω resistors + `C76` RC cap,
    /// short check at 100 ms into pulse 1, 2.5 s timeout, then `PP_CLK` latch (`U31–U34`, 78% lock).
    PulseTrain {
        bst_wait_ms: u64,
        pulse_on_ms: u64,
        pulse_off_ms: u64,
        first_pulse_short_check_ms: u64,
        timeout_ms: u64,
        nch_wait_limit_ms: u64,
    },
    /// `nerv-pro` (full): shared LM5013 (`U39`) current-source charger (~2.5 A), charges one port
    /// at a time up to 83% comparator lock (`U30`/`U38`) with 3 s timeout per port, then `PP_CLK`.
    SharedCharger {
        bst_wait_ms: u64,
        per_port_timeout_ms: u64,
        nch_wait_limit_ms: u64,
    },
}

/// Per-port electrical & protection configuration.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PortConfig {
    pub role: PortRole,
    /// `Px_IMA` scale factor in mV per Ampere (`0.9 * RIMON / RSET * RSNS`).
    pub imon_mv_per_a: f32,
    /// Hardware TPS48111 slow trip current (A) for reference/diagnostics.
    pub hw_slow_trip_a: f32,
    /// Hardware TPS48111 instant short-circuit trip current (A).
    pub hw_fast_trip_a: f32,
    /// Short-circuit detection threshold at 100 ms of first pre-charge pulse (`nerv` pulse mode).
    pub precharge_short_thresh_a: f32,
    /// Fixed extra current allowance (A) for expected-vs-measured monitor (`+0.5 A` on `J13` for neck!).
    pub extra_current_allowance_a: f32,
    /// Estimated cable resistance from port plug to motors (Ω) for contact-drop subtraction.
    pub cable_resistance_ohm: f32,
    /// 60 s RMS leg cable warning threshold (A).
    pub leg_60s_rms_warn_a: f32,
    /// 60 s RMS leg cable stop threshold (A).
    pub leg_60s_rms_stop_a: f32,
}

impl PortConfig {
    pub const fn unused() -> Self {
        Self {
            role: PortRole::Unused,
            imon_mv_per_a: 0.0,
            hw_slow_trip_a: 0.0,
            hw_fast_trip_a: 0.0,
            precharge_short_thresh_a: 0.0,
            extra_current_allowance_a: 0.0,
            cable_resistance_ohm: 0.0,
            leg_60s_rms_warn_a: 0.0,
            leg_60s_rms_stop_a: 0.0,
        }
    }
}

/// Per-motor slot configuration in the 32-slot wire table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotorSlotConfig {
    pub enabled: bool,
    /// Port / CAN bus index `0..num_ports` (`0 = P1/FDCAN1`, `3 = P4/U18`, `4 = P5/U43`).
    pub port_index: u8,
    /// RobStride CAN ID on that bus (`1..=127`).
    pub can_id: u8,
    pub model: MotorModel,
    /// Torque limit written to `0x700B` (N·m) and verified by readback before enable.
    pub torque_limit_nm: f32,
    /// Speed limit written to `0x7017` (rad/s) and verified by readback before enable.
    pub speed_limit_rad_s: f32,
    /// CAN watchdog timeout written to `0x7028` (ms -> `ms * 20` counts) and verified by readback.
    pub can_timeout_ms: u32,
    /// True if this slot is a shoulder J1 motor (monitored for hard-stop hit counting).
    pub is_shoulder_j1: bool,
    /// Arm index (0 = right, 1 = left) if `is_shoulder_j1` is true.
    pub arm_index: u8,
}

impl MotorSlotConfig {
    pub const fn empty() -> Self {
        Self {
            enabled: false,
            port_index: 0,
            can_id: 0,
            model: MotorModel::Rs00,
            torque_limit_nm: 0.0,
            speed_limit_rad_s: DEFAULT_MOTOR_SPEED_LIMIT_RAD_S,
            can_timeout_ms: DEFAULT_MOTOR_CAN_TIMEOUT_MS,
            is_shoulder_j1: false,
            arm_index: 0,
        }
    }
}

/// Complete board configuration parameterizing `nerv` (mini) and `nerv-pro` (full).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoardConfig {
    pub board_kind: BoardKind,
    pub num_ports: usize,
    pub num_brakes: usize,
    pub has_thigh_fans: bool,
    /// Main breaker `HS_IMA` scale factor (mV/A): `22.41` (`nerv`), `22.455` (`nerv-pro`).
    pub breaker_imon_mv_per_a: f32,
    /// Main breaker bootstrap capacitor wait before `HS_PCH` (`40 ms` `nerv`, `80 ms` `nerv-pro`).
    pub breaker_bst_wait_ms: u64,
    /// Minimum brake resistor resistance per channel (Ω) for conservative thermal energy integration.
    pub brake_min_resistance_ohm: f32,
    /// Instantaneous (5 ms tick) total current cap across all motors (`28 A` `nerv`, `80 A` `nerv-pro`).
    pub total_current_cap_a: f32,
    /// 1-second rolling average total current cap (`15 A` `nerv` first-robot `Q1` rule, `35 A` `nerv-pro`).
    pub total_current_1s_avg_cap_a: f32,
    /// Per-leg 0.45 s moving average current cap (`None` on `nerv`, `Some(40.0)` on `nerv-pro`).
    pub leg_450ms_avg_cap_a: Option<f32>,
    /// Per-leg 0.30 s moving average current cap (`None` on `nerv`, `Some(50.0)` on `nerv-pro`).
    pub leg_300ms_avg_cap_a: Option<f32>,
    /// Whether to execute the breaker-open 3-pulse short test + proof-off step on every start.
    /// Enabled by default until `PORT-START-TEST.md` is signed off on real hardware.
    pub run_short_test_on_start: bool,
    pub precharge_mode: PrechargeMode,
    pub ports: [PortConfig; MAX_PORTS],
    pub motors: [MotorSlotConfig; MAX_MOTORS],
}

impl BoardConfig {
    /// Active motor bitmask derived from [`Self::motors`].
    pub const fn active_limb_mask(&self) -> u32 {
        let mut mask = 0u32;
        let mut i = 0;
        while i < MAX_MOTORS {
            if self.motors[i].enabled {
                mask |= 1u32 << i;
            }
            i += 1;
        }
        mask
    }

    /// Count of enabled motors on this board.
    pub const fn active_motor_count(&self) -> usize {
        self.active_limb_mask().count_ones() as usize
    }

    /// Configuration for `nerv` (rook mini): 4 ports, 25 motors, 1 brake, 28 A cap.
    pub const fn nerv_mini() -> Self {
        let mut motors = [MotorSlotConfig::empty(); MAX_MOTORS];

        // Port 0 (P1 / J11 / FDCAN1): Right Leg — 4x RS06 (hip pitch/roll/yaw, knee), 2x RS00 (ankle pitch/roll)
        motors[0] = slot(0, 1, MotorModel::Rs06, 26.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[1] = slot(0, 2, MotorModel::Rs06, 26.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[2] = slot(0, 3, MotorModel::Rs06, 26.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[3] = slot(0, 4, MotorModel::Rs06, 26.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[4] = slot(0, 5, MotorModel::Rs00, 14.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[5] = slot(0, 6, MotorModel::Rs00, 14.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);

        // Port 1 (P2 / J12 / FDCAN2): Left Leg — 4x RS06, 2x RS00
        motors[6] = slot(1, 1, MotorModel::Rs06, 26.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[7] = slot(1, 2, MotorModel::Rs06, 26.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[8] = slot(1, 3, MotorModel::Rs06, 26.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[9] = slot(1, 4, MotorModel::Rs06, 26.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[10] = slot(1, 5, MotorModel::Rs00, 14.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[11] = slot(1, 6, MotorModel::Rs00, 14.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);

        // Port 2 (P3 / J13 / FDCAN3): Right Arm (6 motors; neck gets 48 V power only here)
        motors[12] = slot(2, 1, MotorModel::Rs02, 8.5, SHOULDER_SPEED_LIMIT_RAD_S, true, 0);
        motors[13] = slot(2, 2, MotorModel::Rs02, 6.0, SHOULDER_SPEED_LIMIT_RAD_S, false, 0);
        motors[14] = slot(2, 3, MotorModel::Rs00, 6.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[15] = slot(2, 4, MotorModel::Rs00, 6.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[16] = slot(2, 5, MotorModel::El05, 2.5, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[17] = slot(2, 6, MotorModel::El05, 2.5, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);

        // Port 3 (P4 / J14 / SPI1 U18): Left Arm (6 motors) + Waist (1x RS02)
        motors[18] = slot(3, 1, MotorModel::Rs02, 8.5, SHOULDER_SPEED_LIMIT_RAD_S, true, 1);
        motors[19] = slot(3, 2, MotorModel::Rs02, 6.0, SHOULDER_SPEED_LIMIT_RAD_S, false, 1);
        motors[20] = slot(3, 3, MotorModel::Rs00, 6.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 1);
        motors[21] = slot(3, 4, MotorModel::Rs00, 6.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 1);
        motors[22] = slot(3, 5, MotorModel::El05, 2.5, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 1);
        motors[23] = slot(3, 6, MotorModel::El05, 2.5, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 1);
        motors[24] = slot(3, 7, MotorModel::Rs02, 8.5, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);

        let leg = PortConfig {
            role: PortRole::RightLeg,
            imon_mv_per_a: 89.82,
            hw_slow_trip_a: 17.9,
            hw_fast_trip_a: 52.0,
            // 3x 120 Ω in parallel = 40 Ω -> 1.2 A at 48 V; 75% = 0.90 A
            precharge_short_thresh_a: 0.90,
            extra_current_allowance_a: 0.0,
            cable_resistance_ohm: 0.035,
            leg_60s_rms_warn_a: 12.0,
            leg_60s_rms_stop_a: 15.0,
        };
        let mut left_leg = leg;
        left_leg.role = PortRole::LeftLeg;

        let right_arm = PortConfig {
            role: PortRole::RightArmWithNeckPower,
            imon_mv_per_a: 89.82,
            hw_slow_trip_a: 12.5,
            hw_fast_trip_a: 30.0,
            // 4x 120 Ω in parallel = 30 Ω -> 1.6 A at 48 V; 75% = 1.20 A
            precharge_short_thresh_a: 1.20,
            // STATUS.md: fixed +0.5 A allowance on J13 for the two neck motors
            extra_current_allowance_a: 0.5,
            cable_resistance_ohm: 0.050,
            leg_60s_rms_warn_a: 0.0,
            leg_60s_rms_stop_a: 0.0,
        };
        let mut left_arm = right_arm;
        left_arm.role = PortRole::LeftArmWithWaist;
        left_arm.extra_current_allowance_a = 0.0;

        Self {
            board_kind: BoardKind::NervMini,
            num_ports: 4,
            num_brakes: 1,
            has_thigh_fans: false,
            breaker_imon_mv_per_a: 22.41,
            breaker_bst_wait_ms: 40,
            brake_min_resistance_ohm: 2.2,
            total_current_cap_a: 28.0,
            total_current_1s_avg_cap_a: 15.0,
            leg_450ms_avg_cap_a: None,
            leg_300ms_avg_cap_a: None,
            run_short_test_on_start: true,
            precharge_mode: PrechargeMode::PulseTrain {
                bst_wait_ms: 130,
                pulse_on_ms: 150,
                pulse_off_ms: 20,
                first_pulse_short_check_ms: 100,
                timeout_ms: 2500,
                nch_wait_limit_ms: 60_000,
            },
            ports: [leg, left_leg, right_arm, left_arm, PortConfig::unused()],
            motors,
        }
    }

    /// Configuration for `nerv-pro` (rook full): 5 ports, 31 motors, 2 brakes,
    /// 80 A cap + 40 A / 0.45 s and 50 A / 0.30 s per-leg caps, LM5013 charger,
    /// and switched 48 V thigh fans on `U43 GPIO0`.
    pub const fn nerv_pro() -> Self {
        let mut motors = [MotorSlotConfig::empty(); MAX_MOTORS];

        // Port 0 (P1 / J11 / FDCAN1): Right Leg — 5x RS04 (3 hip + 2 dual knee), 2x RS06 (ankle)
        motors[0] = slot(0, 1, MotorModel::Rs04, 110.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[1] = slot(0, 2, MotorModel::Rs04, 110.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[2] = slot(0, 3, MotorModel::Rs04, 110.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[3] = slot(0, 4, MotorModel::Rs04, 110.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[4] = slot(0, 5, MotorModel::Rs04, 110.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[5] = slot(0, 6, MotorModel::Rs06, 36.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[6] = slot(0, 7, MotorModel::Rs06, 36.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);

        // Port 1 (P2 / J12 / FDCAN2): Left Leg — 5x RS04, 2x RS06
        motors[7] = slot(1, 1, MotorModel::Rs04, 110.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[8] = slot(1, 2, MotorModel::Rs04, 110.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[9] = slot(1, 3, MotorModel::Rs04, 110.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[10] = slot(1, 4, MotorModel::Rs04, 110.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[11] = slot(1, 5, MotorModel::Rs04, 110.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[12] = slot(1, 6, MotorModel::Rs06, 36.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[13] = slot(1, 7, MotorModel::Rs06, 36.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);

        // Port 2 (P3 / J13 / FDCAN3): Right Arm (7 motors: 2 RS03, 2 RS06, 3 RS00; neck 48 V power)
        motors[14] = slot(2, 1, MotorModel::Rs03, 45.0, SHOULDER_SPEED_LIMIT_RAD_S, true, 0);
        motors[15] = slot(2, 2, MotorModel::Rs03, 45.0, SHOULDER_SPEED_LIMIT_RAD_S, false, 0);
        motors[16] = slot(2, 3, MotorModel::Rs06, 26.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[17] = slot(2, 4, MotorModel::Rs06, 26.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[18] = slot(2, 5, MotorModel::Rs00, 12.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[19] = slot(2, 6, MotorModel::Rs00, 12.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[20] = slot(2, 7, MotorModel::Rs00, 12.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);

        // Port 3 (P4 / J14 / SPI1 U18): Left Arm (7 motors: 2 RS03, 2 RS06, 3 RS00)
        motors[21] = slot(3, 1, MotorModel::Rs03, 45.0, SHOULDER_SPEED_LIMIT_RAD_S, true, 1);
        motors[22] = slot(3, 2, MotorModel::Rs03, 45.0, SHOULDER_SPEED_LIMIT_RAD_S, false, 1);
        motors[23] = slot(3, 3, MotorModel::Rs06, 26.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 1);
        motors[24] = slot(3, 4, MotorModel::Rs06, 26.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 1);
        motors[25] = slot(3, 5, MotorModel::Rs00, 12.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 1);
        motors[26] = slot(3, 6, MotorModel::Rs00, 12.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 1);
        motors[27] = slot(3, 7, MotorModel::Rs00, 12.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 1);

        // Port 4 (P5 / J15 / SPI1 U43): Waist (3 motors: 1 RS03 yaw, 2 RS04 lean; neck CAN unused on P5)
        motors[28] = slot(4, 1, MotorModel::Rs03, 45.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[29] = slot(4, 2, MotorModel::Rs04, 100.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);
        motors[30] = slot(4, 3, MotorModel::Rs04, 100.0, DEFAULT_MOTOR_SPEED_LIMIT_RAD_S, false, 0);

        let leg = PortConfig {
            role: PortRole::RightLeg,
            imon_mv_per_a: 22.41,
            hw_slow_trip_a: 45.6,
            hw_fast_trip_a: 139.0,
            precharge_short_thresh_a: 3.5,
            extra_current_allowance_a: 0.0,
            cable_resistance_ohm: 0.018,
            leg_60s_rms_warn_a: 20.0,
            leg_60s_rms_stop_a: 25.0,
        };
        let mut left_leg = leg;
        left_leg.role = PortRole::LeftLeg;

        let right_arm = PortConfig {
            role: PortRole::RightArmWithNeckPower,
            imon_mv_per_a: 89.82,
            hw_slow_trip_a: 17.9,
            hw_fast_trip_a: 52.0,
            precharge_short_thresh_a: 3.5,
            // Neck 48 V power stays on J13 on rook full too (`nerv-pro/README.md`)
            extra_current_allowance_a: 0.5,
            cable_resistance_ohm: 0.030,
            leg_60s_rms_warn_a: 0.0,
            leg_60s_rms_stop_a: 0.0,
        };
        let mut left_arm = right_arm;
        left_arm.role = PortRole::LeftArm;
        left_arm.extra_current_allowance_a = 0.0;

        let mut waist = left_arm;
        waist.role = PortRole::Waist;

        Self {
            board_kind: BoardKind::NervPro,
            num_ports: 5,
            num_brakes: 2,
            has_thigh_fans: true,
            breaker_imon_mv_per_a: 22.455,
            breaker_bst_wait_ms: 80,
            brake_min_resistance_ohm: 2.2,
            total_current_cap_a: 80.0,
            total_current_1s_avg_cap_a: 35.0,
            leg_450ms_avg_cap_a: Some(40.0),
            leg_300ms_avg_cap_a: Some(50.0),
            run_short_test_on_start: true,
            precharge_mode: PrechargeMode::SharedCharger {
                bst_wait_ms: 80,
                per_port_timeout_ms: 3000,
                nch_wait_limit_ms: 60_000,
            },
            ports: [leg, left_leg, right_arm, left_arm, waist],
            motors,
        }
    }
}

const fn slot(
    port_index: u8,
    can_id: u8,
    model: MotorModel,
    torque_limit_nm: f32,
    speed_limit_rad_s: f32,
    is_shoulder_j1: bool,
    arm_index: u8,
) -> MotorSlotConfig {
    MotorSlotConfig {
        enabled: true,
        port_index,
        can_id,
        model,
        torque_limit_nm,
        speed_limit_rad_s,
        can_timeout_ms: DEFAULT_MOTOR_CAN_TIMEOUT_MS,
        is_shoulder_j1,
        arm_index,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_configs_match_mini_25_and_full_31_motors() {
        let mini = BoardConfig::nerv_mini();
        assert_eq!(mini.num_ports, 4);
        assert_eq!(mini.num_brakes, 1);
        assert!(!mini.has_thigh_fans);
        assert_eq!(mini.active_motor_count(), 25);
        assert_eq!(mini.active_limb_mask(), (1u32 << 25) - 1);
        assert_eq!(mini.total_current_cap_a, 28.0);
        assert_eq!(mini.ports[2].extra_current_allowance_a, 0.5);

        let pro = BoardConfig::nerv_pro();
        assert_eq!(pro.num_ports, 5);
        assert_eq!(pro.num_brakes, 2);
        assert!(pro.has_thigh_fans);
        assert_eq!(pro.active_motor_count(), 31);
        assert_eq!(pro.active_limb_mask(), (1u32 << 31) - 1);
        assert_eq!(pro.total_current_cap_a, 80.0);
        assert_eq!(pro.leg_450ms_avg_cap_a, Some(40.0));
        assert_eq!(pro.leg_300ms_avg_cap_a, Some(50.0));
        assert_eq!(pro.ports[2].extra_current_allowance_a, 0.5);
    }
}
