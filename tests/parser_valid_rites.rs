/// Valid glyph sequences for all 10 Rite-Classes.
use lingua_technis::compiler::parse;

#[test]
fn test_all_valid_glyphs_parse() {
    assert!(parse("◊●◊ 01000001 ▣▢▣").is_ok());        // Revelation
    assert!(parse("▣◊▣ 00000001 ▣▢▣").is_ok());        // Decision
    assert!(parse("⌬⌬⌬ 00000000_00101010 ▣▢▣").is_ok()); // Binding
    assert!(parse("◌▢◌ 0001_00001010 ▣▢▣").is_ok());    // Invocation
    assert!(parse("●◊● 00000000_00000001 ▣▢▣").is_ok()); // Calculation
    assert!(parse("⌬◊⌬ 11110000_00001111 ▣▢▣").is_ok()); // Purification
    assert!(parse("▢▢▢ 00000011 ▣▢▣").is_ok());        // Continuance
    assert!(parse("●●◊").is_ok());                       // Termination
    assert!(parse("⌬⌬◊ 01000001 ▣▢▣\n●●◊ 00000000 ▣▢▣").is_ok()); // MacroDefinition + close
    assert!(parse("◌◊◌ 00001111 ▣▢▣").is_ok());         // MacroInvocation
}

#[test]
fn test_each_suffix_with_glyph() {
    assert!(parse("◊●◊ 01000001 ▣▢▣").is_ok()); // Sanctify
    assert!(parse("◊●◊ 01000001 ⌖◊⌖").is_ok()); // Bind
    assert!(parse("◊●◊ 01000001 ●●●").is_ok());  // Unleash
    assert!(parse("◊●◊ 01000001").is_ok());       // No suffix
}

#[test]
fn test_legacy_glyphs_still_work() {
    assert!(parse("◊ 01000001+").is_ok());
    assert!(parse("⊕ 00000000_00000001").is_ok());
    assert!(parse("⊘").is_ok());
}
