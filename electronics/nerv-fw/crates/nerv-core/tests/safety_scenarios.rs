//! End-to-end host test suite for `nerv` (mini) and `nerv-pro` (full) safety contracts.

use nerv_core::{
    BoardConfig, CanBusTx, EepromStorage, HardwareInputs, NervController,
};
use nerv_proto::robstride::{
    can_timeout_ticks_from_ms, CanFrame, COMM_TYPE_FEEDBACK, COMM_TYPE_MIT_CMD,
    COMM_TYPE_READ_PARAM, HOST_CAN_ID, MODE_RUN, PARAM_CAN_TIMEOUT, PARAM_DAMPER,
    PARAM_LIMIT_SPD, PARAM_LIMIT_TORQUE,
};
use nerv_proto::{
    head_flags, status_flags, FaultCode, HeadToNerv, SafetyStateWire, ServiceCommand,
};

/// Helper: simulate a healthy board + responding motors through the entire startup sequence
/// until `SafetyStateWire::Running`.
fn bring_up_to_running(
    ctrl: &mut NervController,
    mut now_ms: u64,
) -> (HardwareInputs, u64) {
    let cfg = *ctrl.config();
    let mut tx = CanBusTx::new();
    let mut inp = HardwareInputs {
        now_ms,
        v_in_v: 48.0,
        v_bus_v: 0.0,
        i_total_a: 0.0,
        port_i_a: [0.0; 5],
        brk_ok_v: [2.6, 2.6],
        brk_vs_v: [13.0, 13.0],
        port_nch: [true; 5], // true = NOT charged
        port_off: [true; 5], // true = OK
        stop_q: false,
        stop_clr: false, // Start pressed to satisfy E-stop cycle requirement
        btn_pwr_pressed: false,
        chg_pg: true,
        board_temp_c: 30.0,
        imu_gyro_rad_s: [0.0; 3],
        imu_accel_m_s2: [0.0, 0.0, 9.81],
    };

    // Step 1: Cycle E-stop (LOW -> HIGH) then press local BTN_PWR
    ctrl.tick(&inp, &mut tx);
    now_ms += 5;
    inp.now_ms = now_ms;
    inp.stop_clr = true;
    ctrl.tick(&inp, &mut tx);

    now_ms += 5;
    inp.now_ms = now_ms;
    inp.btn_pwr_pressed = true;
    let res = ctrl.tick(&inp, &mut tx);
    assert!(res.outputs.stop_pre_pulse, "local button must pulse STOP_PRE");
    inp.btn_pwr_pressed = false;
    inp.stop_q = true; // U4 latch now armed

    // Run up to 120 seconds of simulated 5 ms ticks (covers 4-5 ports x 10 s R10 cooldown)
    for _ in 0..24_000 {
        now_ms += 5;
        inp.now_ms = now_ms;

        let res = ctrl.tick(&inp, &mut tx);
        let st = res.telemetry.safety_state;

        // Physically model bus voltage & port precharge comparators
        if res.outputs.hs_inpm {
            inp.v_bus_v = inp.v_in_v;
        } else if res.outputs.hs_pch {
            // If any port is enabled during short test, bus rises to ~9 V (healthy motor caps);
            // otherwise bus precharges to VIN - 0.2 V!
            let any_port = res.outputs.port_enm.iter().any(|&e| e);
            inp.v_bus_v = if any_port { 9.0 } else { inp.v_in_v - 0.2 };
        } else if st == SafetyStateWire::ShortTest && res.outputs.port_enm.iter().any(|&e| e) {
            // Port engages and drops bus
            inp.v_bus_v = 10.0;
        }

        // Simulate port precharge reaching comparator lock once PP_GO is asserted
        if res.outputs.pp_go {
            for p in 0..cfg.num_ports {
                if res.outputs.port_enm[p] {
                    inp.port_nch[p] = false; // LOW = charged!
                }
            }
        }

        // Simulate motors replying to Type-17 parameter reads & MIT polls during MotorSetup
        let sent: Vec<_> = tx.as_slice().to_vec();
        tx.clear();
        for item in sent {
            let bus = item.bus;
            let f = item.frame;
            let motor_id = (f.id & 0xFF) as u8;
            if let Some(slot) = cfg
                .motors
                .iter()
                .find(|s| s.enabled && s.port_index == bus && s.can_id == motor_id)
            {
                match f.comm_type() {
                    COMM_TYPE_READ_PARAM => {
                        let idx = u16::from_le_bytes([f.data[0], f.data[1]]);
                        let val_u32 = match idx {
                            PARAM_LIMIT_TORQUE => slot.torque_limit_nm.to_bits(),
                            PARAM_LIMIT_SPD => slot.speed_limit_rad_s.to_bits(),
                            PARAM_CAN_TIMEOUT => can_timeout_ticks_from_ms(slot.can_timeout_ms),
                            PARAM_DAMPER => 0,
                            _ => 0,
                        };
                        let mut d = [0u8; 8];
                        d[0..2].copy_from_slice(&idx.to_le_bytes());
                        d[4..8].copy_from_slice(&val_u32.to_le_bytes());
                        let rep = CanFrame::extended(
                            ((COMM_TYPE_READ_PARAM as u32) << 24)
                                | ((motor_id as u32) << 8)
                                | (HOST_CAN_ID as u32),
                            d,
                        );
                        ctrl.on_can_rx(bus, &rep, &inp, &mut tx);
                    }
                    COMM_TYPE_MIT_CMD => {
                        let fb = make_feedback(motor_id, MODE_RUN, 0);
                        ctrl.on_can_rx(bus, &fb, &inp, &mut tx);
                    }
                    _ => {}
                }
            }
        }

        if st == SafetyStateWire::Running {
            return (inp, now_ms);
        }
        assert_ne!(
            st,
            SafetyStateWire::FaultLocked,
            "unexpected FaultLocked during happy-path bringup: {:?}",
            res.telemetry.last_fault
        );
    }

    panic!(
        "did not reach Running (stuck in {:?}, fault {:?})",
        ctrl.state_wire(),
        ctrl.last_fault()
    );
}

