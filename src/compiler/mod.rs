//! Lingua-Technis compiler pipeline.
//!
//! Lex → Parse → AST → MSI runtime execution. Assembly source
//! (`.lta`) enters through `crate::assembly`; both forms produce the
//! same `Program`.

pub mod cli;

use std::collections::{HashMap, HashSet};

use crate::parser::ast::{AluOp, Cond, GlyphNode, Operand, Program, RiteNode, RiteSuffix};
use crate::parser::binary_decoder::decode_binary;
use crate::parser::glyph_lexer::{Glyph, canonicalize_suffix, lex_glyph_seq, lex_suffix_seq};
use crate::parser::scrapcode_error::ScrapcodeError;
use crate::runtime::msi::{BufferedIo, MSI, MachineIo};
use crate::scrapcode::detector::detect_corruption;
use crate::semantics::rites::evaluate_rite_io;
use crate::semantics::suffix::apply_suffix;

/// Default execution budget: generous for real programs, finite so a
/// runaway litany errors instead of hanging forever.
pub const DEFAULT_MAX_STEPS: u64 = 100_000_000;

/// Compile and execute glyph source with buffered (empty) I/O.
/// Program output lands in `msi.io.output`.
pub fn compile(source: &str) -> Result<MSI, ScrapcodeError> {
    compile_with_input(source, &[])
}

/// Compile and execute glyph source, feeding `input` to Supplication.
pub fn compile_with_input(source: &str, input: &[u8]) -> Result<MSI, ScrapcodeError> {
    let program = parse(source)?;
    let mut msi = MSI::new();
    msi.io = BufferedIo::new(input);
    execute(&program, &mut msi)?;
    Ok(msi)
}

/// Parse glyph source into a Program. Errors carry line:col.
pub fn parse(source: &str) -> Result<Program, ScrapcodeError> {
    let mut program = Vec::new();
    let mut macro_depth: i32 = 0;

    for (index, raw_line) in source.lines().enumerate() {
        let line_no = index + 1;
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        // Inline comments: payloads never contain '#'.
        let line = match line.find('#') {
            Some(pos) => line[..pos].trim_end(),
            None => line,
        };
        if line.is_empty() {
            continue;
        }
        let col = raw_line.len() - raw_line.trim_start().len() + 1;
        let node = parse_line(line).map_err(|e| e.at(line_no, col))?;
        if let Some(node) = node {
            match &node.rite {
                RiteNode::MacroDefinition { .. } => macro_depth += 1,
                RiteNode::MacroEnd => {
                    macro_depth -= 1;
                    if macro_depth < 0 {
                        return Err(ScrapcodeError::Parse {
                            line: line_no,
                            col,
                            message: "macro end without a macro definition".to_string(),
                        });
                    }
                }
                _ => {}
            }
            program.push(node);
        }
    }

    if macro_depth != 0 {
        return Err(ScrapcodeError::Parse {
            line: source.lines().count().max(1),
            col: 1,
            message: format!("unclosed macro definition: {} unclosed", macro_depth),
        });
    }

    Ok(program)
}

fn parse_line(line: &str) -> Result<Option<GlyphNode>, ScrapcodeError> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let (glyph, glyph_len) = lex_glyph_seq(trimmed)?;
    let glyph_byte_len: usize = trimmed.chars().take(glyph_len).map(|c| c.len_utf8()).sum();
    let rest = trimmed[glyph_byte_len..].trim();
    let (payload_str, suffix) = split_payload_suffix_v2(rest);

    let corruption_delta = detect_corruption(&format!("{:?}", glyph), payload_str);
    if corruption_delta > 20 {
        return Err(ScrapcodeError::CorruptedPayload {
            glyph: format!("{:?}", glyph),
            delta: corruption_delta,
        });
    }

    let rite = build_rite_node(&glyph, payload_str)?;
    Ok(Some(GlyphNode {
        rite,
        suffix: canonicalize_suffix(suffix),
    }))
}

fn need(bytes: &[u8], count: usize, what: &str) -> Result<(), ScrapcodeError> {
    if bytes.len() < count {
        return Err(ScrapcodeError::InvalidOperand(format!(
            "{} needs {} payload byte(s), got {}",
            what,
            count,
            bytes.len()
        )));
    }
    Ok(())
}

