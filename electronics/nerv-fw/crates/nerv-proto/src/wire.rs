//! USB wire protocol (`v1`) between `nerv` / `nerv-pro` and the Ipse host.
//!
//! All multi-byte integers and IEEE-754 floats are little-endian.
//! Every frame is protected by a trailing Castagnoli CRC32-C checksum.

use crate::crc32c::crc32c;

/// Protocol version encoded in every frame header.
pub const PROTOCOL_VERSION: u8 = 1;

/// Maximum motor slots on the wire (matches Ipse's `MAX_JOINTS = 32`).
/// Covers both rook mini (25 motors on 4 ports) and rook full (31 motors on 5 ports).
pub const MAX_MOTORS: usize = 32;

/// Maximum number of actuator power ports (`nerv` = 4, `nerv-pro` = 5).
pub const MAX_PORTS: usize = 5;

/// Frame header length: `magic[2] + version[1] + msg_type[1] + payload_len[2] + seq[4]`.
pub const FRAME_HEADER_LEN: usize = 10;

/// Trailing CRC32-C length.
pub const FRAME_CRC_LEN: usize = 4;

/// Magic prefix for Head -> Nerv real-time command frames.
pub const MAGIC_HEAD_TO_NERV: [u8; 2] = *b"HN";
/// Magic prefix for Nerv -> Head real-time telemetry frames.
pub const MAGIC_NERV_TO_HEAD: [u8; 2] = *b"NV";
/// Magic prefix for Head -> Nerv maintenance/service commands (motors-off only).
pub const MAGIC_SERVICE_CMD: [u8; 2] = *b"NC";

/// Message type tags.
pub const MSG_TYPE_HEAD_TO_NERV: u8 = 1;
pub const MSG_TYPE_NERV_TO_HEAD: u8 = 2;
pub const MSG_TYPE_SERVICE_CMD: u8 = 3;

/// Encoded byte size of [`MotorCommand`].
pub const MOTOR_COMMAND_BYTES: usize = 20;
/// Encoded byte size of [`MotorTelemetry`].
pub const MOTOR_TELEMETRY_BYTES: usize = 20;

/// Payload byte length of [`HeadToNerv`].
pub const HEAD_TO_NERV_PAYLOAD_LEN: usize = 8 + 4 + 4 + MAX_MOTORS * MOTOR_COMMAND_BYTES;
/// Full framed byte length of [`HeadToNerv`].
pub const HEAD_TO_NERV_FRAME_LEN: usize =
    FRAME_HEADER_LEN + HEAD_TO_NERV_PAYLOAD_LEN + FRAME_CRC_LEN;

/// Payload byte length of [`NervToHead`].
pub const NERV_TO_HEAD_PAYLOAD_LEN: usize =
    8 + 1 + 1 + 1 + 1 + 4 + 4 + 2 + 2 + 4 + 4 + 4 + (MAX_PORTS * 4) + 8 + 8 + 4 + 12 + 12 + 4
        + MAX_MOTORS * MOTOR_TELEMETRY_BYTES;
/// Full framed byte length of [`NervToHead`].
pub const NERV_TO_HEAD_FRAME_LEN: usize =
    FRAME_HEADER_LEN + NERV_TO_HEAD_PAYLOAD_LEN + FRAME_CRC_LEN;

/// Payload byte length of [`ServiceCommand`].
pub const SERVICE_CMD_PAYLOAD_LEN: usize = 6;
/// Full framed byte length of [`ServiceCommand`].
pub const SERVICE_CMD_FRAME_LEN: usize = FRAME_HEADER_LEN + SERVICE_CMD_PAYLOAD_LEN + FRAME_CRC_LEN;

/// Upper bound on any valid wire frame (used to size stack buffers in `#![no_std]`).
pub const MAX_WIRE_FRAME_BYTES: usize = 1024;

/// Flags sent from Head -> Nerv.
///
/// **Safety invariant:** There is intentionally NO arming bit here.
/// Arming `U4` is strictly local to the physical E-stop cycle + switch-on button.
pub mod head_flags {
    /// Safe direction: ask `nerv` to enter soft-damp / orderly stop.
    pub const SOFT_DAMP_REQUEST: u32 = 1 << 0;
    /// Advisory thigh-fan on request (`nerv-pro` only; gated by armed, dry, non-faulted state).
    pub const FAN_ADVISORY_ON: u32 = 1 << 1;
    /// Head advises rain / wet weather: `nerv-pro` forces thigh fans OFF (2026-12-27 decision).
    pub const RAIN_MODE: u32 = 1 << 2;
    /// Operator confirms robot hangs on hoist so orderly switch-off may cut motor power.
    pub const HOIST_CONFIRMED: u32 = 1 << 3;

    /// Mask of all valid bits; any other bit is rejected at decode time.
    pub const VALID_MASK: u32 = SOFT_DAMP_REQUEST | FAN_ADVISORY_ON | RAIN_MODE | HOIST_CONFIRMED;
}

