//! Readable assembly syntax (`.lta`) — the litany in plain speech.
//!
//! Every rite has a mnemonic; labels, comments, numbers (decimal,
//! `0x`, `0b`, negative), character literals and strings are
//! supported. Assembly assembles to the same `Program` as glyph
//! source, emits canonical glyph text, and glyph programs
//! disassemble back to assembly. Both directions round-trip.
//!
//! ```text
//! ; fib.lta — print the first ten Fibonacci numbers
//!         load  r1, 0
//!         load  r2, 1
//!         load  r3, 10
//! loop:   out   r1, num
//!         out   newline
//!         add   r4, r1, r2
//!         mov   r1, r2
//!         mov   r2, r4
//!         sub   r3, r3, 1
//!         jnz   loop
//!         halt
//! ```
//!
//! Suffixes trail the instruction: `@sanctify`, `@unleash`,
//! `@bind rN`. Constants: `.equ NAME, value`.

use std::collections::HashMap;

use crate::parser::ast::{
    AluOp, Cond, GlyphNode, Operand, Program, RiteNode, RiteSuffix, input_mode, output_mode,
};
use crate::parser::glyph_lexer::Glyph;
use crate::parser::scrapcode_error::ScrapcodeError;

fn err(line: usize, col: usize, message: impl Into<String>) -> ScrapcodeError {
    ScrapcodeError::Parse {
        line,
        col,
        message: message.into(),
    }
}

/// Strip a `;` or `#` comment, respecting string/char literals.
fn strip_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut in_string = false;
    let mut in_char = false;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' if in_string || in_char => i += 1,
            b'"' if !in_char => in_string = !in_string,
            b'\'' if !in_string => in_char = !in_char,
            b';' | b'#' if !in_string && !in_char => return line[..i].trim_end(),
            _ => {}
        }
        i += 1;
    }
    line.trim_end()
}

/// Split operands on commas, respecting string/char literals and [].
fn split_operands(text: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut in_string = false;
    let mut in_char = false;
    let mut depth = 0i32;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if in_string || in_char => {
                current.push(c);
                if let Some(next) = chars.next() {
                    current.push(next);
                }
            }
            '"' if !in_char => {
                in_string = !in_string;
                current.push(c);
            }
            '\'' if !in_string => {
                in_char = !in_char;
                current.push(c);
            }
            '[' if !in_string && !in_char => {
                depth += 1;
                current.push(c);
            }
            ']' if !in_string && !in_char => {
                depth -= 1;
                current.push(c);
            }
            ',' if !in_string && !in_char && depth == 0 => {
                parts.push(current.trim().to_string());
                current = String::new();
            }
            _ => current.push(c),
        }
    }
    if !current.trim().is_empty() || !parts.is_empty() {
        parts.push(current.trim().to_string());
    }
    parts.into_iter().filter(|p| !p.is_empty()).collect()
}

fn parse_escape(chars: &mut impl Iterator<Item = char>) -> Result<char, String> {
    match chars.next() {
        Some('n') => Ok('\n'),
        Some('t') => Ok('\t'),
        Some('r') => Ok('\r'),
        Some('0') => Ok('\0'),
        Some('\\') => Ok('\\'),
        Some('"') => Ok('"'),
        Some('\'') => Ok('\''),
        Some(other) => Err(format!("unknown escape \\{}", other)),
        None => Err("trailing backslash".to_string()),
    }
}

pub fn parse_string_literal(text: &str) -> Result<Vec<u8>, String> {
    let inner = text
        .strip_prefix('"')
        .and_then(|t| t.strip_suffix('"'))
        .ok_or_else(|| format!("expected string literal, got {:?}", text))?;
    let mut out = Vec::new();
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            let escaped = parse_escape(&mut chars)?;
            let mut buf = [0u8; 4];
            out.extend_from_slice(escaped.encode_utf8(&mut buf).as_bytes());
        } else {
            let mut buf = [0u8; 4];
            out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
        }
    }
    Ok(out)
}

