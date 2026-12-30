/// Macro invocation tests — ◌◊◌ execution.
use lingua_technis::compiler::compile;
use lingua_technis::macros::definition::{Macro, MacroRegistry};
use lingua_technis::macros::executor::{can_invoke, execute_macro};
use lingua_technis::parser::ast::RiteNode;
use lingua_technis::runtime::msi::MSI;

#[test]
fn test_macro_invocation_sets_r0() {
    // v0.2: invocation executes the defined body (here binding 15),
    // rather than merely recording the macro id in R0.
    let source = "⌬⌬◊ 00001111 ▣▢▣\n⌬⌬⌬ 00000000_00001111 ▣▢▣\n●●◊ 00000000 ▣▢▣\n◌◊◌ 00001111 ▣▢▣";
    let msi = compile(source).unwrap();
    assert_eq!(msi.registers[0], 15);
}

#[test]
fn test_execute_macro_via_registry() {
    let mut msi = MSI::new();
    let mut reg = MacroRegistry::new();
    reg.register(Macro::new(
        1,
        vec![RiteNode::Binding(99), RiteNode::Termination],
    ));
    execute_macro(&mut msi, 1, &reg).unwrap();
    assert_eq!(msi.registers[0], 99);
    assert!(msi.halted);
}

#[test]
fn test_execute_macro_insufficient_purity() {
    let mut msi = MSI::new();
    msi.purity = 5; // below default required_purity=10
    let mut reg = MacroRegistry::new();
    reg.register(Macro::new(1, vec![RiteNode::Termination]));
    assert!(execute_macro(&mut msi, 1, &reg).is_err());
}

#[test]
fn test_can_invoke_check() {
    let mut msi = MSI::new();
    let mut reg = MacroRegistry::new();
    reg.register(Macro::new(1, vec![]));
    assert!(can_invoke(&msi, &reg, 1));
    msi.purity = 5;
    assert!(!can_invoke(&msi, &reg, 1));
}

#[test]
fn test_macro_not_found() {
    let mut msi = MSI::new();
    let reg = MacroRegistry::new();
    assert!(execute_macro(&mut msi, 99, &reg).is_err());
}
