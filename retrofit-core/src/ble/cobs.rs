/// COBS (Consistent Overhead Byte Stuffing) encode/decode.
///
/// Used by the Garmin GFDI protocol to frame messages over BLE.
/// The encoder splits data at zero bytes, removes zeros, and prefixes
/// each chunk with its length+1. Runs of 253+ non-zero bytes are
/// encoded with a 0xFF code byte (253 literal bytes, no trailing zero).

/// Encode data using COBS. Input may contain zero bytes; output never does.
/// Returns None if input is empty.
pub fn encode(data: &[u8]) -> Option<Vec<u8>> {
    if data.is_empty() {
        return None;
    }

    let mut output = Vec::with_capacity(data.len() + 2);
    let mut run_start = 0;

    for i in 0..data.len() {
        if data[i] == 0 {
            output.push((i - run_start + 1) as u8);
            output.extend_from_slice(&data[run_start..i]);
            run_start = i + 1;
        } else if i - run_start == 252 {
            // 253 non-zero bytes: emit 0xFF + 253 bytes (decoder reads 253 for code 0xFF)
            output.push(0xFF);
            output.extend_from_slice(&data[run_start..=i]);
            run_start = i + 1;
        }
    }

    // Handle trailing run (after last zero or entire input if no zeros)
    let remaining = data.len() - run_start;
    if remaining > 0 {
        if remaining < 254 {
            output.push((remaining + 1) as u8);
        } else {
            output.push(0xFF);
        }
        output.extend_from_slice(&data[run_start..]);
    } else {
        // Input ends with zero: emit 0x01 (distance to "phantom" zero)
        output.push(0x01);
    }

    Some(output)
}

/// Decode COBS-encoded data. Input must not contain zero bytes.
/// Returns None on invalid input (empty, or contains zeros).
pub fn decode(data: &[u8]) -> Option<Vec<u8>> {
    if data.is_empty() {
        return None;
    }

    let mut output = Vec::with_capacity(data.len());
    let mut i = 0;

    while i < data.len() {
        let code = data[i];
        if code == 0 {
            return None; // Invalid: COBS output must not contain zeros
        }
        i += 1;

        if code == 0xFF {
            // Copy 253 bytes literally (no zero replacement)
            let copy_len = 253.min(data.len() - i);
            output.extend_from_slice(&data[i..i + copy_len]);
            i += copy_len;
        } else {
            let copy_len = (code - 1) as usize;
            if i + copy_len > data.len() {
                return None; // Truncated
            }
            output.extend_from_slice(&data[i..i + copy_len]);
            i += copy_len;
            // Insert the zero byte that was removed during encoding,
            // unless this is the last code in the stream
            if i < data.len() {
                output.push(0);
            }
        }
    }

    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_empty_returns_none() {
        assert_eq!(encode(&[]), None);
    }

    #[test]
    fn decode_empty_returns_none() {
        assert_eq!(decode(&[]), None);
    }

    #[test]
    fn roundtrip_no_zeros() {
        let data = b"hello world";
        let encoded = encode(data).unwrap();
        assert_eq!(decode(&encoded).unwrap(), data);
    }

    #[test]
    fn roundtrip_with_zeros() {
        let data = vec![0x01, 0x00, 0x02, 0x00, 0x03];
        let encoded = encode(&data).unwrap();
        assert!(!encoded.contains(&0x00));
        assert_eq!(decode(&encoded).unwrap(), data);
    }

    #[test]
    fn roundtrip_leading_zero() {
        let data = vec![0x00, 0x01, 0x02];
        let encoded = encode(&data).unwrap();
        assert_eq!(decode(&encoded).unwrap(), data);
    }

    #[test]
    fn roundtrip_trailing_zero() {
        let data = vec![0x01, 0x02, 0x00];
        let encoded = encode(&data).unwrap();
        assert_eq!(decode(&encoded).unwrap(), data);
    }

    #[test]
    fn roundtrip_consecutive_zeros() {
        let data = vec![0x00, 0x00, 0x00];
        let encoded = encode(&data).unwrap();
        assert_eq!(decode(&encoded).unwrap(), data);
    }

    #[test]
    fn roundtrip_single_zero() {
        let data = vec![0x00];
        let encoded = encode(&data).unwrap();
        assert_eq!(decode(&encoded).unwrap(), data);
    }

    #[test]
    fn roundtrip_all_255() {
        let data = vec![0xFF; 300];
        let encoded = encode(&data).unwrap();
        assert_eq!(decode(&encoded).unwrap(), data);
    }

    #[test]
    fn decode_rejects_zero_in_input() {
        assert_eq!(decode(&[0x01, 0x00, 0x02]), None);
    }

    #[test]
    fn encode_no_zeros_in_output() {
        let data = vec![0x00, 0x01, 0x00, 0x02, 0x00, 0x03, 0x00];
        let encoded = encode(&data).unwrap();
        for &b in &encoded {
            assert_ne!(b, 0x00, "encoded output contains zero byte");
        }
    }

    #[test]
    fn encode_single_zero_produces_no_zeros() {
        let encoded = encode(&[0x00]).unwrap();
        assert!(!encoded.contains(&0x00));
    }
}
