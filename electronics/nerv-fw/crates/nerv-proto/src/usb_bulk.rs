//! USB 2.0 Full-Speed (12 Mbit/s, 64-byte max bulk packet) framing & ZLP handling.
//!
//! On `nerv` and `nerv-pro`, `STM32H723VGT6` pins `PA11`/`PA12` connect directly
//! to USB-C `J3` (no ULPI PHY), so bulk transfers are capped at **64 bytes per packet**.
//!
//! - Outgoing frames > 64 bytes are split into 64-byte chunks by [`BulkChunker`].
//! - If a frame's total length is an exact non-zero multiple of 64 bytes, [`BulkChunker`]
//!   emits a trailing **Zero-Length Packet (ZLP)** (`&[]`) so the USB host/device
//!   unambiguously detects transfer completion.
//! - Incoming packets are reassembled by [`BulkReassembler`], which completes a frame
//!   on a short packet (`len < 64`, including ZLP `len == 0`), and recovers cleanly
//!   from overlength bursts without wedging.

use crate::wire::MAX_WIRE_FRAME_BYTES;

/// USB 2.0 Full-Speed bulk endpoint maximum packet size (bytes).
pub const USB_FS_MAX_PACKET: usize = 64;

/// Splits a framed message into `<= 64`-byte USB Full-Speed bulk packets,
/// appending a trailing Zero-Length Packet (ZLP) when `frame.len() % 64 == 0`.
#[derive(Clone, Debug)]
pub struct BulkChunker<'a> {
    data: &'a [u8],
    offset: usize,
    needs_zlp: bool,
    done: bool,
}

impl<'a> BulkChunker<'a> {
    pub const fn new(data: &'a [u8]) -> Self {
        let needs_zlp = !data.is_empty() && data.len().is_multiple_of(USB_FS_MAX_PACKET);
        Self {
            data,
            offset: 0,
            needs_zlp,
            done: data.is_empty(),
        }
    }
}

impl<'a> Iterator for BulkChunker<'a> {
    type Item = &'a [u8];

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        if self.offset < self.data.len() {
            let end = (self.offset + USB_FS_MAX_PACKET).min(self.data.len());
            let chunk = &self.data[self.offset..end];
            self.offset = end;
            if self.offset == self.data.len() && !self.needs_zlp {
                self.done = true;
            }
            return Some(chunk);
        }
        if self.needs_zlp {
            self.needs_zlp = false;
            self.done = true;
            return Some(&[]);
        }
        self.done = true;
        None
    }
}

/// Outcome of feeding one USB Full-Speed bulk packet into [`BulkReassembler`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReassembleEvent<'a> {
    /// More packets are needed to finish the current transfer.
    Incomplete,
    /// A complete transfer has arrived; slice is valid until the next `push_packet`.
    Complete(&'a [u8]),
    /// Transfer exceeded buffer capacity and was discarded cleanly; ready for next transfer.
    OverflowDiscarded,
}

/// Reassembles multi-packet 64-byte USB Full-Speed bulk transfers with ZLP support.
pub struct BulkReassembler<const CAP: usize = MAX_WIRE_FRAME_BYTES> {
    buf: [u8; CAP],
    len: usize,
    overflowing: bool,
}

impl<const CAP: usize> Default for BulkReassembler<CAP> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const CAP: usize> BulkReassembler<CAP> {
    pub const fn new() -> Self {
        Self {
            buf: [0u8; CAP],
            len: 0,
            overflowing: false,
        }
    }

    /// Clear any partial transfer state (e.g. on USB bus reset or disconnect).
    pub fn reset(&mut self) {
        self.len = 0;
        self.overflowing = false;
    }

    /// Push one bulk packet (`0..=64` bytes).
    ///
    /// A packet shorter than 64 bytes — including a 0-byte ZLP — terminates the transfer.
    pub fn push_packet(&mut self, pkt: &[u8]) -> ReassembleEvent<'_> {
        // ZLP terminates an exact-multiple-of-64 transfer (or is a no-op if idle).
        if pkt.is_empty() {
            if self.overflowing {
                self.reset();
                return ReassembleEvent::OverflowDiscarded;
            }
            if self.len == 0 {
                return ReassembleEvent::Incomplete;
            }
            let frame_len = self.len;
            self.len = 0;
            return ReassembleEvent::Complete(&self.buf[..frame_len]);
        }

