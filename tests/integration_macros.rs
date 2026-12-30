/// Integration test — macro definition and invocation
///
/// v0.2 semantics (bug fix): a macro definition body is NOT executed
/// where it stands; it runs when invoked. Previously the body ran
/// inline and invocation merely stored the macro id in R0.
use lingua_technis::compiler::{compile, parse};

#[test]
fn test_macro_definition_end_to_end() {
    // Define macro 'R' (0x52) revealing 'S', then invoke it.
    let source = "\
⌬⌬◊ 01010010_01001001_01010100_01000101 ▣▢▣
    ◊●◊ 01010011 ▣▢▣
●●◊ 00000000 ▣▢▣
◌◊◌ 01010010 ▣▢▣
";
    let msi = compile(source).unwrap();
    assert_eq!(msi.memory[0], b'S');
    assert!(!msi.halted);
}

#[test]
fn test_macro_definition_body_not_executed_until_invoked() {
    let source = "\
⌬⌬◊ 01010010_01001001_01010100_01000101 ▣▢▣
    ◊●◊ 01010011 ▣▢▣
●●◊ 00000000 ▣▢▣
";
    let msi = compile(source).unwrap();
    assert_eq!(msi.memory[0], 0, "definition body must be skipped");
    assert!(!msi.halted);
}

#[test]
fn test_macro_definition_unclosed_is_error() {
    let source = "\
⌬⌬◊ 01010010 ▣▢▣
    ◊●◊ 01010011 ▣▢▣
";
    let result = parse(source);
    assert!(result.is_err());
}

#[test]
fn test_macro_invocation_basic() {
    // Define macro 14 binding 42, invoke it: R0 becomes 42.
    let source = "\
⌬⌬◊ 00001110 ▣▢▣
    ⌬⌬⌬ 00000000_00101010 ▣▢▣
●●◊ 00000000 ▣▢▣
◌◊◌ 1110_00000001 ▣▢▣
";
    let msi = compile(source).unwrap();
    assert_eq!(msi.registers[0], 42);
}

#[test]
fn test_macro_invocation_undefined_is_error() {
    let result = compile("◌◊◌ 1110_00000001 ▣▢▣");
    assert!(result.is_err());
}

#[test]
fn test_macro_body_purity_effect() {
    // Definition (skipped) + invocation of a 3-revelation body.
    // Sanctify suffixes that execute: definition line, invocation
    // line, 3 body lines, end line = 6 x +3 = +18. Revelations
    // +1 each = +3. Invocation purity cost -3. Total 200+18 = 218.
    let source = "\
⌬⌬◊ 01000001 ▣▢▣
    ◊●◊ 01000001 ▣▢▣
    ◊●◊ 01000010 ▣▢▣
    ◊●◊ 01000011 ▣▢▣
●●◊ 00000000 ▣▢▣
◌◊◌ 01000001 ▣▢▣
";
    let msi = compile(source).unwrap();
    assert_eq!(msi.purity, 218);
    assert_eq!(msi.corruption, 0);
}
