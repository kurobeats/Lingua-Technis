/// Macro definition tests — ⌬⌬◊ enforcement and structure.
use lingua_technis::compiler::parse;
use lingua_technis::macros::definition::{Macro, MacroRegistry};
use lingua_technis::parser::ast::RiteNode;

#[test]
fn test_macro_definition_glyph_enforced() {
    // Valid: ⌬⌬◊ with name and sanctify
    let source = "\
⌬⌬◊ 01000001 ▣▢▣
●●◊ 00000000 ▣▢▣\
";
    let program = parse(source).unwrap();
    assert_eq!(program.len(), 2);
    assert!(matches!(program[0].rite, RiteNode::MacroDefinition { .. }));
    assert!(matches!(program[1].rite, RiteNode::MacroEnd));
}

#[test]
fn test_macro_unclosed_rejected() {
    let source = "\
⌬⌬◊ 01000001 ▣▢▣
    ◊●◊ 01000010 ▣▢▣\
";
    let result = parse(source);
    assert!(result.is_err());
}

#[test]
fn test_macro_registry_store_and_lookup() {
    let mut reg = MacroRegistry::new();
    reg.register(Macro::new(1, vec![RiteNode::Binding(42)]));
    assert!(reg.lookup(1).is_some());
    assert_eq!(reg.lookup(1).unwrap().body[0], RiteNode::Binding(42));
}

#[test]
fn test_macro_registry_overwrite() {
    let mut reg = MacroRegistry::new();
    reg.register(Macro::new(1, vec![RiteNode::Binding(1)]));
    reg.register(Macro::new(1, vec![RiteNode::Binding(2)]));
    // Should have overwritten
    assert_eq!(reg.lookup(1).unwrap().body[0], RiteNode::Binding(2));
}

#[test]
fn test_macro_registry_clear() {
    let mut reg = MacroRegistry::new();
    reg.register(Macro::new(1, vec![]));
    reg.clear();
    assert_eq!(reg.count(), 0);
}
