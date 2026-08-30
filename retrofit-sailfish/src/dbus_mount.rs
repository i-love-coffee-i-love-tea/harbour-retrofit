/// Minimal D-Bus client for calling UDisks2 Mount method.
/// Uses raw Unix socket — no external dependencies.
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;

fn get_uid() -> u32 {
    // Read UID from /proc/self/status
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        for line in status.lines() {
            if line.starts_with("Uid:") {
                if let Some(uid) = line.split_whitespace().nth(1) {
                    if let Ok(uid) = uid.parse::<u32>() {
                        return uid;
                    }
                }
            }
        }
    }
    100000 // defaultuser fallback
}

struct DbusMessage {
    path: String,
    interface: String,
    method: String,
    destination: String,
}

fn encode_string(s: &str) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(&(s.len() as u32).to_le_bytes());
    v.extend_from_slice(s.as_bytes());
    v.push(0); // null terminator
    // pad to 4-byte boundary
    while v.len() % 4 != 0 { v.push(0); }
    v
}

fn encode_u32(val: u32) -> Vec<u8> {
    val.to_le_bytes().to_vec()
}

/// Send a D-Bus method call and return the raw response bytes.
fn dbus_call(msg: &DbusMessage) -> Result<Vec<u8>, String> {
    dbus_call_on("/var/run/dbus/system_bus_socket", msg)
}

/// Send a D-Bus method call on a specific bus socket and return the raw response bytes.
fn dbus_call_on(socket_path: &str, msg: &DbusMessage) -> Result<Vec<u8>, String> {
    let mut stream = UnixStream::connect(socket_path)
        .map_err(|e| format!("D-Bus connect: {}", e))?;

    // Auth: send null byte + AUTH EXTERNAL <uid>
    let uid = get_uid();
    let uid_hex = format!("{}", uid);
    let uid_hex_bytes: String = uid_hex.bytes().map(|b| format!("{:02x}", b)).collect();
    stream.write_all(b"\0").map_err(|e| format!("write null: {}", e))?;
    let auth_cmd = format!("AUTH EXTERNAL {}\r\n", uid_hex_bytes);
    stream.write_all(auth_cmd.as_bytes()).map_err(|e| format!("write auth: {}", e))?;

    // Read auth response
    let mut buf = [0u8; 1024];
    let n = stream.read(&mut buf).map_err(|e| format!("read auth: {}", e))?;
    let auth_resp = String::from_utf8_lossy(&buf[..n]);
    if !auth_resp.starts_with("OK") {
        return Err(format!("D-Bus auth failed: {}", auth_resp));
    }

    // Send BEGIN
    stream.write_all(b"BEGIN\r\n").map_err(|e| format!("write begin: {}", e))?;

    // Build method call message
    // Header: endianness(1) + type(1) + flags(1) + version(1) + body_length(4) + serial(4)
    let mut header_fields = Vec::new();

    // Field 1: Path (o)
    let path_data = encode_string(&msg.path);
    header_fields.push(1u8); // field code
    header_fields.push(b'o'); // signature
    header_fields.extend_from_slice(&path_data);

    // Field 2: Destination (s)
    let dest_data = encode_string(&msg.destination);
    header_fields.push(6u8);
    header_fields.push(b's');
    header_fields.extend_from_slice(&dest_data);

    // Field 3: Interface (s)
    let iface_data = encode_string(&msg.interface);
    header_fields.push(2u8);
    header_fields.push(b's');
    header_fields.extend_from_slice(&iface_data);

    // Field 4: Member (s)
    let method_data = encode_string(&msg.method);
    header_fields.push(3u8);
    header_fields.push(b's');
    header_fields.extend_from_slice(&method_data);

    // Pad header fields to 8-byte boundary
    while header_fields.len() % 8 != 0 { header_fields.push(0); }

    // Body: empty dict a{sv}
    let body: Vec<u8> = vec![
        0, 0, 0, 0, // array length = 0
    ];

    let serial: u32 = 1;
    let header_len = 12 + header_fields.len();

    let mut packet = Vec::new();
    // Fixed header
    packet.push(b'l'); // little-endian
    packet.push(1);    // method call
    packet.push(0);    // flags
    packet.push(1);    // version
    packet.extend_from_slice(&(body.len() as u32).to_le_bytes());
    packet.extend_from_slice(&serial.to_le_bytes());
    // Header fields array length
    packet.extend_from_slice(&((header_fields.len()) as u32).to_le_bytes());
    // Header fields
    packet.extend_from_slice(&header_fields);
    // Body
    packet.extend_from_slice(&body);

    stream.write_all(&packet).map_err(|e| format!("write msg: {}", e))?;

    // Read response
    let mut response = Vec::new();
    let mut buf = [0u8; 4096];
    // Set a timeout
    stream.set_read_timeout(Some(std::time::Duration::from_secs(5)))
        .map_err(|e| format!("set timeout: {}", e))?;
    loop {
        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => response.extend_from_slice(&buf[..n]),
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
            Err(ref e) if e.kind() == std::io::ErrorKind::TimedOut => break,
            Err(e) => return Err(format!("read response: {}", e)),
        }
    }

    Ok(response)
}

