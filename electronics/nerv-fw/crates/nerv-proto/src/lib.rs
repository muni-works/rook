//! Shared `#![no_std]` wire protocol and RobStride Classic CAN 2.0B codec
//! for the `nerv` (rook mini) and `nerv-pro` (rook full) spinal-cord boards
//! and the Ipse host running on the Orin Nano.
//!
//! # Safety invariants enforced at the wire layer
//! - Little-endian everywhere, protected by Castagnoli CRC32-C.
//! - Every `f32` in [`HeadToNerv`] is validated finite on decode (`NaN` / `±Inf` rejected).
//! - [`HeadToNerv`] has **zero** arming bit: the head computer can NEVER request
//!   arming of the hardware `U4` STOP latch; only safe-direction requests
//!   ([`head_flags::SOFT_DAMP_REQUEST`], [`head_flags::RAIN_MODE`], etc.) exist.
//! - 32 motor slots + `active_limb_mask: u32` cover both rook mini (25 motors)
//!   and rook full (31 motors) in one v1 wire layout matching Ipse's `MAX_JOINTS = 32`.
//! - USB Full-Speed (12 Mbit/s, 64-byte max bulk packet, no ULPI PHY on STM32H723
//!   `PA11`/`PA12`) multi-packet reassembly and ZLP framing are handled cleanly
//!   by [`usb_bulk::BulkReassembler`] and [`usb_bulk::BulkChunker`].

#![cfg_attr(not(any(feature = "std", test)), no_std)]

pub mod crc32c;
pub mod ipse;
pub mod robstride;
pub mod usb_bulk;
pub mod wire;

pub use crc32c::crc32c;
pub use robstride::{CanFrame, MotorFeedback, MotorModel, ParamReply, ParamValue};
pub use usb_bulk::{BulkChunker, BulkReassembler, USB_FS_MAX_PACKET};
pub use wire::{
    BoardKind, FaultCode, HeadToNerv, MotorCommand, MotorTelemetry, NervToHead, SafetyStateWire,
    ServiceCommand, WireError, MAX_MOTORS, MAX_PORTS, MAX_WIRE_FRAME_BYTES, PROTOCOL_VERSION,
    head_flags, status_flags,
};