/// Telemetry status flags sent from Nerv -> Head.
pub mod status_flags {
    pub const STOP_LATCH_ARMED: u32 = 1 << 0;
    pub const ESTOP_RELEASED: u32 = 1 << 1;
    pub const BREAKER_CLOSED: u32 = 1 << 2;
    pub const CURRENT_LIMITED: u32 = 1 << 3;
    pub const FANS_ON: u32 = 1 << 4;
    pub const LOW_BATTERY_WARN: u32 = 1 << 5;
    pub const REGEN_LIMITED: u32 = 1 << 6;
    pub const LEG_CABLE_WARN: u32 = 1 << 7;
    pub const SHOULDER_HIT_WARN: u32 = 1 << 8;
    pub const SHOULDER_SCREW_DUE: u32 = 1 << 9;
    pub const USB_STALE: u32 = 1 << 10;
    pub const PORT_LOCKED_EEPROM: u32 = 1 << 11;
    pub const BRAKE_FAULT: u32 = 1 << 12;
    pub const OVER_TEMP_WARN: u32 = 1 << 13;
    pub const OVER_TEMP_CUT: u32 = 1 << 14;
}

/// Hardware board variant reported by firmware.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BoardKind {
    /// `nerv` (rook mini): 4 ports, 1 brake, 28 A / 5 ms cap.
    NervMini = 1,
    /// `nerv-pro` (rook full): 5 ports, 2 brakes, 80 A / 5 ms cap, thigh fans on `U43 GPIO0`.
    NervPro = 2,
}

impl BoardKind {
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            1 => Some(Self::NervMini),
            2 => Some(Self::NervPro),
            _ => None,
        }
    }

    pub const fn port_count(self) -> usize {
        match self {
            Self::NervMini => 4,
            Self::NervPro => 5,
        }
    }
}

/// High-level safety FSM state reported over USB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SafetyStateWire {
    /// Boot / safe idle: breaker open, all ports off, waiting for E-stop cycle + button.
    SafeOff = 0,
    /// Pre-arm interlock checks (`V_IN >= 44 V`, `V_BUS < 5 V`, `Px_NCH` not charged, temp <= 45 C).
    PreArmCheck = 1,
    /// Per-port short test with breaker open (3 pulses + proof port is off).
    ShortTest = 2,
    /// Main bus pre-charge through `R10`/`Q4` and breaker close + brake self-test.
    MainPrecharge = 3,
    /// Port capacitor pre-charge (`PP_GO` pulse train or LM5013 charger) + `PP_CLK` latch.
    PortPrecharge = 4,
    /// Motor parameter write & readback (`0x700B`, `0x7017`, `0x7028`, `0x702A`) before enable.
    MotorSetup = 5,
    /// 200 Hz active closed-loop operation.
    Running = 6,
    /// Orderly soft-damp / arm lowering before motor power removal.
    SoftDamp = 7,
    /// 10 ms active braking window after a port trip while healthy ports shed energy.
    TripBrakingWindow = 8,
    /// Faulted / locked: breaker open, all ports off, requires manual inspection / clear.
    FaultLocked = 9,
}

impl SafetyStateWire {
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::SafeOff),
            1 => Some(Self::PreArmCheck),
            2 => Some(Self::ShortTest),
            3 => Some(Self::MainPrecharge),
            4 => Some(Self::PortPrecharge),
            5 => Some(Self::MotorSetup),
            6 => Some(Self::Running),
            7 => Some(Self::SoftDamp),
            8 => Some(Self::TripBrakingWindow),
            9 => Some(Self::FaultLocked),
            _ => None,
        }
    }
}

/// Specific fault reason codes carried in [`NervToHead::last_fault`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum FaultCode {
    None = 0,
    HardwareEstop = 1,
    BatteryUnderVoltageStart = 2,
    BatteryUnderVoltageRun = 3,
    BreakerStuckClosedAtStart = 4,
    BreakerTripped = 5,
    MainPrechargeFailed = 6,
    ComparatorStuckCharged = 7,
    ShortTestFailed = 8,
    PortStuckOn = 9,
    PortPrechargeShort = 10,
    PortPrechargeTimeout = 11,
    PortHardwareTrip = 12,
    PortLockedEeprom = 13,
    EepromCorrupt = 14,
    BrakeSelfTestFailed = 15,
    BrakeStuckOn = 16,
    BrakeNotHolding = 17,
    BrakeOverEnergy = 18,
    BusOverVoltageRegen = 19,
    MotorSetupFailed = 20,
    MotorFaultReported = 21,
    MotorWatchdogStop = 22,
    MotorWatchdogPortOff = 23,
    UsbWatchdogStop = 24,
    UsbWatchdogPortOff = 25,
    ExpectedCurrentMismatch = 26,
    BreakerCurrentMismatch = 27,
    MotorVbusContactDrop = 28,
    BoardOverTempStart = 29,
    BoardOverTempWarn = 30,
    BoardOverTempCut = 31,
    LegCableOverCurrent = 32,
    TotalCurrentOverCap = 33,
    SoftDampRequested = 34,
}