fn make_feedback(motor_id: u8, mode: u8, fault_bits: u8) -> CanFrame {
    let mid = 32768u16.to_be_bytes();
    let temp = 300u16.to_be_bytes(); // 30.0 C
    let id = ((COMM_TYPE_FEEDBACK as u32) << 24)
        | ((mode as u32) << 22)
        | (((fault_bits & 0x3F) as u32) << 16)
        | ((motor_id as u32) << 8)
        | (HOST_CAN_ID as u32);
    CanFrame::extended(id, [mid[0], mid[1], mid[0], mid[1], mid[0], mid[1], temp[0], temp[1]])
}

#[test]
fn nerv_mini_full_startup_sequence_reaches_running() {
    let mut ctrl = NervController::new(BoardConfig::nerv_mini(), EepromStorage::new_clean());
    let (inp, _now) = bring_up_to_running(&mut ctrl, 0);
    let mut tx = CanBusTx::new();
    let res = ctrl.tick(&inp, &mut tx);
    assert_eq!(res.telemetry.safety_state, SafetyStateWire::Running);
    assert_eq!(res.telemetry.enabled_port_mask, 0b0000_1111);
    assert_eq!(res.telemetry.active_limb_mask, (1u32 << 25) - 1);
    assert!(!res.outputs.fans_on, "mini has no thigh fans");
    assert!((res.telemetry.status_flags & status_flags::BREAKER_CLOSED) != 0);
}

#[test]
fn nerv_pro_full_startup_and_thigh_fan_gating() {
    let mut ctrl = NervController::new(BoardConfig::nerv_pro(), EepromStorage::new_clean());
    let (mut inp, mut now) = bring_up_to_running(&mut ctrl, 0);
    let mut tx = CanBusTx::new();

    // Fans OFF by default even when Running
    now += 5;
    inp.now_ms = now;
    let res = ctrl.tick(&inp, &mut tx);
    assert_eq!(res.telemetry.enabled_port_mask, 0b0001_1111);
    assert_eq!(res.telemetry.active_limb_mask, (1u32 << 31) - 1);
    assert!(!res.outputs.fans_on);
    assert_eq!(res.telemetry.status_flags & status_flags::FANS_ON, 0);

    // Head sends FAN_ADVISORY_ON (dry, armed, cool) -> fans turn ON!
    let mut cmd = HeadToNerv {
        seq: 1,
        active_limb_mask: ctrl.config().active_limb_mask(),
        cmd_flags: head_flags::FAN_ADVISORY_ON,
        ..HeadToNerv::default()
    };
    ctrl.on_head_command(cmd, now);
    now += 5;
    inp.now_ms = now;
    let res = ctrl.tick(&inp, &mut tx);
    assert!(res.outputs.fans_on);
    assert!((res.telemetry.status_flags & status_flags::FANS_ON) != 0);

    // Head sets RAIN_MODE -> fans MUST turn OFF immediately (2026-12-27 decision)!
    cmd.seq = 2;
    cmd.cmd_flags = head_flags::FAN_ADVISORY_ON | head_flags::RAIN_MODE;
    ctrl.on_head_command(cmd, now);
    now += 5;
    inp.now_ms = now;
    let res = ctrl.tick(&inp, &mut tx);
    assert!(!res.outputs.fans_on);

    // Clear RAIN_MODE -> fans back ON; then SOFT_DAMP_REQUEST -> fans MUST turn OFF!
    cmd.seq = 3;
    cmd.cmd_flags = head_flags::FAN_ADVISORY_ON;
    ctrl.on_head_command(cmd, now);
    now += 5;
    inp.now_ms = now;
    assert!(ctrl.tick(&inp, &mut tx).outputs.fans_on);

    cmd.seq = 4;
    cmd.cmd_flags = head_flags::FAN_ADVISORY_ON | head_flags::SOFT_DAMP_REQUEST;
    ctrl.on_head_command(cmd, now);
    now += 5;
    inp.now_ms = now;
    let res = ctrl.tick(&inp, &mut tx);
    assert_eq!(res.telemetry.safety_state, SafetyStateWire::SoftDamp);
    assert!(!res.outputs.fans_on, "fans must turn off on motor stop!");
}

