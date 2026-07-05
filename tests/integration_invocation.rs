/// Integration test — invocation.ltp (Seal spirit)
use lingua_technis::compiler::compile;

#[test]
fn test_invocation_seal_spirit() {
    let source = "◌▢◌ 0011_00001010_00000011 ▣▢▣";
    let msi = compile(source).unwrap();
    // Spirit 3 = Seal. Params [10, 3]. Writes to memory at R0 (default 0).
    // R2 gets count = 2
    assert_eq!(msi.memory[0], 10);
    assert_eq!(msi.memory[1], 3);
    assert_eq!(msi.registers[2], 2);
}

#[test]
fn test_invocation_echo_spirit() {
    let source = "◌▢◌ 0001_00101010 ▣▢▣";
    let msi = compile(source).unwrap();
    // Spirit 1 = Echo. R0 gets first param byte = 42
    assert_eq!(msi.registers[0], 42);
}