impl FaultCode {
    pub const fn from_u16(v: u16) -> Option<Self> {
        match v {
            0 => Some(Self::None),
            1 => Some(Self::HardwareEstop),
            2 => Some(Self::BatteryUnderVoltageStart),
            3 => Some(Self::BatteryUnderVoltageRun),
            4 => Some(Self::BreakerStuckClosedAtStart),
            5 => Some(Self::BreakerTripped),
            6 => Some(Self::MainPrechargeFailed),
            7 => Some(Self::ComparatorStuckCharged),
            8 => Some(Self::ShortTestFailed),
            9 => Some(Self::PortStuckOn),
            10 => Some(Self::PortPrechargeShort),
            11 => Some(Self::PortPrechargeTimeout),
            12 => Some(Self::PortHardwareTrip),
            13 => Some(Self::PortLockedEeprom),
            14 => Some(Self::EepromCorrupt),
            15 => Some(Self::BrakeSelfTestFailed),
            16 => Some(Self::BrakeStuckOn),
            17 => Some(Self::BrakeNotHolding),
            18 => Some(Self::BrakeOverEnergy),
            19 => Some(Self::BusOverVoltageRegen),
            20 => Some(Self::MotorSetupFailed),
            21 => Some(Self::MotorFaultReported),
            22 => Some(Self::MotorWatchdogStop),
            23 => Some(Self::MotorWatchdogPortOff),
            24 => Some(Self::UsbWatchdogStop),
            25 => Some(Self::UsbWatchdogPortOff),
            26 => Some(Self::ExpectedCurrentMismatch),
            27 => Some(Self::BreakerCurrentMismatch),
            28 => Some(Self::MotorVbusContactDrop),
            29 => Some(Self::BoardOverTempStart),
            30 => Some(Self::BoardOverTempWarn),
            31 => Some(Self::BoardOverTempCut),
            32 => Some(Self::LegCableOverCurrent),
            33 => Some(Self::TotalCurrentOverCap),
            34 => Some(Self::SoftDampRequested),
            _ => None,
        }
    }
}

/// Wire encoding/decoding errors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WireError {
    BufferTooSmall,
    FrameTooShort,
    BadMagic,
    UnsupportedVersion(u8),
    UnexpectedMsgType(u8),
    LengthMismatch { expected: usize, got: usize },
    CrcMismatch { expected: u32, got: u32 },
    NonFiniteFloat,
    InvalidFlags(u32),
    InvalidEnumValue,
}

/// Per-motor MIT-style operation command from the head computer.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MotorCommand {
    /// Target joint position (rad).
    pub q_des: f32,
    /// Target joint velocity (rad/s).
    pub dq_des: f32,
    /// Position stiffness gain (N·m/rad).
    pub kp: f32,
    /// Velocity damping gain (N·m·s/rad).
    pub kd: f32,
    /// Feed-forward torque (N·m).
    pub tau_ff: f32,
}

impl MotorCommand {
    #[inline]
    pub fn is_finite(&self) -> bool {
        self.q_des.is_finite()
            && self.dq_des.is_finite()
            && self.kp.is_finite()
            && self.kd.is_finite()
            && self.tau_ff.is_finite()
            && self.kp >= 0.0
            && self.kd >= 0.0
    }
}

/// Real-time 200 Hz command packet from Head (Ipse on Orin Nano) -> `nerv`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeadToNerv {
    pub seq: u32,
    pub host_timestamp_us: u64,
    /// Bit `i` indicates motor slot `i` (`0..32`) is actively commanded.
    pub active_limb_mask: u32,
    /// Safe-direction flags ([`head_flags`]). Contains NO arming bit.
    pub cmd_flags: u32,
    pub motors: [MotorCommand; MAX_MOTORS],
}

impl Default for HeadToNerv {
    fn default() -> Self {
        Self {
            seq: 0,
            host_timestamp_us: 0,
            active_limb_mask: 0,
            cmd_flags: 0,
            motors: [MotorCommand::default(); MAX_MOTORS],
        }
    }
}

impl HeadToNerv {
    /// Encode this packet into `out` with header and Castagnoli CRC32-C.
    /// Rejects non-finite floats or unknown/disallowed `cmd_flags` bits.
    pub fn encode(&self, out: &mut [u8]) -> Result<usize, WireError> {
        if out.len() < HEAD_TO_NERV_FRAME_LEN {
            return Err(WireError::BufferTooSmall);
        }
        if (self.cmd_flags & !head_flags::VALID_MASK) != 0 {
            return Err(WireError::InvalidFlags(self.cmd_flags));
        }
        for m in &self.motors {
            if !m.is_finite() {
                return Err(WireError::NonFiniteFloat);
            }
        }

        let mut w = Writer::new(out);
        w.bytes(&MAGIC_HEAD_TO_NERV);
        w.u8(PROTOCOL_VERSION);
        w.u8(MSG_TYPE_HEAD_TO_NERV);
        w.u16(HEAD_TO_NERV_PAYLOAD_LEN as u16);
        w.u32(self.seq);

        w.u64(self.host_timestamp_us);
        w.u32(self.active_limb_mask);
        w.u32(self.cmd_flags);
        for m in &self.motors {
            w.f32(m.q_des);
            w.f32(m.dq_des);
            w.f32(m.kp);
            w.f32(m.kd);
            w.f32(m.tau_ff);
        }

        let body_len = w.pos;
        debug_assert_eq!(body_len, FRAME_HEADER_LEN + HEAD_TO_NERV_PAYLOAD_LEN);
        let crc = crc32c(&w.buf[..body_len]);
        w.u32(crc);
        Ok(w.pos)
    }