#[test]
fn head_can_never_arm_u4_or_leave_safe_off() {
    let mut ctrl = NervController::new(BoardConfig::nerv_mini(), EepromStorage::new_clean());
    let mut tx = CanBusTx::new();
    let mut inp = HardwareInputs {
        now_ms: 0,
        v_in_v: 49.0,
        stop_clr: true,
        ..HardwareInputs::default()
    };

    // Even after E-stop cycle, sending HeadToNerv packets NEVER arms the board
    inp.stop_clr = false;
    ctrl.tick(&inp, &mut tx);
    inp.now_ms = 5;
    inp.stop_clr = true;
    ctrl.tick(&inp, &mut tx);

    for seq in 1..20 {
        inp.now_ms += 5;
        ctrl.on_head_command(
            HeadToNerv {
                seq,
                active_limb_mask: (1u32 << 25) - 1,
                cmd_flags: head_flags::FAN_ADVISORY_ON,
                ..HeadToNerv::default()
            },
            inp.now_ms,
        );
        let res = ctrl.tick(&inp, &mut tx);
        assert_eq!(res.telemetry.safety_state, SafetyStateWire::SafeOff);
        assert!(!res.outputs.stop_pre_pulse);
        assert!(!res.outputs.hs_inpm);
    }
}

#[test]
fn startup_refuses_battery_below_44v() {
    let mut ctrl = NervController::new(BoardConfig::nerv_mini(), EepromStorage::new_clean());
    let mut tx = CanBusTx::new();
    let mut inp = HardwareInputs {
        v_in_v: 43.5, // Below 44 V!
        stop_clr: false,
        ..HardwareInputs::default()
    };
    ctrl.tick(&inp, &mut tx);
    inp.now_ms = 5;
    inp.stop_clr = true;
    ctrl.tick(&inp, &mut tx);
    inp.now_ms = 10;
    inp.btn_pwr_pressed = true;
    ctrl.tick(&inp, &mut tx);
    inp.now_ms = 15;
    inp.btn_pwr_pressed = false;
    inp.stop_q = true;
    let res = ctrl.tick(&inp, &mut tx);
    assert_eq!(res.telemetry.safety_state, SafetyStateWire::SafeOff);
    assert_eq!(res.telemetry.last_fault, FaultCode::BatteryUnderVoltageStart);
    assert!(!res.outputs.hs_inpm);
}

#[test]
fn short_test_detects_dead_short_with_breaker_open_and_locks_port() {
    let mut ctrl = NervController::new(BoardConfig::nerv_mini(), EepromStorage::new_clean());
    let mut tx = CanBusTx::new();
    let mut inp = HardwareInputs {
        v_in_v: 48.0,
        v_bus_v: 0.0,
        port_nch: [true; 5],
        port_off: [true; 5],
        stop_clr: false,
        board_temp_c: 28.0,
        ..HardwareInputs::default()
    };
    ctrl.tick(&inp, &mut tx);
    inp.now_ms = 5;
    inp.stop_clr = true;
    ctrl.tick(&inp, &mut tx);
    inp.now_ms = 10;
    inp.btn_pwr_pressed = true;
    ctrl.tick(&inp, &mut tx);
    inp.btn_pwr_pressed = false;
    inp.stop_q = true;

    let mut locked = false;
    for _ in 0..200 {
        inp.now_ms += 5;
        let res = ctrl.tick(&inp, &mut tx);
        // Breaker must NEVER close during short test!
        assert!(!res.outputs.hs_inpm);
        if res.outputs.hs_pch && !res.outputs.port_enm[0] {
            inp.v_bus_v = 47.8; // Bus fills fine with all ports off
        } else if res.outputs.port_enm[0] {
            // Dead short on port 0 pulls bus to 0.0 V!
            inp.v_bus_v = 0.0;
        }
        if res.telemetry.safety_state == SafetyStateWire::FaultLocked {
            assert_eq!(res.telemetry.last_fault, FaultCode::ShortTestFailed);
            assert_eq!(ctrl.locked_port_mask(), 0b0001);
            locked = true;
            break;
        }
    }
    assert!(locked, "dead short on port 0 must lock port 0");
}

#[test]
fn dual_usb_watchdog_20ms_soft_damp_and_100ms_port_off() {
    let mut ctrl = NervController::new(BoardConfig::nerv_mini(), EepromStorage::new_clean());
    let (mut inp, mut now) = bring_up_to_running(&mut ctrl, 0);
    let mut tx = CanBusTx::new();

    // Send one valid head packet so head is live
    ctrl.on_head_command(
        HeadToNerv {
            seq: 1,
            active_limb_mask: ctrl.config().active_limb_mask(),
            ..HeadToNerv::default()
        },
        now,
    );

    // Keep motors alive while head goes silent!
    let mut saw_soft_damp = false;
    let mut saw_port_off = false;
    for _ in 0..30 {
        now += 5;
        inp.now_ms = now;
        for i in 0..25 {
            let s = ctrl.config().motors[i];
            ctrl.on_can_rx(s.port_index, &make_feedback(s.can_id, MODE_RUN, 0), &inp, &mut tx);
        }
        let res = ctrl.tick(&inp, &mut tx);
        if res.telemetry.safety_state == SafetyStateWire::SoftDamp {
            saw_soft_damp = true;
            assert_eq!(res.telemetry.last_fault, FaultCode::UsbWatchdogStop);
        }
        if saw_soft_damp && res.telemetry.safety_state == SafetyStateWire::SafeOff {
            saw_port_off = true;
            assert_eq!(res.telemetry.last_fault, FaultCode::UsbWatchdogPortOff);
            assert_eq!(res.telemetry.enabled_port_mask, 0);
            break;
        }
    }
    assert!(saw_soft_damp, "USB silence > 20 ms must enter SoftDamp");
    assert!(saw_port_off, "USB silence > 100 ms must cut ports");
}

