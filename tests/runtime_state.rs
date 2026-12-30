/// Runtime state tests — MSI initialization and basic operations.
use lingua_technis::runtime::msi::MSI;

#[test]
fn test_initial_purity() {
    assert_eq!(MSI::new().purity, 200);
}

#[test]
fn test_initial_corruption() {
    assert_eq!(MSI::new().corruption, 0);
}

#[test]
fn test_initial_temperament() {
    assert_eq!(MSI::new().temperament, 128);
}

#[test]
fn test_registers_all_zero() {
    assert_eq!(MSI::new().registers, [0; 8]);
}

#[test]
fn test_not_halted_on_start() {
    assert!(!MSI::new().halted);
}

#[test]
fn test_not_quarantined_on_start() {
    assert!(!MSI::new().quarantined);
}

#[test]
fn test_memory_is_65536_bytes() {
    assert_eq!(MSI::new().memory.len(), 65536);
}

#[test]
fn test_memory_initialized_to_zero() {
    let msi = MSI::new();
    assert_eq!(msi.memory[0], 0);
    assert_eq!(msi.memory[65535], 0);
}

#[test]
fn test_bind_sets_register() {
    let mut msi = MSI::new();
    msi.bind(42);
    assert_eq!(msi.registers[0], 42);
}

#[test]
fn test_calculator_adds() {
    let mut msi = MSI::new();
    msi.registers[0] = 10;
    msi.registers[1] = 20;
    msi.calculate(0, 1);
    assert_eq!(msi.registers[0], 30);
}

#[test]
fn test_terminate_halts() {
    let mut msi = MSI::new();
    msi.terminate();
    assert!(msi.halted);
}
