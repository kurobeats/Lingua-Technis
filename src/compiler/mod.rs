/// Lingua-Technis compiler pipeline.
///
/// Lex → Parse → AST → Semantic evaluation → MSI runtime execution.

pub mod cli;

use crate::parser::ast::{GlyphNode, RiteNode, RiteSuffix, Program};
use crate::parser::binary_decoder::decode_binary;
use crate::parser::glyph_lexer::{lex_glyph_seq, lex_suffix_seq, canonicalize_suffix, Glyph};
use crate::parser::scrapcode_error::ScrapcodeError;
use crate::runtime::msi::MSI;
use crate::scrapcode::detector::detect_corruption;
use crate::semantics::rites::evaluate_rite;
use crate::semantics::suffix::apply_suffix;

/// Compile and execute a Lingua-Technis source string.
///
/// Full pipeline:
/// 1. Tokenize source into glyph+payload lines
/// 2. Parse into AST (Vec<GlyphNode>)
/// 3. Evaluate each node against MSI runtime
pub fn compile(source: &str) -> Result<MSI, ScrapcodeError> {
    let program = parse(source)?;
    let mut msi = MSI::new();
    execute(&program, &mut msi)?;
    Ok(msi)
}

/// Parse a source string into a Program (AST).
/// Also enforces macro glyph pairing (⌬⌬◊ … ●●◊).
pub fn parse(source: &str) -> Result<Program, ScrapcodeError> {
    let mut program = Vec::new();
    let mut macro_depth: i32 = 0;

    for line in source.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        // Enforce: ⌬ alone (without ⌬⌬◊ sequence) is invalid
        if line.contains('⌬') {
            // Check for invalid partial macros
            let chars: Vec<char> = line.chars().filter(|c| !c.is_whitespace()).collect();
            // Detect single ⌬ or ⌬◊ or ◊⌬ (invalid)
            for window in chars.windows(2) {
                if (window[0] == '⌬' && window[1] != '⌬' && window[1] != '◊')
                    || (window[0] != '⌬' && window[0] != '◊' && window[1] == '⌬')
                {
                    if !chars.windows(3).any(|w| w == ['⌬', '⌬', '◊'] || w == ['⌬', '◊', '⌬'] || w == ['⌬', '⌬', '⌬']) {
                        // Stray ⌬ without being part of a valid 3-char macro glyph
                        // Will be caught by lexer as UnknownGlyph
                    }
                }
            }
        }

        if let Some(node) = parse_line(line)? {
            match &node.rite {
                RiteNode::MacroDefinition { .. } => macro_depth += 1,
                RiteNode::MacroEnd => macro_depth -= 1,
                _ => {}
            }
            program.push(node);
        }
    }

    // Unclosed macro definition
    if macro_depth != 0 {
        return Err(ScrapcodeError::Quarantined(format!(
            "Unclosed macro definition: {} unclosed",
            macro_depth
        )));
    }

    Ok(program)
}

/// Parse a single line into a GlyphNode.
///
/// Format: `<3-char-glyph> <payload> <3-char-suffix>`
/// Legacy format: `<single-char> <payload> <suffix>` also supported.
fn parse_line(line: &str) -> Result<Option<GlyphNode>, ScrapcodeError> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }

    // Try multi-char glyph first
    let (glyph, glyph_len) = lex_glyph_seq(trimmed)?;

    // Extract the glyph text to compute rest offset
    let glyph_chars: Vec<char> = trimmed.chars().take(glyph_len).collect();
    let glyph_byte_len: usize = glyph_chars.iter().map(|c| c.len_utf8()).sum();
    let rest = trimmed[glyph_byte_len..].trim();

    // Extract payload and suffix (multi-char or legacy)
    let (payload_str, suffix) = split_payload_suffix_v2(rest);

    // Detect corruption in payload
    let corruption_delta = detect_corruption(&format!("{:?}", glyph), payload_str);
    if corruption_delta > 20 {
        return Err(ScrapcodeError::CorruptedPayload {
            glyph: format!("{:?}", glyph),
            delta: corruption_delta,
        });
    }

    // Build the rite node
    let rite = build_rite_node(&glyph, payload_str)?;
    let suffix = canonicalize_suffix(suffix);

    Ok(Some(GlyphNode { rite, suffix }))
}

