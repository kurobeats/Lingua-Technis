/// Integration test — purification.ltp
use lingua_technis::compiler::compile;

#[test]
fn test_purification_ritual_cleanses() {
    let source = "\
◊●◊ 01010000_01110101_01110010_01101001_01100110_01111001 ▣▢▣
⌬◊⌬ 11110000_00001111 ▣▢▣\
";
    let msi = compile(source).unwrap();
    // Revelation writes 6 bytes → +6 corruption from sanctified writes
    // 6x sanctify: -12 corruption → net 0 (floor)
    // Purification 0xF00F: -30 corruption (already 0) = 0
    assert_eq!(msi.corruption, 0);
    // Purity: 200 + 1 + 3 (revelation+sanctify per byte? no, once per statement)
    // Line 1: +1 (rev) +3 (sanctify) = +4 → 204
    // Line 2: +10 (ritual purify) +3 (sanctify) = +13 → 217
    assert_eq!(msi.purity, 217);
}

#[test]
fn test_catastrophic_purge_code() {
    let mut msi = lingua_technis::runtime::msi::MSI::new();
    msi.corruption = 50;
    msi.purify(0xFF00).unwrap();
    assert_eq!(msi.corruption, 40); // -10
    assert_eq!(msi.purity, 205); // +5 from base 200
}
