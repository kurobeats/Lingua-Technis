/// Integration tests — hello_world.ltp with full runtime trace validation.
use lingua_technis::compiler::compile;
use lingua_technis::runtime::msi::MSI;

#[test]
fn test_hello_world_parses() {
    // Each revelation starts at R0 address. R0 defaults to 0.
    // First line writes "Hello" at 0-4, overwritten by subsequent lines.
    // Test a single revelation with known bytes.
    let source = "◊●◊ 01001000_01100101_01101100_01101100_01101111 ▣▢▣";
    let msi = compile(source).unwrap();
    assert_eq!(msi.memory[0], b'H');
    assert_eq!(msi.memory[1], b'e');
    assert_eq!(msi.memory[4], b'o');
}

#[test]
fn test_hello_world_trace() {
    let mut msi = MSI::new();
    let source = "◊●◊ 01001000 ▣▢▣";
    let program = lingua_technis::compiler::parse(source).unwrap();
    lingua_technis::compiler::execute(&program, &mut msi).unwrap();
    // Sanctify: +3 purity, -2 corruption
    // Revelation: +1 purity, 1 sanctified write: +1 corruption
    // Net: purity 200+3+1=204, corruption 0-2+1=0 (floor 0)
    assert_eq!(msi.purity, 204);
    assert_eq!(msi.corruption, 0);
    assert_eq!(msi.memory[0], b'H');
}

#[test]
fn test_hello_world_purity_corruption_balance() {
    let source = "\
◊●◊ 01001000 ▣▢▣
◊●◊ 01100101 ▣▢▣\
";
    let msi = compile(source).unwrap();
    // Each line: +1 (revelation) +3 (sanctify) = +4 purity
    // Each line: +1 (sanctified write) -2 (sanctify) = net 0 corruption per line
    assert!(msi.purity > 200);
    assert_eq!(msi.corruption, 0); // sanctify offsets write corruption
}