fn parse_char_literal(text: &str) -> Result<i32, String> {
    let inner = text
        .strip_prefix('\'')
        .and_then(|t| t.strip_suffix('\''))
        .ok_or_else(|| format!("expected character literal, got {:?}", text))?;
    let mut chars = inner.chars();
    let value = match chars.next() {
        Some('\\') => parse_escape(&mut chars)?,
        Some(c) => c,
        None => return Err("empty character literal".to_string()),
    };
    if chars.next().is_some() {
        return Err(format!(
            "character literal {:?} has more than one character",
            text
        ));
    }
    Ok(value as i32)
}

/// Parse a number: decimal, 0x hex, 0b binary, optional sign,
/// underscores allowed, or a character literal, or a `.equ` name.
fn parse_number(text: &str, constants: &HashMap<String, i32>) -> Result<i32, String> {
    let text = text.trim();
    if let Some(value) = constants.get(text) {
        return Ok(*value);
    }
    if text.starts_with('\'') {
        return parse_char_literal(text);
    }
    let cleaned: String = text.chars().filter(|c| *c != '_').collect();
    let (sign, rest) = if let Some(rest) = cleaned.strip_prefix('-') {
        (-1i64, rest)
    } else if let Some(rest) = cleaned.strip_prefix('+') {
        (1i64, rest)
    } else {
        (1i64, cleaned.as_str())
    };
    let value = if let Some(hex) = rest.strip_prefix("0x").or_else(|| rest.strip_prefix("0X")) {
        i64::from_str_radix(hex, 16)
    } else if let Some(bin) = rest.strip_prefix("0b").or_else(|| rest.strip_prefix("0B")) {
        i64::from_str_radix(bin, 2)
    } else {
        rest.parse::<i64>()
    }
    .map_err(|_| format!("expected a number, got {:?}", text))?;
    let value = sign * value;
    i32::try_from(value).map_err(|_| format!("number {} does not fit in 32 bits", text))
}

fn parse_register(text: &str) -> Result<u8, String> {
    let text = text.trim().to_ascii_lowercase();
    let digits = text
        .strip_prefix('r')
        .ok_or_else(|| format!("expected a register (r0-r7), got {:?}", text))?;
    let n: u8 = digits
        .parse()
        .map_err(|_| format!("expected a register (r0-r7), got {:?}", text))?;
    if n > 7 {
        return Err(format!("register r{} does not exist (r0-r7)", n));
    }
    Ok(n)
}

fn is_register(text: &str) -> bool {
    parse_register(text).is_ok()
}

fn parse_operand(text: &str, constants: &HashMap<String, i32>) -> Result<Operand, String> {
    if is_register(text) {
        Ok(Operand::Reg(parse_register(text)?))
    } else {
        Ok(Operand::Imm(parse_number(text, constants)?))
    }
}

struct Line {
    number: usize,
    mnemonic: String,
    operands: Vec<String>,
    suffix: RiteSuffix,
}

