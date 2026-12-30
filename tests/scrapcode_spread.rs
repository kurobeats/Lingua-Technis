use lingua_technis::runtime::msi::MSI;
/// Scrapcode spread tests — corruption propagation.
use lingua_technis::scrapcode::mutator::spread_corruption;

#[test]
fn test_corruption_spreads_adjacent() {
    let mut msi = MSI::new();
    // Pre-fill memory with known pattern
    for slot in msi.memory.iter_mut().take(20) {
        *slot = 0x00;
    }
    spread_corruption(&mut msi, 5, 3);
    // Spread radius = min(3, 16) = 3
    // Affects indices: 2,3,4,5,6,7,8
    // Forward: XOR 0xAA, backward: XOR 0x55
    assert_eq!(msi.memory[5], 0xAA); // origin: ^0xAA
    assert_eq!(msi.memory[4], 0x55); // backward offset 1: ^0x55
    assert_eq!(msi.memory[6], 0xAA); // forward offset 1: ^0xAA
    assert_eq!(msi.memory[3], 0x55); // backward offset 2: ^0x55
}

#[test]
fn test_corruption_no_spread_at_zero() {
    let mut msi = MSI::new();
    msi.memory[0] = 0xFF;
    spread_corruption(&mut msi, 0, 0);
    assert_eq!(msi.memory[0], 0xFF); // unchanged
}

#[test]
fn test_quarantine_triggers_at_threshold() {
    let mut msi = MSI::new();
    msi.corruption = 128;
    assert!(msi.check_corruption().is_err());
    assert!(msi.quarantined);
}
