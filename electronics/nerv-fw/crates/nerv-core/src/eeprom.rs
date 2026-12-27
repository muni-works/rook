//! Dual-copy Castagnoli CRC32-C persistent storage layout for `U27` (`24AA02E48`, 128 B user EEPROM).
//!
//! Enforces three safety rules from `electronics/nerv/STATUS.md`:
//! 1. **Dirty `"ports_on"` marker written BEFORE enabling ports, cleared ONLY after an orderly
//!    switch-off without a trip.** A power cut or pulled plug leaves the marker set -> on next
//!    boot all ports are locked until inspected.
//! 2. **Port locks survive power cycles.** Cleared only over USB with motors off + valid two-way
//!    diode meter readings (`>= 1500 mV` both ways).
//! 3. **Dual-copy shoulder J1 hard-stop counters** (warn at 250, change screws at 300). If both
//!    copies are damaged/corrupt, NEVER reset to zero: report `>= 300` ("change the screws") and
//!    lock all ports!

use nerv_proto::crc32c;

/// Writable user EEPROM space on `24AA02E48` (`0x00..0x7F`; `0xFA..0xFF` is read-only EUI-48).
pub const EEPROM_IMAGE_BYTES: usize = 64;
const SLOT_BYTES: usize = 32;
const SLOT_MAGIC: [u8; 2] = *b"NV";
const SLOT_VERSION: u8 = 1;

/// Warning and mandatory screw-replacement thresholds (`STATUS.md`).
pub const SHOULDER_HITS_WARN: u16 = 250;
pub const SHOULDER_HITS_LIMIT: u16 = 300;
/// Minimum diode-test reading (mV) in both polarities to unlock a port (`STATUS.md`: >= 1.5 V).
pub const PORT_UNLOCK_MIN_DIODE_MV: u16 = 1500;

/// Persistent board state stored in `U27`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EepromRecord {
    /// Monotonic write generation counter (higher wins when both slots are valid).
    pub generation: u32,
    /// Non-zero if ports were enabled without completing an orderly shutdown.
    pub ports_on_dirty: bool,
    /// Bitmask of locked ports (`bit i` = port `i+1` locked due to trip/short/unclean shutdown).
    pub locked_port_mask: u8,
    /// Persistent J1 shoulder hard-stop hit counts `[right_arm, left_arm]`.
    pub shoulder_hits: [u16; 2],
    /// Saved brake resistor thermal energy in Joules (conservative lower bound on reset).
    pub brake_energy_j: u16,
    /// Saved leg cable RMS thermal history seed in deci-amps (0.1 A) `[right_leg, left_leg]`.
    pub leg_rms_seed_da: [u8; 2],
}

/// Outcome of loading dual-copy EEPROM storage at boot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EepromLoadOutcome {
    pub record: EepromRecord,
    /// True if both copies failed CRC/magic check (or EEPROM did not answer).
    pub corrupt: bool,
    /// True if `ports_on_dirty` was set on boot -> all ports were locked.
    pub dirty_shutdown_detected: bool,
}

/// Manages dual-slot serialization/deserialization of [`EepromRecord`].
#[derive(Clone, Copy, Debug)]
pub struct EepromStorage {
    raw: [u8; EEPROM_IMAGE_BYTES],
}

impl Default for EepromStorage {
    fn default() -> Self {
        Self::new_clean()
    }
}

impl EepromStorage {
    /// Create a freshly initialized, valid dual-slot EEPROM image (for factory provisioning / tests).
    pub fn new_clean() -> Self {
        let mut s = Self {
            raw: [0xFF; EEPROM_IMAGE_BYTES],
        };
        let rec = EepromRecord::default();
        s.save(&rec);
        s.save(&rec);
        s
    }

    /// Construct from raw bytes read out of `U27`.
    pub const fn from_raw(raw: [u8; EEPROM_IMAGE_BYTES]) -> Self {
        Self { raw }
    }

    pub const fn as_raw(&self) -> &[u8; EEPROM_IMAGE_BYTES] {
        &self.raw
    }

    /// Load and validate both slots, applying fail-safe rules on dirty marker or corruption.
    pub fn load(&self, num_ports: usize) -> EepromLoadOutcome {
        let all_ports_mask = ((1u16 << num_ports) - 1) as u8;
        let slot_a = decode_slot(&self.raw[0..SLOT_BYTES]);
        let slot_b = decode_slot(&self.raw[SLOT_BYTES..2 * SLOT_BYTES]);

        let chosen = match (slot_a, slot_b) {
            (Some(a), Some(b)) => {
                if b.generation.wrapping_sub(a.generation) < 0x8000_0000 && b.generation != a.generation {
                    Some(b)
                } else {
                    Some(a)
                }
            }
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        };

        match chosen {
            None => EepromLoadOutcome {
                record: EepromRecord {
                    generation: 0,
                    ports_on_dirty: true,
                    locked_port_mask: all_ports_mask,
                    // STATUS.md: if both copies are damaged, NEVER start from zero -> "change the screws"
                    shoulder_hits: [SHOULDER_HITS_LIMIT, SHOULDER_HITS_LIMIT],
                    brake_energy_j: 10_000,
                    leg_rms_seed_da: [120, 120],
                },
                corrupt: true,
                dirty_shutdown_detected: true,
            },
            Some(mut rec) => {
                let dirty = rec.ports_on_dirty;
                if dirty {
                    // STATUS.md: marker found at power-on locks ALL ports!
                    rec.locked_port_mask |= all_ports_mask;
                }
                EepromLoadOutcome {
                    record: rec,
                    corrupt: false,
                    dirty_shutdown_detected: dirty,
                }
            }
        }
    }