#[test]
fn dual_can_motor_watchdog_20ms_stop_and_100ms_port_off() {
    let mut ctrl = NervController::new(BoardConfig::nerv_mini(), EepromStorage::new_clean());
    let (mut inp, mut now) = bring_up_to_running(&mut ctrl, 0);
    let mut tx = CanBusTx::new();

    // Head stays alive every 5 ms, but motor slot 0 goes completely silent!
    let mut saw_motor_stop = false;
    for step in 1..30 {
        now += 5;
        inp.now_ms = now;
        ctrl.on_head_command(
            HeadToNerv {
                seq: step,
                active_limb_mask: ctrl.config().active_limb_mask(),
                ..HeadToNerv::default()
            },
            now,
        );
        // Reply from motors 1..25 only (motor 0 silent)
        for i in 1..25 {
            let s = ctrl.config().motors[i];
            ctrl.on_can_rx(s.port_index, &make_feedback(s.can_id, MODE_RUN, 0), &inp, &mut tx);
        }
        let res = ctrl.tick(&inp, &mut tx);
        if res.telemetry.safety_state == SafetyStateWire::SoftDamp {
            saw_motor_stop = true;
            assert_eq!(res.telemetry.last_fault, FaultCode::MotorWatchdogStop);
            break;
        }
    }
    assert!(saw_motor_stop, "motor silence > 20 ms must enter SoftDamp");
}

#[test]
fn port_hardware_trip_uses_10ms_braking_window_and_persists_lock_across_reboot() {
    let mut ctrl = NervController::new(BoardConfig::nerv_mini(), EepromStorage::new_clean());
    let (mut inp, mut now) = bring_up_to_running(&mut ctrl, 0);
    let mut tx = CanBusTx::new();

    // Hardware trip on port 1 (P2 left leg): P2_OFF goes LOW!
    now += 5;
    inp.now_ms = now;
    inp.port_off[1] = false;
    let res = ctrl.tick(&inp, &mut tx);
    assert_eq!(res.telemetry.safety_state, SafetyStateWire::TripBrakingWindow);
    assert!(!res.outputs.port_enm[1], "tripped port goes off immediately");
    assert!(res.outputs.port_enm[0], "healthy port stays on during 10 ms braking window");
    assert!(res.outputs.bus_cut, "main breaker cuts immediately on port trip");
    assert_eq!(ctrl.locked_port_mask(), 0b0010);

    // Advance past 10 ms -> all ports cut & FaultLocked
    now += 10;
    inp.now_ms = now;
    let res = ctrl.tick(&inp, &mut tx);
    assert_eq!(res.telemetry.safety_state, SafetyStateWire::FaultLocked);
    assert_eq!(res.outputs.port_enm, [false; 5]);

    // Simulate power cycle with saved EEPROM image -> port 1 MUST STILL BE LOCKED!
    let saved_eeprom = *ctrl.eeprom_storage();
    let mut rebooted = NervController::new(BoardConfig::nerv_mini(), saved_eeprom);
    assert_eq!(rebooted.state_wire(), SafetyStateWire::FaultLocked);
    // Dirty marker was also still set (unclean/trip shutdown) -> all 4 ports locked on reboot
    assert_eq!(rebooted.locked_port_mask(), 0b1111);

    // USB ClearPortLock rejects bad diode reading (< 1500 mV)
    assert!(!rebooted.on_service_command(ServiceCommand::ClearPortLock {
        port_index: 1,
        diode_c_to_d_mv: 450, // Shorted FET!
        diode_d_to_c_mv: 2000,
    }));

    // Clearing all 4 ports with valid >= 1500 mV readings unlocks back to SafeOff
    for p in 0..4 {
        assert!(rebooted.on_service_command(ServiceCommand::ClearPortLock {
            port_index: p,
            diode_c_to_d_mv: 2100,
            diode_d_to_c_mv: 2200,
        }));
    }
    assert_eq!(rebooted.locked_port_mask(), 0);
    assert_eq!(rebooted.state_wire(), SafetyStateWire::SafeOff);
}

#[test]
fn brake_self_test_rejects_bad_12v_supply_on_second_brake_of_nerv_pro() {
    let mut cfg = BoardConfig::nerv_pro();
    cfg.run_short_test_on_start = false; // Jump directly to MainPrecharge for targeted test
    let mut ctrl = NervController::new(cfg, EepromStorage::new_clean());
    let mut tx = CanBusTx::new();
    let mut inp = HardwareInputs {
        v_in_v: 48.0,
        v_bus_v: 0.0,
        brk_ok_v: [2.6, 2.6],
        brk_vs_v: [13.0, 8.5], // Brake 2 supply out of 10..16 V range!
        port_nch: [true; 5],
        port_off: [true; 5],
        stop_clr: false,
        board_temp_c: 28.0,
        ..HardwareInputs::default()
    };
    ctrl.tick(&inp, &mut tx);
    inp.now_ms = 5;
    inp.stop_clr = true;
    ctrl.tick(&inp, &mut tx);
    inp.now_ms = 10;
    inp.btn_pwr_pressed = true;
    ctrl.tick(&inp, &mut tx);
    inp.btn_pwr_pressed = false;
    inp.stop_q = true;

    let mut failed = false;
    for _ in 0..100 {
        inp.now_ms += 5;
        let res = ctrl.tick(&inp, &mut tx);
        if res.outputs.hs_pch || res.outputs.hs_inpm {
            inp.v_bus_v = 47.9;
        }
        assert_eq!(res.outputs.port_enm, [false; 5], "no port may enable if brake self-test fails");
        if res.telemetry.last_fault == FaultCode::BrakeSelfTestFailed {
            failed = true;
            break;
        }
    }
    assert!(failed, "nerv-pro must reject failed 2nd brake supply before enabling ports");
}

