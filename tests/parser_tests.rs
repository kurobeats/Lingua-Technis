use lingua_technis::compiler::parse;
use lingua_technis::parser::ast::{RiteNode, RiteSuffix};
use lingua_technis::parser::binary_decoder::{decode_binary, decode_u16, parse_numeric};
use lingua_technis::parser::glyph_lexer::{Glyph, lex_glyph};

#[test]
fn test_glyph_lexer_valid() {
    assert!(lex_glyph('◊').is_ok());
    assert!(lex_glyph('◆').is_ok());
    assert!(lex_glyph('◎').is_ok());
    assert!(lex_glyph('⬡').is_ok());
    assert!(lex_glyph('⊕').is_ok());
    assert!(lex_glyph('↻').is_ok());
    assert!(lex_glyph('✦').is_ok());
    assert!(lex_glyph('⊘').is_ok());
}

#[test]
fn test_glyph_lexer_invalid() {
    assert!(lex_glyph('A').is_err());
    assert!(lex_glyph(' ').is_err());
}

#[test]
fn test_glyph_lexer_maps_correctly() {
    assert_eq!(lex_glyph('◊').unwrap(), Glyph::Revelation);
    assert_eq!(lex_glyph('⊘').unwrap(), Glyph::Termination);
    assert_eq!(lex_glyph('✦').unwrap(), Glyph::Purification);
}

#[test]
fn test_decode_binary_single_byte() {
    assert_eq!(decode_binary("01000001").unwrap(), vec![65]);
}

#[test]
fn test_decode_binary_empty() {
    assert_eq!(decode_binary("").unwrap(), vec![]);
}

#[test]
fn test_decode_binary_multiple() {
    assert_eq!(decode_binary("01000001_01000010").unwrap(), vec![65, 66]);
}

#[test]
fn test_decode_binary_malformed() {
    assert!(decode_binary("01XX0101").is_err());
    assert!(decode_binary("01").is_err());
}

#[test]
fn test_decode_u16() {
    assert_eq!(decode_u16("00000000_00101010").unwrap(), 42);
}

#[test]
fn test_parse_numeric() {
    assert_eq!(parse_numeric("0b1010").unwrap(), 10);
    assert_eq!(parse_numeric("00001010").unwrap(), 10);
}

#[test]
fn test_parse_full_line_revelation() {
    let program = parse("◊ 01000001+").unwrap();
    assert_eq!(program.len(), 1);
    assert_eq!(program[0].suffix, RiteSuffix::Sanctify);
    assert!(matches!(program[0].rite, RiteNode::Revelation(_)));
}

#[test]
fn test_parse_full_line_termination() {
    let program = parse("⊘").unwrap();
    assert_eq!(program.len(), 1);
    assert!(matches!(program[0].rite, RiteNode::Termination));
}

#[test]
fn test_parse_full_line_binding() {
    let program = parse("◎ 00000000_00101010").unwrap();
    assert_eq!(program.len(), 1);
    assert!(matches!(program[0].rite, RiteNode::Binding(42)));
}

#[test]
fn test_parse_comments_skipped() {
    let program = parse("# comment\n⊘\n# another comment").unwrap();
    assert_eq!(program.len(), 1);
}

#[test]
fn test_parse_binding_with_bind_suffix() {
    let program = parse("◎ 00000000_00000101~1").unwrap();
    assert_eq!(program.len(), 1);
    assert!(matches!(program[0].rite, RiteNode::Binding(5)));
    assert_eq!(program[0].suffix, RiteSuffix::Bind(1));
}

#[test]
fn test_parse_unleash_suffix() {
    let program = parse("◊ 01000001!").unwrap();
    assert_eq!(program.len(), 1);
    assert_eq!(program[0].suffix, RiteSuffix::Unleash);
}

#[test]
fn test_parse_calculation() {
    let program = parse("⊕ 00000000_00000001").unwrap();
    assert_eq!(program.len(), 1);
    assert!(matches!(
        program[0].rite,
        RiteNode::Calculation { a: 0, b: 1 }
    ));
}

#[test]
fn test_parse_continuance() {
    let program = parse("↻ 00000011").unwrap();
    assert_eq!(program.len(), 1);
    assert!(matches!(program[0].rite, RiteNode::Continuance(3)));
}

#[test]
fn test_parse_purification() {
    let program = parse("✦ 00000000_00000001").unwrap();
    assert_eq!(program.len(), 1);
    assert!(matches!(program[0].rite, RiteNode::Purification(1)));
}

#[test]
fn test_parse_invocation() {
    let program = parse("⬡ 00000001_00001010").unwrap();
    assert_eq!(program.len(), 1);
    match &program[0].rite {
        RiteNode::Invocation { id, params } => {
            assert_eq!(*id, 1);
            assert_eq!(*params, vec![10]);
        }
        _ => panic!("Expected Invocation"),
    }
}
