/// FIT message structures: MessageHeader, FieldDefinition, DefinitionMessage, DataMessage.
///
/// Ported from Java MessageHeader.java, DefinitionMessage.java, FitMessage.java.

use super::types::{FitBaseType, FitValue};

/// FIT message header (1 byte).
#[derive(Debug, Clone)]
pub struct MessageHeader {
    pub raw: u8,
}

impl MessageHeader {
    pub fn new(raw: u8) -> MessageHeader {
        MessageHeader { raw }
    }

    /// True if this is a definition message (bit 6 set).
    pub fn is_definition(&self) -> bool {
        self.raw & 0x40 != 0
    }

    /// True if this is a compressed timestamp header (bit 7 set).
    pub fn is_compressed(&self) -> bool {
        self.raw & 0x80 != 0
    }

    /// True if this message has developer data (bit 5 set).
    pub fn has_developer_data(&self) -> bool {
        self.raw & 0x20 != 0
    }

    /// Local message type (bits 0-3).
    pub fn local_type(&self) -> u8 {
        self.raw & 0x0F
    }
}

/// A field definition within a definition message.
#[derive(Debug, Clone)]
pub struct FieldDefinition {
    pub field_number: u8,
    pub size: u8,
    pub base_type: FitBaseType,
}

impl FieldDefinition {
    /// Parse a 3-byte field definition from a byte slice.
    pub fn parse(data: &[u8]) -> Option<FieldDefinition> {
        if data.len() < 3 {
            return None;
        }
        let base_type = FitBaseType::from_byte(data[2])?;
        Some(FieldDefinition {
            field_number: data[0],
            size: data[1],
            base_type,
        })
    }

    /// Serialize to 3 bytes.
    pub fn to_bytes(&self) -> [u8; 3] {
        [self.field_number, self.size, self.base_type as u8]
    }
}

/// Architecture (endianness) of a definition message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Architecture {
    LittleEndian = 0,
    BigEndian = 1,
}

/// A FIT definition message describing the structure of subsequent data messages.
#[derive(Debug, Clone)]
pub struct DefinitionMessage {
    pub header: MessageHeader,
    pub architecture: Architecture,
    pub global_message_number: u16,
    pub field_definitions: Vec<FieldDefinition>,
}

impl DefinitionMessage {
    /// Parse a definition message from a byte slice (starting at the header byte).
    pub fn parse(data: &[u8]) -> Result<(DefinitionMessage, usize), String> {
        if data.len() < 6 {
            return Err("Not enough bytes for definition message".to_string());
        }

        let header = MessageHeader::new(data[0]);
        // byte 1: reserved
        let arch = if data[2] == 0 {
            Architecture::LittleEndian
        } else {
            Architecture::BigEndian
        };
        let global_msg_num = u16::from_le_bytes([data[3], data[4]]);
        let field_count = data[5] as usize;

        let mut fields = Vec::with_capacity(field_count);
        let mut pos = 6;
        for _ in 0..field_count {
            if pos + 3 > data.len() {
                return Err("Truncated field definition".to_string());
            }
            let fd = FieldDefinition::parse(&data[pos..])
                .ok_or("Invalid field definition")?;
            fields.push(fd);
            pos += 3;
        }

        Ok((
            DefinitionMessage {
                header,
                architecture: arch,
                global_message_number: global_msg_num,
                field_definitions: fields,
            },
            pos,
        ))
    }

    /// Serialize this definition message to bytes.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(6 + self.field_definitions.len() * 3);
        bytes.push(self.header.raw);
        bytes.push(0); // reserved
        bytes.push(self.architecture as u8);
        bytes.extend_from_slice(&self.global_message_number.to_le_bytes());
        bytes.push(self.field_definitions.len() as u8);
        for fd in &self.field_definitions {
            bytes.extend_from_slice(&fd.to_bytes());
        }
        bytes
    }

    /// Total size of data messages using this definition (1 header byte + field sizes).
    pub fn data_message_size(&self) -> usize {
        1 + self.field_definitions.iter().map(|f| f.size as usize).sum::<usize>()
    }
}

