use lingua_technis::invoke::engine::invoke;
/// Invocation nesting tests — stack behavior.
use lingua_technis::invoke::stack::{InvocationFrame, InvocationStack};
use lingua_technis::runtime::msi::MSI;

#[test]
fn test_stack_push_peek_pop() {
    let mut stack = InvocationStack::new();
    stack
        .push(InvocationFrame {
            spirit_id: 7,
            return_pc: 42,
            saved_registers: [0; 8],
            params: vec![1],
        })
        .unwrap();
    assert_eq!(stack.depth(), 1);
    assert_eq!(stack.peek().unwrap().spirit_id, 7);
    let popped = stack.pop().unwrap();
    assert_eq!(popped.return_pc, 42);
    assert!(stack.is_empty());
}

#[test]
fn test_stack_max_depth() {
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
                spirit_id: 99,
                return_pc: 99,
                saved_registers: [0; 8],
                params: vec![],
            })
            .is_err()
    );
}

#[test]
fn test_sequential_invocations_reset_depth() {
    let mut msi = MSI::new();
    // Each invocation increments and decrements — depth stays 0 after completion
    invoke(&mut msi, 0x01, &[1]).unwrap();
    assert_eq!(msi.invocation_depth, 0);
    invoke(&mut msi, 0x01, &[2]).unwrap();
    assert_eq!(msi.invocation_depth, 0);
}

#[test]
fn test_nested_invocation_limit_placeholder() {
    // True nesting requires sub-spirits to invoke other spirits.
    // Current engine tracks depth per-invocation and resets after each.
    let mut msi = MSI::new();
    msi.invocation_depth = 16;
    // At limit (16), next invoke should fail
    let result = invoke(&mut msi, 0x01, &[]);
    // Depth is 16 before call, engine increments to 17 > 16 → error
    assert!(result.is_err());
}