        let is_short = pkt.len() < USB_FS_MAX_PACKET;

        if self.overflowing {
            if is_short {
                self.reset();
                return ReassembleEvent::OverflowDiscarded;
            }
            return ReassembleEvent::Incomplete;
        }

        if self.len + pkt.len() > CAP {
            if is_short {
                self.reset();
                return ReassembleEvent::OverflowDiscarded;
            }
            self.overflowing = true;
            self.len = 0;
            return ReassembleEvent::Incomplete;
        }

        self.buf[self.len..self.len + pkt.len()].copy_from_slice(pkt);
        self.len += pkt.len();

        if is_short {
            let frame_len = self.len;
            self.len = 0;
            ReassembleEvent::Complete(&self.buf[..frame_len])
        } else {
            ReassembleEvent::Incomplete
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wire::{HeadToNerv, NervToHead};

    #[test]
    fn exact_64_byte_multiple_emits_zlp_and_reassembles() {
        let payload = [0xA5u8; 128];
        let chunks: [&[u8]; 3] = {
            let mut it = BulkChunker::new(&payload);
            [it.next().unwrap(), it.next().unwrap(), it.next().unwrap()]
        };
        assert_eq!(chunks[0].len(), 64);
        assert_eq!(chunks[1].len(), 64);
        assert_eq!(chunks[2].len(), 0); // Trailing ZLP!

        let mut re = BulkReassembler::<256>::new();
        assert_eq!(re.push_packet(chunks[0]), ReassembleEvent::Incomplete);
        assert_eq!(re.push_packet(chunks[1]), ReassembleEvent::Incomplete);
        assert_eq!(re.push_packet(chunks[2]), ReassembleEvent::Complete(&payload));
    }

    #[test]
    fn head_to_nerv_and_nerv_to_head_chunk_and_reassemble_end_to_end() {
        let mut wire_buf = [0u8; MAX_WIRE_FRAME_BYTES];
        let cmd = HeadToNerv {
            seq: 55,
            active_limb_mask: 0x01FF_FFFF,
            ..HeadToNerv::default()
        };
        let n = cmd.encode(&mut wire_buf).unwrap();

        let mut re = BulkReassembler::<MAX_WIRE_FRAME_BYTES>::new();
        let mut completed = None;
        for pkt in BulkChunker::new(&wire_buf[..n]) {
            assert!(pkt.len() <= USB_FS_MAX_PACKET);
            if let ReassembleEvent::Complete(frame) = re.push_packet(pkt) {
                completed = Some(HeadToNerv::decode(frame).unwrap());
            }
        }
        assert_eq!(completed, Some(cmd));

        let tlm = NervToHead {
            seq: 99,
            v_bus_mv: 48_900,
            ..NervToHead::default()
        };
        let nt = tlm.encode(&mut wire_buf).unwrap();
        let mut completed_tlm = None;
        for pkt in BulkChunker::new(&wire_buf[..nt]) {
            assert!(pkt.len() <= USB_FS_MAX_PACKET);
            if let ReassembleEvent::Complete(frame) = re.push_packet(pkt) {
                completed_tlm = Some(NervToHead::decode(frame).unwrap());
            }
        }
        assert_eq!(completed_tlm, Some(tlm));
    }

    #[test]
    fn overflow_discards_cleanly_and_accepts_next_frame() {
        let mut re = BulkReassembler::<128>::new();
        let full = [0x11u8; 64];
        assert_eq!(re.push_packet(&full), ReassembleEvent::Incomplete);
        assert_eq!(re.push_packet(&full), ReassembleEvent::Incomplete);
        // 3rd full packet overflows CAP=128
        assert_eq!(re.push_packet(&full), ReassembleEvent::Incomplete);
        // Short packet ends the oversized transfer
        assert_eq!(re.push_packet(&[0x22u8; 10]), ReassembleEvent::OverflowDiscarded);

        // Next valid frame succeeds immediately
        let valid = [0x5Au8; 20];
        assert_eq!(re.push_packet(&valid), ReassembleEvent::Complete(&valid));
    }

    #[test]
    fn idle_zlp_is_ignored() {
        let mut re = BulkReassembler::<128>::new();
        assert_eq!(re.push_packet(&[]), ReassembleEvent::Incomplete);
    }
}
