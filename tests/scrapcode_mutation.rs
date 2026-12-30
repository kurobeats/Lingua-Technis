use lingua_technis::parser::ast::RiteNode;
use lingua_technis::runtime::msi::MSI;
/// Scrapcode mutation tests — register flips, memory corruption, logic inversion.
use lingua_technis::scrapcode::mutator::{
    invert_rite, mutate_memory, mutate_register, spread_corruption,
};

#[test]
fn test_mutation_register_bit_flip() {
    let mut msi = MSI::new();
    msi.registers[0] = 0;
    mutate_register(&mut msi, 0, 5);
    assert_eq!(msi.registers[0], 32); // bit 5
}

#[test]
fn test_mutation_memory_corruption() {
    let mut msi = MSI::new();
    msi.memory[10] = 0xFF;
    mutate_memory(&mut msi, 10, 7);
    // 7 * 13 = 91 = 0x5B, 0xFF ^ 0x5B = 0xA4
    assert_eq!(msi.memory[10], 0xA4);
}

#[test]
fn test_logic_inversion_termination_to_revelation() {
    let result = invert_rite(&RiteNode::Termination, 25);
    assert!(result.is_some());
    assert!(matches!(result.unwrap(), RiteNode::Revelation(_)));
}

#[test]
fn test_logic_inversion_purification_to_binding() {
    let result = invert_rite(&RiteNode::Purification(0x0001), 25);
    assert!(result.is_some());
    assert!(matches!(result.unwrap(), RiteNode::Binding(_)));
}

#[test]
fn test_logic_inversion_revelation_to_termination() {
    let result = invert_rite(&RiteNode::Revelation(vec![1, 2]), 30);
    assert!(result.is_some());
    assert!(matches!(result.unwrap(), RiteNode::Termination));
}

#[test]
fn test_no_inversion_below_threshold() {
    assert!(invert_rite(&RiteNode::Termination, 10).is_none());
    assert!(invert_rite(&RiteNode::Purification(0x0001), 15).is_none());
}

#[test]
fn test_corruption_spread_radius() {
    let mut msi = MSI::new();
    for slot in msi.memory.iter_mut().take(50) {
        *slot = 0x00;
    }
    // corruption=10 → spread radius = 10
    spread_corruption(&mut msi, 25, 10);
    // Origin at 25: +0→25 ^0xAA, +1→26 ^0xAA, -1→24 ^0x55, +2→27 ^0xAA, -2→23 ^0x55, ...
    assert_eq!(msi.memory[25], 0xAA);
    assert_eq!(msi.memory[24], 0x55);
    assert_eq!(msi.memory[26], 0xAA);
    // Outside radius: unchanged
    assert_eq!(msi.memory[36], 0x00);
}