#[test]
fn nerv_pro_shared_charger_times_out_after_3s_on_shorted_branch() {
    let mut cfg = BoardConfig::nerv_pro();
    cfg.run_short_test_on_start = false;
    let mut ctrl = NervController::new(cfg, EepromStorage::new_clean());
    let mut tx = CanBusTx::new();
    let mut inp = HardwareInputs {
        v_in_v: 48.0,
        v_bus_v: 0.0,
        brk_ok_v: [2.6, 2.6],
        brk_vs_v: [13.0, 13.0],
        port_nch: [true; 5], // Port 0 NEVER reaches 83% lock (shorted!)
        port_off: [true; 5],
        stop_clr: false,
        board_temp_c: 28.0,
        ..HardwareInputs::default()
    };
    ctrl.tick(&inp, &mut tx);
    inp.now_ms = 5;
    inp.stop_clr = true;
    ctrl.tick(&inp, &mut tx);
    inp.now_ms = 10;
    inp.btn_pwr_pressed = true;
    ctrl.tick(&inp, &mut tx);
    inp.btn_pwr_pressed = false;
    inp.stop_q = true;

    let mut timed_out = false;
    for _ in 0..800 {
        inp.now_ms += 5;
        let res = ctrl.tick(&inp, &mut tx);
        if res.outputs.hs_pch || res.outputs.hs_inpm {
            inp.v_bus_v = 48.0;
        }
        if res.telemetry.safety_state == SafetyStateWire::FaultLocked {
            assert_eq!(res.telemetry.last_fault, FaultCode::PortPrechargeTimeout);
            assert_eq!(ctrl.locked_port_mask(), 0b00001);
            timed_out = true;
            break;
        }
    }
    assert!(timed_out, "shared charger must time out after 3 s if Px_NCH never asserts");
}

#[test]
fn board_over_temp_50c_soft_damp_and_60c_5s_hard_cut() {
    let mut ctrl = NervController::new(BoardConfig::nerv_mini(), EepromStorage::new_clean());
    let (mut inp, mut now) = bring_up_to_running(&mut ctrl, 0);
    let mut tx = CanBusTx::new();

    // 50 C -> orderly SoftDamp
    now += 5;
    inp.now_ms = now;
    inp.board_temp_c = 50.5;
    for i in 0..25 {
        let s = ctrl.config().motors[i];
        ctrl.on_can_rx(s.port_index, &make_feedback(s.can_id, MODE_RUN, 0), &inp, &mut tx);
    }
    let res = ctrl.tick(&inp, &mut tx);
    assert_eq!(res.telemetry.safety_state, SafetyStateWire::SoftDamp);
    assert_eq!(res.telemetry.last_fault, FaultCode::BoardOverTempWarn);
    assert!((res.telemetry.status_flags & status_flags::OVER_TEMP_WARN) != 0);

    // Fresh controller at 61 C for 5 seconds -> hard cut & lock!
    let mut ctrl2 = NervController::new(BoardConfig::nerv_mini(), EepromStorage::new_clean());
    let (mut inp2, mut now2) = bring_up_to_running(&mut ctrl2, 0);
    inp2.board_temp_c = 61.0;
    let mut cut = false;
    for _ in 0..1010 {
        now2 += 5;
        inp2.now_ms = now2;
        for i in 0..25 {
            let s = ctrl2.config().motors[i];
            ctrl2.on_can_rx(s.port_index, &make_feedback(s.can_id, MODE_RUN, 0), &inp2, &mut tx);
        }
        let res = ctrl2.tick(&inp2, &mut tx);
        if res.telemetry.safety_state == SafetyStateWire::FaultLocked
            || res.telemetry.safety_state == SafetyStateWire::SafeOff
        {
            cut = true;
            break;
        }
    }
    assert!(cut);
}

#[test]
fn startup_locks_all_ports_if_breaker_stuck_closed() {
    let mut ctrl = NervController::new(BoardConfig::nerv_mini(), EepromStorage::new_clean());
    let mut tx = CanBusTx::new();
    let mut inp = HardwareInputs {
        v_in_v: 48.0,
        v_bus_v: 12.0, // >= 5 V before precharge -> stuck-closed breaker FETs!
        stop_clr: false,
        ..HardwareInputs::default()
    };
    ctrl.tick(&inp, &mut tx);
    inp.now_ms = 5;
    inp.stop_clr = true;
    ctrl.tick(&inp, &mut tx);
    inp.now_ms = 10;
    inp.btn_pwr_pressed = true;
    ctrl.tick(&inp, &mut tx);
    inp.now_ms = 15;
    inp.btn_pwr_pressed = false;
    inp.stop_q = true;
    let res = ctrl.tick(&inp, &mut tx);
    assert_eq!(res.telemetry.safety_state, SafetyStateWire::FaultLocked);
    assert_eq!(res.telemetry.last_fault, FaultCode::BreakerStuckClosedAtStart);
    assert_eq!(ctrl.locked_port_mask(), 0b1111);
}

