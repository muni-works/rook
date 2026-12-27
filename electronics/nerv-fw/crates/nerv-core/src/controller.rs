//! Top-level `#![no_std]` safety FSM and 200 Hz controller (`NervController`)
//! for `nerv` (rook mini) and `nerv-pro` (rook full).

use crate::board::{
    BoardConfig, PrechargeMode, BRAKE_OK_REST_MIN_V, BRAKE_VS_MAX_V, BRAKE_VS_MIN_V,
    PRECHARGE_MAX_DELTA_V, R10_COOLDOWN_MS, SHORT_TEST_MIN_VBUS_V, START_MAX_BOARD_TEMP_C,
    START_MAX_RESIDUAL_VBUS_V, START_MIN_BATTERY_V, WATCHDOG_PORT_OFF_MS, WATCHDOG_STOP_MS,
};
use crate::eeprom::{
    EepromRecord, EepromStorage, PORT_UNLOCK_MIN_DIODE_MV, SHOULDER_HITS_LIMIT, SHOULDER_HITS_WARN,
};
use crate::io::{CanBusTx, HardwareInputs, HardwareOutputs};
use crate::limiter::{CurrentLimitResult, CurrentLimiter};
use crate::monitors::{MonitorAction, MonitorFlags, SafetyMonitors};
use crate::motor_setup::{MotorSetupGate, SetupStatus};
use nerv_proto::robstride::{
    decode_feedback, decode_param_reply, encode_mit_cmd, encode_read_param, encode_stop, CanFrame,
    COMM_TYPE_FEEDBACK, COMM_TYPE_READ_PARAM, MODE_RUN, PARAM_VBUS,
};
use nerv_proto::wire::{
    head_flags, status_flags, volts_to_mv_u16, volts_to_mv_u32, FaultCode, HeadToNerv,
    MotorCommand, MotorTelemetry, NervToHead, SafetyStateWire, ServiceCommand, MAX_MOTORS,
    MAX_PORTS,
};

