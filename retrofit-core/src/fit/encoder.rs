/// FIT file encoder/assembler.
///
/// Ported from Java FitFileAssembler.java. Builds a valid FIT file
/// from a list of messages with auto-assigned local message numbers.

use super::crc;
use super::header::FileHeader;
use super::message::{Architecture, DataMessage, DefinitionMessage, FieldDefinition, MessageHeader};
use super::types::FitValue;
use std::collections::HashMap;

/// A message to be encoded, consisting of a definition and data.
#[derive(Debug, Clone)]
pub struct EncodedMessage {
    pub definition: DefinitionMessage,
    pub data: DataMessage,
}

impl EncodedMessage {
    /// Create a new encoded message from a global message number and field values.
    ///
    /// Field definitions are inferred from the values.
    pub fn new(global_msg_num: u16, fields: Vec<(u8, FitValue)>) -> EncodedMessage {
        let field_defs: Vec<FieldDefinition> = fields
            .iter()
            .map(|(field_num, value)| {
                let base_type = value.base_type();
                let size = match base_type {
                    super::types::FitBaseType::String => {
                        // String size = bytes + null terminator
                        match value {
                            FitValue::String(s) => (s.len() + 1) as u8,
                            _ => 1,
                        }
                    }
                    _ => base_type.size() as u8,
                };
                FieldDefinition {
                    field_number: *field_num,
                    size,
                    base_type,
                }
            })
            .collect();

        let definition = DefinitionMessage {
            header: MessageHeader::new(0x40), // will be updated during assembly
            architecture: Architecture::LittleEndian,
            global_message_number: global_msg_num,
            field_definitions: field_defs,
        };

        let data = DataMessage {
            header: MessageHeader::new(0x00), // will be updated during assembly
            global_message_number: global_msg_num,
            fields,
        };

        EncodedMessage { definition, data }
    }
}

/// FIT file encoder.
pub struct FitEncoder {
    protocol_version: u8,
    profile_version: u16,
    messages: Vec<EncodedMessage>,
}

impl FitEncoder {
    pub fn new() -> FitEncoder {
        FitEncoder {
            protocol_version: 16,
            profile_version: 2025,
            messages: Vec::new(),
        }
    }

    pub fn with_protocol_version(mut self, version: u8) -> Self {
        self.protocol_version = version;
        self
    }

    pub fn with_profile_version(mut self, version: u16) -> Self {
        self.profile_version = version;
        self
    }

    /// Add a pre-built encoded message.
    pub fn add_message(&mut self, msg: EncodedMessage) {
        self.messages.push(msg);
    }

