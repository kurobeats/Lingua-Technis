/// Runtime Decision tests — conditional branching.
use lingua_technis::runtime::msi::MSI;

#[test]
fn test_decision_branches_when_r0_nonzero() {
    let mut msi = MSI::new();
    msi.registers[0] = 1;
    let branched = msi.decide(3);
    assert!(branched);
    assert_eq!(msi.pc, 4);
}

#[test]
fn test_decision_no_branch_when_r0_zero() {
    let mut msi = MSI::new();
    msi.registers[0] = 0;
    let branched = msi.decide(3);
    assert!(!branched);
    assert_eq!(msi.pc, 1);
}

#[test]
fn test_decision_with_negative_r0() {
    let mut msi = MSI::new();
    msi.registers[0] = -1;
    let branched = msi.decide(0);
    assert!(branched);
}

#[test]
fn test_decision_zero_offset() {
    let mut msi = MSI::new();
    msi.registers[0] = 42;
    msi.decide(0);
    assert_eq!(msi.pc, 1); // skip 0 = go to next instruction
}
