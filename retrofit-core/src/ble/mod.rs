/// Garmin BLE protocol implementation.
///
/// Layers:
/// - `cobs`: COBS encode/decode for GFDI framing
/// - `crc16`: CRC-16/CCITT for GFDI message integrity
/// - `ml`: Multi-Link protocol (handle management, chunking)
/// - `gfdi`: GFDI protocol (message framing, file transfer commands)
/// - `bluez`: BlueZ D-Bus transport (BLE GATT operations)

pub mod cobs;
pub mod crc16;
pub mod gfdi;
pub mod ml;
