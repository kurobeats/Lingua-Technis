/// Invocation return type tests — spec §6 registers.
use lingua_technis::invoke::engine::{InvocationResult, invoke};
use lingua_technis::runtime::msi::MSI;

#[test]
fn test_blessing_to_r0() {
    let mut msi = MSI::new();
    let result = invoke(&mut msi, 0x00, &[]).unwrap();
    assert!(matches!(result, InvocationResult::Blessing(_)));
    assert_eq!(msi.registers[0], 0); // no-op blessing
}

#[test]
fn test_echo_puts_first_byte_in_r0() {
    let mut msi = MSI::new();
    invoke(&mut msi, 0x01, &[0x42, 0x99]).unwrap();
    assert_eq!(msi.registers[0], 0x42);
}

#[test]
fn test_summon_binding_to_r1() {
    let mut msi = MSI::new();
    let result = invoke(&mut msi, 0x02, &[10, 20]).unwrap();
    assert!(matches!(
        result,
        InvocationResult::Binding { register: 1, .. }
    ));
    assert_eq!(msi.registers[1], 30);
}

#[test]
fn test_seal_binding_to_r2() {
    let mut msi = MSI::new();
    msi.registers[0] = 50;
    let result = invoke(&mut msi, 0x03, &[0x11, 0x22, 0x33]).unwrap();
    assert!(matches!(
        result,
        InvocationResult::Binding { register: 2, .. }
    ));
    assert_eq!(msi.registers[2], 3);
    assert_eq!(msi.memory[50], 0x11);
    assert_eq!(msi.memory[52], 0x33);
}

#[test]
fn test_omen_to_r7() {
    let mut msi = MSI::new();
    let result = invoke(&mut msi, 0x42, &[]).unwrap();
    assert!(matches!(result, InvocationResult::Omen(_)));
    assert_eq!(msi.registers[7], 0x42);
}