/// A FIT data message containing field values.
#[derive(Debug, Clone)]
pub struct DataMessage {
    pub header: MessageHeader,
    pub global_message_number: u16,
    pub fields: Vec<(u8, FitValue)>,
}

impl DataMessage {
    /// Parse a data message given its definition.
    pub fn parse(data: &[u8], def: &DefinitionMessage) -> Result<(DataMessage, usize), String> {
        if data.is_empty() {
            return Err("Empty data message".to_string());
        }

        let header = MessageHeader::new(data[0]);
        let mut pos = 1;
        let mut fields = Vec::new();

        for fd in &def.field_definitions {
            let end = pos + fd.size as usize;
            if end > data.len() {
                return Err("Truncated data message".to_string());
            }
            if let Some(value) = FitValue::from_le_bytes(fd.base_type, &data[pos..end]) {
                fields.push((fd.field_number, value));
            }
            pos = end;
        }

        Ok((
            DataMessage {
                header,
                global_message_number: def.global_message_number,
                fields,
            },
            pos,
        ))
    }

    /// Get a field value by field number.
    pub fn get(&self, field_num: u8) -> Option<&FitValue> {
        self.fields.iter().find(|(n, _)| *n == field_num).map(|(_, v)| v)
    }

    /// Serialize this data message to bytes given its definition.
    pub fn to_bytes(&self, def: &DefinitionMessage) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(def.data_message_size());
        bytes.push(self.header.raw);

        for fd in &def.field_definitions {
            let value = self.get(fd.field_number);
            match value {
                Some(v) => {
                    let mut val_bytes = v.to_le_bytes();
                    // Pad or truncate to match field definition size
                    if val_bytes.len() < fd.size as usize {
                        val_bytes.resize(fd.size as usize, 0);
                    } else if val_bytes.len() > fd.size as usize {
                        val_bytes.truncate(fd.size as usize);
                    }
                    bytes.extend_from_slice(&val_bytes);
                }
                None => {
                    // Use invalid value for this type
                    let invalid = fd.base_type.invalid_bytes();
                    if invalid.len() == fd.size as usize {
                        bytes.extend_from_slice(invalid);
                    } else {
                        // Pad with 0xFF for multi-byte types
                        for _ in 0..fd.size {
                            bytes.push(0xFF);
                        }
                    }
                }
            }
        }

        bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_message_header() {
        let h = MessageHeader::new(0x40); // definition message, local type 0
        assert!(h.is_definition());
        assert!(!h.is_compressed());
        assert_eq!(h.local_type(), 0);

        let h = MessageHeader::new(0x00); // data message, local type 0
        assert!(!h.is_definition());
        assert_eq!(h.local_type(), 0);

        let h = MessageHeader::new(0x03); // data message, local type 3
        assert!(!h.is_definition());
        assert_eq!(h.local_type(), 3);
    }

    #[test]
    fn test_field_definition_roundtrip() {
        let fd = FieldDefinition {
            field_number: 1,
            size: 4,
            base_type: FitBaseType::Sint32,
        };
        let bytes = fd.to_bytes();
        let parsed = FieldDefinition::parse(&bytes).unwrap();
        assert_eq!(parsed.field_number, 1);
        assert_eq!(parsed.size, 4);
        assert_eq!(parsed.base_type, FitBaseType::Sint32);
    }

    #[test]
    fn test_definition_message_roundtrip() {
        let def = DefinitionMessage {
            header: MessageHeader::new(0x40),
            architecture: Architecture::LittleEndian,
            global_message_number: 29,
            field_definitions: vec![
                FieldDefinition { field_number: 0, size: 16, base_type: FitBaseType::String },
                FieldDefinition { field_number: 1, size: 4, base_type: FitBaseType::Sint32 },
                FieldDefinition { field_number: 2, size: 4, base_type: FitBaseType::Sint32 },
            ],
        };

        let bytes = def.to_bytes();
        let (parsed, _) = DefinitionMessage::parse(&bytes).unwrap();
        assert_eq!(parsed.global_message_number, 29);
        assert_eq!(parsed.field_definitions.len(), 3);
        assert_eq!(parsed.field_definitions[0].base_type, FitBaseType::String);
    }
}