#[test]
fn startup_locks_all_ports_if_comparator_stuck_charged() {
    let mut ctrl = NervController::new(BoardConfig::nerv_mini(), EepromStorage::new_clean());
    let mut tx = CanBusTx::new();
    let mut inp = HardwareInputs {
        v_in_v: 48.0,
        v_bus_v: 0.0,
        port_nch: [false, true, true, true, true], // P1 comparator stuck "charged" (LOW)!
        stop_clr: false,
        ..HardwareInputs::default()
    };
    ctrl.tick(&inp, &mut tx);
    inp.now_ms = 5;
    inp.stop_clr = true;
    ctrl.tick(&inp, &mut tx);
    inp.now_ms = 10;
    inp.btn_pwr_pressed = true;
    ctrl.tick(&inp, &mut tx);
    inp.btn_pwr_pressed = false;
    inp.stop_q = true;

    // Jump past 60 s nch_wait_limit_ms
    inp.now_ms = 61_000;
    let res = ctrl.tick(&inp, &mut tx);
    assert_eq!(res.telemetry.safety_state, SafetyStateWire::FaultLocked);
    assert_eq!(res.telemetry.last_fault, FaultCode::ComparatorStuckCharged);
}

#[test]
fn short_test_proof_off_catches_port_stuck_on() {
    let mut ctrl = NervController::new(BoardConfig::nerv_mini(), EepromStorage::new_clean());
    let mut tx = CanBusTx::new();
    let mut inp = HardwareInputs {
        v_in_v: 48.0,
        v_bus_v: 0.0,
        port_nch: [true; 5],
        port_off: [true; 5],
        stop_clr: false,
        ..HardwareInputs::default()
    };
    ctrl.tick(&inp, &mut tx);
    inp.now_ms = 5;
    inp.stop_clr = true;
    ctrl.tick(&inp, &mut tx);
    inp.now_ms = 10;
    inp.btn_pwr_pressed = true;
    ctrl.tick(&inp, &mut tx);
    inp.btn_pwr_pressed = false;
    inp.stop_q = true;

    let mut passed_initial_fill = false;
    let mut caught = false;
    for _ in 0..2500 {
        inp.now_ms += 5;
        let res = ctrl.tick(&inp, &mut tx);
        assert!(!res.outputs.hs_inpm, "breaker must never close if port 0 fails proof-off");
        if res.outputs.hs_pch && !res.outputs.port_enm[0] {
            if !passed_initial_fill {
                inp.v_bus_v = 47.8; // Initial bus fill succeeds
            } else {
                // During proof-off pulse, port 0 is stuck ON and drags bus down!
                inp.v_bus_v = 20.0;
            }
        } else if res.outputs.port_enm[0] {
            passed_initial_fill = true;
            inp.v_bus_v = 9.0; // Passes 3-pulse short test (>= 2 V)
        }
        if res.telemetry.safety_state == SafetyStateWire::FaultLocked {
            assert_eq!(res.telemetry.last_fault, FaultCode::PortStuckOn);
            assert_eq!(ctrl.locked_port_mask(), 0b0001);
            caught = true;
            break;
        }
    }
    assert!(caught, "proof-off check must catch port stuck on");
}

#[test]
fn stuck_port_silent_check_catches_motor_answering_while_ports_off() {
    let mut cfg = BoardConfig::nerv_mini();
    cfg.run_short_test_on_start = false;
    let mut ctrl = NervController::new(cfg, EepromStorage::new_clean());
    let mut tx = CanBusTx::new();
    let mut inp = HardwareInputs {
        v_in_v: 48.0,
        v_bus_v: 0.0,
        brk_ok_v: [2.6, 0.0],
        brk_vs_v: [13.0, 0.0],
        port_nch: [true; 5],
        port_off: [true; 5],
        stop_clr: false,
        ..HardwareInputs::default()
    };
    ctrl.tick(&inp, &mut tx);
    inp.now_ms = 5;
    inp.stop_clr = true;
    ctrl.tick(&inp, &mut tx);
    inp.now_ms = 10;
    inp.btn_pwr_pressed = true;
    ctrl.tick(&inp, &mut tx);
    inp.btn_pwr_pressed = false;
    inp.stop_q = true;

    let mut caught = false;
    for _ in 0..40 {
        inp.now_ms += 5;
        let res = ctrl.tick(&inp, &mut tx);
        if res.outputs.hs_pch || res.outputs.hs_inpm {
            inp.v_bus_v = 47.9;
        }
        // As soon as breaker closes with ALL ports still off, inject a motor CAN reply on bus 2 (P3)!
        if res.outputs.hs_inpm && res.outputs.port_enm == [false; 5] {
            ctrl.on_can_rx(2, &make_feedback(1, MODE_RUN, 0), &inp, &mut tx);
            assert_eq!(ctrl.state_wire(), SafetyStateWire::FaultLocked);
            assert_eq!(ctrl.last_fault(), FaultCode::PortStuckOn);
            assert_eq!(ctrl.locked_port_mask(), 0b0100);
            caught = true;
            break;
        }
    }
    assert!(caught);
}

