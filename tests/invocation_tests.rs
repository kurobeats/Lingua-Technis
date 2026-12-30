use lingua_technis::invoke::engine::{InvocationResult, invoke};
use lingua_technis::invoke::stack::{InvocationFrame, InvocationStack};
use lingua_technis::runtime::msi::MSI;

#[test]
fn test_basic_invocation_noop() {
    let mut msi = MSI::new();
    let result = invoke(&mut msi, 0x00, &[]).unwrap();
    assert_eq!(result, InvocationResult::Blessing(vec![]));
}

#[test]
fn test_echo_spirit_returns_params() {
    let mut msi = MSI::new();
    let result = invoke(&mut msi, 0x01, &[1, 2, 3]).unwrap();
    assert_eq!(result, InvocationResult::Blessing(vec![1, 2, 3]));
}

#[test]
fn test_summon_spirit_sums_params() {
    let mut msi = MSI::new();
    invoke(&mut msi, 0x02, &[10, 20, 30]).unwrap();
    assert_eq!(msi.registers[1], 60); // binding → R1 per spec §6
}

#[test]
fn test_seal_spirit_writes_memory() {
    let mut msi = MSI::new();
    msi.registers[0] = 100; // destination address
    invoke(&mut msi, 0x03, &[0x42, 0xFF]).unwrap();
    assert_eq!(msi.memory[100], 0x42);
    assert_eq!(msi.memory[101], 0xFF);
}

#[test]
fn test_possessed_invocation_fails() {
    let mut msi = MSI::new();
    let result = invoke(&mut msi, 255, &[]);
    assert!(result.is_err());
    assert!(msi.corruption > 0);
}

#[test]
fn test_possessed_invocation_adds_corruption() {
    let mut msi = MSI::new();
    let before = msi.corruption;
    let _ = invoke(&mut msi, 250, &[1, 2]);
    assert!(msi.corruption > before);
}

#[test]
fn test_user_spirit_returns_omen() {
    let mut msi = MSI::new();
    let result = invoke(&mut msi, 0x20, &[]).unwrap();
    match result {
        InvocationResult::Omen(msg) => assert!(msg.contains("Unregistered")),
        _ => panic!("Expected Omen"),
    }
}

#[test]
fn test_invocation_not_found() {
    let mut msi = MSI::new();
    // v0.2: every system spirit 0x00..=0x0F has a handler; 0x04 is
    // the Herald (proclaims its params). Possessed ids still error.
    let result = invoke(&mut msi, 0x04, b"Hi");
    assert!(result.is_ok());
    assert_eq!(msi.io.output, b"Hi");
    assert!(invoke(&mut msi, 0xF5, &[]).is_err());
}

//
// Stack tests
//

#[test]
fn test_stack_push_pop() {
    let mut stack = InvocationStack::new();
    let frame = InvocationFrame {
        spirit_id: 1,
        return_pc: 42,
        saved_registers: [0; 8],
        params: vec![1, 2, 3],
    };
    stack.push(frame.clone()).unwrap();
    assert_eq!(stack.depth(), 1);
    let popped = stack.pop().unwrap();
    assert_eq!(popped.spirit_id, 1);
    assert_eq!(popped.return_pc, 42);
}

#[test]
fn test_stack_overflow() {
    let mut stack = InvocationStack::new();
    for i in 0..64 {
        stack
            .push(InvocationFrame {
                spirit_id: i as u8,
                return_pc: i,
                saved_registers: [0; 8],
                params: vec![],
            })
            .unwrap();
    }
    assert!(
        stack
            .push(InvocationFrame {
                spirit_id: 64,
                return_pc: 64,
                saved_registers: [0; 8],
                params: vec![],
            })
            .is_err()
    );
}

#[test]
fn test_stack_clear() {
    let mut stack = InvocationStack::new();
    stack
        .push(InvocationFrame {
            spirit_id: 1,
            return_pc: 0,
            saved_registers: [0; 8],
            params: vec![],
        })
        .unwrap();
    stack.clear();
    assert!(stack.is_empty());
}

#[test]
fn test_stack_peek() {
    let mut stack = InvocationStack::new();
    stack
        .push(InvocationFrame {
            spirit_id: 7,
            return_pc: 100,
            saved_registers: [0; 8],
            params: vec![9],
        })
        .unwrap();
    assert_eq!(stack.peek().unwrap().spirit_id, 7);
}