/// Result of one 5 ms controller tick.
pub struct TickResult {
    pub outputs: HardwareOutputs,
    pub telemetry: NervToHead,
    /// True if EEPROM storage was modified on this tick and should be flushed asynchronously to `U27`.
    pub eeprom_dirty: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ShortTestPhase {
    FillBus { started_ms: u64 },
    WaitPortEngage { started_ms: u64, bus_before_v_mv: u32 },
    Pulse { pulse_idx: u8, started_ms: u64, min_vbus_mv: u32 },
    CooldownBeforeProof { started_ms: u64 },
    ProofOffPulse { started_ms: u64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MainPrechargePhase {
    BstWait { started_ms: u64 },
    Pulse { started_ms: u64 },
    BreakerClosedCheck { started_ms: u64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PortPrechargePhase {
    WaitAllNotCharged { started_ms: u64 },
    PulseBstWait { started_ms: u64 },
    PulseTrain { started_ms: u64, pulse_idx: u8, phase_started_ms: u64, pulse_on: bool },
    SharedChargerPort { port_idx: usize, started_ms: u64 },
    LatchPulse { started_ms: u64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    SafeOff,
    PreArmCheck { started_ms: u64 },
    ShortTest { port_idx: usize, phase: ShortTestPhase },
    MainPrecharge { phase: MainPrechargePhase },
    PortPrecharge { phase: PortPrechargePhase },
    MotorSetup,
    Running,
    SoftDamp { started_ms: u64, reason: FaultCode },
    TripBrakingWindow {
        started_ms: u64,
        tripped_port_mask: u8,
        vbus_at_trip_mv: u32,
        stop_burst_count: u8,
        reason: FaultCode,
    },
    FaultLocked { reason: FaultCode },
}

impl State {
    const fn wire(self) -> SafetyStateWire {
        match self {
            Self::SafeOff => SafetyStateWire::SafeOff,
            Self::PreArmCheck { .. } => SafetyStateWire::PreArmCheck,
            Self::ShortTest { .. } => SafetyStateWire::ShortTest,
            Self::MainPrecharge { .. } => SafetyStateWire::MainPrecharge,
            Self::PortPrecharge { .. } => SafetyStateWire::PortPrecharge,
            Self::MotorSetup => SafetyStateWire::MotorSetup,
            Self::Running => SafetyStateWire::Running,
            Self::SoftDamp { .. } => SafetyStateWire::SoftDamp,
            Self::TripBrakingWindow { .. } => SafetyStateWire::TripBrakingWindow,
            Self::FaultLocked { .. } => SafetyStateWire::FaultLocked,
        }
    }
}

/// Complete `nerv` / `nerv-pro` safety state machine & 200 Hz real-time controller.
pub struct NervController {
    cfg: BoardConfig,
    state: State,
    eeprom: EepromStorage,
    record: EepromRecord,
    eeprom_corrupt: bool,
    eeprom_dirty: bool,

    // Hardware E-stop cycle tracking (`STATUS.md`: must see STOP_CLR low then high since power-on)
    seen_estop_low: bool,
    seen_estop_cycle: bool,
    prev_btn_pwr: bool,

    // Subsystems
    monitors: SafetyMonitors,
    limiter: CurrentLimiter,
    setup_gate: MotorSetupGate,

    // Active motor state & timestamps
    motor_tlm: [MotorTelemetry; MAX_MOTORS],
    motor_last_rx_ms: [u64; MAX_MOTORS],
    motor_seen: [bool; MAX_MOTORS],
    vbus_poll_cursor: [u8; MAX_PORTS],

    // Latest validated head command & watchdog
    last_head_cmd: HeadToNerv,
    last_head_rx_ms: u64,
    head_ever_seen: bool,
    usb_stale: bool,

    // Enabled port tracking, telemetry sequence, last fault & monitor flags
    enabled_ports: [bool; MAX_PORTS],
    last_fault: FaultCode,
    last_mon_flags: MonitorFlags,
    last_limit_res: Option<CurrentLimitResult>,
    fans_on: bool,
    tlm_seq: u32,
}

impl NervController {
    /// Initialize the controller from board config and the EEPROM image read from `U27`.
    pub fn new(cfg: BoardConfig, eeprom: EepromStorage) -> Self {
        let loaded = eeprom.load(cfg.num_ports);
        let monitors = SafetyMonitors::new(
            &cfg,
            loaded.record.brake_energy_j,
            loaded.record.leg_rms_seed_da,
        );
        let (initial_state, initial_fault) = if loaded.corrupt {
            (State::FaultLocked { reason: FaultCode::EepromCorrupt }, FaultCode::EepromCorrupt)
        } else if loaded.record.locked_port_mask != 0 {
            (
                State::FaultLocked {
                    reason: FaultCode::PortLockedEeprom,
                },
                FaultCode::PortLockedEeprom,
            )
        } else {
            (State::SafeOff, FaultCode::None)
        };

        Self {
            cfg,
            state: initial_state,
            eeprom,
            record: loaded.record,
            eeprom_corrupt: loaded.corrupt,
            eeprom_dirty: loaded.dirty_shutdown_detected && !loaded.corrupt,
            seen_estop_low: false,
            seen_estop_cycle: false,
            prev_btn_pwr: false,
            monitors,
            limiter: CurrentLimiter::new(),
            setup_gate: MotorSetupGate::new(),
            motor_tlm: [MotorTelemetry::default(); MAX_MOTORS],
            motor_last_rx_ms: [0; MAX_MOTORS],
            motor_seen: [false; MAX_MOTORS],
            vbus_poll_cursor: [0; MAX_PORTS],
            last_head_cmd: HeadToNerv::default(),
            last_head_rx_ms: 0,
            head_ever_seen: false,
            usb_stale: false,
            enabled_ports: [false; MAX_PORTS],
            last_fault: initial_fault,
            last_mon_flags: MonitorFlags::default(),
            last_limit_res: None,
            fans_on: false,
            tlm_seq: 0,
        }
    }

    pub const fn config(&self) -> &BoardConfig {
        &self.cfg
    }

    pub const fn state_wire(&self) -> SafetyStateWire {
        self.state.wire()
    }

    pub const fn last_fault(&self) -> FaultCode {
        self.last_fault
    }

    pub const fn locked_port_mask(&self) -> u8 {
        self.record.locked_port_mask
    }

    pub const fn eeprom_storage(&self) -> &EepromStorage {
        &self.eeprom
    }

    pub fn clear_eeprom_dirty_flag(&mut self) {
        self.eeprom_dirty = false;
    }

    /// Feed a validated [`HeadToNerv`] packet received over USB.
    ///
    /// **Safety contract:** This method can NEVER arm `U4` or leave `SafeOff`/`FaultLocked`.
    /// It updates desired joint targets, fan advisory, rain mode, hoist confirmation, and
    /// safe-direction `SOFT_DAMP_REQUEST`.
    pub fn on_head_command(&mut self, cmd: HeadToNerv, now_ms: u64) {
        self.last_head_cmd = cmd;
        self.last_head_rx_ms = now_ms;
        self.head_ever_seen = true;
        self.usb_stale = false;

        // Safe-direction soft-damp request from head
        if (cmd.cmd_flags & head_flags::SOFT_DAMP_REQUEST) != 0 && matches!(self.state, State::Running)
        {
            self.enter_soft_damp(now_ms, FaultCode::SoftDampRequested);
        }
    }

    /// Process a USB maintenance [`ServiceCommand`].
    /// Strictly refused unless breaker & all ports are OFF (`SafeOff` or `FaultLocked`)!
    pub fn on_service_command(&mut self, cmd: ServiceCommand) -> bool {
        if !matches!(self.state, State::SafeOff | State::FaultLocked { .. }) {
            return false;
        }
        match cmd {
            ServiceCommand::ClearPortLock {
                port_index,
                diode_c_to_d_mv,
                diode_d_to_c_mv,
            } => {
                let idx = port_index as usize;
                if idx >= self.cfg.num_ports {
                    return false;
                }
                // STATUS.md: both meter diode readings must be open or >= 1.5 V (1500 mV)!
                if diode_c_to_d_mv < PORT_UNLOCK_MIN_DIODE_MV
                    || diode_d_to_c_mv < PORT_UNLOCK_MIN_DIODE_MV
                {
                    return false;
                }
                self.record.locked_port_mask &= !(1u8 << idx);
                self.record.ports_on_dirty = false;
                self.eeprom_corrupt = false;
                self.persist_record();
                if self.record.locked_port_mask == 0 && !self.monitors.brake_fault_latched() {
                    self.state = State::SafeOff;
                    self.last_fault = FaultCode::None;
                }
                true
            }
            ServiceCommand::ResetShoulderHits { arm_index } => {
                let idx = arm_index as usize;
                if idx >= 2 {
                    return false;
                }
                self.record.shoulder_hits[idx] = 0;
                self.persist_record();
                true
            }
        }
    }

    /// Feed an inbound Classic CAN frame received on `bus` (`0..num_ports`).
    pub fn on_can_rx(
        &mut self,
        bus: u8,
        frame: &CanFrame,
        inputs: &HardwareInputs,
        tx: &mut CanBusTx,
    ) {
        let bus_idx = bus as usize;
        if bus_idx >= self.cfg.num_ports {
            return;
        }

        // STATUS.md: With breaker closed and ALL ports OFF, NO motor may answer on any port!
        // If one answers -> Q11..Q15 is stuck ON -> open breaker and lock that port!
        if matches!(
            self.state,
            State::MainPrecharge {
                phase: MainPrechargePhase::BreakerClosedCheck { .. }
            }
        ) && !self.enabled_ports[bus_idx]
        {
            self.lock_port_and_fault(1u8 << bus_idx, FaultCode::PortStuckOn);
            return;
        }

        match frame.comm_type() {
            COMM_TYPE_READ_PARAM => {
                if let Some(reply) = decode_param_reply(frame) {
                    if matches!(self.state, State::MotorSetup) {
                        self.setup_gate
                            .on_param_reply(&self.cfg, bus, reply, inputs.now_ms, tx);
                    } else if reply.index == PARAM_VBUS
                        && reply.ok
                        && let Some(slot_idx) = find_slot(&self.cfg, bus, reply.motor_id)
                    {
                        let mv_f = reply.as_f32();
                        self.motor_tlm[slot_idx].vbus_mv = volts_to_mv_u16(mv_f);
                        if let Some(fault) = self.monitors.on_motor_vbus_sample(
                            &self.cfg,
                            slot_idx,
                            inputs.v_bus_v,
                            mv_f,
                            inputs.port_i_a[bus_idx],
                        ) {
                            self.lock_port_and_fault(1u8 << bus_idx, fault);
                        }
                    }
                }
            }
            COMM_TYPE_FEEDBACK => {
                let motor_id = ((frame.id >> 8) & 0xFF) as u8;
                let Some(slot_idx) = find_slot(&self.cfg, bus, motor_id) else {
                    return;
                };
                let model = self.cfg.motors[slot_idx].model;
                if let Some(fb) = decode_feedback(frame, model) {
                    self.motor_tlm[slot_idx].q = fb.pos_rad;
                    self.motor_tlm[slot_idx].dq = fb.vel_rad_s;
                    self.motor_tlm[slot_idx].tau = fb.tau_nm;
                    self.motor_tlm[slot_idx].temp_deci_c = fb.temp_deci_c;
                    self.motor_tlm[slot_idx].fault_bits = fb.fault_bits;
                    self.motor_tlm[slot_idx].mode = fb.mode;
                    self.motor_tlm[slot_idx].stale_ms = 0;
                    self.motor_last_rx_ms[slot_idx] = inputs.now_ms;
                    self.motor_seen[slot_idx] = true;

                    if matches!(self.state, State::MotorSetup) {
                        self.setup_gate.on_feedback(&self.cfg, bus, fb);
                    } else if matches!(self.state, State::Running) && fb.fault_bits != 0 {
                        self.enter_soft_damp(inputs.now_ms, FaultCode::MotorFaultReported);
                    }
                }
            }
            _ => {}
        }
    }

    /// Execute one 5 ms (200 Hz) control & safety tick.
    ///
    /// Outbound CAN frames are appended to `tx`; the caller flushes `tx` to the
    /// physical CAN controllers and clears it after transmission.
    pub fn tick(&mut self, inputs: &HardwareInputs, tx: &mut CanBusTx) -> TickResult {
        let now_ms = inputs.now_ms;

        // 1. Track hardware E-stop cycle (`STOP_CLR` seen LOW, then HIGH since power-on)
        if !inputs.stop_clr {
            self.seen_estop_low = true;
        } else if self.seen_estop_low {
            self.seen_estop_cycle = true;
        }
        let btn_rising = inputs.btn_pwr_pressed && !self.prev_btn_pwr;
        self.prev_btn_pwr = inputs.btn_pwr_pressed;

        // 2. Hardware E-stop (`STOP_CLR` low) or unexpected bus loss overrides EVERY active state!
        let active_power_state = !matches!(self.state, State::SafeOff | State::FaultLocked { .. });
        if active_power_state && !inputs.stop_clr {
            // STATUS.md: when STOP_CLR goes low, also take HS_INP low & BUS_CUT high immediately
            self.enabled_ports = [false; MAX_PORTS];
            self.fans_on = false;
            self.state = State::SafeOff;
            self.last_fault = FaultCode::HardwareEstop;
            // Clear dirty marker on deliberate E-stop only if no port tripped
            if self.record.locked_port_mask == 0 && self.record.ports_on_dirty {
                self.record.ports_on_dirty = false;
                self.persist_record();
            }
            return self.finish_tick(inputs, HardwareOutputs::emergency_cut());
        }

        // 3. Hardware port trip (`Px_OFF` low while port is enabled) -> 10 ms braking window!
        if matches!(
            self.state,
            State::MotorSetup | State::Running | State::SoftDamp { .. }
        ) {
            let mut tripped_mask = 0u8;
            for p in 0..self.cfg.num_ports {
                if self.enabled_ports[p] && !inputs.port_off[p] {
                    tripped_mask |= 1u8 << p;
                }
            }
            if tripped_mask != 0 {
                // Immediately disable tripped port(s), lock them in EEPROM, enter 10 ms braking window
                for p in 0..self.cfg.num_ports {
                    if (tripped_mask & (1u8 << p)) != 0 {
                        self.enabled_ports[p] = false;
                    }
                }
                self.record.locked_port_mask |= tripped_mask;
                self.persist_record();
                self.fans_on = false;
                self.last_fault = FaultCode::PortHardwareTrip;
                self.send_stop_all_motors(tx);
                self.state = State::TripBrakingWindow {
                    started_ms: now_ms,
                    tripped_port_mask: tripped_mask,
                    vbus_at_trip_mv: volts_to_mv_u32(inputs.v_bus_v),
                    stop_burst_count: 1,
                    reason: FaultCode::PortHardwareTrip,
                };
            }
        }

        // 4. Unexpected bus loss while breaker is commanded closed (`STATUS.md`: distinguish E-stop / empty pack / breaker trip)
        if matches!(
            self.state,
            State::PortPrecharge { .. }
                | State::MotorSetup
                | State::Running
                | State::SoftDamp { .. }
        ) && inputs.v_bus_v < 20.0
        {
            let cause = if !inputs.stop_clr {
                FaultCode::HardwareEstop
            } else if inputs.v_in_v < 36.0 {
                FaultCode::BatteryUnderVoltageRun
            } else {
                // Breaker tripped without identifying which port -> lock ALL ports per STATUS.md!
                let all_mask = ((1u16 << self.cfg.num_ports) - 1) as u8;
                self.record.locked_port_mask |= all_mask;
                self.persist_record();
                FaultCode::BreakerTripped
            };
            self.enabled_ports = [false; MAX_PORTS];
            self.fans_on = false;
            self.last_fault = cause;
            self.state = State::FaultLocked { reason: cause };
            return self.finish_tick(inputs, HardwareOutputs::emergency_cut());
        }

        // 5. Execute current state
        let mut out = HardwareOutputs::safe_off();

        match self.state {
            State::SafeOff => {
                self.enabled_ports = [false; MAX_PORTS];
                self.fans_on = false;
                // Arming requires: no locked ports, no brake fault, E-stop cycle observed,
                // STOP_CLR currently HIGH, and LOCAL physical BTN_PWR press!
                if btn_rising
                    && inputs.stop_clr
                    && self.seen_estop_cycle
                    && self.record.locked_port_mask == 0
                    && !self.monitors.brake_fault_latched()
                {
                    out.stop_pre_pulse = true;
                    self.state = State::PreArmCheck { started_ms: now_ms };
                }
            }

            State::PreArmCheck { started_ms } => {
                // Wait for U4 hardware latch STOP_Q to read armed (with 100 ms timeout)
                if !inputs.stop_q {
                    if now_ms.saturating_sub(started_ms) > 100 {
                        self.state = State::SafeOff;
                    } else {
                        out.stop_pre_pulse = true;
                    }
                } else if inputs.v_in_v < START_MIN_BATTERY_V {
                    self.abort_to_safe_off(FaultCode::BatteryUnderVoltageStart);
                } else if inputs.v_bus_v >= START_MAX_RESIDUAL_VBUS_V {
                    self.lock_all_and_fault(FaultCode::BreakerStuckClosedAtStart);
                } else if inputs.board_temp_c > START_MAX_BOARD_TEMP_C {
                    self.abort_to_safe_off(FaultCode::BoardOverTempStart);
                } else if self.monitors.brake_energy_j() >= 20_000.0 {
                    self.abort_to_safe_off(FaultCode::BrakeOverEnergy);
                } else {
                    // Verify ALL active Px_NCH read "not charged" (`true`) before starting!
                    let all_not_charged = (0..self.cfg.num_ports).all(|p| inputs.port_nch[p]);
                    if !all_not_charged {
                        let limit = match self.cfg.precharge_mode {
                            PrechargeMode::PulseTrain {
                                nch_wait_limit_ms, ..
                            }
                            | PrechargeMode::SharedCharger {
                                nch_wait_limit_ms, ..
                            } => nch_wait_limit_ms,
                        };
                        if now_ms.saturating_sub(started_ms) >= limit {
                            self.lock_all_and_fault(FaultCode::ComparatorStuckCharged);
                        }
                    } else if self.cfg.run_short_test_on_start {
                        self.state = State::ShortTest {
                            port_idx: 0,
                            phase: ShortTestPhase::FillBus { started_ms: now_ms },
                        };
                    } else {
                        self.state = State::MainPrecharge {
                            phase: MainPrechargePhase::BstWait { started_ms: now_ms },
                        };
                    }
                }
            }

            State::ShortTest { port_idx, phase } => {
                // Breaker stays OPEN (`hs_inpm = false`) throughout the entire short test!
                out.hs_inpm = false;
                match phase {
                    ShortTestPhase::FillBus { started_ms } => {
                        out.hs_pch = true;
                        let elapsed = now_ms.saturating_sub(started_ms);
                        if elapsed >= 25 {
                            if inputs.v_in_v - inputs.v_bus_v > PRECHARGE_MAX_DELTA_V {
                                self.lock_port_and_fault(
                                    1u8 << port_idx,
                                    FaultCode::MainPrechargeFailed,
                                );
                            } else {
                                self.state = State::ShortTest {
                                    port_idx,
                                    phase: ShortTestPhase::WaitPortEngage {
                                        started_ms: now_ms,
                                        bus_before_v_mv: volts_to_mv_u32(inputs.v_bus_v),
                                    },
                                };
                            }
                        }
                    }
                    ShortTestPhase::WaitPortEngage {
                        started_ms,
                        bus_before_v_mv,
                    } => {
                        out.port_enm[port_idx] = true;
                        let elapsed = now_ms.saturating_sub(started_ms);
                        let v_now_mv = volts_to_mv_u32(inputs.v_bus_v);
                        // Wait for bus voltage drop indicating port FET engaged (or 120 ms max)
                        if v_now_mv + 2000 < bus_before_v_mv || elapsed >= 120 {
                            self.state = State::ShortTest {
                                port_idx,
                                phase: ShortTestPhase::Pulse {
                                    pulse_idx: 0,
                                    started_ms: now_ms,
                                    min_vbus_mv: u32::MAX,
                                },
                            };
                        }
                    }
                    ShortTestPhase::Pulse {
                        pulse_idx,
                        started_ms,
                        mut min_vbus_mv,
                    } => {
                        out.port_enm[port_idx] = true;
                        out.hs_pch = true;
                        let elapsed = now_ms.saturating_sub(started_ms);
                        // STATUS.md: track LOWEST bus voltage in last 8 ms of each 25 ms pulse
                        if elapsed >= 17 {
                            let mv = volts_to_mv_u32(inputs.v_bus_v);
                            if mv < min_vbus_mv {
                                min_vbus_mv = mv;
                            }
                        }
                        if elapsed >= 25 {
                            if pulse_idx < 2 {
                                self.state = State::ShortTest {
                                    port_idx,
                                    phase: ShortTestPhase::Pulse {
                                        pulse_idx: pulse_idx + 1,
                                        started_ms: now_ms,
                                        min_vbus_mv,
                                    },
                                };
                            } else {
                                // All 3 pulses complete -> check lowest bus voltage against 2.0 V limit!
                                let min_v = min_vbus_mv as f32 * 0.001;
                                if min_v < SHORT_TEST_MIN_VBUS_V {
                                    self.lock_port_and_fault(
                                        1u8 << port_idx,
                                        FaultCode::ShortTestFailed,
                                    );
                                } else {
                                    // Port off, 10 s cooldown before proving port is truly off!
                                    self.state = State::ShortTest {
                                        port_idx,
                                        phase: ShortTestPhase::CooldownBeforeProof {
                                            started_ms: now_ms,
                                        },
                                    };
                                }
                            }
                        } else {
                            self.state = State::ShortTest {
                                port_idx,
                                phase: ShortTestPhase::Pulse {
                                    pulse_idx,
                                    started_ms,
                                    min_vbus_mv,
                                },
                            };
                        }
                    }
                    ShortTestPhase::CooldownBeforeProof { started_ms } => {
                        // All ports off, R10 cools for 10 s
                        if now_ms.saturating_sub(started_ms) >= R10_COOLDOWN_MS {
                            self.state = State::ShortTest {
                                port_idx,
                                phase: ShortTestPhase::ProofOffPulse { started_ms: now_ms },
                            };
                        }
                    }
                    ShortTestPhase::ProofOffPulse { started_ms } => {
                        // Pulse R10 with all ports off -> bus must come within 3 V of VIN!
                        out.hs_pch = true;
                        if now_ms.saturating_sub(started_ms) >= 25 {
                            if inputs.v_in_v - inputs.v_bus_v > PRECHARGE_MAX_DELTA_V {
                                self.lock_port_and_fault(1u8 << port_idx, FaultCode::PortStuckOn);
                            } else if port_idx + 1 < self.cfg.num_ports {
                                // Bus is already filled for the next port!
                                self.state = State::ShortTest {
                                    port_idx: port_idx + 1,
                                    phase: ShortTestPhase::WaitPortEngage {
                                        started_ms: now_ms,
                                        bus_before_v_mv: volts_to_mv_u32(inputs.v_bus_v),
                                    },
                                };
                            } else {
                                // Last port proved off AND bus is pre-charged -> close breaker!
                                self.state = State::MainPrecharge {
                                    phase: MainPrechargePhase::BreakerClosedCheck {
                                        started_ms: now_ms,
                                    },
                                };
                            }
                        }
                    }
                }
            }

            State::MainPrecharge { phase } => match phase {
                MainPrechargePhase::BstWait { started_ms } => {
                    if now_ms.saturating_sub(started_ms) >= self.cfg.breaker_bst_wait_ms {
                        self.state = State::MainPrecharge {
                            phase: MainPrechargePhase::Pulse { started_ms: now_ms },
                        };
                    }
                }
                MainPrechargePhase::Pulse { started_ms } => {
                    out.hs_pch = true;
                    let elapsed = now_ms.saturating_sub(started_ms);
                    if elapsed >= 30 {
                        if inputs.v_in_v - inputs.v_bus_v > PRECHARGE_MAX_DELTA_V {
                            self.abort_to_safe_off(FaultCode::MainPrechargeFailed);
                        } else {
                            out.hs_inpm = true;
                            self.state = State::MainPrecharge {
                                phase: MainPrechargePhase::BreakerClosedCheck {
                                    started_ms: now_ms,
                                },
                            };
                        }
                    }
                }
                MainPrechargePhase::BreakerClosedCheck { started_ms } => {
                    out.hs_inpm = true;
                    // Brake self-test AFTER breaker closes, BEFORE first port goes on!
                    let mut brake_ok = true;
                    for ch in 0..self.cfg.num_brakes {
                        if inputs.brk_ok_v[ch] < BRAKE_OK_REST_MIN_V
                            || inputs.brk_vs_v[ch] < BRAKE_VS_MIN_V
                            || inputs.brk_vs_v[ch] > BRAKE_VS_MAX_V
                        {
                            brake_ok = false;
                        }
                    }
                    if !brake_ok {
                        self.abort_to_safe_off(FaultCode::BrakeSelfTestFailed);
                    } else if now_ms.saturating_sub(started_ms) >= 15 {
                        // Write dirty `"ports_on"` marker to EEPROM BEFORE enabling any port!
                        self.record.ports_on_dirty = true;
                        self.persist_record();
                        self.state = State::PortPrecharge {
                            phase: PortPrechargePhase::WaitAllNotCharged { started_ms: now_ms },
                        };
                    }
                }
            },

            State::PortPrecharge { phase } => {
                out.hs_inpm = true;
                match phase {
                    PortPrechargePhase::WaitAllNotCharged { started_ms } => {
                        let all_nch = (0..self.cfg.num_ports).all(|p| inputs.port_nch[p]);
                        match self.cfg.precharge_mode {
                            PrechargeMode::PulseTrain {
                                nch_wait_limit_ms, ..
                            } => {
                                if all_nch {
                                    self.state = State::PortPrecharge {
                                        phase: PortPrechargePhase::PulseBstWait {
                                            started_ms: now_ms,
                                        },
                                    };
                                } else if now_ms.saturating_sub(started_ms) >= nch_wait_limit_ms {
                                    self.lock_all_and_fault(FaultCode::ComparatorStuckCharged);
                                }
                            }
                            PrechargeMode::SharedCharger {
                                nch_wait_limit_ms, ..
                            } => {
                                if all_nch {
                                    self.state = State::PortPrecharge {
                                        phase: PortPrechargePhase::SharedChargerPort {
                                            port_idx: 0,
                                            started_ms: now_ms,
                                        },
                                    };
                                } else if now_ms.saturating_sub(started_ms) >= nch_wait_limit_ms {
                                    self.lock_all_and_fault(FaultCode::ComparatorStuckCharged);
                                }
                            }
                        }
                    }
                    PortPrechargePhase::PulseBstWait { started_ms } => {
                        for p in 0..self.cfg.num_ports {
                            out.port_enm[p] = true;
                        }
                        if let PrechargeMode::PulseTrain { bst_wait_ms, .. } =
                            self.cfg.precharge_mode
                            && now_ms.saturating_sub(started_ms) >= bst_wait_ms
                        {
                            self.state = State::PortPrecharge {
                                phase: PortPrechargePhase::PulseTrain {
                                    started_ms: now_ms,
                                    pulse_idx: 0,
                                    phase_started_ms: now_ms,
                                    pulse_on: true,
                                },
                            };
                        }
                    }
                    PortPrechargePhase::PulseTrain {
                        started_ms,
                        pulse_idx,
                        phase_started_ms,
                        pulse_on,
                    } => {
                        for p in 0..self.cfg.num_ports {
                            out.port_enm[p] = true;
                        }
                        if let PrechargeMode::PulseTrain {
                            pulse_on_ms,
                            pulse_off_ms,
                            first_pulse_short_check_ms,
                            timeout_ms,
                            ..
                        } = self.cfg.precharge_mode
                        {
                            // Check if all ports are charged (`Px_NCH` == LOW -> `false`)!
                            let all_charged = (0..self.cfg.num_ports).all(|p| !inputs.port_nch[p]);
                            if all_charged {
                                out.pp_clk_pulse = true;
                                for p in 0..self.cfg.num_ports {
                                    self.enabled_ports[p] = true;
                                }
                                self.state = State::PortPrecharge {
                                    phase: PortPrechargePhase::LatchPulse { started_ms: now_ms },
                                };
                            } else if now_ms.saturating_sub(started_ms) >= timeout_ms {
                                self.lock_all_and_fault(FaultCode::PortPrechargeTimeout);
                            } else {
                                out.pp_go = pulse_on;
                                let phase_elapsed = now_ms.saturating_sub(phase_started_ms);
                                // STATUS.md: 100 ms into first pulse, any port still drawing >= 75% short current -> cut!
                                if pulse_idx == 0
                                    && pulse_on
                                    && phase_elapsed >= first_pulse_short_check_ms
                                {
                                    for p in 0..self.cfg.num_ports {
                                        if inputs.port_i_a[p]
                                            >= self.cfg.ports[p].precharge_short_thresh_a
                                        {
                                            self.lock_port_and_fault(
                                                1u8 << p,
                                                FaultCode::PortPrechargeShort,
                                            );
                                            return self.finish_tick(
                                                inputs,
                                                HardwareOutputs::emergency_cut(),
                                            );
                                        }
                                    }
                                }
                                if pulse_on && phase_elapsed >= pulse_on_ms {
                                    self.state = State::PortPrecharge {
                                        phase: PortPrechargePhase::PulseTrain {
                                            started_ms,
                                            pulse_idx,
                                            phase_started_ms: now_ms,
                                            pulse_on: false,
                                        },
                                    };
                                } else if !pulse_on && phase_elapsed >= pulse_off_ms {
                                    self.state = State::PortPrecharge {
                                        phase: PortPrechargePhase::PulseTrain {
                                            started_ms,
                                            pulse_idx: pulse_idx.saturating_add(1),
                                            phase_started_ms: now_ms,
                                            pulse_on: true,
                                        },
                                    };
                                }
                            }
                        }
                    }
                    PortPrechargePhase::SharedChargerPort {
                        port_idx,
                        started_ms,
                    } => {
                        // `nerv-pro`: charge one branch at a time via shared LM5013 (`U39`)
                        for p in 0..=port_idx {
                            out.port_enm[p] = true;
                        }
                        out.pp_go = true;

                        let timeout_ms = match self.cfg.precharge_mode {
                            PrechargeMode::SharedCharger {
                                per_port_timeout_ms,
                                ..
                            } => per_port_timeout_ms,
                            _ => 3000,
                        };

                        if !inputs.port_nch[port_idx] {
                            // Port reached 83% comparator lock -> clock latch for this port!
                            out.pp_clk_pulse = true;
                            self.enabled_ports[port_idx] = true;
                            if port_idx + 1 < self.cfg.num_ports {
                                self.state = State::PortPrecharge {
                                    phase: PortPrechargePhase::SharedChargerPort {
                                        port_idx: port_idx + 1,
                                        started_ms: now_ms,
                                    },
                                };
                            } else {
                                self.state = State::PortPrecharge {
                                    phase: PortPrechargePhase::LatchPulse { started_ms: now_ms },
                                };
                            }
                        } else if now_ms.saturating_sub(started_ms) >= timeout_ms {
                            self.lock_port_and_fault(
                                1u8 << port_idx,
                                FaultCode::PortPrechargeTimeout,
                            );
                        }
                    }
                    PortPrechargePhase::LatchPulse { .. } => {
                        for p in 0..self.cfg.num_ports {
                            out.port_enm[p] = true;
                            self.enabled_ports[p] = true;
                        }
                        out.pp_clk_pulse = true;
                        self.setup_gate.reset();
                        self.state = State::MotorSetup;
                    }
                }
            }

            State::MotorSetup => {
                out.hs_inpm = true;
                for p in 0..self.cfg.num_ports {
                    out.port_enm[p] = self.enabled_ports[p];
                }
                match self.setup_gate.tick(&self.cfg, now_ms, tx) {
                    SetupStatus::InProgress => {}
                    SetupStatus::AllVerifiedAndEnabled => {
                        // Initialize hold pose & fresh watchdog timestamps at transition to Running
                        let init_pos = *self.setup_gate.initial_positions();
                        for (i, &q0) in init_pos.iter().enumerate() {
                            if self.cfg.motors[i].enabled {
                                self.last_head_cmd.motors[i] = MotorCommand {
                                    q_des: q0,
                                    dq_des: 0.0,
                                    kp: 20.0,
                                    kd: 1.0,
                                    tau_ff: 0.0,
                                };
                                self.motor_last_rx_ms[i] = now_ms;
                                self.motor_seen[i] = true;
                            }
                        }
                        self.last_head_cmd.active_limb_mask = self.cfg.active_limb_mask();
                        self.last_head_rx_ms = now_ms;
                        self.limiter.reset();
                        self.state = State::Running;
                    }
                    SetupStatus::Failed { .. } => {
                        self.send_stop_all_motors(tx);
                        self.abort_to_safe_off(FaultCode::MotorSetupFailed);
                        out = HardwareOutputs::emergency_cut();
                    }
                }
            }

            State::Running => {
                out.hs_inpm = true;
                for p in 0..self.cfg.num_ports {
                    out.port_enm[p] = self.enabled_ports[p];
                }

                // A. Record measured currents into rolling limiter windows
                self.limiter
                    .record_measured(inputs.i_total_a, [inputs.port_i_a[0], inputs.port_i_a[1]]);

                // B. Check dual watchdogs: Head USB (20 ms stop / 100 ms port-off)
                let usb_age_ms = now_ms.saturating_sub(self.last_head_rx_ms);
                if self.head_ever_seen && usb_age_ms > WATCHDOG_PORT_OFF_MS {
                    self.usb_stale = true;
                    self.send_stop_all_motors(tx);
                    self.orderly_ports_off(FaultCode::UsbWatchdogPortOff);
                    return self.finish_tick(inputs, HardwareOutputs::safe_off());
                } else if self.head_ever_seen && usb_age_ms > WATCHDOG_STOP_MS {
                    self.usb_stale = true;
                    self.enter_soft_damp(now_ms, FaultCode::UsbWatchdogStop);
                }

                // C. Check dual watchdogs: Per-Motor CAN (20 ms stop / 100 ms port-off)
                let mut worst_motor_watchdog: Option<(u8, FaultCode)> = None;
                for i in 0..MAX_MOTORS {
                    let slot = &self.cfg.motors[i];
                    if !slot.enabled {
                        continue;
                    }
                    let age = now_ms.saturating_sub(self.motor_last_rx_ms[i]);
                    self.motor_tlm[i].stale_ms = age.min(u16::MAX as u64) as u16;
                    if age > WATCHDOG_PORT_OFF_MS {
                        worst_motor_watchdog =
                            Some((slot.port_index, FaultCode::MotorWatchdogPortOff));
                        break;
                    } else if age > WATCHDOG_STOP_MS && worst_motor_watchdog.is_none() {
                        worst_motor_watchdog =
                            Some((slot.port_index, FaultCode::MotorWatchdogStop));
                    }
                }
                if let Some((port_idx, fault)) = worst_motor_watchdog {
                    if fault == FaultCode::MotorWatchdogPortOff {
                        self.send_stop_all_motors(tx);
                        self.enabled_ports[port_idx as usize] = false;
                        self.orderly_ports_off(fault);
                        return self.finish_tick(inputs, HardwareOutputs::safe_off());
                    } else if matches!(self.state, State::Running) {
                        self.enter_soft_damp(now_ms, fault);
                    }
                }

                // D. Evaluate continuous safety monitors
                let shoulder_hits = self.monitors.check_shoulder_hits(&self.cfg, &self.motor_tlm);
                for (arm, &did_hit) in shoulder_hits.iter().enumerate() {
                    if did_hit {
                        self.record.shoulder_hits[arm] =
                            self.record.shoulder_hits[arm].saturating_add(1);
                        self.persist_record();
                    }
                }

                let (mon_action, mon_flags) = self.monitors.evaluate_tick(
                    &self.cfg,
                    inputs,
                    &self.motor_tlm,
                    &self.enabled_ports,
                    self.record.shoulder_hits,
                );
                self.last_mon_flags = mon_flags;

                match mon_action {
                    MonitorAction::Ok => {}
                    MonitorAction::OrderlyStop(fault) => {
                        if matches!(self.state, State::Running) {
                            self.enter_soft_damp(now_ms, fault);
                        }
                    }
                    MonitorAction::CutPort { port_index, fault } => {
                        self.send_stop_all_motors(tx);
                        self.lock_port_and_fault(1u8 << port_index, fault);
                        return self.finish_tick(inputs, HardwareOutputs::emergency_cut());
                    }
                    MonitorAction::EmergencyBusCut(fault) => {
                        self.send_stop_all_motors(tx);
                        self.lock_all_and_fault(fault);
                        return self.finish_tick(inputs, HardwareOutputs::emergency_cut());
                    }
                }

                // E. Gate `nerv-pro` thigh fans (`U43 GPIO0`): ON only when Running, head asks,
                //    NOT in rain mode, NOT over-temp, and board actually has fans!
                let head_wants_fans =
                    (self.last_head_cmd.cmd_flags & head_flags::FAN_ADVISORY_ON) != 0;
                let rain_mode = (self.last_head_cmd.cmd_flags & head_flags::RAIN_MODE) != 0;
                self.fans_on = self.cfg.has_thigh_fans
                    && matches!(self.state, State::Running)
                    && head_wants_fans
                    && !rain_mode
                    && !mon_flags.over_temp_warn
                    && !mon_flags.over_temp_cut;
                out.fans_on = self.fans_on;

                // F. Current-scale commands BEFORE transmitting on CAN
                let lim = self.limiter.limit_commands(
                    &self.cfg,
                    inputs.v_bus_v,
                    self.last_head_cmd.active_limb_mask,
                    &self.last_head_cmd.motors,
                    &self.motor_tlm,
                    mon_flags.regen_limited,
                );
                self.last_limit_res = Some(lim);

                for i in 0..MAX_MOTORS {
                    let slot = &self.cfg.motors[i];
                    if !slot.enabled || !self.enabled_ports[slot.port_index as usize] {
                        continue;
                    }
                    let c = lim.scaled_commands[i];
                    tx.push(
                        slot.port_index,
                        encode_mit_cmd(slot.can_id, slot.model, c.q_des, c.dq_des, c.kp, c.kd, c.tau_ff),
                    );
                }

                // G. Round-robin `VBUS` (`0x701C`) poll: 1 motor per port every 5 ms (`STATUS.md`)
                self.poll_one_motor_vbus_per_port(tx);
            }

            State::SoftDamp { started_ms, reason } => {
                // Fans MUST turn OFF immediately on any motor stop / soft damp!
                self.fans_on = false;
                out.fans_on = false;
                out.hs_inpm = true;
                for p in 0..self.cfg.num_ports {
                    out.port_enm[p] = self.enabled_ports[p];
                }

                // Check USB 100 ms port-off watchdog while in SoftDamp
                let usb_age_ms = now_ms.saturating_sub(self.last_head_rx_ms);
                let usb_port_off = self.head_ever_seen && usb_age_ms > WATCHDOG_PORT_OFF_MS;
                let hoist_ok =
                    (self.last_head_cmd.cmd_flags & head_flags::HOIST_CONFIRMED) != 0;
                let elapsed = now_ms.saturating_sub(started_ms);

                // Keep sending hold-position / soft-damp MIT frames so motors don't drop abruptly
                for i in 0..MAX_MOTORS {
                    let slot = &self.cfg.motors[i];
                    if !slot.enabled || !self.enabled_ports[slot.port_index as usize] {
                        continue;
                    }
                    let q_hold = self.motor_tlm[i].q;
                    let kp = if self.cfg.ports[slot.port_index as usize].role.is_leg() {
                        25.0
                    } else {
                        0.0
                    };
                    let kd = 2.0;
                    tx.push(
                        slot.port_index,
                        encode_mit_cmd(slot.can_id, slot.model, q_hold, 0.0, kp, kd, 0.0),
                    );
                }

                // Transition to ports-off after hoist confirmation, 100 ms USB timeout, or 4 s arm-lower completion
                if usb_port_off || hoist_ok || elapsed >= 4000 {
                    let final_fault = if usb_port_off && reason == FaultCode::UsbWatchdogStop {
                        FaultCode::UsbWatchdogPortOff
                    } else {
                        reason
                    };
                    self.send_stop_all_motors(tx);
                    self.orderly_ports_off(final_fault);
                    out = HardwareOutputs::safe_off();
                }
            }

            State::TripBrakingWindow {
                started_ms,
                tripped_port_mask: _,
                vbus_at_trip_mv,
                mut stop_burst_count,
                reason,
            } => {
                // STATUS.md: healthy ports stay on up to 10 ms so brake on VBUS48 absorbs regen,
                // cut immediately if VBUS drops > 5 V below value at trip or all motors report off!
                self.fans_on = false;
                out.fans_on = false;
                let elapsed = now_ms.saturating_sub(started_ms);
                if stop_burst_count < 3 {
                    self.send_stop_all_motors(tx);
                    stop_burst_count += 1;
                }
                let all_motors_reset = (0..MAX_MOTORS).all(|i| {
                    !self.cfg.motors[i].enabled
                        || !self.enabled_ports[self.cfg.motors[i].port_index as usize]
                        || self.motor_tlm[i].mode != MODE_RUN
                });
                let now_vbus_mv = volts_to_mv_u32(inputs.v_bus_v);
                let bus_dropped = vbus_at_trip_mv.saturating_sub(now_vbus_mv) > 5000;
                if elapsed >= 10 || bus_dropped || all_motors_reset {
                    self.enabled_ports = [false; MAX_PORTS];
                    self.state = State::FaultLocked { reason };
                    out = HardwareOutputs::emergency_cut();
                } else {
                    out.hs_inpm = false; // Main breaker opened at once on trip
                    out.bus_cut = true;
                    for p in 0..self.cfg.num_ports {
                        out.port_enm[p] = self.enabled_ports[p];
                    }
                    self.state = State::TripBrakingWindow {
                        started_ms,
                        tripped_port_mask: self.record.locked_port_mask,
                        vbus_at_trip_mv,
                        stop_burst_count,
                        reason,
                    };
                }
            }

            State::FaultLocked { .. } => {
                self.enabled_ports = [false; MAX_PORTS];
                self.fans_on = false;
                out = HardwareOutputs::emergency_cut();
            }
        }

        self.finish_tick(inputs, out)
    }

    fn poll_one_motor_vbus_per_port(&mut self, tx: &mut CanBusTx) {
        for p in 0..self.cfg.num_ports {
            if !self.enabled_ports[p] {
                continue;
            }
            let start = self.vbus_poll_cursor[p] as usize;
            for step in 0..MAX_MOTORS {
                let idx = (start + step) % MAX_MOTORS;
                let slot = &self.cfg.motors[idx];
                if slot.enabled && slot.port_index as usize == p {
                    tx.push(slot.port_index, encode_read_param(slot.can_id, PARAM_VBUS));
                    self.vbus_poll_cursor[p] = ((idx + 1) % MAX_MOTORS) as u8;
                    break;
                }
            }
        }
    }

    fn send_stop_all_motors(&self, tx: &mut CanBusTx) {
        for i in 0..MAX_MOTORS {
            let slot = &self.cfg.motors[i];
            if slot.enabled {
                tx.push(slot.port_index, encode_stop(slot.can_id, false));
            }
        }
    }

    fn enter_soft_damp(&mut self, now_ms: u64, reason: FaultCode) {
        self.fans_on = false;
        self.last_fault = reason;
        self.state = State::SoftDamp {
            started_ms: now_ms,
            reason,
        };
    }

    fn abort_to_safe_off(&mut self, reason: FaultCode) {
        self.enabled_ports = [false; MAX_PORTS];
        self.fans_on = false;
        self.last_fault = reason;
        self.state = State::SafeOff;
    }

    fn orderly_ports_off(&mut self, reason: FaultCode) {
        self.enabled_ports = [false; MAX_PORTS];
        self.fans_on = false;
        self.last_fault = reason;
        // Orderly switch-off without a trip clears the `"ports_on"` dirty marker!
        if self.record.locked_port_mask == 0 && self.record.ports_on_dirty {
            self.record.ports_on_dirty = false;
            let rms = self.monitors.leg_rms_a();
            self.record.leg_rms_seed_da = [
                (rms[0] * 10.0).clamp(0.0, 255.0) as u8,
                (rms[1] * 10.0).clamp(0.0, 255.0) as u8,
            ];
            self.record.brake_energy_j =
                self.monitors.brake_energy_j().clamp(0.0, u16::MAX as f32) as u16;
            self.persist_record();
        }
        self.state = State::SafeOff;
    }

    fn lock_port_and_fault(&mut self, mask: u8, reason: FaultCode) {
        self.enabled_ports = [false; MAX_PORTS];
        self.fans_on = false;
        self.record.locked_port_mask |= mask;
        self.persist_record();
        self.last_fault = reason;
        self.state = State::FaultLocked { reason };
    }

    fn lock_all_and_fault(&mut self, reason: FaultCode) {
        let all_mask = ((1u16 << self.cfg.num_ports) - 1) as u8;
        self.lock_port_and_fault(all_mask, reason);
    }

    fn persist_record(&mut self) {
        self.record.generation = self.record.generation.wrapping_add(1);
        self.eeprom.save(&self.record);
        self.eeprom_dirty = true;
    }

    fn finish_tick(&mut self, inputs: &HardwareInputs, outputs: HardwareOutputs) -> TickResult {
        self.tlm_seq = self.tlm_seq.wrapping_add(1);

        let mut enabled_port_mask = 0u8;
        for p in 0..self.cfg.num_ports {
            if self.enabled_ports[p] {
                enabled_port_mask |= 1u8 << p;
            }
        }

        let mut sflags = 0u32;
        if inputs.stop_q {
            sflags |= status_flags::STOP_LATCH_ARMED;
        }
        if inputs.stop_clr {
            sflags |= status_flags::ESTOP_RELEASED;
        }
        if outputs.hs_inpm && !outputs.bus_cut {
            sflags |= status_flags::BREAKER_CLOSED;
        }
        if self.last_limit_res.is_some_and(|r| r.current_limited) {
            sflags |= status_flags::CURRENT_LIMITED;
        }
        if outputs.fans_on {
            sflags |= status_flags::FANS_ON;
        }
        if self.last_mon_flags.low_battery_warn {
            sflags |= status_flags::LOW_BATTERY_WARN;
        }
        if self.last_mon_flags.regen_limited {
            sflags |= status_flags::REGEN_LIMITED;
        }
        if self.last_mon_flags.leg_cable_warn {
            sflags |= status_flags::LEG_CABLE_WARN;
        }
        if self.record.shoulder_hits[0] >= SHOULDER_HITS_WARN
            || self.record.shoulder_hits[1] >= SHOULDER_HITS_WARN
        {
            sflags |= status_flags::SHOULDER_HIT_WARN;
        }
        if self.eeprom_corrupt
            || self.record.shoulder_hits[0] >= SHOULDER_HITS_LIMIT
            || self.record.shoulder_hits[1] >= SHOULDER_HITS_LIMIT
        {
            sflags |= status_flags::SHOULDER_SCREW_DUE;
        }
        if self.usb_stale {
            sflags |= status_flags::USB_STALE;
        }
        if self.record.locked_port_mask != 0 {
            sflags |= status_flags::PORT_LOCKED_EEPROM;
        }
        if self.monitors.brake_fault_latched() {
            sflags |= status_flags::BRAKE_FAULT;
        }
        if self.last_mon_flags.over_temp_warn {
            sflags |= status_flags::OVER_TEMP_WARN;
        }
        if self.last_mon_flags.over_temp_cut {
            sflags |= status_flags::OVER_TEMP_CUT;
        }

        let mut port_current_ma = [0i32; MAX_PORTS];
        for (p, dst) in port_current_ma.iter_mut().enumerate().take(self.cfg.num_ports) {
            *dst = (inputs.port_i_a[p] * 1000.0) as i32;
        }
        let leg450 = self.limiter.leg_avg_450ms_a();
        let leg300 = self.limiter.leg_avg_300ms_a();

        let telemetry = NervToHead {
            seq: self.tlm_seq,
            nerv_timestamp_us: inputs.now_ms.saturating_mul(1000),
            board_kind: self.cfg.board_kind,
            safety_state: self.state.wire(),
            fault_port_mask: self.record.locked_port_mask,
            enabled_port_mask,
            active_limb_mask: self.cfg.active_limb_mask(),
            status_flags: sflags,
            last_fault: self.last_fault,
            board_temp_deci_c: (inputs.board_temp_c * 10.0) as i16,
            v_bus_mv: volts_to_mv_u32(inputs.v_bus_v),
            v_in_mv: volts_to_mv_u32(inputs.v_in_v),
            i_total_ma: (inputs.i_total_a * 1000.0) as i32,
            port_current_ma,
            leg_avg_450ms_ma: [(leg450[0] * 1000.0) as i32, (leg450[1] * 1000.0) as i32],
            leg_avg_300ms_ma: [(leg300[0] * 1000.0) as i32, (leg300[1] * 1000.0) as i32],
            brake_energy_j: self.monitors.brake_energy_j().max(0.0) as u32,
            imu_gyro_rad_s: inputs.imu_gyro_rad_s,
            imu_accel_m_s2: inputs.imu_accel_m_s2,
            shoulder_hits: self.record.shoulder_hits,
            motors: self.motor_tlm,
        };

        TickResult {
            outputs,
            telemetry,
            eeprom_dirty: self.eeprom_dirty,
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