/// Assemble `.lta` source into a Program.
pub fn assemble(source: &str) -> Result<Program, ScrapcodeError> {
    let mut constants: HashMap<String, i32> = HashMap::new();
    let mut lines: Vec<Line> = Vec::new();
    let mut labels: HashMap<String, usize> = HashMap::new();

    for (index, raw) in source.lines().enumerate() {
        let number = index + 1;
        let text = strip_comment(raw).trim();
        if text.is_empty() {
            continue;
        }
        // .equ NAME, value
        if let Some(rest) = text.strip_prefix(".equ") {
            let parts = split_operands(rest.trim());
            if parts.len() != 2 {
                return Err(err(number, 1, ".equ expects: .equ NAME, value"));
            }
            let value = parse_number(&parts[1], &constants).map_err(|m| err(number, 1, m))?;
            if constants.insert(parts[0].clone(), value).is_some() {
                return Err(err(number, 1, format!("duplicate constant {:?}", parts[0])));
            }
            continue;
        }

        // Optional label(s): `name:` possibly followed by an instruction.
        let mut rest = text;
        while let Some(colon) = rest.find(':') {
            let candidate = &rest[..colon];
            if candidate.is_empty()
                || candidate.contains(char::is_whitespace)
                || candidate.starts_with('"')
            {
                break;
            }
            if labels.contains_key(candidate) {
                return Err(err(number, 1, format!("duplicate label {:?}", candidate)));
            }
            labels.insert(candidate.to_string(), lines.len());
            rest = rest[colon + 1..].trim();
            if rest.is_empty() {
                break;
            }
        }
        if rest.is_empty() {
            continue;
        }

        // Suffix: trailing @sanctify / @unleash / @bind rN
        let (rest, suffix) = parse_suffix(rest).map_err(|m| err(number, 1, m))?;

        let (mnemonic, operand_text) = match rest.find(char::is_whitespace) {
            Some(pos) => (
                rest[..pos].to_ascii_lowercase(),
                rest[pos..].trim().to_string(),
            ),
            None => (rest.to_ascii_lowercase(), String::new()),
        };
        lines.push(Line {
            number,
            mnemonic,
            operands: split_operands(&operand_text),
            suffix,
        });
    }

    let mut program = Vec::with_capacity(lines.len());
    for line in &lines {
        let rite = build_rite(line, &labels, &constants)?;
        program.push(GlyphNode {
            rite,
            suffix: line.suffix,
        });
    }
    Ok(program)
}

fn parse_suffix(text: &str) -> Result<(&str, RiteSuffix), String> {
    let Some(at) = text.rfind('@') else {
        return Ok((text, RiteSuffix::None));
    };
    // '@' inside a string literal is not a suffix.
    if text[..at].matches('"').count() % 2 == 1 {
        return Ok((text, RiteSuffix::None));
    }
    let suffix_text = text[at + 1..].trim().to_ascii_lowercase();
    let body = text[..at].trim_end();
    let suffix = if suffix_text == "sanctify" {
        RiteSuffix::Sanctify
    } else if suffix_text == "unleash" {
        RiteSuffix::Unleash
    } else if let Some(reg) = suffix_text.strip_prefix("bind") {
        RiteSuffix::Bind(parse_register(reg.trim())?)
    } else {
        return Err(format!(
            "unknown suffix @{} (expected @sanctify, @unleash, @bind rN)",
            suffix_text
        ));
    };
    Ok((body, suffix))
}

fn expect(line: &Line, count: usize, usage: &str) -> Result<(), ScrapcodeError> {
    if line.operands.len() != count {
        return Err(err(
            line.number,
            1,
            format!("{} expects {} operand(s): {}", line.mnemonic, count, usage),
        ));
    }
    Ok(())
}

fn num(line: &Line, text: &str, constants: &HashMap<String, i32>) -> Result<i32, ScrapcodeError> {
    parse_number(text, constants).map_err(|m| err(line.number, 1, m))
}

fn reg(line: &Line, text: &str) -> Result<u8, ScrapcodeError> {
    parse_register(text).map_err(|m| err(line.number, 1, m))
}

fn byte(line: &Line, text: &str, constants: &HashMap<String, i32>) -> Result<u8, ScrapcodeError> {
    let value = num(line, text, constants)?;
    u8::try_from(value)
        .map_err(|_| err(line.number, 1, format!("{} does not fit in a byte", value)))
}

fn target(line: &Line, text: &str, labels: &HashMap<String, usize>) -> Result<u32, ScrapcodeError> {
    if let Some(&index) = labels.get(text.trim()) {
        return u32::try_from(index).map_err(|_| err(line.number, 1, "program too large"));
    }
    // Numeric targets are allowed (disassembler output uses labels,
    // but hand-written absolute indices work too).
    let value: i64 = text
        .trim()
        .parse()
        .map_err(|_| err(line.number, 1, format!("unknown label {:?}", text.trim())))?;
    u32::try_from(value).map_err(|_| err(line.number, 1, format!("bad target {}", value)))
}