/// Mount a block device via UDisks2.
pub fn udisks_mount(device_path: &str) -> Result<String, String> {
    let dev_name = std::path::Path::new(device_path)
        .file_name()
        .ok_or("invalid device path")?
        .to_string_lossy()
        .to_string();
    let udisks_path = format!("/org/freedesktop/UDisks2/block_devices/{}", dev_name);

    let msg = DbusMessage {
        path: udisks_path,
        interface: "org.freedesktop.UDisks2.Filesystem".to_string(),
        method: "Mount".to_string(),
        destination: "org.freedesktop.UDisks2".to_string(),
    };

    let response = dbus_call(&msg)?;

    // Check for error response (type 3 = ERROR)
    if response.len() > 1 && response[1] == 3 {
        return Err("D-Bus returned error (device may already be mounted)".to_string());
    }

    // Parse mount path from response (skip header, find string in body)
    // The response body contains the mount path as a string
    // Find the string after the header fields
    if response.len() > 12 {
        // Look for the mount path in the response body
        // Body starts after fixed header (12 bytes) + header fields array length + fields
        // For simplicity, look for /run/media pattern
        let resp_str = String::from_utf8_lossy(&response);
        if let Some(start) = resp_str.find("/run/media") {
            let end = resp_str[start..].find('\0').unwrap_or(resp_str.len() - start);
            return Ok(resp_str[start..start + end].to_string());
        }
    }

    Ok("mounted".to_string())
}

/// Find the session bus socket path.
fn session_bus_socket() -> Option<String> {
    if let Ok(addr) = std::env::var("DBUS_SESSION_BUS_ADDRESS") {
        if let Some(path) = addr.strip_prefix("unix:path=") {
            return Some(path.to_string());
        }
    }
    let uid = get_uid();
    // Sailfish OS uses this non-standard path
    let sailfish_path = format!("/run/user/{}/dbus/user_bus_socket", uid);
    if std::path::Path::new(&sailfish_path).exists() {
        return Some(sailfish_path);
    }
    let standard_path = format!("/run/user/{}/bus", uid);
    if std::path::Path::new(&standard_path).exists() {
        return Some(standard_path);
    }
    None
}

/// Open Sailfish OS storage settings page via session D-Bus.
pub fn open_storage_settings() -> Result<(), String> {
    let socket = session_bus_socket()
        .ok_or("Cannot find session bus socket")?;

    let msg = DbusMessage {
        path: "/com/jolla/settings/ui".to_string(),
        interface: "com.jolla.settings.ui".to_string(),
        method: "showPage".to_string(),
        destination: "com.jolla.settings".to_string(),
    };

    // We need to send a string argument with the page path.
    // The existing dbus_call sends an empty body, so we need a variant that sends a string arg.
    dbus_call_with_string_arg(&socket, &msg, "system_settings/system/storage")
}

