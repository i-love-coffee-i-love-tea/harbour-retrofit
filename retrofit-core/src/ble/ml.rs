/// Garmin Multi-Link (ML) protocol.
///
/// Multiplexes multiple services over BLE characteristic pairs.
/// Each service is registered to a single-byte handle. Messages are
/// prefixed with the handle byte and chunked to fit the 20-byte MTU.

/// Garmin BLE GATT service UUID.
pub const GARMIN_SERVICE_UUID: &str = "6a4e2800-667b-11e3-949a-0800200c9a66";

/// Characteristic UUIDs for the three read/write pairs.
/// Pair 0: write 2820, read/notify 2810
/// Pair 1: write 2821, read/notify 2811
/// Pair 2: write 2822, read/notify 2812
pub const CHAR_WRITE: [&str; 3] = [
    "6a4e2820-667b-11e3-949a-0800200c9a66",
    "6a4e2821-667b-11e3-949a-0800200c9a66",
    "6a4e2822-667b-11e3-949a-0800200c9a66",
];

pub const CHAR_READ: [&str; 3] = [
    "6a4e2810-667b-11e3-949a-0800200c9a66",
    "6a4e2811-667b-11e3-949a-0800200c9a66",
    "6a4e2812-667b-11e3-949a-0800200c9a66",
];

/// Maximum BLE payload per packet.
pub const MTU: usize = 20;

/// ML service IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum Service {
    Gfdi = 1,
    Nfc = 2,
    HealthSdk = 3,
    Registration = 4,
    Connext = 5,
    RealTimeHr = 6,
    RealTimeSteps = 7,
    RealTimeCalories = 8,
    RealTimeFloors = 9,
    RealTimeIntensity = 10,
    RealTimeDummy = 11,
    RealTimeHrv = 12,
    RealTimeStress = 13,
    AuthStatus = 14,
    Echo = 15,
    RealTimeAccelerometer = 16,
    RealTimeSpam = 17,
    RealTimeBmxRaw = 18,
    RealTimeSpo2 = 19,
    RealTimeBodyBattery = 20,
    RealTimeRespiration = 21,
    KeepAlive = 22,
    RealTimeActiveTime = 26,
}

impl Service {
    pub fn from_u16(val: u16) -> Option<Self> {
        match val {
            1 => Some(Self::Gfdi),
            2 => Some(Self::Nfc),
            3 => Some(Self::HealthSdk),
            4 => Some(Self::Registration),
            5 => Some(Self::Connext),
            6 => Some(Self::RealTimeHr),
            7 => Some(Self::RealTimeSteps),
            8 => Some(Self::RealTimeCalories),
            9 => Some(Self::RealTimeFloors),
            10 => Some(Self::RealTimeIntensity),
            11 => Some(Self::RealTimeDummy),
            12 => Some(Self::RealTimeHrv),
            13 => Some(Self::RealTimeStress),
            14 => Some(Self::AuthStatus),
            15 => Some(Self::Echo),
            16 => Some(Self::RealTimeAccelerometer),
            17 => Some(Self::RealTimeSpam),
            18 => Some(Self::RealTimeBmxRaw),
            19 => Some(Self::RealTimeSpo2),
            20 => Some(Self::RealTimeBodyBattery),
            21 => Some(Self::RealTimeRespiration),
            22 => Some(Self::KeepAlive),
            26 => Some(Self::RealTimeActiveTime),
            _ => None,
        }
    }
}

/// ML handle management message types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum HandleMsgType {
    RegisterRequest = 0x00,
    RegisterResponse = 0x01,
    CloseRequest = 0x02,
    CloseResponse = 0x03,
    UnknownHandle = 0x04,
    CloseAllRequest = 0x05,
    CloseAllResponse = 0x06,
    UnknownRequest = 0x07,
    UnknownResponse = 0x08,
    ProtocolError = 0xFF,
}

/// Registration request: `00 00 <client_uuid:8> <service:2> <reliable:1>`
pub fn build_register_request(client_uuid: u64, service: Service, reliable: bool) -> Vec<u8> {
    let mut msg = Vec::with_capacity(12);
    msg.push(0x00); // handle management
    msg.push(HandleMsgType::RegisterRequest as u8);
    msg.extend_from_slice(&client_uuid.to_le_bytes());
    msg.extend_from_slice(&(service as u16).to_le_bytes());
    msg.push(if reliable { 0x02 } else { 0x00 });
    msg
}

/// Parse a register response. Returns (status, handle, reliable, ml_service).
pub fn parse_register_response(data: &[u8]) -> Option<(u8, u8, bool, bool)> {
    // Minimum: 00 01 <client_uuid:8> <service:2> <status> [handle] [flags]
    if data.len() < 12 {
        return None;
    }
    if data[0] != 0x00 || data[1] != HandleMsgType::RegisterResponse as u8 {
        return None;
    }
    let status = data[11];
    if status != 0x00 {
        // Not SUCCESS — return status but no handle
        return Some((status, 0, false, false));
    }
    if data.len() < 14 {
        return Some((status, 0, false, false));
    }
    let handle = data[12];
    let flags = data[13];
    let reliable = flags > 0;
    let ml_service = data.len() > 14 && data[14] == 0x01;
    Some((status, handle, reliable, ml_service))
}

/// Build a close handle request.
pub fn build_close_request(client_uuid: u64, service: Service, handle: u8) -> Vec<u8> {
    let mut msg = Vec::with_capacity(12);
    msg.push(0x00);
    msg.push(HandleMsgType::CloseRequest as u8);
    msg.extend_from_slice(&client_uuid.to_le_bytes());
    msg.extend_from_slice(&(service as u16).to_le_bytes());
    msg.push(handle);
    msg
}