    /// Decode and strictly validate a `HeadToNerv` frame (magic, version, length,
    /// CRC32-C, valid flags, and finite floats).
    pub fn decode(frame: &[u8]) -> Result<Self, WireError> {
        let seq = verify_header_and_crc(
            frame,
            MAGIC_HEAD_TO_NERV,
            MSG_TYPE_HEAD_TO_NERV,
            HEAD_TO_NERV_PAYLOAD_LEN,
        )?;
        let mut r = Reader::new(&frame[FRAME_HEADER_LEN..FRAME_HEADER_LEN + HEAD_TO_NERV_PAYLOAD_LEN]);
        let host_timestamp_us = r.u64()?;
        let active_limb_mask = r.u32()?;
        let cmd_flags = r.u32()?;
        if (cmd_flags & !head_flags::VALID_MASK) != 0 {
            return Err(WireError::InvalidFlags(cmd_flags));
        }

        let mut motors = [MotorCommand::default(); MAX_MOTORS];
        for slot in &mut motors {
            let cmd = MotorCommand {
                q_des: r.finite_f32()?,
                dq_des: r.finite_f32()?,
                kp: r.finite_f32()?,
                kd: r.finite_f32()?,
                tau_ff: r.finite_f32()?,
            };
            if !cmd.is_finite() {
                return Err(WireError::NonFiniteFloat);
            }
            *slot = cmd;
        }

        Ok(Self {
            seq,
            host_timestamp_us,
            active_limb_mask,
            cmd_flags,
            motors,
        })
    }
}

/// Per-motor feedback telemetry sent from `nerv` -> Head.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MotorTelemetry {
    /// Measured position (rad).
    pub q: f32,
    /// Measured velocity (rad/s).
    pub dq: f32,
    /// Measured torque (N·m).
    pub tau: f32,
    /// Motor winding/sensor temperature in 0.1 °C.
    pub temp_deci_c: i16,
    /// 6-bit RobStride fault register from feedback frame.
    pub fault_bits: u8,
    /// RobStride mode (0 = reset, 1 = cal, 2 = run).
    pub mode: u8,
    /// Motor's own `VBUS` (`0x701C`) reading in millivolts (saturating clamp to `u16::MAX` = 65.535 V).
    pub vbus_mv: u16,
    /// Age of last CAN reply from this motor in milliseconds (`u16::MAX` if never seen).
    pub stale_ms: u16,
}

/// Real-time 200 Hz telemetry packet from `nerv` -> Head (Ipse).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NervToHead {
    pub seq: u32,
    pub nerv_timestamp_us: u64,
    pub board_kind: BoardKind,
    pub safety_state: SafetyStateWire,
    /// Bits `0..5`: ports currently faulted or EEPROM-locked.
    pub fault_port_mask: u8,
    /// Bits `0..5`: ports currently enabled.
    pub enabled_port_mask: u8,
    /// Bit `i`: motor slot `i` (`0..32`) active in this robot configuration.
    pub active_limb_mask: u32,
    /// [`status_flags`] bitmask (includes `CURRENT_LIMITED`, `FANS_ON`, etc.).
    pub status_flags: u32,
    pub last_fault: FaultCode,
    /// Higher of `U7` (STM32 die) and `U26` (`ISM330DHCX`) board temperature in 0.1 °C (NOT neck temp).
    pub board_temp_deci_c: i16,
    /// `VBUS48` in millivolts (`u32` so transient peaks up to 100 V never wrap).
    pub v_bus_mv: u32,
    /// Pack input `VIN` in millivolts.
    pub v_in_mv: u32,
    /// Main breaker `HS_IMA` total current in milliamps.
    pub i_total_ma: i32,
    /// Measured current per port (`P1..P5`) in milliamps (`port_current_ma[4] == 0` on `nerv`).
    pub port_current_ma: [i32; MAX_PORTS],
    /// Per-leg 0.45 s moving average current in mA (`[right_leg, left_leg]`; required for `nerv-pro` 40 A cap).
    pub leg_avg_450ms_ma: [i32; 2],
    /// Per-leg 0.30 s moving average current in mA (`[right_leg, left_leg]`; required for `nerv-pro` 50 A cap).
    pub leg_avg_300ms_ma: [i32; 2],
    /// Integrated brake resistor energy in Joules.
    pub brake_energy_j: u32,
    /// `ISM330DHCX` gyro in body frame (rad/s).
    pub imu_gyro_rad_s: [f32; 3],
    /// `ISM330DHCX` accelerometer in body frame (m/s²).
    pub imu_accel_m_s2: [f32; 3],
    /// Persistent J1 shoulder hard-stop hit counters `[right_arm, left_arm]` from `U27` EEPROM.
    pub shoulder_hits: [u16; 2],
    pub motors: [MotorTelemetry; MAX_MOTORS],
}

