use lingua_technis::macros::definition::{Macro, MacroRegistry};
use lingua_technis::macros::executor::{can_invoke, execute_macro, validate_macro};
use lingua_technis::parser::ast::RiteNode;
use lingua_technis::runtime::msi::MSI;

#[test]
fn test_macro_definition() {
    let m = Macro::new(1, vec![]);
    assert_eq!(m.id, 1);
    assert!(m.is_empty());
}

#[test]
fn test_macro_with_body() {
    let m = Macro::new(1, vec![RiteNode::Binding(42), RiteNode::Termination]);
    assert_eq!(m.len(), 2);
    assert!(!m.is_empty());
}

#[test]
fn test_macro_registry_register() {
    let mut reg = MacroRegistry::new();
    reg.register(Macro::new(1, vec![RiteNode::Termination]));
    assert_eq!(reg.count(), 1);
}

#[test]
fn test_macro_registry_lookup() {
    let mut reg = MacroRegistry::new();
    reg.register(Macro::new(1, vec![RiteNode::Binding(10)]));
    assert!(reg.lookup(1).is_some());
    assert!(reg.lookup(2).is_none());
}

#[test]
fn test_macro_registry_remove() {
    let mut reg = MacroRegistry::new();
    reg.register(Macro::new(1, vec![]));
    assert_eq!(reg.count(), 1);
    let removed = reg.remove(1);
    assert!(removed.is_some());
    assert_eq!(reg.count(), 0);
}

#[test]
fn test_macro_registry_overwrite() {
    let mut reg = MacroRegistry::new();
    reg.register(Macro::new(1, vec![RiteNode::Binding(1)]));
    reg.register(Macro::new(1, vec![RiteNode::Binding(2)]));
    assert_eq!(reg.count(), 1);
    // The second register overwrites the first
}

#[test]
fn test_execute_macro_basic() {
    let mut msi = MSI::new();
    let mut reg = MacroRegistry::new();
    reg.register(Macro::new(
        1,
        vec![RiteNode::Binding(42), RiteNode::Termination],
    ));
    execute_macro(&mut msi, 1, &reg).unwrap();
    assert_eq!(msi.registers[0], 42);
    assert!(msi.halted);
}

#[test]
fn test_execute_macro_purity_check() {
    let mut msi = MSI::new();
    msi.purity = 5; // below default required_purity of 10
    let mut reg = MacroRegistry::new();
    reg.register(Macro::new(1, vec![RiteNode::Termination]));
    assert!(execute_macro(&mut msi, 1, &reg).is_err());
}

#[test]
fn test_execute_macro_not_found() {
    let mut msi = MSI::new();
    let reg = MacroRegistry::new();
    assert!(execute_macro(&mut msi, 99, &reg).is_err());
}

#[test]
fn test_can_invoke() {
    let mut msi = MSI::new();
    let mut reg = MacroRegistry::new();
    reg.register(Macro::new(1, vec![]));
    assert!(can_invoke(&msi, &reg, 1));
    msi.purity = 5;
    assert!(!can_invoke(&msi, &reg, 1));
}

#[test]
fn test_validate_macro_empty_fails() {
    let reg = MacroRegistry::new();
    assert!(validate_macro(&[], &reg).is_err());
}

#[test]
fn test_validate_macro_valid() {
    let reg = MacroRegistry::new();
    assert!(validate_macro(&[RiteNode::Binding(1)], &reg).is_ok());
}