fn i32_at(bytes: &[u8], offset: usize) -> i32 {
    i32::from_be_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

fn u32_at(bytes: &[u8], offset: usize) -> u32 {
    u32::from_be_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

fn operand_at(bytes: &[u8], offset: usize, what: &str) -> Result<Operand, ScrapcodeError> {
    need(bytes, offset + 2, what)?;
    match bytes[offset] {
        0 => Ok(Operand::Reg(bytes[offset + 1])),
        1 => {
            need(bytes, offset + 5, what)?;
            Ok(Operand::Imm(i32_at(bytes, offset + 1)))
        }
        other => Err(ScrapcodeError::InvalidOperand(format!(
            "{} operand kind {} (expected 0=register, 1=immediate)",
            what, other
        ))),
    }
}

/// Build a RiteNode from a Glyph and payload string. Payload layouts
/// for the extended rites are documented in docs/assembly.md.
fn build_rite_node(glyph: &Glyph, payload_str: &str) -> Result<RiteNode, ScrapcodeError> {
    let bytes = decode_binary(payload_str)?;
    Ok(match glyph {
        Glyph::Revelation => RiteNode::Revelation(bytes),
        Glyph::Decision => RiteNode::Decision(if payload_str.is_empty() {
            1
        } else {
            crate::parser::binary_decoder::parse_numeric(payload_str)?
        }),
        Glyph::Binding => RiteNode::Binding(if payload_str.is_empty() {
            0
        } else {
            crate::parser::binary_decoder::decode_u16(payload_str)?
        }),
        Glyph::Invocation => {
            let id = bytes.first().copied().unwrap_or(0);
            let params = if bytes.len() > 1 {
                bytes[1..].to_vec()
            } else {
                vec![]
            };
            RiteNode::Invocation { id, params }
        }
        Glyph::Calculation => RiteNode::Calculation {
            a: bytes.first().copied().unwrap_or(0),
            b: bytes.get(1).copied().unwrap_or(1),
        },
        Glyph::Continuance => RiteNode::Continuance(if payload_str.is_empty() {
            1
        } else {
            crate::parser::binary_decoder::parse_numeric(payload_str)?
        }),
        Glyph::Purification => RiteNode::Purification(if payload_str.is_empty() {
            0x0000
        } else {
            crate::parser::binary_decoder::decode_u16(payload_str)?
        }),
        Glyph::Termination => {
            if payload_str == "00000000" {
                RiteNode::MacroEnd
            } else {
                RiteNode::Termination
            }
        }
        Glyph::MacroDefinition => {
            let id = bytes.first().copied().unwrap_or(0);
            let name = if bytes.len() > 1 {
                bytes[1..].to_vec()
            } else {
                vec![]
            };
            RiteNode::MacroDefinition { id, name }
        }
        Glyph::MacroInvocation => RiteNode::MacroInvocation(if payload_str.is_empty() {
            0
        } else {
            crate::parser::binary_decoder::parse_numeric(payload_str)?
        }),
        Glyph::Inscription => {
            need(&bytes, 5, "inscription")?;
            RiteNode::Inscription {
                reg: bytes[0],
                value: i32_at(&bytes, 1),
            }
        }
        Glyph::Transmutation => {
            need(&bytes, 3, "transmutation")?;
            let op = AluOp::from_code(bytes[0]).ok_or_else(|| {
                ScrapcodeError::InvalidOperand(format!("unknown transmutation op {}", bytes[0]))
            })?;
            RiteNode::Transmutation {
                op,
                dst: bytes[1],
                a: bytes[2],
                b: operand_at(&bytes, 3, "transmutation")?,
            }
        }
        Glyph::Discernment => {
            need(&bytes, 1, "discernment")?;
            RiteNode::Discernment {
                a: bytes[0],
                b: operand_at(&bytes, 1, "discernment")?,
            }
        }
        Glyph::Pilgrimage => {
            need(&bytes, 4, "pilgrimage")?;
            RiteNode::Pilgrimage {
                target: u32_at(&bytes, 0),
            }
        }
        Glyph::ConditionalPilgrimage => {
            need(&bytes, 5, "conditional pilgrimage")?;
            let cond = Cond::from_code(bytes[0]).ok_or_else(|| {
                ScrapcodeError::InvalidOperand(format!("unknown branch condition {}", bytes[0]))
            })?;
            RiteNode::ConditionalPilgrimage {
                cond,
                target: u32_at(&bytes, 1),
            }
        }
        Glyph::Summoning => {
            need(&bytes, 4, "summoning")?;
            RiteNode::Summoning {
                target: u32_at(&bytes, 0),
            }
        }
        Glyph::Return => RiteNode::Return,
        Glyph::Offering => {
            need(&bytes, 1, "offering")?;
            RiteNode::Offering { reg: bytes[0] }
        }
        Glyph::Reclamation => {
            need(&bytes, 1, "reclamation")?;
            RiteNode::Reclamation { reg: bytes[0] }
        }
        Glyph::Gaze => {
            need(&bytes, 2, "gaze")?;
            RiteNode::Gaze {
                reg: bytes[0],
                addr: bytes[1],
            }
        }
        Glyph::Imprint => {
            need(&bytes, 2, "imprint")?;
            RiteNode::Imprint {
                reg: bytes[0],
                addr: bytes[1],
            }
        }
        Glyph::Supplication => {
            need(&bytes, 2, "supplication")?;
            RiteNode::Supplication {
                reg: bytes[0],
                mode: bytes[1],
            }
        }
        Glyph::Proclamation => {
            need(&bytes, 2, "proclamation")?;
            RiteNode::Proclamation {
                reg: bytes[0],
                mode: bytes[1],
            }
        }
        Glyph::Stillness => RiteNode::Stillness,
    })
}

/// Split rest into (payload, suffix): 3-glyph suffixes and legacy ASCII.
fn split_payload_suffix_v2(rest: &str) -> (&str, RiteSuffix) {
    let rest = rest.trim();
    if rest.is_empty() {
        return ("", RiteSuffix::None);
    }
    if let Some((suffix, suffix_chars)) = lex_suffix_seq(rest) {
        let total_chars: Vec<char> = rest.chars().collect();
        if total_chars.len() >= suffix_chars {
            let keep_chars = total_chars.len() - suffix_chars;
            let byte_len: usize = total_chars[..keep_chars].iter().map(|c| c.len_utf8()).sum();
            return (rest[..byte_len].trim(), suffix);
        }
    }
    let chars: Vec<char> = rest.chars().collect();
    let n = chars.len();
    if n >= 2 && chars[n - 2] == '~' && chars[n - 1].is_ascii_digit() {
        let reg = chars[n - 1].to_digit(10).unwrap_or(0) as u8;
        let byte_len: usize = chars[..n - 2].iter().map(|c| c.len_utf8()).sum();
        return (rest[..byte_len].trim(), RiteSuffix::Bind(reg));
    }
    let last_char = chars[n - 1];
    match last_char {
        '+' | '!' | '~' => {
            let byte_len = rest.len() - last_char.len_utf8();
            let suffix = match last_char {
                '+' => RiteSuffix::LegacySanctify,
                '!' => RiteSuffix::LegacyUnleash,
                _ => RiteSuffix::LegacyBind,
            };
            (rest[..byte_len].trim(), suffix)
        }
        _ => (rest, RiteSuffix::None),
    }
}

/// One executed rite, reported to trace hooks before it runs.
#[derive(Debug, Clone)]
pub struct TraceEvent {
    pub pc: usize,
    pub rite: RiteNode,
    pub registers: [i32; 8],
    pub purity: i32,
    pub corruption: i32,
}

/// Execution options: step budget, breakpoints, tracing.
pub struct ExecuteOptions<'a> {
    pub max_steps: u64,
    pub breakpoints: HashSet<usize>,
    pub trace: Option<&'a mut dyn FnMut(&TraceEvent)>,
}

impl Default for ExecuteOptions<'_> {
    fn default() -> Self {
        ExecuteOptions {
            max_steps: DEFAULT_MAX_STEPS,
            breakpoints: HashSet::new(),
            trace: None,
        }
    }
}