impl Default for NervToHead {
    fn default() -> Self {
        Self {
            seq: 0,
            nerv_timestamp_us: 0,
            board_kind: BoardKind::NervMini,
            safety_state: SafetyStateWire::SafeOff,
            fault_port_mask: 0,
            enabled_port_mask: 0,
            active_limb_mask: 0,
            status_flags: 0,
            last_fault: FaultCode::None,
            board_temp_deci_c: 250,
            v_bus_mv: 0,
            v_in_mv: 0,
            i_total_ma: 0,
            port_current_ma: [0; MAX_PORTS],
            leg_avg_450ms_ma: [0; 2],
            leg_avg_300ms_ma: [0; 2],
            brake_energy_j: 0,
            imu_gyro_rad_s: [0.0; 3],
            imu_accel_m_s2: [0.0; 3],
            shoulder_hits: [0; 2],
            motors: [MotorTelemetry::default(); MAX_MOTORS],
        }
    }
}

impl NervToHead {
    /// Encode telemetry frame into `out` with header and Castagnoli CRC32-C.
    pub fn encode(&self, out: &mut [u8]) -> Result<usize, WireError> {
        if out.len() < NERV_TO_HEAD_FRAME_LEN {
            return Err(WireError::BufferTooSmall);
        }
        for &v in self.imu_gyro_rad_s.iter().chain(self.imu_accel_m_s2.iter()) {
            if !v.is_finite() {
                return Err(WireError::NonFiniteFloat);
            }
        }
        for m in &self.motors {
            if !m.q.is_finite() || !m.dq.is_finite() || !m.tau.is_finite() {
                return Err(WireError::NonFiniteFloat);
            }
        }

        let mut w = Writer::new(out);
        w.bytes(&MAGIC_NERV_TO_HEAD);
        w.u8(PROTOCOL_VERSION);
        w.u8(MSG_TYPE_NERV_TO_HEAD);
        w.u16(NERV_TO_HEAD_PAYLOAD_LEN as u16);
        w.u32(self.seq);

        w.u64(self.nerv_timestamp_us);
        w.u8(self.board_kind as u8);
        w.u8(self.safety_state as u8);
        w.u8(self.fault_port_mask);
        w.u8(self.enabled_port_mask);
        w.u32(self.active_limb_mask);
        w.u32(self.status_flags);
        w.u16(self.last_fault as u16);
        w.i16(self.board_temp_deci_c);
        w.u32(self.v_bus_mv);
        w.u32(self.v_in_mv);
        w.i32(self.i_total_ma);
        for &c in &self.port_current_ma {
            w.i32(c);
        }
        for &c in &self.leg_avg_450ms_ma {
            w.i32(c);
        }
        for &c in &self.leg_avg_300ms_ma {
            w.i32(c);
        }
        w.u32(self.brake_energy_j);
        for &g in &self.imu_gyro_rad_s {
            w.f32(g);
        }
        for &a in &self.imu_accel_m_s2 {
            w.f32(a);
        }
        w.u16(self.shoulder_hits[0]);
        w.u16(self.shoulder_hits[1]);
        for m in &self.motors {
            w.f32(m.q);
            w.f32(m.dq);
            w.f32(m.tau);
            w.i16(m.temp_deci_c);
            w.u8(m.fault_bits);
            w.u8(m.mode);
            w.u16(m.vbus_mv);
            w.u16(m.stale_ms);
        }

        let body_len = w.pos;
        debug_assert_eq!(body_len, FRAME_HEADER_LEN + NERV_TO_HEAD_PAYLOAD_LEN);
        let crc = crc32c(&w.buf[..body_len]);
        w.u32(crc);
        Ok(w.pos)
    }

    /// Decode and verify a `NervToHead` telemetry frame.
    pub fn decode(frame: &[u8]) -> Result<Self, WireError> {
        let seq = verify_header_and_crc(
            frame,
            MAGIC_NERV_TO_HEAD,
            MSG_TYPE_NERV_TO_HEAD,
            NERV_TO_HEAD_PAYLOAD_LEN,
        )?;
        let mut r =
            Reader::new(&frame[FRAME_HEADER_LEN..FRAME_HEADER_LEN + NERV_TO_HEAD_PAYLOAD_LEN]);
        let nerv_timestamp_us = r.u64()?;
        let board_kind = BoardKind::from_u8(r.u8()?).ok_or(WireError::InvalidEnumValue)?;
        let safety_state = SafetyStateWire::from_u8(r.u8()?).ok_or(WireError::InvalidEnumValue)?;
        let fault_port_mask = r.u8()?;
        let enabled_port_mask = r.u8()?;
        let active_limb_mask = r.u32()?;
        let status_flags = r.u32()?;
        let last_fault = FaultCode::from_u16(r.u16()?).ok_or(WireError::InvalidEnumValue)?;
        let board_temp_deci_c = r.i16()?;
        let v_bus_mv = r.u32()?;
        let v_in_mv = r.u32()?;
        let i_total_ma = r.i32()?;
        let mut port_current_ma = [0i32; MAX_PORTS];
        for c in &mut port_current_ma {
            *c = r.i32()?;
        }
        let leg_avg_450ms_ma = [r.i32()?, r.i32()?];
        let leg_avg_300ms_ma = [r.i32()?, r.i32()?];
        let brake_energy_j = r.u32()?;
        let imu_gyro_rad_s = [r.finite_f32()?, r.finite_f32()?, r.finite_f32()?];
        let imu_accel_m_s2 = [r.finite_f32()?, r.finite_f32()?, r.finite_f32()?];
        let shoulder_hits = [r.u16()?, r.u16()?];
        let mut motors = [MotorTelemetry::default(); MAX_MOTORS];
        for slot in &mut motors {
            *slot = MotorTelemetry {
                q: r.finite_f32()?,
                dq: r.finite_f32()?,
                tau: r.finite_f32()?,
                temp_deci_c: r.i16()?,
                fault_bits: r.u8()?,
                mode: r.u8()?,
                vbus_mv: r.u16()?,
                stale_ms: r.u16()?,
            };
        }

        Ok(Self {
            seq,
            nerv_timestamp_us,
            board_kind,
            safety_state,
            fault_port_mask,
            enabled_port_mask,
            active_limb_mask,
            status_flags,
            last_fault,
            board_temp_deci_c,
            v_bus_mv,
            v_in_mv,
            i_total_ma,
            port_current_ma,
            leg_avg_450ms_ma,
            leg_avg_300ms_ma,
            brake_energy_j,
            imu_gyro_rad_s,
            imu_accel_m_s2,
            shoulder_hits,
            motors,
        })
    }
}