/// Chunk a message for a given handle into MTU-sized packets.
/// Each packet is prefixed with the handle byte.
pub fn chunk_message(handle: u8, data: &[u8]) -> Vec<Vec<u8>> {
    let max_payload = MTU - 1; // 1 byte for handle prefix
    let mut chunks = Vec::new();
    let mut offset = 0;

    while offset < data.len() {
        let end = (offset + max_payload).min(data.len());
        let mut packet = Vec::with_capacity(end - offset + 1);
        packet.push(handle);
        packet.extend_from_slice(&data[offset..end]);
        chunks.push(packet);
        offset = end;
    }

    chunks
}

/// Reassemble chunks from notifications. Returns complete messages.
/// Chunks are identified by handle byte; consecutive chunks with the
/// same handle are concatenated until a different handle appears.
pub struct Reassembler {
    current_handle: Option<u8>,
    buffer: Vec<u8>,
}

impl Reassembler {
    pub fn new() -> Self {
        Self {
            current_handle: None,
            buffer: Vec::new(),
        }
    }

    /// Feed a notification packet. Returns a complete message if ready.
    pub fn feed(&mut self, packet: &[u8]) -> Option<Vec<u8>> {
        if packet.is_empty() {
            return None;
        }

        let handle = packet[0];
        let payload = &packet[1..];

        match self.current_handle {
            Some(h) if h == handle => {
                // Continuation of current message
                self.buffer.extend_from_slice(payload);
                // ML messages are complete when a full MTU packet arrives
                // with less than max_payload bytes (or exactly MTU for
                // single-packet messages)
                if packet.len() < MTU {
                    let result = self.buffer.clone();
                    self.current_handle = None;
                    self.buffer.clear();
                    return Some(result);
                }
                None
            }
            Some(_) => {
                // Different handle: flush previous message, start new one
                let result = if self.buffer.is_empty() {
                    None
                } else {
                    Some(self.buffer.clone())
                };
                self.current_handle = Some(handle);
                self.buffer.clear();
                self.buffer.extend_from_slice(payload);
                if packet.len() < MTU {
                    let msg = self.buffer.clone();
                    self.current_handle = None;
                    self.buffer.clear();
                    return Some(msg);
                }
                result
            }
            None => {
                // New message
                self.current_handle = Some(handle);
                self.buffer.clear();
                self.buffer.extend_from_slice(payload);
                if packet.len() < MTU {
                    let msg = self.buffer.clone();
                    self.current_handle = None;
                    self.buffer.clear();
                    return Some(msg);
                }
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_register_request_format() {
        let msg = build_register_request(0x01, Service::Registration, false);
        assert_eq!(msg[0], 0x00); // handle management
        assert_eq!(msg[1], 0x00); // register request
        assert_eq!(msg[2], 0x01); // client_uuid byte 0
        assert_eq!(msg[10], 0x04); // service low byte (Registration=4)
        assert_eq!(msg[12], 0x00); // not reliable
    }

    #[test]
    fn chunk_message_single_packet() {
        let data = vec![0x01, 0x02, 0x03];
        let chunks = chunk_message(0x42, &data);
        assert_eq!(chunks.len(), 1);
        assert_eq!(chunks[0][0], 0x42); // handle
        assert_eq!(&chunks[0][1..], &[0x01, 0x02, 0x03]);
    }

    #[test]
    fn chunk_message_multiple_packets() {
        let data = vec![0xAA; 50]; // 50 bytes > MTU-1=19
        let chunks = chunk_message(0x01, &data);
        assert_eq!(chunks.len(), 3); // 19 + 19 + 12
        for chunk in &chunks {
            assert_eq!(chunk[0], 0x01);
            assert!(chunk.len() <= MTU);
        }
        // Reassemble
        let mut reassembled = Vec::new();
        for chunk in &chunks {
            reassembled.extend_from_slice(&chunk[1..]);
        }
        assert_eq!(reassembled, data);
    }

    #[test]
    fn reassembler_single_packet() {
        let mut r = Reassembler::new();
        let packet = vec![0x01, 0x02, 0x03]; // handle=0x01, 2 bytes payload, < MTU
        let result = r.feed(&packet);
        assert!(result.is_some());
        assert_eq!(result.unwrap(), vec![0x02, 0x03]);
    }

    #[test]
    fn reassembler_multi_packet() {
        let mut r = Reassembler::new();
        // First packet: full MTU
        let mut p1 = vec![0x01]; // handle
        p1.extend_from_slice(&[0xAA; 19]); // 19 bytes = MTU-1
        assert!(r.feed(&p1).is_none()); // not done yet

        // Second packet: partial
        let mut p2 = vec![0x01]; // same handle
        p2.extend_from_slice(&[0xBB; 5]);
        let result = r.feed(&p2);
        assert!(result.is_some());
        let msg = result.unwrap();
        assert_eq!(msg.len(), 24); // 19 + 5
        assert_eq!(&msg[..19], &[0xAA; 19]);
        assert_eq!(&msg[19..], &[0xBB; 5]);
    }

    #[test]
    fn service_from_u16() {
        assert_eq!(Service::from_u16(4), Some(Service::Registration));
        assert_eq!(Service::from_u16(1), Some(Service::Gfdi));
        assert_eq!(Service::from_u16(99), None);
    }
}