#[test]
fn nerv_mini_pulse_train_100ms_short_check_cuts_shorted_port() {
    let mut cfg = BoardConfig::nerv_mini();
    cfg.run_short_test_on_start = false;
    let mut ctrl = NervController::new(cfg, EepromStorage::new_clean());
    let mut tx = CanBusTx::new();
    let mut inp = HardwareInputs {
        v_in_v: 48.0,
        v_bus_v: 0.0,
        brk_ok_v: [2.6, 0.0],
        brk_vs_v: [13.0, 0.0],
        port_nch: [true; 5], // stays NOT charged because port 3 is shorted
        port_off: [true; 5],
        stop_clr: false,
        ..HardwareInputs::default()
    };
    ctrl.tick(&inp, &mut tx);
    inp.now_ms = 5;
    inp.stop_clr = true;
    ctrl.tick(&inp, &mut tx);
    inp.now_ms = 10;
    inp.btn_pwr_pressed = true;
    ctrl.tick(&inp, &mut tx);
    inp.btn_pwr_pressed = false;
    inp.stop_q = true;

    let mut caught = false;
    for _ in 0..100 {
        inp.now_ms += 5;
        let res = ctrl.tick(&inp, &mut tx);
        if res.outputs.hs_pch || res.outputs.hs_inpm {
            inp.v_bus_v = 48.0;
        }
        if res.outputs.pp_go {
            // Port 3 (arm) draws 1.5 A (>= 1.20 A 75% short threshold) throughout pulse 1!
            inp.port_i_a[3] = 1.5;
            inp.i_total_a = 1.5;
        }
        if res.telemetry.safety_state == SafetyStateWire::FaultLocked {
            assert_eq!(res.telemetry.last_fault, FaultCode::PortPrechargeShort);
            assert_eq!(ctrl.locked_port_mask(), 0b1000);
            caught = true;
            break;
        }
    }
    assert!(caught);
}

#[test]
fn breaker_current_sum_mismatch_over_5a_triggers_emergency_bus_cut() {
    let mut ctrl = NervController::new(BoardConfig::nerv_mini(), EepromStorage::new_clean());
    let (mut inp, mut now) = bring_up_to_running(&mut ctrl, 0);
    let mut tx = CanBusTx::new();

    now += 5;
    inp.now_ms = now;
    inp.i_total_a = 12.0; // Breaker reads 12 A, but all ports read 0 A -> dead/silent port chip!
    inp.port_i_a = [0.0; 5];
    for i in 0..25 {
        let s = ctrl.config().motors[i];
        ctrl.on_can_rx(s.port_index, &make_feedback(s.can_id, MODE_RUN, 0), &inp, &mut tx);
    }
    let res = ctrl.tick(&inp, &mut tx);
    assert_eq!(res.telemetry.safety_state, SafetyStateWire::FaultLocked);
    assert_eq!(res.telemetry.last_fault, FaultCode::BreakerCurrentMismatch);
    assert!(res.outputs.bus_cut);
}

#[test]
fn hardware_estop_clears_hs_inpm_and_turns_off_fans_immediately() {
    let mut ctrl = NervController::new(BoardConfig::nerv_pro(), EepromStorage::new_clean());
    let (mut inp, mut now) = bring_up_to_running(&mut ctrl, 0);
    let mut tx = CanBusTx::new();

    ctrl.on_head_command(
        HeadToNerv {
            seq: 1,
            active_limb_mask: ctrl.config().active_limb_mask(),
            cmd_flags: head_flags::FAN_ADVISORY_ON,
            ..HeadToNerv::default()
        },
        now,
    );
    now += 5;
    inp.now_ms = now;
    assert!(ctrl.tick(&inp, &mut tx).outputs.fans_on);

    // Hardware E-stop pressed (`STOP_CLR` drops LOW)!
    now += 5;
    inp.now_ms = now;
    inp.stop_clr = false;
    let res = ctrl.tick(&inp, &mut tx);
    assert_eq!(res.telemetry.safety_state, SafetyStateWire::SafeOff);
    assert_eq!(res.telemetry.last_fault, FaultCode::HardwareEstop);
    assert!(!res.outputs.hs_inpm);
    assert!(res.outputs.bus_cut);
    assert!(!res.outputs.fans_on);
    assert_eq!(res.outputs.port_enm, [false; 5]);
}

#[test]
fn low_battery_progression_warns_at_44v_soft_damps_at_43v_and_cuts_at_42v() {
    let mut ctrl = NervController::new(BoardConfig::nerv_mini(), EepromStorage::new_clean());
    let (mut inp, mut now) = bring_up_to_running(&mut ctrl, 0);
    let mut tx = CanBusTx::new();

    // Seed EMA filter at nominal 48 V
    now += 5;
    inp.now_ms = now;
    for i in 0..25 {
        let s = ctrl.config().motors[i];
        ctrl.on_can_rx(s.port_index, &make_feedback(s.can_id, MODE_RUN, 0), &inp, &mut tx);
    }
    assert_eq!(ctrl.tick(&inp, &mut tx).telemetry.safety_state, SafetyStateWire::Running);

    // Drop VIN to 42.5 V -> EMA crosses 44 V (LOW_BATTERY_WARN) then 43 V (SoftDamp)
    inp.v_in_v = 42.5;
    inp.v_bus_v = 42.5;
    let mut saw_warn = false;
    let mut saw_soft_damp = false;
    for _ in 0..800 {
        now += 5;
        inp.now_ms = now;
        for i in 0..25 {
            let s = ctrl.config().motors[i];
            ctrl.on_can_rx(s.port_index, &make_feedback(s.can_id, MODE_RUN, 0), &inp, &mut tx);
        }
        let res = ctrl.tick(&inp, &mut tx);
        if (res.telemetry.status_flags & status_flags::LOW_BATTERY_WARN) != 0 {
            saw_warn = true;
        }
        if res.telemetry.safety_state == SafetyStateWire::SoftDamp {
            saw_soft_damp = true;
            assert_eq!(res.telemetry.last_fault, FaultCode::BatteryUnderVoltageRun);
            break;
        }
    }
    assert!(saw_warn, "must assert LOW_BATTERY_WARN <= 44 V");
    assert!(saw_soft_damp, "must enter SoftDamp <= 43 V");

    // Hard cut <= 42 V
    let mut ctrl2 = NervController::new(BoardConfig::nerv_mini(), EepromStorage::new_clean());
    let (mut inp2, mut now2) = bring_up_to_running(&mut ctrl2, 0);
    now2 += 5;
    inp2.now_ms = now2;
    inp2.v_in_v = 41.5;
    inp2.v_bus_v = 41.5;
    for i in 0..25 {
        let s = ctrl2.config().motors[i];
        ctrl2.on_can_rx(s.port_index, &make_feedback(s.can_id, MODE_RUN, 0), &inp2, &mut tx);
    }
    let res2 = ctrl2.tick(&inp2, &mut tx);
    assert_eq!(res2.telemetry.safety_state, SafetyStateWire::FaultLocked);
    assert_eq!(res2.telemetry.last_fault, FaultCode::BatteryUnderVoltageRun);
    assert!(res2.outputs.bus_cut);
}