fn build_rite(
    line: &Line,
    labels: &HashMap<String, usize>,
    constants: &HashMap<String, i32>,
) -> Result<RiteNode, ScrapcodeError> {
    let ops = &line.operands;
    let m = line.mnemonic.as_str();
    let rite = match m {
        // Classic rites
        "reveal" | ".bytes" | ".ascii" => {
            let mut bytes = Vec::new();
            for operand in ops {
                if operand.starts_with('"') {
                    bytes.extend(
                        parse_string_literal(operand).map_err(|msg| err(line.number, 1, msg))?,
                    );
                } else {
                    bytes.push(byte(line, operand, constants)?);
                }
            }
            RiteNode::Revelation(bytes)
        }
        "decide" => {
            expect(line, 1, "decide offset")?;
            RiteNode::Decision(byte(line, &ops[0], constants)?)
        }
        "bind" => {
            expect(line, 1, "bind value")?;
            let value = num(line, &ops[0], constants)?;
            let value = u16::try_from(value)
                .map_err(|_| err(line.number, 1, format!("{} does not fit in 16 bits", value)))?;
            RiteNode::Binding(value)
        }
        "invoke" => {
            if ops.is_empty() {
                return Err(err(
                    line.number,
                    1,
                    "invoke expects: invoke id[, params...]",
                ));
            }
            let id = byte(line, &ops[0], constants)?;
            let mut params = Vec::new();
            for operand in &ops[1..] {
                if operand.starts_with('"') {
                    params.extend(
                        parse_string_literal(operand).map_err(|msg| err(line.number, 1, msg))?,
                    );
                } else {
                    params.push(byte(line, operand, constants)?);
                }
            }
            RiteNode::Invocation { id, params }
        }
        "calc" => {
            expect(line, 2, "calc ra, rb   ; R0 = Ra + Rb")?;
            RiteNode::Calculation {
                a: reg(line, &ops[0])?,
                b: reg(line, &ops[1])?,
            }
        }
        "purify" => {
            expect(line, 1, "purify code")?;
            let value = num(line, &ops[0], constants)?;
            let code = u16::try_from(value)
                .map_err(|_| err(line.number, 1, format!("{} does not fit in 16 bits", value)))?;
            RiteNode::Purification(code)
        }
        "continue" => {
            expect(line, 1, "continue count")?;
            RiteNode::Continuance(byte(line, &ops[0], constants)?)
        }
        "halt" | "terminate" => {
            expect(line, 0, "halt")?;
            RiteNode::Termination
        }
        "macro" => {
            if ops.is_empty() || ops.len() > 2 {
                return Err(err(line.number, 1, "macro expects: macro id[, \"name\"]"));
            }
            let id = byte(line, &ops[0], constants)?;
            let name = if ops.len() == 2 {
                parse_string_literal(&ops[1]).map_err(|msg| err(line.number, 1, msg))?
            } else {
                Vec::new()
            };
            RiteNode::MacroDefinition { id, name }
        }
        "endmacro" => {
            expect(line, 0, "endmacro")?;
            RiteNode::MacroEnd
        }
        "callmacro" => {
            expect(line, 1, "callmacro id")?;
            RiteNode::MacroInvocation(byte(line, &ops[0], constants)?)
        }
        // Extended rites
        "load" => {
            expect(line, 2, "load rN, value")?;
            RiteNode::Inscription {
                reg: reg(line, &ops[0])?,
                value: num(line, &ops[1], constants)?,
            }
        }
        "mov" => {
            expect(line, 2, "mov rN, rM|value")?;
            let dst = reg(line, &ops[0])?;
            if is_register(&ops[1]) {
                RiteNode::Transmutation {
                    op: AluOp::Or,
                    dst,
                    a: reg(line, &ops[1])?,
                    b: Operand::Imm(0),
                }
            } else {
                RiteNode::Inscription {
                    reg: dst,
                    value: num(line, &ops[1], constants)?,
                }
            }
        }
        "add" | "sub" | "mul" | "div" | "mod" | "and" | "or" | "xor" | "shl" | "shr" => {
            expect(line, 3, "add rDst, rA, rB|value")?;
            let op = match m {
                "add" => AluOp::Add,
                "sub" => AluOp::Sub,
                "mul" => AluOp::Mul,
                "div" => AluOp::Div,
                "mod" => AluOp::Mod,
                "and" => AluOp::And,
                "or" => AluOp::Or,
                "xor" => AluOp::Xor,
                "shl" => AluOp::Shl,
                _ => AluOp::Shr,
            };
            RiteNode::Transmutation {
                op,
                dst: reg(line, &ops[0])?,
                a: reg(line, &ops[1])?,
                b: parse_operand(&ops[2], constants).map_err(|msg| err(line.number, 1, msg))?,
            }
        }
        "cmp" => {
            expect(line, 2, "cmp rA, rB|value")?;
            RiteNode::Discernment {
                a: reg(line, &ops[0])?,
                b: parse_operand(&ops[1], constants).map_err(|msg| err(line.number, 1, msg))?,
            }
        }
        "jmp" | "jz" | "jnz" | "jneg" | "jpos" | "jlt" | "jle" | "jgt" | "jge" => {
            expect(line, 1, "jmp label")?;
            let cond = match m {
                "jmp" => Cond::Always,
                "jz" => Cond::Zero,
                "jnz" => Cond::NotZero,
                "jneg" => Cond::Negative,
                "jpos" => Cond::Positive,
                "jlt" => Cond::Less,
                "jle" => Cond::LessEq,
                "jgt" => Cond::Greater,
                _ => Cond::GreaterEq,
            };
            let target = target(line, &ops[0], labels)?;
            if cond == Cond::Always {
                RiteNode::Pilgrimage { target }
            } else {
                RiteNode::ConditionalPilgrimage { cond, target }
            }
        }
        "call" => {
            expect(line, 1, "call label")?;
            RiteNode::Summoning {
                target: target(line, &ops[0], labels)?,
            }
        }
        "ret" => {
            expect(line, 0, "ret")?;
            RiteNode::Return
        }
        "push" => {
            expect(line, 1, "push rN")?;
            RiteNode::Offering {
                reg: reg(line, &ops[0])?,
            }
        }
        "pop" => {
            expect(line, 1, "pop rN")?;
            RiteNode::Reclamation {
                reg: reg(line, &ops[0])?,
            }
        }
        "loadb" => {
            expect(line, 2, "loadb rN, [rAddr]")?;
            RiteNode::Gaze {
                reg: reg(line, &ops[0])?,
                addr: bracket_register(line, &ops[1])?,
            }
        }
        "storeb" => {
            expect(line, 2, "storeb rN, [rAddr]")?;
            RiteNode::Imprint {
                reg: reg(line, &ops[0])?,
                addr: bracket_register(line, &ops[1])?,
            }
        }
        "in" => {
            expect(line, 2, "in rN, byte|num|line")?;
            let mode = match ops[1].to_ascii_lowercase().as_str() {
                "byte" => input_mode::BYTE,
                "num" | "number" => input_mode::NUMBER,
                "line" => input_mode::LINE,
                other => {
                    return Err(err(
                        line.number,
                        1,
                        format!("unknown input mode {:?} (byte, num, line)", other),
                    ));
                }
            };
            RiteNode::Supplication {
                reg: reg(line, &ops[0])?,
                mode,
            }
        }
        "out" => {
            if ops.len() == 1 && ops[0].eq_ignore_ascii_case("newline") {
                RiteNode::Proclamation {
                    reg: 0,
                    mode: output_mode::NEWLINE,
                }
            } else {
                expect(line, 2, "out rN, char|num|str   (or: out newline)")?;
                let mode = match ops[1].to_ascii_lowercase().as_str() {
                    "char" => output_mode::CHAR,
                    "num" | "number" => output_mode::NUMBER,
                    "str" | "string" => output_mode::STRING,
                    "newline" => output_mode::NEWLINE,
                    other => {
                        return Err(err(
                            line.number,
                            1,
                            format!("unknown output mode {:?} (char, num, str, newline)", other),
                        ));
                    }
                };
                RiteNode::Proclamation {
                    reg: reg(line, &ops[0])?,
                    mode,
                }
            }
        }
        "nop" => {
            expect(line, 0, "nop")?;
            RiteNode::Stillness
        }
        other => {
            return Err(err(
                line.number,
                1,
                format!("unknown mnemonic {:?} — see docs/assembly.md", other),
            ));
        }
    };
    Ok(rite)
}