    /// Assemble all messages into a valid FIT file.
    pub fn assemble(&mut self) -> Result<Vec<u8>, String> {
        if self.messages.is_empty() {
            return Err("No messages to assemble".to_string());
        }

        // Assign unique local message numbers (0-15) to each global message type
        let mut global_to_local: HashMap<u16, u8> = HashMap::new();
        let mut next_local: u8 = 0;
        for msg in &mut self.messages {
            let global = msg.data.global_message_number;
            let local = *global_to_local.entry(global).or_insert_with(|| {
                let l = next_local;
                next_local += 1;
                l
            });
            msg.definition.header = MessageHeader::new(0x40 + local);
            msg.data.header = MessageHeader::new(local);
        }

        // Compute maximum field sizes per global message type for string fields
        let mut max_sizes: HashMap<(u16, u8), u8> = HashMap::new();
        for msg in &self.messages {
            let global = msg.data.global_message_number;
            for (field_num, value) in &msg.data.fields {
                if let FitValue::String(s) = value {
                    let key = (global, *field_num);
                    let len = (s.len() + 1) as u8; // +1 for null terminator
                    let entry = max_sizes.entry(key).or_insert(0);
                    if len > *entry {
                        *entry = len;
                    }
                }
            }
        }

        // Update all definitions to use maximum string sizes
        for msg in &mut self.messages {
            let global = msg.data.global_message_number;
            for fd in &mut msg.definition.field_definitions {
                if fd.base_type == super::types::FitBaseType::String {
                    let key = (global, fd.field_number);
                    if let Some(&max_size) = max_sizes.get(&key) {
                        if max_size > fd.size {
                            fd.size = max_size;
                        }
                    }
                }
            }
        }

        // Compute file size
        let mut size: u64 = 14 + 2; // header + file CRC
        let mut written_defs: HashMap<u16, bool> = HashMap::new();
        for msg in &self.messages {
            let global = msg.data.global_message_number;
            if !written_defs.contains_key(&global) {
                size += msg.definition.to_bytes().len() as u64;
                written_defs.insert(global, true);
            }
            size += msg.data.to_bytes(&msg.definition).len() as u64;
        }

        // Allocate file
        let total_size = size as usize;
        let mut fit = vec![0u8; total_size];

        // Write header
        let header = FileHeader::from_total_size(
            14,
            self.protocol_version,
            self.profile_version,
            total_size as u64,
        );
        let header_bytes = header.to_bytes();
        fit[..14].copy_from_slice(&header_bytes);

        // Write messages
        let mut pos = 14;
        let mut written_defs: HashMap<u16, bool> = HashMap::new();
        for msg in &self.messages {
            let global = msg.data.global_message_number;
            if !written_defs.contains_key(&global) {
                let def_bytes = msg.definition.to_bytes();
                fit[pos..pos + def_bytes.len()].copy_from_slice(&def_bytes);
                pos += def_bytes.len();
                written_defs.insert(global, true);
            }
            let data_bytes = msg.data.to_bytes(&msg.definition);
            fit[pos..pos + data_bytes.len()].copy_from_slice(&data_bytes);
            pos += data_bytes.len();
        }

        // Compute and insert CRCs
        crc::compute_and_insert_crcs(&mut fit);

        Ok(fit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::parser::{parse_fit, FitParserCallback};
    use super::super::types::FitBaseType;

    struct CollectCallback {
        messages: Vec<(u16, DataMessage)>,
    }

    impl CollectCallback {
        fn new() -> CollectCallback {
            CollectCallback { messages: Vec::new() }
        }
    }

    impl FitParserCallback for CollectCallback {
        fn on_message(&mut self, global_msg_num: u16, message: &DataMessage) {
            self.messages.push((global_msg_num, message.clone()));
        }
    }

    #[test]
    fn test_encode_and_parse_minimal() {
        // Encode a minimal FIT file with file_id + one location
        let mut encoder = FitEncoder::new();

        // FileId message (global msg 0)
        encoder.add_message(EncodedMessage::new(0, vec![
            (0, FitValue::Enum(8)),      // type = locations
            (1, FitValue::Uint16(1)),     // manufacturer = garmin
            (2, FitValue::Uint16(2050)),  // product = fenix 5s
            (3, FitValue::Uint32(0)),     // serial_number
            (4, FitValue::Uint32(1000000)), // time_created
            (5, FitValue::Uint16(0xFFFF)), // number
        ]));

        // FileCreator message (global msg 49)
        encoder.add_message(EncodedMessage::new(49, vec![
            (0, FitValue::Uint16(240)),  // software_version
            (1, FitValue::Uint8(255)),   // hardware_version
        ]));

        // Location message (global msg 29)
        encoder.add_message(EncodedMessage::new(29, vec![
            (0, FitValue::String("Berlin HBF".to_string())), // name
            (1, FitValue::Sint32(1170417792)),  // position_lat (semicircles)
            (2, FitValue::Sint32(238498816)),   // position_long (semicircles)
            (254, FitValue::Uint16(0)),          // message_index
        ]));

        let fit_bytes = encoder.assemble().expect("Failed to assemble");

        // Verify FIT magic
        assert_eq!(&fit_bytes[8..12], b".FIT");

        // Parse it back
        let mut cb = CollectCallback::new();
        let header = parse_fit(&fit_bytes, &mut cb).expect("Failed to parse");

        assert_eq!(header.data_type, ".FIT");

        // Should have 3 messages: file_id, file_creator, location
        assert_eq!(cb.messages.len(), 3);
        assert_eq!(cb.messages[0].0, 0);  // file_id
        assert_eq!(cb.messages[1].0, 49); // file_creator
        assert_eq!(cb.messages[2].0, 29); // location

        // Verify location fields
        let loc = &cb.messages[2].1;
        let name = loc.get(0).unwrap();
        assert_eq!(name.as_str(), Some("Berlin HBF"));

        let lat = loc.get(1).unwrap();
        assert_eq!(lat.as_i32(), Some(1170417792));
    }

    #[test]
    fn test_encode_multiple_locations() {
        let mut encoder = FitEncoder::new();

        // FileId
        encoder.add_message(EncodedMessage::new(0, vec![
            (0, FitValue::Enum(8)),
            (1, FitValue::Uint16(1)),
            (2, FitValue::Uint16(2050)),
            (3, FitValue::Uint32(0)),
            (4, FitValue::Uint32(1000000)),
            (5, FitValue::Uint16(0xFFFF)),
        ]));

        // 3 locations
        for (i, (name, lat, lon)) in [
            ("Berlin HBF", 1170417792i32, 238498816i32),
            ("Brandenb. Tor", 1170234624, 238643200),
            ("Alexanderplatz", 1170348032, 239222784),
        ].iter().enumerate() {
            encoder.add_message(EncodedMessage::new(29, vec![
                (0, FitValue::String(name.to_string())),
                (1, FitValue::Sint32(*lat)),
                (2, FitValue::Sint32(*lon)),
                (254, FitValue::Uint16(i as u16)),
            ]));
        }

        let fit_bytes = encoder.assemble().expect("Failed to assemble");

        let mut cb = CollectCallback::new();
        parse_fit(&fit_bytes, &mut cb).expect("Failed to parse");

        // file_id + 3 locations = 4 messages
        assert_eq!(cb.messages.len(), 4);

        // Verify each location
        for i in 0..3 {
            let (msg_num, loc) = &cb.messages[i + 1];
            assert_eq!(*msg_num, 29); // global msg num
            let name = loc.get(0).unwrap();
            assert!(!name.as_str().unwrap().is_empty());
        }
    }

    #[test]
    fn test_encode_course() {
        let mut encoder = FitEncoder::new();

        // FileId
        encoder.add_message(EncodedMessage::new(0, vec![
            (0, FitValue::Enum(6)),      // type = course
            (1, FitValue::Uint16(1)),
            (2, FitValue::Uint16(2050)),
            (3, FitValue::Uint32(0)),
            (4, FitValue::Uint32(1000000)),
            (5, FitValue::Uint16(0xFFFF)),
        ]));

        // Course
        encoder.add_message(EncodedMessage::new(31, vec![
            (5, FitValue::String("running".to_string())), // name
        ]));

        // CoursePoint
        encoder.add_message(EncodedMessage::new(32, vec![
            (254, FitValue::Uint16(0)),          // message_index
            (1, FitValue::Uint32(1000000)),      // timestamp
            (2, FitValue::Sint32(1170417792)),   // position_lat
            (3, FitValue::Sint32(238498816)),    // position_long
            (4, FitValue::Uint32(0)),            // distance
            (5, FitValue::Enum(0)),              // type = generic
            (6, FitValue::String("Start".to_string())), // name
        ]));

        let fit_bytes = encoder.assemble().expect("Failed to assemble");

        let mut cb = CollectCallback::new();
        parse_fit(&fit_bytes, &mut cb).expect("Failed to parse");

        assert_eq!(cb.messages.len(), 3);
        assert_eq!(cb.messages[0].0, 0);  // file_id
        assert_eq!(cb.messages[1].0, 31); // course
        assert_eq!(cb.messages[2].0, 32); // course_point
    }

    #[test]
    fn test_empty_encoder_fails() {
        let mut encoder = FitEncoder::new();
        let result = encoder.assemble();
        assert!(result.is_err());
    }
}
