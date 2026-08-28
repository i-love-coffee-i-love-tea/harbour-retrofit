/// CRC-16/CCITT for GFDI protocol messages.
///
/// Polynomial: 0x1021, Initial value: 0x0000
/// Used by Garmin GFDI to validate message integrity.
/// This is different from the FIT file CRC (which uses a nibble table).

const POLYNOMIAL: u16 = 0x1021;

/// Compute CRC-16/CCITT over a byte slice.
pub fn compute(data: &[u8]) -> u16 {
    let mut crc: u16 = 0x0000;
    for &byte in data {
        crc ^= (byte as u16) << 8;
        for _ in 0..8 {
            if crc & 0x8000 != 0 {
                crc = (crc << 1) ^ POLYNOMIAL;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

/// Append CRC-16 to a message buffer (little-endian).
pub fn append(data: &mut Vec<u8>) {
    let crc = compute(data);
    data.push((crc & 0xFF) as u8);
    data.push((crc >> 8) as u8);
}

/// Validate CRC-16 at the end of a message (last 2 bytes, little-endian).
pub fn validate(data: &[u8]) -> bool {
    if data.len() < 2 {
        return false;
    }
    let body = &data[..data.len() - 2];
    let expected = compute(body);
    let actual = (data[data.len() - 2] as u16) | ((data[data.len() - 1] as u16) << 8);
    expected == actual
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compute_empty() {
        assert_eq!(compute(&[]), 0x0000);
    }

    #[test]
    fn compute_known_value() {
        // "123456789" → CRC-16/CCITT (init=0x0000) = 0x31C3
        let data = b"123456789";
        assert_eq!(compute(data), 0x31C3);
    }

    #[test]
    fn append_and_validate() {
        let mut msg = vec![0x09, 0x00, 0x08, 0x98, 0x28, 0x01, 0x10];
        append(&mut msg);
        assert_eq!(msg.len(), 9); // 7 body + 2 CRC
        assert!(validate(&msg));
    }

    #[test]
    fn validate_rejects_corrupted() {
        let mut msg = vec![0x01, 0x02, 0x03];
        append(&mut msg);
        msg[0] ^= 0xFF; // corrupt
        assert!(!validate(&msg));
    }

    #[test]
    fn validate_rejects_short() {
        assert!(!validate(&[0x01]));
        assert!(!validate(&[]));
    }

    #[test]
    fn roundtrip_gfdi_like_message() {
        // Simulate a GFDI-like message: length + type + payload + CRC
        let mut msg = Vec::new();
        msg.extend_from_slice(&[0x0D, 0x00]); // length
        msg.extend_from_slice(&[0x00, 0x96]); // message type 5000
        msg.extend_from_slice(&[0x90, 0x13]); // original type
        msg.extend_from_slice(&[0x00]);        // status: ACK
        msg.extend_from_slice(&[0x00, 0xC5, 0x00, 0x10]); // data
        append(&mut msg);
        assert!(validate(&msg));
    }
}