fn bracket_register(line: &Line, text: &str) -> Result<u8, ScrapcodeError> {
    let inner = text
        .trim()
        .strip_prefix('[')
        .and_then(|t| t.strip_suffix(']'))
        .ok_or_else(|| err(line.number, 1, format!("expected [rAddr], got {:?}", text)))?;
    reg(line, inner.trim())
}

// ---------------------------------------------------------------------
// Glyph emission
// ---------------------------------------------------------------------

fn payload_bytes(rite: &RiteNode) -> (Glyph, Vec<u8>) {
    match rite {
        RiteNode::Revelation(bytes) => (Glyph::Revelation, bytes.clone()),
        RiteNode::Decision(offset) => (Glyph::Decision, vec![*offset]),
        RiteNode::Binding(value) => (Glyph::Binding, value.to_be_bytes().to_vec()),
        RiteNode::Invocation { id, params } => {
            let mut bytes = vec![*id];
            bytes.extend_from_slice(params);
            (Glyph::Invocation, bytes)
        }
        RiteNode::Calculation { a, b } | RiteNode::LegacyCalc { a, b } => {
            (Glyph::Calculation, vec![*a, *b])
        }
        RiteNode::Purification(code) => (Glyph::Purification, code.to_be_bytes().to_vec()),
        RiteNode::Continuance(n) | RiteNode::LegacyLoop(n) => (Glyph::Continuance, vec![*n]),
        RiteNode::Termination | RiteNode::LegacyHalt => (Glyph::Termination, vec![]),
        RiteNode::MacroDefinition { id, name } => {
            let mut bytes = vec![*id];
            bytes.extend_from_slice(name);
            (Glyph::MacroDefinition, bytes)
        }
        RiteNode::MacroEnd => (Glyph::Termination, vec![0]),
        RiteNode::MacroInvocation(id) => (Glyph::MacroInvocation, vec![*id]),
        RiteNode::Inscription { reg, value } => {
            let mut bytes = vec![*reg];
            bytes.extend_from_slice(&value.to_be_bytes());
            (Glyph::Inscription, bytes)
        }
        RiteNode::Transmutation { op, dst, a, b } => {
            let mut bytes = vec![op.code(), *dst, *a];
            push_operand(&mut bytes, *b);
            (Glyph::Transmutation, bytes)
        }
        RiteNode::Discernment { a, b } => {
            let mut bytes = vec![*a];
            push_operand(&mut bytes, *b);
            (Glyph::Discernment, bytes)
        }
        RiteNode::Pilgrimage { target } => (Glyph::Pilgrimage, target.to_be_bytes().to_vec()),
        RiteNode::ConditionalPilgrimage { cond, target } => {
            let mut bytes = vec![cond.code()];
            bytes.extend_from_slice(&target.to_be_bytes());
            (Glyph::ConditionalPilgrimage, bytes)
        }
        RiteNode::Summoning { target } => (Glyph::Summoning, target.to_be_bytes().to_vec()),
        RiteNode::Return => (Glyph::Return, vec![]),
        RiteNode::Offering { reg } => (Glyph::Offering, vec![*reg]),
        RiteNode::Reclamation { reg } => (Glyph::Reclamation, vec![*reg]),
        RiteNode::Gaze { reg, addr } => (Glyph::Gaze, vec![*reg, *addr]),
        RiteNode::Imprint { reg, addr } => (Glyph::Imprint, vec![*reg, *addr]),
        RiteNode::Supplication { reg, mode } => (Glyph::Supplication, vec![*reg, *mode]),
        RiteNode::Proclamation { reg, mode } => (Glyph::Proclamation, vec![*reg, *mode]),
        RiteNode::Stillness => (Glyph::Stillness, vec![]),
    }
}