/// Send a D-Bus method call with a single string argument.
fn dbus_call_with_string_arg(socket_path: &str, msg: &DbusMessage, arg: &str) -> Result<(), String> {
    let mut stream = UnixStream::connect(socket_path)
        .map_err(|e| format!("D-Bus connect: {}", e))?;

    let uid = get_uid();
    let uid_hex = format!("{}", uid);
    let uid_hex_bytes: String = uid_hex.bytes().map(|b| format!("{:02x}", b)).collect();
    stream.write_all(b"\0").map_err(|e| format!("write null: {}", e))?;
    let auth_cmd = format!("AUTH EXTERNAL {}\r\n", uid_hex_bytes);
    stream.write_all(auth_cmd.as_bytes()).map_err(|e| format!("write auth: {}", e))?;

    let mut buf = [0u8; 1024];
    let n = stream.read(&mut buf).map_err(|e| format!("read auth: {}", e))?;
    let auth_resp = String::from_utf8_lossy(&buf[..n]);
    if !auth_resp.starts_with("OK") {
        return Err(format!("D-Bus auth failed: {}", auth_resp));
    }

    stream.write_all(b"BEGIN\r\n").map_err(|e| format!("write begin: {}", e))?;

    let mut header_fields = Vec::new();

    let path_data = encode_string(&msg.path);
    header_fields.push(1u8);
    header_fields.push(b'o');
    header_fields.extend_from_slice(&path_data);

    let dest_data = encode_string(&msg.destination);
    header_fields.push(6u8);
    header_fields.push(b's');
    header_fields.extend_from_slice(&dest_data);

    let iface_data = encode_string(&msg.interface);
    header_fields.push(2u8);
    header_fields.push(b's');
    header_fields.extend_from_slice(&iface_data);

    let method_data = encode_string(&msg.method);
    header_fields.push(3u8);
    header_fields.push(b's');
    header_fields.extend_from_slice(&method_data);

    // Signature field: "s" (one string argument)
    let sig_data = encode_string("s");
    header_fields.push(8u8); // SIGNATURE field code
    header_fields.push(b'g');
    header_fields.extend_from_slice(&sig_data);

    while header_fields.len() % 8 != 0 { header_fields.push(0); }

    // Body: one string argument
    let mut body = Vec::new();
    body.extend_from_slice(&(arg.len() as u32).to_le_bytes());
    body.extend_from_slice(arg.as_bytes());
    body.push(0);
    while body.len() % 4 != 0 { body.push(0); }

    let serial: u32 = 1;

    let mut packet = Vec::new();
    packet.push(b'l');
    packet.push(1);    // method call
    packet.push(0);    // flags
    packet.push(1);    // version
    packet.extend_from_slice(&(body.len() as u32).to_le_bytes());
    packet.extend_from_slice(&serial.to_le_bytes());
    packet.extend_from_slice(&((header_fields.len()) as u32).to_le_bytes());
    packet.extend_from_slice(&header_fields);
    packet.extend_from_slice(&body);

    stream.write_all(&packet).map_err(|e| format!("write msg: {}", e))?;

    // Read response with short timeout
    let mut response = Vec::new();
    let mut buf = [0u8; 4096];
    stream.set_read_timeout(Some(std::time::Duration::from_secs(2)))
        .map_err(|e| format!("set timeout: {}", e))?;
    loop {
        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => response.extend_from_slice(&buf[..n]),
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
            Err(ref e) if e.kind() == std::io::ErrorKind::TimedOut => break,
            Err(e) => return Err(format!("read response: {}", e)),
        }
    }

    // Check for error response
    if response.len() > 1 && response[1] == 3 {
        return Err("D-Bus returned error".to_string());
    }

    Ok(())
}
