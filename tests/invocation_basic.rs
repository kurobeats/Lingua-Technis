/// Basic invocation tests — all system spirits.
use lingua_technis::invoke::engine::{InvocationResult, invoke};
use lingua_technis::runtime::msi::MSI;

#[test]
fn test_noop_spirit() {
    let mut msi = MSI::new();
    let r = invoke(&mut msi, 0x00, &[]).unwrap();
    assert_eq!(r, InvocationResult::Blessing(vec![]));
}

#[test]
fn test_echo_spirit_returns_params() {
    let mut msi = MSI::new();
    let r = invoke(&mut msi, 0x01, &[1, 2, 3]).unwrap();
    assert_eq!(r, InvocationResult::Blessing(vec![1, 2, 3]));
}

#[test]
fn test_summon_spirit_binding() {
    let mut msi = MSI::new();
    let r = invoke(&mut msi, 0x02, &[10, 20]).unwrap();
    assert_eq!(
        r,
        InvocationResult::Binding {
            register: 1,
            value: 30
        }
    );
}

#[test]
fn test_seal_spirit_writes_memory() {
    let mut msi = MSI::new();
    msi.registers[0] = 10;
    invoke(&mut msi, 0x03, &[0xAA, 0xBB]).unwrap();
    assert_eq!(msi.memory[10], 0xAA);
    assert_eq!(msi.memory[11], 0xBB);
}

#[test]
fn test_user_spirit_omen() {
    let mut msi = MSI::new();
    let r = invoke(&mut msi, 0x20, &[]).unwrap();
    match r {
        InvocationResult::Omen(msg) => assert!(msg.contains("Unregistered")),
        _ => panic!("Expected Omen"),
    }
}

#[test]
fn test_possessed_invocation_fails() {
    let mut msi = MSI::new();
    assert!(invoke(&mut msi, 250, &[1]).is_err());
}
