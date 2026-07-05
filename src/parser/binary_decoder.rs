use super::scrapcode_error::ScrapcodeError;

/// Decode a binary payload string into bytes.
///
/// Payload format: underscore-delimited groups of 4 or 8 bits each.
/// 4-bit groups are zero-padded to 8 bits.
/// Example: "01000001_01000010" decodes to [65, 66] = "AB".
pub fn decode_binary(payload: &str) -> Result<Vec<u8>, ScrapcodeError> {
    if payload.is_empty() {
        return Ok(vec![]);
    }
    let mut bytes = Vec::new();
    for group in payload.split('_') {
        let group = group.trim();
        if group.is_empty() {
            continue;
        }
        if !group.chars().all(|c| c == '0' || c == '1') {
            return Err(ScrapcodeError::MalformedBinary(group.to_string()));
        }
        // ponytail: support 4-bit (nibble) groups, zero-pad to 8 bits
        let padded = if group.len() == 4 {
            format!("0000{}", group)
        } else if group.len() == 8 {
            group.to_string()
        } else {
            return Err(ScrapcodeError::MalformedBinary(group.to_string()));
        };
        let byte = u8::from_str_radix(&padded, 2)
            .map_err(|_| ScrapcodeError::MalformedBinary(group.to_string()))?;
        bytes.push(byte);
    }
    Ok(bytes)
}

/// Decode a single u16 from two binary groups.
pub fn decode_u16(payload: &str) -> Result<u16, ScrapcodeError> {
    let bytes = decode_binary(payload)?;
    if bytes.len() < 2 {
        return Err(ScrapcodeError::MalformedBinary(format!(
            "Need 2 bytes for u16, got {}",
            bytes.len()
        )));
    }
    Ok(u16::from_be_bytes([bytes[0], bytes[1]]))
}

/// Decode a single u8 from one binary group.
pub fn decode_u8(payload: &str) -> Result<u8, ScrapcodeError> {
    let bytes = decode_binary(payload)?;
    bytes
        .first()
        .copied()
        .ok_or_else(|| ScrapcodeError::MalformedBinary("Empty payload for u8".to_string()))
}

/// Parse a numeric literal in binary payload. Supports 0b prefix.
pub fn parse_numeric(payload: &str) -> Result<u8, ScrapcodeError> {
    let stripped = payload.strip_prefix("0b").unwrap_or(payload);
    if stripped.len() <= 8 && stripped.chars().all(|c| c == '0' || c == '1') {
        u8::from_str_radix(stripped, 2)
            .map_err(|_| ScrapcodeError::MalformedBinary(stripped.to_string()))
    } else {
        decode_u8(stripped)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_empty() {
        assert_eq!(decode_binary("").unwrap(), vec![]);
    }

    #[test]
    fn test_decode_single_byte() {
        assert_eq!(decode_binary("01000001").unwrap(), vec![65]);
    }

    #[test]
    fn test_decode_multiple_bytes() {
        assert_eq!(
            decode_binary("01000001_01000010").unwrap(),
            vec![65, 66]
        );
    }

    #[test]
    fn test_decode_4bit_group() {
        // 0011 = 0x03 (zero-padded to 00000011)
        assert_eq!(decode_binary("0011").unwrap(), vec![3]);
    }

    #[test]
    fn test_decode_mixed_groups() {
        // 4-bit then 8-bit
        assert_eq!(
            decode_binary("0011_00001010").unwrap(),
            vec![3, 10]
        );
    }

    #[test]
    fn test_decode_malformed_short() {
        // 3-bit group is invalid
        assert!(decode_binary("010").is_err());
    }

    #[test]
    fn test_decode_malformed_chars() {
        assert!(decode_binary("0101abc1").is_err());
    }

    #[test]
    fn test_decode_u16() {
        assert_eq!(decode_u16("00000000_00001010").unwrap(), 10);
    }

    #[test]
    fn test_parse_numeric_0b() {
        assert_eq!(parse_numeric("0b1010").unwrap(), 10);
    }

    #[test]
    fn test_parse_numeric_plain() {
        assert_eq!(parse_numeric("00001010").unwrap(), 10);
    }
}