fn push_operand(bytes: &mut Vec<u8>, operand: Operand) {
    match operand {
        Operand::Reg(r) => {
            bytes.push(0);
            bytes.push(r);
        }
        Operand::Imm(value) => {
            bytes.push(1);
            bytes.extend_from_slice(&value.to_be_bytes());
        }
    }
}

fn binary_groups(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{:08b}", b))
        .collect::<Vec<_>>()
        .join("_")
}

/// Emit canonical glyph source for a program. Parsing the result
/// yields the identical program (Bind suffixes use the legacy `~N`
/// form, the only encoding that carries the register).
pub fn emit_glyphs(program: &Program) -> String {
    let mut out = String::new();
    for node in program {
        let (glyph, bytes) = payload_bytes(&node.rite);
        out.push_str(glyph.text());
        if !bytes.is_empty() {
            out.push(' ');
            out.push_str(&binary_groups(&bytes));
        }
        match node.suffix {
            RiteSuffix::Sanctify | RiteSuffix::LegacySanctify => out.push_str(" ▣▢▣"),
            RiteSuffix::Unleash | RiteSuffix::LegacyUnleash => out.push_str(" ●●●"),
            RiteSuffix::Bind(r) => out.push_str(&format!("~{}", r & 0x7)),
            RiteSuffix::LegacyBind => out.push_str("~0"),
            RiteSuffix::None => {}
        }
        out.push('\n');
    }
    out
}

