use lingua_technis::parser::ast::RiteNode;
use lingua_technis::runtime::msi::MSI;
use lingua_technis::scrapcode::detector::{
    CorruptionLevel, analyze_glyph, analyze_payload, detect_corruption,
    detect_invocation_possession,
};
use lingua_technis::scrapcode::mutator::{invert_rite, mutate_memory, mutate_register};
use lingua_technis::scrapcode::purge::{full_purge, major_purge, minor_purge, purify_memory};

//
// Detector tests
//

#[test]
fn test_detect_corruption_clean() {
    assert_eq!(detect_corruption("Revelation", "01010101"), 0);
}

#[test]
fn test_detect_corruption_tainted_all_ones() {
    // 4 all-ones bytes = tainted
    assert_eq!(
        detect_corruption("Revelation", "11111111_11111111_11111111_11111111"),
        2
    );
}

#[test]
fn test_detect_corruption_bad_chars() {
    assert!(detect_corruption("Revelation", "01XX01XX") > 0);
}

#[test]
fn test_detect_corruption_unknown_glyph() {
    assert!(detect_corruption("UnknownRite", "01010101") > 0);
}

#[test]
fn test_detect_corruption_empty_payload() {
    assert_eq!(detect_corruption("Revelation", ""), 0);
}

#[test]
fn test_detect_invocation_possession() {
    assert!(detect_invocation_possession(255));
    assert!(detect_invocation_possession(240));
    assert!(!detect_invocation_possession(10));
    assert!(!detect_invocation_possession(0));
}

#[test]
fn test_analyze_glyph_valid() {
    assert_eq!(analyze_glyph('◊'), CorruptionLevel::Clean);
    assert_eq!(analyze_glyph('⊘'), CorruptionLevel::Clean);
    assert_eq!(analyze_glyph('+'), CorruptionLevel::Clean);
}

#[test]
fn test_analyze_glyph_tainted() {
    assert_eq!(analyze_glyph('A'), CorruptionLevel::Tainted);
    assert_eq!(analyze_glyph('9'), CorruptionLevel::Tainted);
}

#[test]
fn test_analyze_glyph_corrupted() {
    assert_eq!(analyze_glyph('λ'), CorruptionLevel::Corrupted);
}

#[test]
fn test_analyze_payload_clean() {
    assert_eq!(analyze_payload("01010101"), CorruptionLevel::Clean);
    assert_eq!(analyze_payload(""), CorruptionLevel::Clean);
}

#[test]
fn test_analyze_payload_tainted() {
    assert_eq!(
        analyze_payload("11111111_11111111_11111111_11111111"),
        CorruptionLevel::Tainted
    );
}

#[test]
fn test_analyze_payload_corrupted() {
    assert_eq!(
        analyze_payload("01XX01XX"),
        CorruptionLevel::Possessed // 2 out of 1 groups have non-binary chars → >50% → Possessed
    );
}

//
// Mutator tests
//

#[test]
fn test_mutate_register_flips_bit() {
    let mut msi = MSI::new();
    msi.registers[0] = 0;
    mutate_register(&mut msi, 0, 5);
    // corruption 5 → bit 5 flipped → 0x20 = 32
    assert_eq!(msi.registers[0], 32);
}

#[test]
fn test_mutate_register_no_effect_at_zero() {
    let mut msi = MSI::new();
    msi.registers[0] = 0;
    mutate_register(&mut msi, 0, 0);
    assert_eq!(msi.registers[0], 0);
}

#[test]
fn test_mutate_memory_xor_pattern() {
    let mut msi = MSI::new();
    msi.memory[0] = 0xFF;
    mutate_memory(&mut msi, 0, 7);
    // 7 * 13 = 91 = 0x5B; 0xFF ^ 0x5B = 0xA4
    assert_eq!(msi.memory[0], 0xA4);
}

#[test]
fn test_invert_rite_termination_to_revelation() {
    let result = invert_rite(&RiteNode::Termination, 25);
    assert!(result.is_some());
    assert!(matches!(result.unwrap(), RiteNode::Revelation(_)));
}

#[test]
fn test_invert_rite_below_threshold() {
    assert!(invert_rite(&RiteNode::Termination, 10).is_none());
}

#[test]
fn test_invert_rite_revelation_to_termination() {
    let result = invert_rite(&RiteNode::Revelation(vec![1, 2, 3]), 25);
    assert!(result.is_some());
    assert!(matches!(result.unwrap(), RiteNode::Termination));
}

//
// Purge tests
//

#[test]
fn test_minor_purge_reduces_corruption() {
    let mut msi = MSI::new();
    msi.corruption = 10;
    minor_purge(&mut msi).unwrap();
    assert_eq!(msi.corruption, 5);
}

#[test]
fn test_minor_purge_too_corrupted() {
    let mut msi = MSI::new();
    msi.corruption = 60;
    assert!(minor_purge(&mut msi).is_err());
}

#[test]
fn test_major_purge_reduces_corruption() {
    let mut msi = MSI::new();
    msi.corruption = 60;
    major_purge(&mut msi).unwrap();
    assert_eq!(msi.corruption, 40);
}

#[test]
fn test_major_purge_too_corrupted() {
    let mut msi = MSI::new();
    msi.corruption = 85;
    assert!(major_purge(&mut msi).is_err());
}

#[test]
fn test_full_purge_resets_everything() {
    let mut msi = MSI::new();
    msi.corruption = 99;
    msi.purity = 5;
    msi.quarantined = true;
    full_purge(&mut msi).unwrap();
    assert_eq!(msi.corruption, 0);
    assert_eq!(msi.purity, 200);
    assert!(!msi.quarantined);
}

#[test]
fn test_purify_memory_undoes_patterns() {
    let mut msi = MSI::new();
    msi.memory[0] = 0xAA;
    msi.memory[1] = 0x55;
    msi.memory[2] = 0x42; // not a corruption pattern
    purify_memory(&mut msi, 0, 3);
    assert_eq!(msi.memory[0], 0);
    assert_eq!(msi.memory[1], 0);
    assert_eq!(msi.memory[2], 0x42); // untouched
}
