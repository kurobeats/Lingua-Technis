/// Integration test — macro definition and invocation
use lingua_technis::compiler::{compile, parse};
use lingua_technis::runtime::msi::MSI;

#[test]
fn test_macro_definition_end_to_end() {
    // This program defines a macro then the macro end closes it.
    // No macro invocation — just validates parsing and execution.
    let source = "\
⌬⌬◊ 01010010_01001001_01010100_01000101 ▣▢▣
    ◊●◊ 01010011 ▣▢▣
●●◊ 00000000 ▣▢▣\
";
    let msi = compile(source).unwrap();
    // Macro definition body: 1 revelation of 'S' (0x53)
    assert_eq!(msi.memory[0], b'S');
    // Macro definition doesn't halt
    assert!(!msi.halted);
}

#[test]
fn test_macro_definition_unclosed_is_error() {
    let source = "\
⌬⌬◊ 01010010 ▣▢▣
    ◊●◊ 01010011 ▣▢▣\
";
    let result = parse(source);
    assert!(result.is_err());
}

#[test]
fn test_macro_invocation_basic() {
    let source = "◌◊◌ 1110_00000001 ▣▢▣";
    let msi = compile(source).unwrap();
    // Macro invocation stores the ID in R0
    assert_eq!(msi.registers[0], 0x0E); // 1110 = 14
}

#[test]
fn test_macro_body_purity_effect() {
    let mut msi = MSI::new();
    // Simulate a macro body with 3 rites
    let source = "\
⌬⌬◊ 01000001 ▣▢▣
    ◊●◊ 01000001 ▣▢▣
    ◊●◊ 01000010 ▣▢▣
    ◊●◊ 01000011 ▣▢▣
●●◊ 00000000 ▣▢▣\
";
    let msi = compile(source).unwrap();
    // Each line with ▣▢▣ adds +3 purity (sanctify suffix)
    // Lines 1-5 all have sanctify: 5 × 3 = +15
    // Body revelations also add +1 each: 3 × 1 = +3
    // Total: 200 + 15 + 3 = 218
    assert_eq!(msi.purity, 218);
    assert_eq!(msi.corruption, 0);
}
