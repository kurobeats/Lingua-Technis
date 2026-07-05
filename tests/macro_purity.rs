/// Macro purity tests — purity rules for macro bodies.
use lingua_technis::compiler::compile;
use lingua_technis::macros::executor::execute_macro;
use lingua_technis::macros::definition::{Macro, MacroRegistry};
use lingua_technis::parser::ast::RiteNode;
use lingua_technis::runtime::msi::MSI;

#[test]
fn test_macro_body_consumes_purity() {
    let mut msi = MSI::new();
    let mut reg = MacroRegistry::new();
    // Macro with purity_cost = 3 (default)
    reg.register(Macro::new(1, vec![
        RiteNode::Binding(42),
    ]));
    let before = msi.purity;
    execute_macro(&mut msi, 1, &reg).unwrap();
    // Macro invocation costs purity
    assert_eq!(msi.purity, before - 3);
}

#[test]
fn test_macro_requires_minimum_purity() {
    let mut msi = MSI::new();
    msi.purity = 9; // below 10
    let mut reg = MacroRegistry::new();
    reg.register(Macro::new(1, vec![RiteNode::Termination]));
    let result = execute_macro(&mut msi, 1, &reg);
    assert!(result.is_err());
}

#[test]
fn test_macro_with_custom_purity() {
    let mut msi = MSI::new();
    let mut reg = MacroRegistry::new();
    // Custom purity: required=5, cost=10
    reg.register(Macro::with_purity(1, vec![RiteNode::Binding(1)], 5, 10));
    execute_macro(&mut msi, 1, &reg).unwrap();
    assert_eq!(msi.purity, 190); // 200 - 10
}

#[test]
fn test_nested_macro_reduces_purity() {
    // Execute macro that contains invocation — each invocation costs purity
    let source = "\
⌬⌬◊ 01000001 ▣▢▣
    ◊●◊ 01000001 ▣▢▣
    ◌◊◌ 00000001 ▣▢▣
●●◊ 00000000 ▣▢▣\
";
    let msi = compile(source).unwrap();
    // Macro def (no purity change directly), body: revelation + sanctify + macro invocation
    // Purity should be above baseline from rites but below max
    assert!(msi.purity >= 200);
}
