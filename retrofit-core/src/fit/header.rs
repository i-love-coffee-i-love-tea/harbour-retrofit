/// FIT file header parsing and construction.
///
/// Ported from Java FileHeader.java. Standard FIT header is 14 bytes.

use super::crc;

/// FIT file header (14 bytes).
#[derive(Debug, Clone)]
pub struct FileHeader {
    pub header_size: u8,
    pub protocol_version: u8,
    pub profile_version: u16,
    pub data_size: u32,
    pub data_type: String,
}

impl FileHeader {
    /// Parse a FIT file header from the start of a byte slice.
    pub fn parse(data: &[u8]) -> Result<FileHeader, String> {
        if data.len() < 14 {
            return Err("Not enough bytes for FIT header".to_string());
        }

        let header_size = data[0];
        if header_size != 14 && header_size != 12 {
            return Err(format!("Invalid header size: {}", header_size));
        }

        let data_type = String::from_utf8_lossy(&data[8..12]).to_string();
        if data_type != ".FIT" {
            return Err(format!("Invalid data type: {:?}", data_type));
        }

        Ok(FileHeader {
            header_size,
            protocol_version: data[1],
            profile_version: u16::from_le_bytes([data[2], data[3]]),
            data_size: u32::from_le_bytes([data[4], data[5], data[6], data[7]]),
            data_type,
        })
    }

    /// Create a new header from total file size.
    /// data_size = total_size - header_size - 2 (file CRC).
    pub fn from_total_size(
        header_size: u8,
        protocol_version: u8,
        profile_version: u16,
        total_size: u64,
    ) -> FileHeader {
        let data_size = (total_size - header_size as u64 - 2) as u32;
        FileHeader {
            header_size,
            protocol_version,
            profile_version,
            data_size,
            data_type: ".FIT".to_string(),
        }
    }

    /// Serialize this header to bytes (without CRC — call `insert_crc` after).
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = vec![0u8; self.header_size as usize];
        bytes[0] = self.header_size;
        bytes[1] = self.protocol_version;
        let pv = self.profile_version.to_le_bytes();
        bytes[2] = pv[0];
        bytes[3] = pv[1];
        let ds = self.data_size.to_le_bytes();
        bytes[4..8].copy_from_slice(&ds);
        bytes[8] = b'.';
        bytes[9] = b'F';
        bytes[10] = b'I';
        bytes[11] = b'T';
        bytes
    }

    /// Compute and insert the header CRC (bytes 12-13).
    pub fn insert_crc(bytes: &mut [u8]) {
        if bytes.len() >= 14 {
            let header_crc = crc::compute_crc(&bytes[..12]);
            bytes[12] = (header_crc & 0xFF) as u8;
            bytes[13] = (header_crc >> 8) as u8;
        }
    }

    /// Total file size = header_size + data_size + 2 (file CRC).
    pub fn total_size(&self) -> u64 {
        self.header_size as u64 + self.data_size as u64 + 2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_known_fit_file() {
        let path = "/home/gobuki/garmin-sync/LCTNS.FIT";
        let data = match std::fs::read(path) {
            Ok(d) => d,
            Err(_) => {
                eprintln!("Skipping test: {} not found", path);
                return;
            }
        };

        let header = FileHeader::parse(&data).expect("Failed to parse header");
        assert_eq!(header.header_size, 14);
        assert_eq!(header.data_type, ".FIT");
        assert!(header.data_size > 0);
        assert_eq!(header.total_size(), data.len() as u64);
    }

    #[test]
    fn test_create_and_parse() {
        let header = FileHeader::from_total_size(14, 16, 2025, 100);
        assert_eq!(header.data_size, 84); // 100 - 14 - 2

        let mut bytes = header.to_bytes();
        FileHeader::insert_crc(&mut bytes);

        let parsed = FileHeader::parse(&bytes).expect("Failed to parse");
        assert_eq!(parsed.header_size, 14);
        assert_eq!(parsed.protocol_version, 16);
        assert_eq!(parsed.profile_version, 2025);
        assert_eq!(parsed.data_size, 84);
    }
}
