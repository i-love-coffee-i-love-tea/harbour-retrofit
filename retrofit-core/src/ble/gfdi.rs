/// Garmin GFDI (Garmin Fit Data Interface) protocol.
///
/// Messages are COBS-encoded with a CRC-16 checksum.
/// Request format: length(u16 LE) + type(u16 LE) + payload + crc(u16 LE)
/// Response format: length(u16 LE) + type(u16 LE) + original_type(u16 LE) + status + payload + crc(u16 LE)
///
/// When the sequence flag (req[3] & 0x80) is set, the message type is
/// encoded in a single byte (req[2]) as 5000+req[2], and req[3] carries
/// the sequence number in its lower 5 bits.

use super::cobs;
use super::crc16;

/// GFDI message types we need.
pub const MSG_RESPONSE: u16 = 5000;
pub const MSG_DIR_FILTER: u16 = 5007;
pub const MSG_SET_FILE_FLAGS: u16 = 5008;

/// Response status codes.
pub const STATUS_ACK: u8 = 0x00;
pub const STATUS_NAK: u8 = 0x01;
pub const STATUS_UNKNOWN: u8 = 0x02;
pub const STATUS_COBS_ERROR: u8 = 0x03;
pub const STATUS_CRC_ERROR: u8 = 0x04;
pub const STATUS_LENGTH_ERROR: u8 = 0x05;

/// File flags for Set File Flags (5008).
pub const FLAG_ARCHIVE: u8 = 0x10;
pub const FLAG_ERASE: u8 = 0x20;
pub const FLAG_WRITE: u8 = 0x40;
pub const FLAG_READ: u8 = 0x80;

/// A decoded GFDI message.
#[derive(Debug, Clone, PartialEq)]
pub struct GfdiMessage {
    pub msg_type: u16,
    pub sequence: Option<u8>,
    pub payload: Vec<u8>,
}

/// Encode a GFDI request message (before COBS encoding).
/// Returns the raw message bytes (length + type + payload, without CRC).
fn build_request_raw(msg_type: u16, sequence: Option<u8>, payload: &[u8]) -> Vec<u8> {
    let use_single_byte = sequence.is_some() && msg_type >= 5000 && msg_type <= 5255;

    let body_len = if use_single_byte {
        4 + payload.len() // type(1) + flags(1) + seq_in_flags(1) + ... but actually:
        // length(2) + type_byte(1) + flags_with_seq(1) + payload
    } else {
        4 + payload.len() // length(2) + type(2) + payload
    };

    let mut msg = Vec::with_capacity(body_len + 2); // +2 for CRC
    msg.extend_from_slice(&(body_len as u16).to_le_bytes());

    if use_single_byte {
        let type_byte = (msg_type - 5000) as u8;
        let flags = 0x80 | (sequence.unwrap() & 0x1F);
        msg.push(type_byte);
        msg.push(flags);
    } else {
        msg.extend_from_slice(&msg_type.to_le_bytes());
    }

    msg.extend_from_slice(payload);
    msg
}

/// Build a complete GFDI request: raw message + CRC, then COBS encode.
pub fn encode_request(msg_type: u16, sequence: Option<u8>, payload: &[u8]) -> Vec<u8> {
    let mut raw = build_request_raw(msg_type, sequence, payload);
    crc16::append(&mut raw);
    cobs::encode(&raw).unwrap_or_default()
}

/// Decode a COBS-encoded GFDI response.
pub fn decode_response(data: &[u8]) -> Option<GfdiMessage> {
    let decoded = cobs::decode(data)?;
    if decoded.len() < 6 {
        return None;
    }

    // Validate CRC
    if !crc16::validate(&decoded) {
        return None;
    }

    let body = &decoded[..decoded.len() - 2]; // strip CRC
    let _length = u16::from_le_bytes([body[0], body[1]]);

    // Check if single-byte type encoding was used
    if body.len() >= 4 && body[3] & 0x80 != 0 {
        // Single-byte type: type = 5000 + body[2], sequence in body[3] & 0x1F
        let msg_type = 5000 + body[2] as u16;
        let sequence = body[3] & 0x1F;
        let payload = body[4..].to_vec();
        Some(GfdiMessage {
            msg_type,
            sequence: Some(sequence),
            payload,
        })
    } else {
        // Two-byte type
        let msg_type = u16::from_le_bytes([body[2], body[3]]);
        let payload = body[4..].to_vec();
        Some(GfdiMessage {
            msg_type,
            sequence: None,
            payload,
        })
    }
}

/// Build a Set File Flags (5008) request.
pub fn build_set_file_flags(sequence: u8, file_index: u16, flags: u8) -> Vec<u8> {
    let mut payload = Vec::with_capacity(3);
    payload.extend_from_slice(&file_index.to_le_bytes());
    payload.push(flags);
    encode_request(MSG_SET_FILE_FLAGS, Some(sequence), &payload)
}

/// Parse a response to a Set File Flags request.
/// Returns (status, new_file_index) if successful.
pub fn parse_set_file_flags_response(msg: &GfdiMessage) -> Option<(u8, u16)> {
    if msg.msg_type != MSG_RESPONSE {
        return None;
    }
    // payload: original_type(2) + status(1) + data...
    if msg.payload.len() < 3 {
        return None;
    }
    let status = msg.payload[2];
    let file_index = if msg.payload.len() >= 5 {
        u16::from_le_bytes([msg.payload[3], msg.payload[4]])
    } else {
        0
    };
    Some((status, file_index))
}

/// Sequence number tracker for GFDI requests.
pub struct SequenceCounter {
    next: u8,
}

impl SequenceCounter {
    pub fn new() -> Self {
        Self { next: 0 }
    }

    pub fn next(&mut self) -> u8 {
        let seq = self.next;
        self.next = (self.next + 1) & 0x1F;
        seq
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_decode_roundtrip() {
        let payload = vec![0x01, 0x02, 0x03];
        let encoded = encode_request(5008, Some(5), &payload);
        // Encoded should not contain zeros
        assert!(!encoded.contains(&0x00));
        // Should be decodable
        let decoded = decode_response(&encoded).unwrap();
        assert_eq!(decoded.msg_type, 5008);
    }

    #[test]
    fn build_set_file_flags_format() {
        let msg = build_set_file_flags(3, 0x0128, FLAG_ARCHIVE);
        // Should be COBS-encoded, non-empty
        assert!(!msg.is_empty());
        assert!(!msg.contains(&0x00));
    }

    #[test]
    fn sequence_counter_wraps() {
        let mut counter = SequenceCounter::new();
        for i in 0..32 {
            assert_eq!(counter.next(), (i % 32) as u8);
        }
    }

    #[test]
    fn decode_response_too_short() {
        assert_eq!(decode_response(&[0x01, 0x02]), None);
    }

    #[test]
    fn encode_request_no_single_byte_when_no_sequence() {
        let encoded = encode_request(5008, None, &[]);
        let decoded = decode_response(&encoded).unwrap();
        assert_eq!(decoded.msg_type, 5008);
        assert_eq!(decoded.sequence, None);
    }
}
