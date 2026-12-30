/// Parser payload tests — binary payload decoding.
use lingua_technis::parser::binary_decoder::{decode_binary, decode_u8, decode_u16, parse_numeric};

#[test]
fn test_decode_ascii_hello() {
    // "Hello" in binary
    let bytes = decode_binary("01001000_01100101_01101100_01101100_01101111").unwrap();
    assert_eq!(bytes, vec![72, 101, 108, 108, 111]);
}

#[test]
fn test_decode_u16_value() {
    assert_eq!(decode_u16("00000000_00101010").unwrap(), 42);
}

#[test]
fn test_decode_u8_value() {
    assert_eq!(decode_u8("11111111").unwrap(), 255);
}

#[test]
fn test_decode_mixed_4bit_8bit() {
    let bytes = decode_binary("0011_00001010_11111111").unwrap();
    assert_eq!(bytes, vec![3, 10, 255]);
}

#[test]
fn test_decode_empty() {
    assert_eq!(decode_binary("").unwrap(), vec![]);
}

#[test]
fn test_malformed_chars() {
    assert!(decode_binary("01XX0101").is_err());
}

#[test]
fn test_malformed_length() {
    assert!(decode_binary("01010").is_err()); // 5 bits
}

#[test]
fn test_parse_numeric_0b_prefix() {
    assert_eq!(parse_numeric("0b00101010").unwrap(), 42);
}

#[test]
fn test_parse_numeric_plain() {
    assert_eq!(parse_numeric("00001010").unwrap(), 10);
}