// ---------------------------------------------------------------------
// Disassembly
// ---------------------------------------------------------------------

fn escape_string(bytes: &[u8]) -> String {
    let mut out = String::from("\"");
    for &b in bytes {
        match b {
            b'"' => out.push_str("\\\""),
            b'\\' => out.push_str("\\\\"),
            b'\n' => out.push_str("\\n"),
            b'\t' => out.push_str("\\t"),
            b'\r' => out.push_str("\\r"),
            0 => out.push_str("\\0"),
            0x20..=0x7e => out.push(b as char),
            _ => out.push_str(&format!("\\x{:02x}", b)),
        }
    }
    out.push('"');
    out
}

fn operand_text(operand: Operand) -> String {
    match operand {
        Operand::Reg(r) => format!("r{}", r & 0x7),
        Operand::Imm(value) => value.to_string(),
    }
}

/// One rite as assembly text (no label, no suffix). Jump/call
/// targets are rendered through `label_for`.
pub fn rite_text(rite: &RiteNode, label_for: &dyn Fn(u32) -> String) -> String {
    match rite {
        RiteNode::Revelation(bytes) => {
            if bytes
                .iter()
                .all(|&b| (0x20..0x7f).contains(&b) || matches!(b, b'\n' | b'\t' | b'\r'))
                && !bytes.is_empty()
            {
                format!("reveal {}", escape_string(bytes))
            } else if bytes.is_empty() {
                "reveal".to_string()
            } else {
                let list: Vec<String> = bytes.iter().map(|b| b.to_string()).collect();
                format!("reveal {}", list.join(", "))
            }
        }
        RiteNode::Decision(offset) => format!("decide {}", offset),
        RiteNode::Binding(value) => format!("bind {}", value),
        RiteNode::Invocation { id, params } => {
            if params.is_empty() {
                format!("invoke {}", id)
            } else {
                let list: Vec<String> = params.iter().map(|b| b.to_string()).collect();
                format!("invoke {}, {}", id, list.join(", "))
            }
        }
        RiteNode::Calculation { a, b } | RiteNode::LegacyCalc { a, b } => {
            format!("calc r{}, r{}", a & 0x7, b & 0x7)
        }
        RiteNode::Purification(code) => format!("purify 0x{:04x}", code),
        RiteNode::Continuance(n) | RiteNode::LegacyLoop(n) => format!("continue {}", n),
        RiteNode::Termination | RiteNode::LegacyHalt => "halt".to_string(),
        RiteNode::MacroDefinition { id, name } => {
            if name.is_empty() {
                format!("macro {}", id)
            } else {
                format!("macro {}, {}", id, escape_string(name))
            }
        }
        RiteNode::MacroEnd => "endmacro".to_string(),
        RiteNode::MacroInvocation(id) => format!("callmacro {}", id),
        RiteNode::Inscription { reg, value } => format!("load r{}, {}", reg & 0x7, value),
        RiteNode::Transmutation { op, dst, a, b } => format!(
            "{} r{}, r{}, {}",
            op.mnemonic(),
            dst & 0x7,
            a & 0x7,
            operand_text(*b)
        ),
        RiteNode::Discernment { a, b } => {
            format!("cmp r{}, {}", a & 0x7, operand_text(*b))
        }
        RiteNode::Pilgrimage { target } => format!("jmp {}", label_for(*target)),
        RiteNode::ConditionalPilgrimage { cond, target } => {
            format!("{} {}", cond.mnemonic(), label_for(*target))
        }
        RiteNode::Summoning { target } => format!("call {}", label_for(*target)),
        RiteNode::Return => "ret".to_string(),
        RiteNode::Offering { reg } => format!("push r{}", reg & 0x7),
        RiteNode::Reclamation { reg } => format!("pop r{}", reg & 0x7),
        RiteNode::Gaze { reg, addr } => format!("loadb r{}, [r{}]", reg & 0x7, addr & 0x7),
        RiteNode::Imprint { reg, addr } => format!("storeb r{}, [r{}]", reg & 0x7, addr & 0x7),
        RiteNode::Supplication { reg, mode } => {
            let mode = match *mode {
                input_mode::BYTE => "byte",
                input_mode::NUMBER => "num",
                input_mode::LINE => "line",
                _ => "byte",
            };
            format!("in r{}, {}", reg & 0x7, mode)
        }
        RiteNode::Proclamation { reg, mode } => match *mode {
            output_mode::NEWLINE => "out newline".to_string(),
            output_mode::NUMBER => format!("out r{}, num", reg & 0x7),
            output_mode::STRING => format!("out r{}, str", reg & 0x7),
            _ => format!("out r{}, char", reg & 0x7),
        },
        RiteNode::Stillness => "nop".to_string(),
    }
}