/// Why execution stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopReason {
    /// Ran off the end, halted, or quarantined.
    Finished,
    /// Paused before executing the rite at this pc (breakpoint/step).
    Breakpoint(usize),
}

/// Macro table: id -> body start pc, definition pc -> pc after end.
fn macro_table(program: &Program) -> (HashMap<u8, usize>, HashMap<usize, usize>) {
    let mut bodies = HashMap::new();
    let mut skip_to = HashMap::new();
    let mut stack: Vec<usize> = Vec::new();
    for (pc, node) in program.iter().enumerate() {
        match &node.rite {
            RiteNode::MacroDefinition { id, .. } => {
                bodies.insert(*id, pc + 1);
                stack.push(pc);
            }
            RiteNode::MacroEnd => {
                if let Some(start) = stack.pop() {
                    skip_to.insert(start, pc + 1);
                }
            }
            _ => {}
        }
    }
    (bodies, skip_to)
}

/// Execute with the MSI's buffered I/O and default options.
pub fn execute(program: &Program, msi: &mut MSI) -> Result<(), ScrapcodeError> {
    let mut io = std::mem::take(&mut msi.io);
    let result = execute_io(program, msi, &mut io, &mut ExecuteOptions::default());
    msi.io = io;
    result.map(|_| ())
}

