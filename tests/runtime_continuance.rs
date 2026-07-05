/// Runtime Continuance tests — loop behavior.
use lingua_technis::runtime::msi::MSI;
use lingua_technis::compiler::{parse, execute};

#[test]
fn test_continuance_sets_up_loop() {
    let mut msi = MSI::new();
    msi.repeat(5);
    assert_eq!(msi.registers[7], 5);
    assert_eq!(msi.loop_stack.len(), 1);
}

#[test]
fn test_continuance_loop_executes_n_times() {
    let mut msi = MSI::new();
    // Continuance(3) — loop body is empty, loops 3 times
    let program = parse("▢▢▢ 00000011").unwrap();
    execute(&program, &mut msi).unwrap();
    assert_eq!(msi.registers[7], 0);
}

#[test]
fn test_continuance_no_infinite_loop() {
    let mut msi = MSI::new();
    let program = parse("▢▢▢ 00000001").unwrap();
    execute(&program, &mut msi).unwrap();
    // Should complete immediately (1 iteration)
    assert_eq!(msi.loop_stack.len(), 0);
}

#[test]
fn test_continuance_zero_iterations() {
    let mut msi = MSI::new();
    msi.repeat(0);
    assert_eq!(msi.loop_stack.len(), 0);
}