/// Maintenance / service commands accepted over USB ONLY when motors and breaker are OFF.
/// Note: still contains NO arming command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServiceCommand {
    /// Clear a single locked port in EEPROM after the manual two-way diode meter check
    /// (`STATUS.md`: both readings must be open or >= 1500 mV).
    ClearPortLock {
        port_index: u8,
        diode_c_to_d_mv: u16,
        diode_d_to_c_mv: u16,
    },
    /// Reset the J1 shoulder hard-stop counter for one arm (0 = right, 1 = left)
    /// after replacing the 8 shoulder screws (`STATUS.md`).
    ResetShoulderHits { arm_index: u8 },
}

impl ServiceCommand {
    pub fn encode(&self, seq: u32, out: &mut [u8]) -> Result<usize, WireError> {
        if out.len() < SERVICE_CMD_FRAME_LEN {
            return Err(WireError::BufferTooSmall);
        }
        let mut w = Writer::new(out);
        w.bytes(&MAGIC_SERVICE_CMD);
        w.u8(PROTOCOL_VERSION);
        w.u8(MSG_TYPE_SERVICE_CMD);
        w.u16(SERVICE_CMD_PAYLOAD_LEN as u16);
        w.u32(seq);
        match *self {
            Self::ClearPortLock {
                port_index,
                diode_c_to_d_mv,
                diode_d_to_c_mv,
            } => {
                w.u8(1);
                w.u8(port_index);
                w.u16(diode_c_to_d_mv);
                w.u16(diode_d_to_c_mv);
            }
            Self::ResetShoulderHits { arm_index } => {
                w.u8(2);
                w.u8(arm_index);
                w.u16(0);
                w.u16(0);
            }
        }
        let body_len = w.pos;
        let crc = crc32c(&w.buf[..body_len]);
        w.u32(crc);
        Ok(w.pos)
    }

    pub fn decode(frame: &[u8]) -> Result<(u32, Self), WireError> {
        let seq = verify_header_and_crc(
            frame,
            MAGIC_SERVICE_CMD,
            MSG_TYPE_SERVICE_CMD,
            SERVICE_CMD_PAYLOAD_LEN,
        )?;
        let mut r =
            Reader::new(&frame[FRAME_HEADER_LEN..FRAME_HEADER_LEN + SERVICE_CMD_PAYLOAD_LEN]);
        let op = r.u8()?;
        let idx = r.u8()?;
        let a = r.u16()?;
        let b = r.u16()?;
        let cmd = match op {
            1 => Self::ClearPortLock {
                port_index: idx,
                diode_c_to_d_mv: a,
                diode_d_to_c_mv: b,
            },
            2 => Self::ResetShoulderHits { arm_index: idx },
            _ => return Err(WireError::InvalidEnumValue),
        };
        Ok((seq, cmd))
    }
}

/// Saturating voltage-in-volts to millivolts `u32` conversion (never wraps, rejects NaN).
#[inline]
pub fn volts_to_mv_u32(v: f32) -> u32 {
    if !v.is_finite() || v <= 0.0 {
        0
    } else if v >= 4_000_000.0 {
        u32::MAX
    } else {
        (v * 1000.0 + 0.5) as u32
    }
}

/// Saturating voltage-in-volts to millivolts `u16` conversion (clamped at 65,535 mV).
#[inline]
pub fn volts_to_mv_u16(v: f32) -> u16 {
    let mv = volts_to_mv_u32(v);
    if mv > u16::MAX as u32 {
        u16::MAX
    } else {
        mv as u16
    }
}

