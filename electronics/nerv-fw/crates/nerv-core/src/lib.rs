//! Core `#![no_std]` safety state machine, startup sequencer, current/thermal/VBUS
//! monitors, motor setup gate, and watchdogs for `nerv` (rook mini) and `nerv-pro` (rook full).
//!
//! Designed with zero hardware/OS dependencies so every fault path, watchdog,
//! startup short test, current limiter, and persistent EEPROM lock condition
//! is exhaustively deterministic and unit-testable on the host via `cargo test`.

#![cfg_attr(not(any(feature = "std", test)), no_std)]

pub mod board;
pub mod controller;
pub mod eeprom;
pub mod io;
pub mod limiter;
pub mod monitors;
pub mod motor_setup;

pub use board::{BoardConfig, MotorSlotConfig, PortConfig, PortRole, PrechargeMode};
pub use controller::{NervController, TickResult};
pub use eeprom::{EepromRecord, EepromStorage, EEPROM_IMAGE_BYTES};
pub use io::{CanBusTx, CanTxFrame, HardwareInputs, HardwareOutputs};
pub use limiter::{CurrentLimitResult, CurrentLimiter};
pub use monitors::{MonitorFlags, SafetyMonitors};
pub use motor_setup::{MotorSetupGate, SetupStatus};