/// Build a RiteNode from a Glyph and payload string.
fn build_rite_node(glyph: &Glyph, payload_str: &str) -> Result<RiteNode, ScrapcodeError> {
    match glyph {
        Glyph::Revelation => {
            let bytes = decode_binary(payload_str)?;
            Ok(RiteNode::Revelation(bytes))
        }
        Glyph::Decision => {
            let offset = if payload_str.is_empty() {
                1
            } else {
                crate::parser::binary_decoder::parse_numeric(payload_str)?
            };
            Ok(RiteNode::Decision(offset))
        }
        Glyph::Binding => {
            let value = if payload_str.is_empty() {
                0
            } else {
                crate::parser::binary_decoder::decode_u16(payload_str)?
            };
            Ok(RiteNode::Binding(value))
        }
        Glyph::Invocation => {
            let bytes = decode_binary(payload_str)?;
            let id = bytes.first().copied().unwrap_or(0);
            let params = if bytes.len() > 1 {
                bytes[1..].to_vec()
            } else {
                vec![]
            };
            Ok(RiteNode::Invocation { id, params })
        }
        Glyph::Calculation => {
            let bytes = decode_binary(payload_str)?;
            let a = bytes.first().copied().unwrap_or(0);
            let b = bytes.get(1).copied().unwrap_or(1);
            Ok(RiteNode::Calculation { a, b })
        }
        Glyph::Continuance => {
            let n = if payload_str.is_empty() {
                1
            } else {
                crate::parser::binary_decoder::parse_numeric(payload_str)?
            };
            Ok(RiteNode::Continuance(n))
        }
        Glyph::Purification => {
            let code = if payload_str.is_empty() {
                0x0000
            } else {
                crate::parser::binary_decoder::decode_u16(payload_str)?
            };
            Ok(RiteNode::Purification(code))
        }
        Glyph::Termination => {
            // ●●◊ with payload 00000000 → MacroEnd (spec §7)
            // ●●◊ without payload or other payload → Termination (spec §3.8)
            if payload_str == "00000000" {
                Ok(RiteNode::MacroEnd)
            } else {
                Ok(RiteNode::Termination)
            }
        }
        Glyph::MacroDefinition => {
            let bytes = decode_binary(payload_str)?;
            let id = bytes.first().copied().unwrap_or(0);
            let name = if bytes.len() > 1 {
                bytes[1..].to_vec()
            } else {
                bytes.to_vec()
            };
            Ok(RiteNode::MacroDefinition { id, name })
        }
        Glyph::MacroInvocation => {
            let id = if payload_str.is_empty() {
                0
            } else {
                crate::parser::binary_decoder::parse_numeric(payload_str)?
            };
            Ok(RiteNode::MacroInvocation(id))
        }
    }
}

/// Split rest into (payload, suffix). Supports multi-char 3-glyph suffixes and legacy ASCII.
fn split_payload_suffix_v2(rest: &str) -> (&str, RiteSuffix) {
    let rest = rest.trim();
    if rest.is_empty() {
        return ("", RiteSuffix::None);
    }

    // Try 3-char suffix at the end
    if let Some((suffix, suffix_chars)) = lex_suffix_seq(rest) {
        // Compute byte length of last `suffix_chars` characters
        let total_chars: Vec<char> = rest.chars().collect();
        if total_chars.len() >= suffix_chars {
            let keep_chars = total_chars.len() - suffix_chars;
            let byte_len: usize = total_chars[..keep_chars].iter().map(|c| c.len_utf8()).sum();
            return (&rest[..byte_len].trim(), suffix);
        }
    }

    // Legacy single-char suffix (backward compat)
    let chars: Vec<char> = rest.chars().collect();
    let n = chars.len();

    // Check for ~N pattern (tilde + digit at end)
    if n >= 2 && chars[n - 2] == '~' && chars[n - 1].is_ascii_digit() {
        let reg = chars[n - 1].to_digit(10).unwrap() as u8;
        let byte_len: usize = chars[..n - 2].iter().map(|c| c.len_utf8()).sum();
        return (&rest[..byte_len].trim(), RiteSuffix::Bind(reg));
    }

    let last_char = chars[n - 1];
    match last_char {
        '+' | '!' | '~' => {
            let byte_len = rest.len() - last_char.len_utf8();
            let suffix = match last_char {
                '+' => RiteSuffix::LegacySanctify,
                '!' => RiteSuffix::LegacyUnleash,
                '~' => RiteSuffix::LegacyBind,
                _ => unreachable!(),
            };
            (&rest[..byte_len].trim(), suffix)
        }
        _ => (rest, RiteSuffix::None),
    }
}

