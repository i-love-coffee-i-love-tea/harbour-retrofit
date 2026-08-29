/// FIT base types and value storage.
///
/// Ported from Java BaseType.java and ByteUtil.java.

/// FIT base type identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum FitBaseType {
    Enum = 0,
    Sint8 = 1,
    Uint8 = 2,
    String = 7,
    Uint8z = 10,
    Byte = 13,
    Sint16 = 131,
    Uint16 = 132,
    Sint32 = 133,
    Uint32 = 134,
    Float32 = 136,
    Float64 = 137,
    Uint16z = 139,
    Uint32z = 140,
    Sint64 = 142,
    Uint64 = 143,
    Uint64z = 144,
}

impl FitBaseType {
    /// Look up a base type by its byte value.
    pub fn from_byte(b: u8) -> Option<FitBaseType> {
        match b {
            0 => Some(FitBaseType::Enum),
            1 => Some(FitBaseType::Sint8),
            2 => Some(FitBaseType::Uint8),
            7 => Some(FitBaseType::String),
            10 => Some(FitBaseType::Uint8z),
            13 => Some(FitBaseType::Byte),
            131 => Some(FitBaseType::Sint16),
            132 => Some(FitBaseType::Uint16),
            133 => Some(FitBaseType::Sint32),
            134 => Some(FitBaseType::Uint32),
            136 => Some(FitBaseType::Float32),
            137 => Some(FitBaseType::Float64),
            139 => Some(FitBaseType::Uint16z),
            140 => Some(FitBaseType::Uint32z),
            142 => Some(FitBaseType::Sint64),
            143 => Some(FitBaseType::Uint64),
            144 => Some(FitBaseType::Uint64z),
            _ => None,
        }
    }

    /// Size in bytes of this base type (0 for variable-length strings).
    pub fn size(&self) -> usize {
        match self {
            FitBaseType::Enum | FitBaseType::Sint8 | FitBaseType::Uint8 | FitBaseType::Uint8z | FitBaseType::Byte => 1,
            FitBaseType::Sint16 | FitBaseType::Uint16 | FitBaseType::Uint16z => 2,
            FitBaseType::Sint32 | FitBaseType::Uint32 | FitBaseType::Uint32z | FitBaseType::Float32 => 4,
            FitBaseType::Float64 | FitBaseType::Sint64 | FitBaseType::Uint64 | FitBaseType::Uint64z => 8,
            FitBaseType::String => 0, // variable
        }
    }

    /// Invalid value bytes for this type (used when a field has no value).
    pub fn invalid_bytes(&self) -> &'static [u8] {
        match self {
            FitBaseType::Enum => &[0xFF],
            FitBaseType::Sint8 => &[0x7F],
            FitBaseType::Uint8 => &[0xFF],
            FitBaseType::Uint8z => &[0x00],
            FitBaseType::Byte => &[0xFF],
            FitBaseType::Sint16 => &[0xFF, 0x7F],
            FitBaseType::Uint16 => &[0xFF, 0xFF],
            FitBaseType::Uint16z => &[0x00, 0x00],
            FitBaseType::Sint32 => &[0xFF, 0xFF, 0xFF, 0x7F],
            FitBaseType::Uint32 => &[0xFF, 0xFF, 0xFF, 0xFF],
            FitBaseType::Uint32z => &[0x00, 0x00, 0x00, 0x00],
            FitBaseType::Float32 => &[0xFF, 0xFF, 0xFF, 0xFF],
            FitBaseType::Float64 => &[0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF],
            FitBaseType::Sint64 => &[0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x7F],
            FitBaseType::Uint64 => &[0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF],
            FitBaseType::Uint64z => &[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
            FitBaseType::String => &[0x00],
        }
    }
}

/// A typed FIT field value.
#[derive(Debug, Clone)]
pub enum FitValue {
    Enum(u8),
    Sint8(i8),
    Uint8(u8),
    Uint8z(u8),
    Byte(u8),
    Sint16(i16),
    Uint16(u16),
    Uint16z(u16),
    Sint32(i32),
    Uint32(u32),
    Uint32z(u32),
    Float32(f32),
    Float64(f64),
    Sint64(i64),
    Uint64(u64),
    Uint64z(u64),
    String(String),
}

