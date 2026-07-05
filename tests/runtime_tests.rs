use lingua_technis::runtime::msi::MSI;

#[test]
fn test_msi_initial_state() {
    let msi = MSI::new();
    assert_eq!(msi.purity, 200);
    assert_eq!(msi.corruption, 0);
    assert_eq!(msi.temperament, 128);
    assert_eq!(msi.registers, [0; 8]);
    assert!(!msi.halted);
    assert!(!msi.quarantined);
}

#[test]
fn test_msi_bind_and_read() {
    let mut msi = MSI::new();
    msi.bind(42);
    assert_eq!(msi.registers[0], 42);
}

#[test]
fn test_msi_reveal_increases_purity() {
    let mut msi = MSI::new();
    msi.reveal(&[1, 2, 3]).unwrap();
    assert!(msi.purity > 200);
}

#[test]
fn test_msi_decide_branches() {
    let mut msi = MSI::new();
    msi.registers[0] = 1;
    let branched = msi.decide(3);
    assert!(branched);
    assert_eq!(msi.pc, 4);
}

#[test]
fn test_msi_decide_no_branch() {
    let mut msi = MSI::new();
    msi.registers[0] = 0;
    let branched = msi.decide(3);
    assert!(!branched);
}

#[test]
fn test_msi_calculate() {
    let mut msi = MSI::new();
    msi.registers[0] = 10;
    msi.registers[1] = 20;
    msi.calculate(0, 1);
    assert_eq!(msi.registers[0], 30);
}

#[test]
fn test_msi_repeat_sets_up_loop() {
    let mut msi = MSI::new();
    msi.repeat(5);
    assert_eq!(msi.registers[7], 5);
    assert_eq!(msi.loop_stack.len(), 1);
}

#[test]
fn test_msi_purify_minor() {
    let mut msi = MSI::new();
    msi.corruption = 10;
    msi.purify(0x0000).unwrap();
    assert_eq!(msi.corruption, 5);
}

#[test]
fn test_msi_purify_major() {
    let mut msi = MSI::new();
    msi.corruption = 30;
    msi.purify(0x0001).unwrap();
    assert_eq!(msi.corruption, 10);
}

#[test]
fn test_msi_full_purge() {
    let mut msi = MSI::new();
    msi.corruption = 50;
    msi.purity = 20;
    msi.quarantined = true;
    msi.purify(0xFFFF).unwrap();
    assert_eq!(msi.corruption, 0);
    assert_eq!(msi.purity, 200);
    assert!(!msi.quarantined);
}

#[test]
fn test_msi_terminate() {
    let mut msi = MSI::new();
    msi.terminate();
    assert!(msi.halted);
}

#[test]
fn test_msi_corruption_quarantine() {
    let mut msi = MSI::new();
    msi.corruption = 127;
    assert!(msi.check_corruption().is_ok());
    msi.corruption = 128;
    assert!(msi.check_corruption().is_err());
    assert!(msi.quarantined);
}

#[test]
fn test_msi_memory_read_write() {
    let mut msi = MSI::new();
    // Write to sanctified memory at addr 100
    msi.write_byte(100, 0x42).unwrap();
    assert_eq!(msi.read_byte(100).unwrap(), 0x42);
}

#[test]
fn test_msi_memory_write_adds_corruption() {
    let mut msi = MSI::new();
    let before = msi.corruption;
    msi.write_byte(0, 0xFF).unwrap();
    assert!(msi.corruption > before);
}

#[test]
fn test_msi_temperament_clamped() {
    let mut msi = MSI::new();
    msi.adjust_temperament(200);
    assert_eq!(msi.temperament, 255); // clamped at 255
    msi.adjust_temperament(-300);
    assert_eq!(msi.temperament, 0); // clamped at 0
}
