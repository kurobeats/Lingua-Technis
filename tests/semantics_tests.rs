use lingua_technis::parser::ast::RiteNode;
use lingua_technis::parser::ast::RiteSuffix;
use lingua_technis::runtime::msi::MSI;
use lingua_technis::semantics::rites::evaluate_rite;
use lingua_technis::semantics::suffix::apply_suffix;

#[test]
fn test_revelation_increases_purity() {
    let mut msi = MSI::new();
    evaluate_rite(&RiteNode::Revelation(vec![1, 2, 3]), &mut msi).unwrap();
    assert!(msi.purity > 200);
}

#[test]
fn test_revelation_writes_memory() {
    let mut msi = MSI::new();
    msi.registers[0] = 0;
    evaluate_rite(&RiteNode::Revelation(vec![0x41, 0x42]), &mut msi).unwrap();
    assert_eq!(msi.memory[0], 0x41);
    assert_eq!(msi.memory[1], 0x42);
}

#[test]
fn test_decision_branch_taken() {
    let mut msi = MSI::new();
    msi.registers[0] = 1; // non-zero → branch
    evaluate_rite(&RiteNode::Decision(3), &mut msi).unwrap();
    assert_eq!(msi.pc, 4);
}

#[test]
fn test_decision_branch_not_taken() {
    let mut msi = MSI::new();
    msi.registers[0] = 0; // zero → no branch
    evaluate_rite(&RiteNode::Decision(3), &mut msi).unwrap();
    assert_eq!(msi.pc, 1);
}

#[test]
fn test_binding_stores_value() {
    let mut msi = MSI::new();
    evaluate_rite(&RiteNode::Binding(42), &mut msi).unwrap();
    assert_eq!(msi.registers[0], 42);
}

#[test]
fn test_calculation_adds_registers() {
    let mut msi = MSI::new();
    msi.registers[0] = 10;
    msi.registers[1] = 20;
    evaluate_rite(&RiteNode::Calculation { a: 0, b: 1 }, &mut msi).unwrap();
    assert_eq!(msi.registers[0], 30);
}

#[test]
fn test_purification_reduces_corruption() {
    let mut msi = MSI::new();
    msi.corruption = 30;
    evaluate_rite(&RiteNode::Purification(0x0000), &mut msi).unwrap();
    assert_eq!(msi.corruption, 25);
}

#[test]
fn test_termination_halts() {
    let mut msi = MSI::new();
    evaluate_rite(&RiteNode::Termination, &mut msi).unwrap();
    assert!(msi.halted);
}

#[test]
fn test_continuance_sets_up_loop() {
    let mut msi = MSI::new();
    evaluate_rite(&RiteNode::Continuance(3), &mut msi).unwrap();
    assert_eq!(msi.registers[7], 3);
    assert_eq!(msi.loop_stack.len(), 1);
}

#[test]
fn test_sanctify_suffix_boosts_purity() {
    let mut msi = MSI::new();
    let before = msi.purity;
    apply_suffix(&mut msi, RiteSuffix::Sanctify).unwrap();
    assert!(msi.purity > before);
}

#[test]
fn test_bind_suffix_stores_register() {
    let mut msi = MSI::new();
    msi.registers[0] = 42;
    apply_suffix(&mut msi, RiteSuffix::Bind(3)).unwrap();
    assert_eq!(msi.registers[3], 42);
}

#[test]
fn test_unleash_suffix_adds_corruption() {
    let mut msi = MSI::new();
    msi.registers[0] = 0; // block 0
    apply_suffix(&mut msi, RiteSuffix::Unleash).unwrap();
    assert!(msi.corruption > 0);
}
