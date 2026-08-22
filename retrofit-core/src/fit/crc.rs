/// FIT CRC-16 computation.
///
/// Ported from Java FitCRC.java. Uses a 16-entry lookup table
/// for nibble-based CRC calculation.

const CRC_TABLE: [u16; 16] = [
    0x0000, 0xCC01, 0xD801, 0x1400, 0xF001, 0x3C00, 0x2800, 0xE401,
    0xA001, 0x6C00, 0x7800, 0xB401, 0x5000, 0x9C01, 0x8801, 0x4400,
];

/// Compute CRC for a single byte, updating the running CRC value.
fn compute_byte_crc(b: u8, crc: u16) -> u16 {
    // Lower nibble
    let mut tmp = CRC_TABLE[(crc & 0xF) as usize];
    let mut c = (crc >> 4) & 0x0FFF;
    c = tmp ^ c ^ CRC_TABLE[(b & 0xF) as usize];
    // Upper nibble
    tmp = CRC_TABLE[(c & 0xF) as usize];
    c = (c >> 4) & 0x0FFF;
    c ^ tmp ^ CRC_TABLE[((b >> 4) & 0xF) as usize]
}

/// Compute CRC over a byte slice.
pub fn compute_crc(data: &[u8]) -> u16 {
    let mut crc: u16 = 0;
    for &b in data {
        crc = compute_byte_crc(b, crc);
    }
    crc
}

/// Validate the header CRC (bytes 0-11 → CRC at bytes 12-13).
pub fn validate_header_crc(data: &[u8]) -> bool {
    if data.len() < 14 {
        return false;
    }
    let crc = compute_crc(&data[..12]);
    data[12] == (crc & 0xFF) as u8 && data[13] == (crc >> 8) as u8
}

/// Validate the file CRC (all bytes except last 2 → CRC at last 2 bytes).
pub fn validate_file_crc(data: &[u8]) -> bool {
    if data.len() < 2 {
        return false;
    }
    let crc = compute_crc(&data[..data.len() - 2]);
    let end = data.len();
    data[end - 2] == (crc & 0xFF) as u8 && data[end - 1] == (crc >> 8) as u8
}

/// Compute and insert header CRC (at bytes 12-13) and file CRC (at last 2 bytes).
pub fn compute_and_insert_crcs(data: &mut Vec<u8>) {
    // Header CRC over bytes 0-11
    let header_crc = compute_crc(&data[..12]);
    data[12] = (header_crc & 0xFF) as u8;
    data[13] = (header_crc >> 8) as u8;

    // File CRC over all bytes except last 2
    let len = data.len();
    let file_crc = compute_crc(&data[..len - 2]);
    data[len - 2] = (file_crc & 0xFF) as u8;
    data[len - 1] = (file_crc >> 8) as u8;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crc_empty() {
        let crc = compute_crc(&[]);
        assert_eq!(crc, 0);
    }

    #[test]
    fn test_validate_known_fit_file() {
        let path = "/home/gobuki/garmin-sync/LCTNS.FIT";
        let data = match std::fs::read(path) {
            Ok(d) => d,
            Err(_) => {
                eprintln!("Skipping test: {} not found", path);
                return;
            }
        };

        assert!(validate_header_crc(&data), "Header CRC should be valid");
        assert!(validate_file_crc(&data), "File CRC should be valid");
    }

    #[test]
    fn test_compute_and_insert_crcs() {
        // Build a minimal FIT file: 14-byte header + 6-byte data + 2-byte CRC
        let mut data = vec![0u8; 22];
        data[0] = 14; // header size
        data[1] = 16; // protocol version
        // profile version at 2-3 (LE)
        data[2] = 0x09;
        data[3] = 0x07;
        // data length at 4-7 (LE) = 6 bytes
        data[4] = 6;
        // magic ".FIT" at 8-11
        data[8] = b'.';
        data[9] = b'F';
        data[10] = b'I';
        data[11] = b'T';

        compute_and_insert_crcs(&mut data);

        assert!(validate_header_crc(&data), "Header CRC should be valid after insert");
        assert!(validate_file_crc(&data), "File CRC should be valid after insert");
    }
}
