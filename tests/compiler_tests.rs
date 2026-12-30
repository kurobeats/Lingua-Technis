use lingua_technis::compiler::{compile, execute, parse};
use lingua_technis::runtime::msi::MSI;

#[test]
fn test_compile_empty() {
    let msi = compile("").unwrap();
    assert_eq!(msi.purity, 200);
    assert!(!msi.halted);
}

#[test]
fn test_compile_revelation() {
    let msi = compile("◊ 01000001+").unwrap();
    // Revealed 'A' at R0=0 address
    assert_eq!(msi.memory[0], 65);
    assert!(msi.purity > 200);
}

#[test]
fn test_compile_binding() {
    let msi = compile("◎ 00000000_00101010").unwrap();
    assert_eq!(msi.registers[0], 42);
}

#[test]
fn test_compile_termination() {
    let msi = compile("⊘").unwrap();
    assert!(msi.halted);
}

#[test]
fn test_compile_multiple_rites() {
    let source = "\
◎ 00000000_00000101~1
◎ 00000000_00000011~2
⊕ 00000001_00000010
⊘\
";
    let msi = compile(source).unwrap();
    // R0=5 stored in R1, R0=3 stored in R2, then R0 = R1 + R2 = 5 + 3 = 8
    assert_eq!(msi.registers[0], 8);
    assert!(msi.halted);
}

#[test]
fn test_compile_decision_no_branch() {
    let source = "\
◎ 00000000_00000000
◆ 00000001
◎ 00000000_00101010
⊘\
";
    let msi = compile(source).unwrap();
    // R0=0, so no branch. Next: R0=42, then halt.
    assert_eq!(msi.registers[0], 42);
}

#[test]
fn test_compile_decision_branch() {
    let source = "\
◎ 00000000_00000001
◆ 00000001
◎ 00000000_00101010
⊘\
";
    let msi = compile(source).unwrap();
    // R0=1, branch skips 1 rite (the R0=42), goes straight to halt.
    assert_eq!(msi.registers[0], 1);
}

#[test]
fn test_compile_purification() {
    let mut msi = MSI::new();
    msi.corruption = 10;
    let program = parse("✦ 00000000_00000000").unwrap();
    execute(&program, &mut msi).unwrap();
    assert_eq!(msi.corruption, 5);
}

#[test]
fn test_compile_with_comments() {
    let source = "\
# This is a comment
◎ 00000000_00000101
# Another comment
⊘\
";
    let msi = compile(source).unwrap();
    assert_eq!(msi.registers[0], 5);
    assert!(msi.halted);
}

#[test]
fn test_compile_invocation() {
    let source = "⬡ 00000001_00001010_00010100\n⊘";
    let msi = compile(source).unwrap();
    // Echo spirit returns params, result is Blessing — no register change
    // Just ensure it doesn't error
    assert!(msi.halted);
}

#[test]
fn test_compile_scrapcode_detection() {
    // Malformed payload should error
    let result = compile("◊ 01XX0101+");
    assert!(result.is_err());
}

#[test]
fn test_compile_unknown_glyph() {
    let result = compile("A 01010101");
    assert!(result.is_err());
}

#[test]
fn test_compile_sanctify_suffix() {
    let msi = compile("◎ 00000000_00000001+").unwrap();
    // Binding with Sanctify: +1 purity
    assert_eq!(msi.purity, 203);
}

#[test]
fn test_parse_and_execute_separate() {
    let source = "◎ 00000000_00101010\n⊘";
    let program = parse(source).unwrap();
    assert_eq!(program.len(), 2);

    let mut msi = MSI::new();
    execute(&program, &mut msi).unwrap();
    assert_eq!(msi.registers[0], 42);
    assert!(msi.halted);
}
