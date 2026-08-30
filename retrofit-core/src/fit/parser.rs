/// FIT file parser.
///
/// Ported from Java FitFileParser.java. Streaming callback-based parser.

use super::crc;
use super::header::FileHeader;
use super::message::{DataMessage, DefinitionMessage, MessageHeader};
use std::collections::HashMap;

/// Callback trait for FIT file parsing.
pub trait FitParserCallback {
    /// Called for each parsed data message.
    fn on_message(&mut self, global_msg_num: u16, message: &DataMessage);
}

/// Parse a FIT file from bytes, calling the callback for each data message.
pub fn parse_fit(data: &[u8], callback: &mut dyn FitParserCallback) -> Result<FileHeader, String> {
    // Parse header
    let header = FileHeader::parse(data)?;

    // Validate header CRC (unless absent — 12-byte header or zeroed CRC)
    if header.header_size >= 14 && !(data[12] == 0 && data[13] == 0) {
        if !crc::validate_header_crc(data) {
            return Err("Invalid header CRC".to_string());
        }
    }

    // Validate file CRC
    if !crc::validate_file_crc(data) {
        return Err("Invalid file CRC".to_string());
    }

    // Parse messages
    let mut definitions: HashMap<u8, DefinitionMessage> = HashMap::new();
    let mut pos = header.header_size as usize;
    let end = data.len() - 2; // exclude file CRC

    while pos < end {
        let header_byte = data[pos];
        let mh = MessageHeader::new(header_byte);

        if mh.is_definition() {
            let (def, consumed) = DefinitionMessage::parse(&data[pos..])?;
            definitions.insert(mh.local_type(), def);
            pos += consumed;
        } else {
            let def = definitions.get(&mh.local_type())
                .ok_or_else(|| format!("Data message without definition: local type {}", mh.local_type()))?;
            let (msg, consumed) = DataMessage::parse(&data[pos..], def)?;
            callback.on_message(def.global_message_number, &msg);
            pos += consumed;
        }
    }

    Ok(header)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// Simple callback that collects all messages.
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
    fn test_parse_lctns_fit() {
        let path = "/home/gobuki/garmin-sync/LCTNS.FIT";
        let data = match std::fs::read(path) {
            Ok(d) => d,
            Err(_) => {
                eprintln!("Skipping test: {} not found", path);
                return;
            }
        };

        let mut cb = CollectCallback::new();
        let header = parse_fit(&data, &mut cb).expect("Failed to parse LCTNS.FIT");

        assert_eq!(header.data_type, ".FIT");
        assert!(header.data_size > 0);
        assert!(!cb.messages.is_empty(), "Should have parsed messages");

        // Count message types
        let mut type_counts: HashMap<u16, usize> = HashMap::new();
        for (msg_num, _) in &cb.messages {
            *type_counts.entry(*msg_num).or_insert(0) += 1;
        }

        // Should have file_id (0), file_creator (49), and location (29) messages
        assert!(type_counts.contains_key(&0), "Should have file_id messages");
        assert!(type_counts.contains_key(&29), "Should have location messages");

        let location_count = type_counts.get(&29).unwrap();
        assert!(*location_count > 0, "Should have at least one location");
        println!("Parsed {} locations from LCTNS.FIT", location_count);
    }

    #[test]
    fn test_parse_known_good_course() {
        let test_dir = "/home/gobuki/RetroFIT/retrofit-sdk/src/test/resources/known-good";
        let entries = match std::fs::read_dir(test_dir) {
            Ok(e) => e,
            Err(_) => {
                eprintln!("Skipping test: {} not found", test_dir);
                return;
            }
        };

        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().map(|e| e == "FIT").unwrap_or(false) {
                let data = std::fs::read(&path).expect("Failed to read file");
                let mut cb = CollectCallback::new();
                match parse_fit(&data, &mut cb) {
                    Ok(header) => {
                        println!("  {:?}: {} messages, data_size={}", path.file_name().unwrap(), cb.messages.len(), header.data_size);
                    }
                    Err(e) => {
                        println!("  {:?}: parse error: {}", path.file_name().unwrap(), e);
                    }
                }
            }
        }
    }

    #[test]
    fn test_dump_device_fit() {
        let path = "/tmp/device.fit";
        let data = match std::fs::read(path) {
            Ok(d) => d,
            Err(_) => {
                eprintln!("Skipping test: {} not found", path);
                return;
            }
        };

        let mut cb = CollectCallback::new();
        let _header = parse_fit(&data, &mut cb).expect("Failed to parse DEVICE.FIT");

        println!("=== DEVICE.FIT: {} messages ===", cb.messages.len());
        for (i, (msg_num, msg)) in cb.messages.iter().enumerate() {
            println!("Message {}: global_msg_num={} fields:", i, msg_num);
            for (field_num, value) in &msg.fields {
                println!("  field {} = {:?}", field_num, value);
            }
        }
    }

    #[test]
    fn test_dump_settings_fit() {
        let path = "/tmp/settings.fit";
        let data = match std::fs::read(path) {
            Ok(d) => d,
            Err(_) => {
                eprintln!("Skipping test: {} not found", path);
                return;
            }
        };

        let mut cb = CollectCallback::new();
        let header = parse_fit(&data, &mut cb).expect("Failed to parse SETTINGS.FIT");

        println!("=== SETTINGS.FIT: {} messages ===", cb.messages.len());
        for (i, (msg_num, msg)) in cb.messages.iter().enumerate() {
            println!("Message {}: global_msg_num={} fields:", i, msg_num);
            for (field_num, value) in &msg.fields {
                println!("  field {} = {:?}", field_num, value);
            }
        }
    }

    #[test]
    fn test_invalid_crc() {
        let mut data = vec![0u8; 22];
        data[0] = 14;
        data[8] = b'.';
        data[9] = b'F';
        data[10] = b'I';
        data[11] = b'T';
        // Intentionally don't set valid CRC

        let mut cb = CollectCallback::new();
        let result = parse_fit(&data, &mut cb);
        assert!(result.is_err(), "Should fail with invalid CRC");
    }
}
