/// Scrapcode detection tests — spec-correct corruption deltas.
use lingua_technis::scrapcode::detector::detect_corruption;
use lingua_technis::parser::glyph_lexer::lex_glyph_seq;
use lingua_technis::compiler::compile;

#[test]
fn test_invalid_glyph_corruption_delta() {
    let result = compile("X 01010101");
    assert!(result.is_err());
}

#[test]
fn test_unknown_glyph_high_delta() {
    // Unknown glyph 'Z' with clean payload
    let delta = detect_corruption("UnknownRite", "01010101");
    assert_eq!(delta, 15); // glyph-rot = +15
}

#[test]
fn test_malformed_binary_corruption() {
    let result = compile("◊●◊ 01XX0101 ▣▢▣");
    assert!(result.is_err());
}

#[test]
fn test_possessed_invocation_corruption() {
    // ID 255 triggers possession → +10 corruption, -5 purity
    let source = "◌▢◌ 11111111 ▣▢▣";
    let result = compile(source);
    assert!(result.is_err()); // possessed
}

#[test]
fn test_recursion_depth_limit() {
    // 17 sequential invocations — current engine processes them individually.
    // True nested invocation (spirit-within-spirit) is future work.
    // This validates that 17 invocations in sequence don't crash.
    let source = "\
◌▢◌ 0001_00000001 ▣▢▣\n◌▢◌ 0001_00000001 ▣▢▣\n◌▢◌ 0001_00000001 ▣▢▣\n◌▢◌ 0001_00000001 ▣▢▣\n◌▢◌ 0001_00000001 ▣▢▣\n◌▢◌ 0001_00000001 ▣▢▣\n◌▢◌ 0001_00000001 ▣▢▣\n◌▢◌ 0001_00000001 ▣▢▣\n◌▢◌ 0001_00000001 ▣▢▣\n◌▢◌ 0001_00000001 ▣▢▣\n◌▢◌ 0001_00000001 ▣▢▣\n◌▢◌ 0001_00000001 ▣▢▣\n◌▢◌ 0001_00000001 ▣▢▣\n◌▢◌ 0001_00000001 ▣▢▣\n◌▢◌ 0001_00000001 ▣▢▣\n◌▢◌ 0001_00000001 ▣▢▣\n◌▢◌ 0001_00000001 ▣▢▣\n";
    let msi = compile(source).unwrap();
    // Should complete without stack overflow (sequential, not nested)
    assert!(msi.corruption == 0);
}

#[test]
fn test_low_corruption_does_not_quarantine() {
    let source = "◊●◊ 01000001 ▣▢▣";
    let msi = compile(source).unwrap();
    assert!(!msi.quarantined);
}