/// Execute a program. Returns why it stopped (breakpoints pause
/// *before* the rite at that pc; call again to resume — the paused
/// rite is stepped over once via `resume_past_breakpoint`).
pub fn execute_io(
    program: &Program,
    msi: &mut MSI,
    io: &mut dyn MachineIo,
    options: &mut ExecuteOptions,
) -> Result<StopReason, ScrapcodeError> {
    execute_inner(program, msi, io, options, None)
}

/// Execute at most `step_budget` rites (debugger single-stepping).
pub fn execute_steps(
    program: &Program,
    msi: &mut MSI,
    io: &mut dyn MachineIo,
    options: &mut ExecuteOptions,
    step_budget: u64,
) -> Result<StopReason, ScrapcodeError> {
    execute_inner(program, msi, io, options, Some(step_budget))
}

fn execute_inner(
    program: &Program,
    msi: &mut MSI,
    io: &mut dyn MachineIo,
    options: &mut ExecuteOptions,
    step_budget: Option<u64>,
) -> Result<StopReason, ScrapcodeError> {
    let (macro_bodies, macro_skip) = macro_table(program);
    let mut steps: u64 = 0;
    // A breakpoint at the entry pc pauses immediately; resuming is
    // the caller's job (step once, or clear it).
    while msi.pc < program.len() && !msi.halted && !msi.quarantined {
        if steps > 0 && options.breakpoints.contains(&msi.pc) {
            return Ok(StopReason::Breakpoint(msi.pc));
        }
        if let Some(budget) = step_budget
            && steps >= budget
        {
            return Ok(StopReason::Breakpoint(msi.pc));
        }
        if steps >= options.max_steps {
            return Err(ScrapcodeError::StepLimitExceeded(options.max_steps));
        }
        steps += 1;

        let pc = msi.pc;
        let node = &program[pc];
        if let Some(trace) = options.trace.as_deref_mut() {
            trace(&TraceEvent {
                pc,
                rite: node.rite.clone(),
                registers: msi.registers,
                purity: msi.purity,
                corruption: msi.corruption,
            });
        }

        match &node.rite {
            RiteNode::MacroDefinition { .. } => {
                // Definitions are not executed; jump past the body.
                apply_suffix(msi, node.suffix)?;
                msi.pc = macro_skip.get(&pc).copied().unwrap_or(program.len());
                continue;
            }
            RiteNode::MacroInvocation(id) => {
                let body = macro_bodies
                    .get(id)
                    .copied()
                    .ok_or(ScrapcodeError::InvocationNotFound(*id))?;
                if msi.purity < 10 {
                    return Err(ScrapcodeError::ImpureOperation {
                        required: 10,
                        current: msi.purity,
                    });
                }
                if msi.call_stack.len() >= crate::semantics::rites::MAX_CALL_DEPTH {
                    return Err(ScrapcodeError::StackOverflow);
                }
                msi.purity -= 3;
                msi.adjust_temperament(-2);
                msi.call_stack.push(pc + 1);
                apply_suffix(msi, node.suffix)?;
                msi.pc = body;
                continue;
            }
            RiteNode::MacroEnd => {
                apply_suffix(msi, node.suffix)?;
                match msi.call_stack.pop() {
                    Some(return_pc) => msi.pc = return_pc,
                    None => msi.pc = pc + 1,
                }
                continue;
            }
            _ => {}
        }

        evaluate_rite_io(&node.rite, msi, io)?;

        // Legacy continuance loop handling (unchanged semantics).
        if let RiteNode::Continuance(_) = &node.rite {
            if msi.registers[7] > 0 {
                msi.registers[7] -= 1;
                if let Some(&loop_pc) = msi.loop_stack.last() {
                    apply_suffix(msi, node.suffix)?;
                    msi.pc = loop_pc;
                    continue;
                }
            } else {
                msi.loop_stack.pop();
            }
        }

        let control_flow = matches!(
            node.rite,
            RiteNode::Decision(_)
                | RiteNode::Pilgrimage { .. }
                | RiteNode::ConditionalPilgrimage { .. }
                | RiteNode::Summoning { .. }
                | RiteNode::Return
        );
        if !control_flow && !matches!(node.rite, RiteNode::Continuance(_)) {
            msi.pc = pc + 1;
        }
        if matches!(node.rite, RiteNode::Continuance(_)) && msi.registers[7] == 0 {
            msi.pc = pc + 1;
        }

        apply_suffix(msi, node.suffix)?;
        msi.check_corruption()?;
    }
    Ok(StopReason::Finished)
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