    /// Write `record` to the alternating slot (Slot A for even generation, Slot B for odd),
    /// ensuring one known-good copy always survives a power loss mid-write!
    pub fn save(&mut self, record: &EepromRecord) -> usize {
        let slot_idx = (record.generation as usize) & 1;
        let offset = slot_idx * SLOT_BYTES;
        encode_slot(record, &mut self.raw[offset..offset + SLOT_BYTES]);
        offset
    }
}

fn encode_slot(rec: &EepromRecord, out: &mut [u8]) {
    out.fill(0);
    out[0..2].copy_from_slice(&SLOT_MAGIC);
    out[2] = SLOT_VERSION;
    out[3] = if rec.ports_on_dirty { 1 } else { 0 };
    out[4..8].copy_from_slice(&rec.generation.to_le_bytes());
    out[8] = rec.locked_port_mask;
    out[9] = rec.leg_rms_seed_da[0];
    out[10] = rec.leg_rms_seed_da[1];
    out[11] = 0;
    out[12..14].copy_from_slice(&rec.shoulder_hits[0].to_le_bytes());
    out[14..16].copy_from_slice(&rec.shoulder_hits[1].to_le_bytes());
    out[16..18].copy_from_slice(&rec.brake_energy_j.to_le_bytes());
    let crc = crc32c(&out[0..28]);
    out[28..32].copy_from_slice(&crc.to_le_bytes());
}

fn decode_slot(slot: &[u8]) -> Option<EepromRecord> {
    if slot.len() < SLOT_BYTES {
        return None;
    }
    if slot[0..2] != SLOT_MAGIC || slot[2] != SLOT_VERSION {
        return None;
    }
    let stored_crc = u32::from_le_bytes([slot[28], slot[29], slot[30], slot[31]]);
    if crc32c(&slot[0..28]) != stored_crc {
        return None;
    }
    Some(EepromRecord {
        generation: u32::from_le_bytes([slot[4], slot[5], slot[6], slot[7]]),
        ports_on_dirty: slot[3] != 0,
        locked_port_mask: slot[8],
        leg_rms_seed_da: [slot[9], slot[10]],
        shoulder_hits: [
            u16::from_le_bytes([slot[12], slot[13]]),
            u16::from_le_bytes([slot[14], slot[15]]),
        ],
        brake_energy_j: u16::from_le_bytes([slot[16], slot[17]]),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dual_slot_survives_single_slot_corruption() {
        let mut store = EepromStorage::new_clean();
        let rec1 = EepromRecord {
            generation: 1,
            ports_on_dirty: false,
            locked_port_mask: 0b0010,
            shoulder_hits: [42, 17],
            brake_energy_j: 500,
            leg_rms_seed_da: [80, 90],
        };
        store.save(&rec1);

        // Corrupt slot B (where generation 1 was written) -> falls back to slot A (generation 0)
        let mut raw = *store.as_raw();
        raw[SLOT_BYTES + 5] ^= 0xFF;
        let recovered = EepromStorage::from_raw(raw).load(4);
        assert!(!recovered.corrupt);
        assert_eq!(recovered.record.generation, 0);
    }

    #[test]
    fn both_slots_corrupt_locks_all_ports_and_flags_shoulder_screws() {
        let store = EepromStorage::from_raw([0xFF; EEPROM_IMAGE_BYTES]);
        let outcome = store.load(5);
        assert!(outcome.corrupt);
        assert!(outcome.dirty_shutdown_detected);
        assert_eq!(outcome.record.locked_port_mask, 0b0001_1111);
        assert!(outcome.record.shoulder_hits[0] >= SHOULDER_HITS_LIMIT);
        assert!(outcome.record.shoulder_hits[1] >= SHOULDER_HITS_LIMIT);
    }

    #[test]
    fn dirty_marker_on_boot_locks_all_ports() {
        let mut store = EepromStorage::new_clean();
        let dirty_rec = EepromRecord {
            generation: 5,
            ports_on_dirty: true,
            locked_port_mask: 0,
            ..EepromRecord::default()
        };
        store.save(&dirty_rec);
        let outcome = store.load(4);
        assert!(!outcome.corrupt);
        assert!(outcome.dirty_shutdown_detected);
        assert_eq!(outcome.record.locked_port_mask, 0b0000_1111);
    }
}
