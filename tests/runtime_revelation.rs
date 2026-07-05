/// Runtime Revelation tests — purity and memory effects.
use lingua_technis::runtime::msi::MSI;

#[test]
fn test_revelation_increases_purity() {
    let mut msi = MSI::new();
    msi.reveal(&[1, 2, 3]).unwrap();
    assert_eq!(msi.purity, 201);
}

#[test]
fn test_revelation_writes_to_memory() {
    let mut msi = MSI::new();
    msi.reveal(&[0x41, 0x42, 0x43]).unwrap();
    assert_eq!(msi.memory[0], b'A');
    assert_eq!(msi.memory[1], b'B');
    assert_eq!(msi.memory[2], b'C');
}

#[test]
fn test_revelation_respects_r0_offset() {
    let mut msi = MSI::new();
    msi.registers[0] = 100;
    msi.reveal(&[0xFF]).unwrap();
    assert_eq!(msi.memory[100], 0xFF);
}

#[test]
fn test_revelation_causes_corruption() {
    let mut msi = MSI::new();
    msi.reveal(&[1, 2, 3, 4, 5]).unwrap();
    assert_eq!(msi.corruption, 5); // 5 sanctified writes
}

#[test]
fn test_revelation_purity_capped() {
    let mut msi = MSI::new();
    msi.purity = 255;
    msi.reveal(&[1]).unwrap();
    assert_eq!(msi.purity, 255); // capped at 255
}
