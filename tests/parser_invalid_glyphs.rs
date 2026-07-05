/// Invalid glyph tests — scrapcode detection on bad input.
use lingua_technis::compiler::parse;

#[test]
fn test_unknown_single_char() {
    assert!(parse("X 01010101").is_err());
}

#[test]
fn test_unknown_multi_char() {
    assert!(parse("ABC 01010101").is_err());
}

#[test]
fn test_empty_line_is_skipped() {
    let result = parse("  \n# comment\n⊘");
    assert!(result.is_ok());
}

#[test]
fn test_bad_suffix_rejected() {
    // Unknown 3-char suffix is treated as payload (not rejected at parser level).
    // Scrapcode detection happens at runtime when payload is malformed.
    let result = parse("◊●◊ 01000001 ◊◊◊");
    // The payload becomes "01000001 ◊◊◊" which has spaces — malformed.
    assert!(result.is_err());
}

#[test]
fn test_stray_macro_glyph() {
    // ⌬ without proper 3-char sequence → unknown glyph
    let result = parse("⌬ 01000001");
    assert!(result.is_err());
}

#[test]
fn test_unicode_garbage() {
    assert!(parse("λμν 01010101").is_err());
}
