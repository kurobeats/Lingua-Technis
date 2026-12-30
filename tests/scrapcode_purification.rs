use lingua_technis::runtime::msi::MSI;
/// Scrapcode purification tests — all purification codes.
use lingua_technis::scrapcode::purge::{
    full_purge, major_purge, minor_purge, purification_cost, purify_memory,
};

#[test]
fn test_minor_purge_works() {
    let mut msi = MSI::new();
    msi.corruption = 40;
    minor_purge(&mut msi).unwrap();
    assert_eq!(msi.corruption, 35);
    assert_eq!(msi.purity, 202); // 200 + 2
}

#[test]
fn test_minor_purge_too_corrupted() {
    let mut msi = MSI::new();
    msi.corruption = 60;
    assert!(minor_purge(&mut msi).is_err());
}

#[test]
fn test_major_purge_works() {
    let mut msi = MSI::new();
    msi.corruption = 60;
    major_purge(&mut msi).unwrap();
    assert_eq!(msi.corruption, 40);
    assert_eq!(msi.purity, 210); // 200 + 10
}

#[test]
fn test_full_purge_from_quarantine() {
    let mut msi = MSI::new();
    msi.corruption = 130;
    msi.purity = 50;
    msi.quarantined = true;
    full_purge(&mut msi).unwrap();
    assert_eq!(msi.corruption, 0);
    assert_eq!(msi.purity, 200);
    assert!(!msi.quarantined);
}

#[test]
fn test_purify_memory_pattern() {
    let mut msi = MSI::new();
    msi.memory[0] = 0xAA;
    msi.memory[1] = 0x55;
    msi.memory[2] = 0x42;
    purify_memory(&mut msi, 0, 3);
    assert_eq!(msi.memory[0], 0);
    assert_eq!(msi.memory[1], 0);
    assert_eq!(msi.memory[2], 0x42); // untouched
}

#[test]
fn test_purification_costs() {
    assert_eq!(purification_cost(0x0000), 1);
    assert_eq!(purification_cost(0x0001), 5);
    assert_eq!(purification_cost(0xFFFF), 20);
}
