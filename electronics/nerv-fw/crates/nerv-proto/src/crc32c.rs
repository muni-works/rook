//! Pure `#![no_std]` Castagnoli CRC32-C (polynomial `0x82F63B78`, reflected).

const POLY_REFLECTED: u32 = 0x82F6_3B78;

const fn make_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i = 0usize;
    while i < 256 {
        let mut crc = i as u32;
        let mut b = 0;
        while b < 8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ POLY_REFLECTED;
            } else {
                crc >>= 1;
            }
            b += 1;
        }
        table[i] = crc;
        i += 1;
    }
    table
}

const CRC32C_TABLE: [u32; 256] = make_table();

/// Compute the Castagnoli CRC32-C checksum over `data`.
#[inline]
pub const fn crc32c(data: &[u8]) -> u32 {
    crc32c_update(0, data)
}

/// Incrementally update a Castagnoli CRC32-C checksum.
#[inline]
pub const fn crc32c_update(prev: u32, data: &[u8]) -> u32 {
    let mut crc = !prev;
    let mut i = 0usize;
    while i < data.len() {
        let idx = ((crc ^ (data[i] as u32)) & 0xFF) as usize;
        crc = (crc >> 8) ^ CRC32C_TABLE[idx];
        i += 1;
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_check_vector_123456789() {
        // RFC 3720 / iSCSI standard Castagnoli CRC32-C check value for "123456789"
        assert_eq!(crc32c(b"123456789"), 0xE306_9283);
    }

    #[test]
    fn empty_and_incremental() {
        assert_eq!(crc32c(b""), 0x0000_0000);
        let a = crc32c_update(0, b"1234");
        let b = crc32c_update(a, b"56789");
        assert_eq!(b, 0xE306_9283);
    }

    #[test]
    fn single_bit_flip_detected() {
        let mut msg = *b"rook-nerv-proto";
        let good = crc32c(&msg);
        msg[7] ^= 0x01;
        assert_ne!(crc32c(&msg), good);
    }
}