/// Execute a parsed program against an MSI.
pub fn execute(program: &Program, msi: &mut MSI) -> Result<(), ScrapcodeError> {
    while msi.pc < program.len() && !msi.halted && !msi.quarantined {
        let node = &program[msi.pc];
        let suffix = node.suffix;

        evaluate_rite(&node.rite, msi)?;

        // Handle loop continuance
        if let RiteNode::Continuance(_n) = &node.rite {
            if msi.registers[7] > 0 {
                msi.registers[7] -= 1;
                if let Some(&loop_pc) = msi.loop_stack.last() {
                    msi.pc = loop_pc;
                    continue;
                }
            } else {
                msi.loop_stack.pop();
            }
        }

        // Handle decision branches
        if let RiteNode::Decision(_) = &node.rite {
            // PC already updated by decide()
        } else if !matches!(&node.rite, RiteNode::Continuance(_)) {
            msi.pc += 1;
        }

        // Apply suffix
        apply_suffix(msi, suffix)?;

        // Handle continuance increment (if not already jumped)
        if matches!(&node.rite, RiteNode::Continuance(_)) {
            if msi.registers[7] == 0 {
                msi.pc += 1;
            }
        }

        // Check corruption threshold
        msi.check_corruption()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compile_empty() {
        let msi = compile("").unwrap();
        assert_eq!(msi.purity, 200);
    }

    #[test]
    fn test_parse_revelation() {
        let program = parse("◊ 01000001+").unwrap();
        assert_eq!(program.len(), 1);
        assert_eq!(program[0].suffix, RiteSuffix::Sanctify);
    }

    #[test]
    fn test_parse_termination() {
        let program = parse("⊘").unwrap();
        assert_eq!(program.len(), 1);
        assert!(matches!(program[0].rite, RiteNode::Termination));
    }

    #[test]
    fn test_compile_revelation() {
        let msi = compile("◊ 01000001+").unwrap();
        assert!(msi.purity > 100); // sanctify boosted
        assert_eq!(msi.memory[0], 65); // 'A'
    }

    #[test]
    fn test_compile_binding() {
        let msi = compile("◎ 00000000_00101010").unwrap();
        assert_eq!(msi.registers[0], 42);
    }

    #[test]
    fn test_compile_decision() {
        let mut msi = MSI::new();
        msi.registers[0] = 1;
        let program = parse("◆ 00000010").unwrap();
        execute(&program, &mut msi).unwrap();
        assert_eq!(msi.pc, 3);
    }

    #[test]
    fn test_compile_calculation() {
        let mut msi = MSI::new();
        msi.registers[0] = 5;
        msi.registers[1] = 3;
        let program = parse("⊕ 00000000_00000001").unwrap();
        execute(&program, &mut msi).unwrap();
        assert_eq!(msi.registers[0], 8);
    }

    #[test]
    fn test_compile_continuance() {
        let mut msi = MSI::new();
        let program = parse("↻ 00000011").unwrap();
        execute(&program, &mut msi).unwrap();
        // Loop counting in R7
        assert_eq!(msi.registers[7], 0); // decremented to 0 after 3 iterations
    }

    #[test]
    fn test_skip_comments() {
        let program = parse("# This is a comment\n⊘").unwrap();
        assert_eq!(program.len(), 1);
    }
}