fn verify_header_and_crc(
    frame: &[u8],
    expected_magic: [u8; 2],
    expected_msg_type: u8,
    expected_payload_len: usize,
) -> Result<u32, WireError> {
    let total_expected = FRAME_HEADER_LEN + expected_payload_len + FRAME_CRC_LEN;
    if frame.len() < FRAME_HEADER_LEN + FRAME_CRC_LEN {
        return Err(WireError::FrameTooShort);
    }
    if frame[0..2] != expected_magic {
        return Err(WireError::BadMagic);
    }
    let version = frame[2];
    if version != PROTOCOL_VERSION {
        return Err(WireError::UnsupportedVersion(version));
    }
    let msg_type = frame[3];
    if msg_type != expected_msg_type {
        return Err(WireError::UnexpectedMsgType(msg_type));
    }
    let declared_payload_len = u16::from_le_bytes([frame[4], frame[5]]) as usize;
    if declared_payload_len != expected_payload_len || frame.len() != total_expected {
        return Err(WireError::LengthMismatch {
            expected: total_expected,
            got: frame.len(),
        });
    }
    let seq = u32::from_le_bytes([frame[6], frame[7], frame[8], frame[9]]);
    let body_end = FRAME_HEADER_LEN + expected_payload_len;
    let got_crc = u32::from_le_bytes([
        frame[body_end],
        frame[body_end + 1],
        frame[body_end + 2],
        frame[body_end + 3],
    ]);
    let expected_crc = crc32c(&frame[..body_end]);
    if got_crc != expected_crc {
        return Err(WireError::CrcMismatch {
            expected: expected_crc,
            got: got_crc,
        });
    }
    Ok(seq)
}

struct Writer<'a> {
    buf: &'a mut [u8],
    pos: usize,
}

impl<'a> Writer<'a> {
    fn new(buf: &'a mut [u8]) -> Self {
        Self { buf, pos: 0 }
    }
    fn bytes(&mut self, src: &[u8]) {
        self.buf[self.pos..self.pos + src.len()].copy_from_slice(src);
        self.pos += src.len();
    }
    fn u8(&mut self, v: u8) {
        self.buf[self.pos] = v;
        self.pos += 1;
    }
    fn u16(&mut self, v: u16) {
        self.bytes(&v.to_le_bytes());
    }
    fn i16(&mut self, v: i16) {
        self.bytes(&v.to_le_bytes());
    }
    fn u32(&mut self, v: u32) {
        self.bytes(&v.to_le_bytes());
    }
    fn i32(&mut self, v: i32) {
        self.bytes(&v.to_le_bytes());
    }
    fn u64(&mut self, v: u64) {
        self.bytes(&v.to_le_bytes());
    }
    fn f32(&mut self, v: f32) {
        self.bytes(&v.to_le_bytes());
    }
}

struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }
    fn take<const N: usize>(&mut self) -> Result<[u8; N], WireError> {
        if self.pos + N > self.buf.len() {
            return Err(WireError::FrameTooShort);
        }
        let mut out = [0u8; N];
        out.copy_from_slice(&self.buf[self.pos..self.pos + N]);
        self.pos += N;
        Ok(out)
    }
    fn u8(&mut self) -> Result<u8, WireError> {
        Ok(self.take::<1>()?[0])
    }
    fn u16(&mut self) -> Result<u16, WireError> {
        Ok(u16::from_le_bytes(self.take::<2>()?))
    }
    fn i16(&mut self) -> Result<i16, WireError> {
        Ok(i16::from_le_bytes(self.take::<2>()?))
    }
    fn u32(&mut self) -> Result<u32, WireError> {
        Ok(u32::from_le_bytes(self.take::<4>()?))
    }
    fn i32(&mut self) -> Result<i32, WireError> {
        Ok(i32::from_le_bytes(self.take::<4>()?))
    }
    fn u64(&mut self) -> Result<u64, WireError> {
        Ok(u64::from_le_bytes(self.take::<8>()?))
    }
    fn finite_f32(&mut self) -> Result<f32, WireError> {
        let v = f32::from_le_bytes(self.take::<4>()?);
        if v.is_finite() {
            Ok(v)
        } else {
            Err(WireError::NonFiniteFloat)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn head_to_nerv_round_trip() {
        let mut cmd = HeadToNerv {
            seq: 42,
            host_timestamp_us: 1_234_567_890,
            active_limb_mask: (1u32 << 25) - 1,
            cmd_flags: head_flags::FAN_ADVISORY_ON,
            motors: [MotorCommand::default(); MAX_MOTORS],
        };
        cmd.motors[0] = MotorCommand {
            q_des: 0.45,
            dq_des: -0.25,
            kp: 40.0,
            kd: 1.5,
            tau_ff: 3.2,
        };
        cmd.motors[30] = MotorCommand {
            q_des: -1.1,
            dq_des: 0.0,
            kp: 12.0,
            kd: 0.5,
            tau_ff: -0.8,
        };

        let mut buf = [0u8; MAX_WIRE_FRAME_BYTES];
        let n = cmd.encode(&mut buf).unwrap();
        assert_eq!(n, HEAD_TO_NERV_FRAME_LEN);
        let decoded = HeadToNerv::decode(&buf[..n]).unwrap();
        assert_eq!(decoded, cmd);
    }

    #[test]
    fn head_to_nerv_rejects_nan_inf_negative_gains_and_unknown_flags() {
        let mut buf = [0u8; MAX_WIRE_FRAME_BYTES];
        let cmd = HeadToNerv::default();
        let n = cmd.encode(&mut buf).unwrap();

        // Inject NaN directly into motor[3].q_des and recompute CRC to ensure decode catches NaN
        let motor3_offset = FRAME_HEADER_LEN + 16 + 3 * MOTOR_COMMAND_BYTES;
        buf[motor3_offset..motor3_offset + 4].copy_from_slice(&f32::NAN.to_le_bytes());
        let body_end = n - FRAME_CRC_LEN;
        let crc = crc32c(&buf[..body_end]);
        buf[body_end..n].copy_from_slice(&crc.to_le_bytes());
        assert_eq!(HeadToNerv::decode(&buf[..n]), Err(WireError::NonFiniteFloat));

        // Inject +Inf into tau_ff
        buf[motor3_offset..motor3_offset + 4].copy_from_slice(&0.0f32.to_le_bytes());
        buf[motor3_offset + 16..motor3_offset + 20].copy_from_slice(&f32::INFINITY.to_le_bytes());
        let crc = crc32c(&buf[..body_end]);
        buf[body_end..n].copy_from_slice(&crc.to_le_bytes());
        assert_eq!(HeadToNerv::decode(&buf[..n]), Err(WireError::NonFiniteFloat));

        // Inject negative kp
        buf[motor3_offset + 16..motor3_offset + 20].copy_from_slice(&0.0f32.to_le_bytes());
        buf[motor3_offset + 8..motor3_offset + 12].copy_from_slice(&(-1.0f32).to_le_bytes());
        let crc = crc32c(&buf[..body_end]);
        buf[body_end..n].copy_from_slice(&crc.to_le_bytes());
        assert_eq!(HeadToNerv::decode(&buf[..n]), Err(WireError::NonFiniteFloat));

        // Unknown / unauthorized flag bit (e.g. attempting to smuggle an arm bit)
        let bad_cmd = HeadToNerv {
            cmd_flags: 1 << 31,
            ..HeadToNerv::default()
        };
        assert_eq!(
            bad_cmd.encode(&mut buf),
            Err(WireError::InvalidFlags(1 << 31))
        );
    }

    #[test]
    fn head_to_nerv_rejects_corrupted_crc() {
        let mut buf = [0u8; MAX_WIRE_FRAME_BYTES];
        let cmd = HeadToNerv::default();
        let n = cmd.encode(&mut buf).unwrap();
        buf[20] ^= 0x80;
        assert!(matches!(
            HeadToNerv::decode(&buf[..n]),
            Err(WireError::CrcMismatch { .. })
        ));
    }

    #[test]
    fn nerv_to_head_round_trip_supports_mini_and_pro() {
        let mut tlm = NervToHead {
            seq: 9001,
            nerv_timestamp_us: 99_887_766,
            board_kind: BoardKind::NervPro,
            safety_state: SafetyStateWire::Running,
            fault_port_mask: 0,
            enabled_port_mask: 0b0001_1111,
            active_limb_mask: (1u32 << 31) - 1,
            status_flags: status_flags::STOP_LATCH_ARMED
                | status_flags::BREAKER_CLOSED
                | status_flags::CURRENT_LIMITED
                | status_flags::FANS_ON,
            last_fault: FaultCode::None,
            board_temp_deci_c: 412,
            v_bus_mv: 50_400,
            v_in_mv: 50_450,
            i_total_ma: 42_300,
            port_current_ma: [18_000, 17_500, 2_100, 2_200, 2_500],
            leg_avg_450ms_ma: [19_400, 18_100],
            leg_avg_300ms_ma: [21_200, 20_000],
            brake_energy_j: 120,
            imu_gyro_rad_s: [0.01, -0.02, 0.03],
            imu_accel_m_s2: [0.0, 0.0, 9.81],
            shoulder_hits: [12, 7],
            motors: [MotorTelemetry::default(); MAX_MOTORS],
        };
        tlm.motors[30] = MotorTelemetry {
            q: 0.123,
            dq: -0.456,
            tau: 12.34,
            temp_deci_c: 485,
            fault_bits: 0,
            mode: 2,
            vbus_mv: 50_350,
            stale_ms: 5,
        };

        let mut buf = [0u8; MAX_WIRE_FRAME_BYTES];
        let n = tlm.encode(&mut buf).unwrap();
        assert_eq!(n, NERV_TO_HEAD_FRAME_LEN);
        let decoded = NervToHead::decode(&buf[..n]).unwrap();
        assert_eq!(decoded, tlm);
    }

    #[test]
    fn service_command_round_trip() {
        let mut buf = [0u8; 64];
        let clear = ServiceCommand::ClearPortLock {
            port_index: 2,
            diode_c_to_d_mv: 2100,
            diode_d_to_c_mv: 2200,
        };
        let n = clear.encode(77, &mut buf).unwrap();
        assert_eq!(ServiceCommand::decode(&buf[..n]).unwrap(), (77, clear));

        let reset = ServiceCommand::ResetShoulderHits { arm_index: 1 };
        let n2 = reset.encode(78, &mut buf).unwrap();
        assert_eq!(ServiceCommand::decode(&buf[..n2]).unwrap(), (78, reset));
    }

    #[test]
    fn v_bus_mv_handles_high_transient_without_overflow() {
        assert_eq!(volts_to_mv_u32(95.4), 95_400);
        assert_eq!(volts_to_mv_u32(-1.0), 0);
        assert_eq!(volts_to_mv_u32(f32::NAN), 0);
        assert_eq!(volts_to_mv_u16(95.4), u16::MAX);
    }
}