impl FitValue {
    /// Serialize this value to little-endian bytes.
    pub fn to_le_bytes(&self) -> Vec<u8> {
        match self {
            FitValue::Enum(v) | FitValue::Uint8(v) | FitValue::Uint8z(v) | FitValue::Byte(v) => vec![*v],
            FitValue::Sint8(v) => vec![*v as u8],
            FitValue::Sint16(v) => v.to_le_bytes().to_vec(),
            FitValue::Uint16(v) | FitValue::Uint16z(v) => v.to_le_bytes().to_vec(),
            FitValue::Sint32(v) => v.to_le_bytes().to_vec(),
            FitValue::Uint32(v) | FitValue::Uint32z(v) => v.to_le_bytes().to_vec(),
            FitValue::Float32(v) => v.to_le_bytes().to_vec(),
            FitValue::Float64(v) => v.to_le_bytes().to_vec(),
            FitValue::Sint64(v) => v.to_le_bytes().to_vec(),
            FitValue::Uint64(v) | FitValue::Uint64z(v) => v.to_le_bytes().to_vec(),
            FitValue::String(s) => {
                let mut bytes = s.as_bytes().to_vec();
                bytes.push(0); // null terminator
                bytes
            }
        }
    }

    /// Parse a value from little-endian bytes given a base type.
    pub fn from_le_bytes(base_type: FitBaseType, bytes: &[u8]) -> Option<FitValue> {
        match base_type {
            FitBaseType::Enum => bytes.first().map(|&v| FitValue::Enum(v)),
            FitBaseType::Sint8 => bytes.first().map(|&v| FitValue::Sint8(v as i8)),
            FitBaseType::Uint8 => bytes.first().map(|&v| FitValue::Uint8(v)),
            FitBaseType::Uint8z => bytes.first().map(|&v| FitValue::Uint8z(v)),
            FitBaseType::Byte => bytes.first().map(|&v| FitValue::Byte(v)),
            FitBaseType::Sint16 if bytes.len() >= 2 => Some(FitValue::Sint16(i16::from_le_bytes([bytes[0], bytes[1]]))),
            FitBaseType::Uint16 if bytes.len() >= 2 => Some(FitValue::Uint16(u16::from_le_bytes([bytes[0], bytes[1]]))),
            FitBaseType::Uint16z if bytes.len() >= 2 => Some(FitValue::Uint16z(u16::from_le_bytes([bytes[0], bytes[1]]))),
            FitBaseType::Sint32 if bytes.len() >= 4 => Some(FitValue::Sint32(i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))),
            FitBaseType::Uint32 if bytes.len() >= 4 => Some(FitValue::Uint32(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))),
            FitBaseType::Uint32z if bytes.len() >= 4 => Some(FitValue::Uint32z(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))),
            FitBaseType::Float32 if bytes.len() >= 4 => Some(FitValue::Float32(f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))),
            FitBaseType::Float64 if bytes.len() >= 8 => Some(FitValue::Float64(f64::from_le_bytes([
                bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
            ]))),
            FitBaseType::Sint64 if bytes.len() >= 8 => Some(FitValue::Sint64(i64::from_le_bytes([
                bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
            ]))),
            FitBaseType::Uint64 if bytes.len() >= 8 => Some(FitValue::Uint64(u64::from_le_bytes([
                bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
            ]))),
            FitBaseType::Uint64z if bytes.len() >= 8 => Some(FitValue::Uint64z(u64::from_le_bytes([
                bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
            ]))),
            FitBaseType::String => {
                // Read until null terminator or end of bytes
                let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
                Some(FitValue::String(String::from_utf8_lossy(&bytes[..end]).to_string()))
            }
            _ => None,
        }
    }

    /// Get the base type for this value.
    pub fn base_type(&self) -> FitBaseType {
        match self {
            FitValue::Enum(_) => FitBaseType::Enum,
            FitValue::Sint8(_) => FitBaseType::Sint8,
            FitValue::Uint8(_) => FitBaseType::Uint8,
            FitValue::Uint8z(_) => FitBaseType::Uint8z,
            FitValue::Byte(_) => FitBaseType::Byte,
            FitValue::Sint16(_) => FitBaseType::Sint16,
            FitValue::Uint16(_) => FitBaseType::Uint16,
            FitValue::Uint16z(_) => FitBaseType::Uint16z,
            FitValue::Sint32(_) => FitBaseType::Sint32,
            FitValue::Uint32(_) => FitBaseType::Uint32,
            FitValue::Uint32z(_) => FitBaseType::Uint32z,
            FitValue::Float32(_) => FitBaseType::Float32,
            FitValue::Float64(_) => FitBaseType::Float64,
            FitValue::Sint64(_) => FitBaseType::Sint64,
            FitValue::Uint64(_) => FitBaseType::Uint64,
            FitValue::Uint64z(_) => FitBaseType::Uint64z,
            FitValue::String(_) => FitBaseType::String,
        }
    }

    /// Convenience: extract as u8
    pub fn as_u8(&self) -> Option<u8> {
        match self {
            FitValue::Uint8(v) | FitValue::Uint8z(v) => Some(*v),
            FitValue::Enum(v) => Some(*v),
            _ => None,
        }
    }

    /// Convenience: extract as u16 (for field numbers, indices, etc.)
    pub fn as_u16(&self) -> Option<u16> {
        match self {
            FitValue::Uint16(v) | FitValue::Uint16z(v) => Some(*v),
            FitValue::Uint8(v) => Some(*v as u16),
            FitValue::Enum(v) => Some(*v as u16),
            _ => None,
        }
    }

    /// Convenience: extract as u32
    pub fn as_u32(&self) -> Option<u32> {
        match self {
            FitValue::Uint32(v) | FitValue::Uint32z(v) => Some(*v),
            FitValue::Uint16(v) | FitValue::Uint16z(v) => Some(*v as u32),
            FitValue::Uint8(v) => Some(*v as u32),
            _ => None,
        }
    }

    /// Convenience: extract as i32
    pub fn as_i32(&self) -> Option<i32> {
        match self {
            FitValue::Sint32(v) => Some(*v),
            FitValue::Sint16(v) => Some(*v as i32),
            FitValue::Sint8(v) => Some(*v as i32),
            FitValue::Uint32(v) => Some(*v as i32),
            FitValue::Uint16(v) => Some(*v as i32),
            FitValue::Uint8(v) => Some(*v as i32),
            _ => None,
        }
    }

    /// Convenience: extract as u64
    pub fn as_u64(&self) -> Option<u64> {
        match self {
            FitValue::Uint64(v) | FitValue::Uint64z(v) => Some(*v),
            FitValue::Uint32(v) | FitValue::Uint32z(v) => Some(*v as u64),
            FitValue::Uint16(v) | FitValue::Uint16z(v) => Some(*v as u64),
            FitValue::Uint8(v) => Some(*v as u64),
            _ => None,
        }
    }

    /// Convenience: extract as f64
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            FitValue::Float64(v) => Some(*v),
            FitValue::Float32(v) => Some(*v as f64),
            _ => None,
        }
    }

    /// Convenience: extract as string reference
    pub fn as_str(&self) -> Option<&str> {
        match self {
            FitValue::String(s) => Some(s),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base_type_from_byte() {
        assert_eq!(FitBaseType::from_byte(0), Some(FitBaseType::Enum));
        assert_eq!(FitBaseType::from_byte(134), Some(FitBaseType::Uint32));
        assert_eq!(FitBaseType::from_byte(7), Some(FitBaseType::String));
        assert_eq!(FitBaseType::from_byte(99), None);
    }

    #[test]
    fn test_base_type_size() {
        assert_eq!(FitBaseType::Uint8.size(), 1);
        assert_eq!(FitBaseType::Uint16.size(), 2);
        assert_eq!(FitBaseType::Uint32.size(), 4);
        assert_eq!(FitBaseType::Float64.size(), 8);
        assert_eq!(FitBaseType::String.size(), 0);
    }

    #[test]
    fn test_value_roundtrip() {
        let v = FitValue::Sint32(-11930464);
        let bytes = v.to_le_bytes();
        let parsed = FitValue::from_le_bytes(FitBaseType::Sint32, &bytes).unwrap();
        assert_eq!(parsed.as_i32(), Some(-11930464));

        let v = FitValue::Float64(52.524844);
        let bytes = v.to_le_bytes();
        let parsed = FitValue::from_le_bytes(FitBaseType::Float64, &bytes).unwrap();
        assert!((parsed.as_f64().unwrap() - 52.524844).abs() < 0.000001);
    }

    #[test]
    fn test_string_value() {
        let v = FitValue::String("Berlin HBF".to_string());
        let bytes = v.to_le_bytes();
        assert_eq!(bytes.last(), Some(&0)); // null terminated
        let parsed = FitValue::from_le_bytes(FitBaseType::String, &bytes).unwrap();
        assert_eq!(parsed.as_str(), Some("Berlin HBF"));
    }
}