fn suffix_text(suffix: RiteSuffix) -> &'static str {
    match suffix {
        RiteSuffix::Sanctify | RiteSuffix::LegacySanctify => " @sanctify",
        RiteSuffix::Unleash | RiteSuffix::LegacyUnleash => " @unleash",
        RiteSuffix::None => "",
        RiteSuffix::Bind(_) | RiteSuffix::LegacyBind => "",
    }
}

/// Disassemble a program to `.lta` text. Assembling the result
/// yields the identical program (for programs whose registers are
/// in r0-r7, as all parsed/assembled programs are).
pub fn disassemble(program: &Program) -> String {
    let mut targets: Vec<usize> = Vec::new();
    for node in program {
        let target = match &node.rite {
            RiteNode::Pilgrimage { target }
            | RiteNode::ConditionalPilgrimage { target, .. }
            | RiteNode::Summoning { target } => Some(*target as usize),
            _ => None,
        };
        if let Some(t) = target
            && t < program.len()
            && !targets.contains(&t)
        {
            targets.push(t);
        }
    }
    let label_for = |target: u32| -> String {
        if (target as usize) < program.len() {
            format!("L{}", target)
        } else {
            target.to_string()
        }
    };
    let mut out = String::from("; disassembled by Lingua-Technis\n");
    for (pc, node) in program.iter().enumerate() {
        if targets.contains(&pc) {
            out.push_str(&format!("L{}:\n", pc));
        }
        out.push_str("        ");
        out.push_str(&rite_text(&node.rite, &label_for));
        match node.suffix {
            RiteSuffix::Bind(r) => out.push_str(&format!(" @bind r{}", r & 0x7)),
            RiteSuffix::LegacyBind => out.push_str(" @bind r0"),
            other => out.push_str(suffix_text(other)),
        }
        out.push('\n');
    }
    out
}