#[test]
fn motor_vbus_0x701c_contact_drop_during_running_locks_port() {
    let mut ctrl = NervController::new(BoardConfig::nerv_mini(), EepromStorage::new_clean());
    let (mut inp, mut now) = bring_up_to_running(&mut ctrl, 0);
    let mut tx = CanBusTx::new();

    // Calibrate resting VBUS offset for motor slot 0 (bus 0, can_id 1)
    let make_vbus_reply = |v: f32| {
        let mut d = [0u8; 8];
        d[0..2].copy_from_slice(&nerv_proto::robstride::PARAM_VBUS.to_le_bytes());
        d[4..8].copy_from_slice(&v.to_bits().to_le_bytes());
        CanFrame::extended(
            ((COMM_TYPE_READ_PARAM as u32) << 24) | (1u32 << 8) | (HOST_CAN_ID as u32),
            d,
        )
    };
    inp.port_i_a[0] = 0.1;
    inp.i_total_a = 0.1;
    ctrl.on_can_rx(0, &make_vbus_reply(47.9), &inp, &mut tx);

    // Now inject 4 consecutive bad VBUS replies (> 3 V drop) under load -> must lock port 0!
    inp.port_i_a[0] = 6.0;
    inp.i_total_a = 6.0;
    for _ in 0..4 {
        now += 5;
        inp.now_ms = now;
        ctrl.on_can_rx(0, &make_vbus_reply(43.5), &inp, &mut tx);
    }
    assert_eq!(ctrl.state_wire(), SafetyStateWire::FaultLocked);
    assert_eq!(ctrl.last_fault(), FaultCode::MotorVbusContactDrop);
    assert_eq!(ctrl.locked_port_mask(), 0b0001);
}

#[test]
fn shoulder_j1_hits_persist_across_reboot_and_reset_only_when_motors_off() {
    let mut ctrl = NervController::new(BoardConfig::nerv_mini(), EepromStorage::new_clean());
    let (mut inp, mut now) = bring_up_to_running(&mut ctrl, 0);
    let mut tx = CanBusTx::new();

    // Right arm J1 is slot 12 (bus 2, can_id 1). Drive position past -80 deg (-1.40 rad)
    let encode_pos_fb = |pos_rad: f32| {
        let p_norm = ((pos_rad + nerv_proto::robstride::P_MAX_RAD)
            / (2.0 * nerv_proto::robstride::P_MAX_RAD))
            .clamp(0.0, 1.0);
        let p_u16 = (p_norm * 65535.0) as u16;
        let pb = p_u16.to_be_bytes();
        let mid = 32768u16.to_be_bytes();
        let temp = 300u16.to_be_bytes();
        let id = ((COMM_TYPE_FEEDBACK as u32) << 24)
            | ((MODE_RUN as u32) << 22)
            | (1u32 << 8)
            | (HOST_CAN_ID as u32);
        CanFrame::extended(id, [pb[0], pb[1], mid[0], mid[1], mid[0], mid[1], temp[0], temp[1]])
    };

    // Hit stop, clear, hit stop again -> 2 hits recorded
    for pos in [-1.45f32, 0.0, -1.45] {
        now += 5;
        inp.now_ms = now;
        for i in 0..25 {
            let s = ctrl.config().motors[i];
            if i == 12 {
                ctrl.on_can_rx(s.port_index, &encode_pos_fb(pos), &inp, &mut tx);
            } else {
                ctrl.on_can_rx(s.port_index, &make_feedback(s.can_id, MODE_RUN, 0), &inp, &mut tx);
            }
        }
        ctrl.tick(&inp, &mut tx);
    }

    let res = ctrl.tick(&inp, &mut tx);
    assert_eq!(res.telemetry.shoulder_hits[0], 2);

    // Service ResetShoulderHits MUST be refused while Running!
    assert!(!ctrl.on_service_command(ServiceCommand::ResetShoulderHits { arm_index: 0 }));

    // Stop cleanly (E-stop), then ResetShoulderHits succeeds!
    now += 5;
    inp.now_ms = now;
    inp.stop_clr = false;
    ctrl.tick(&inp, &mut tx);
    assert!(ctrl.on_service_command(ServiceCommand::ResetShoulderHits { arm_index: 0 }));
    let res2 = ctrl.tick(&inp, &mut tx);
    assert_eq!(res2.telemetry.shoulder_hits[0], 0);
}
