use crate::parser::ast::{AluOp, Cond, Operand, RiteNode, input_mode, output_mode};
use crate::parser::scrapcode_error::ScrapcodeError;
use crate::runtime::msi::{MSI, MachineIo};

pub const MAX_CALL_DEPTH: usize = 1024;
pub const MAX_DATA_STACK: usize = 65536;

fn reg(msi: &MSI, r: u8) -> i32 {
    msi.registers[(r & 0x7) as usize]
}

fn operand_value(msi: &MSI, operand: Operand) -> i32 {
    match operand {
        Operand::Reg(r) => reg(msi, r),
        Operand::Imm(v) => v,
    }
}

/// Does a branch condition hold under the current flags?
pub fn cond_holds(cond: Cond, msi: &MSI) -> bool {
    match cond {
        Cond::Always => true,
        Cond::Zero => msi.flag_zero,
        Cond::NotZero => !msi.flag_zero,
        Cond::Negative => msi.flag_negative,
        Cond::Positive => !msi.flag_negative && !msi.flag_zero,
        Cond::Less => msi.flag_negative,
        Cond::LessEq => msi.flag_negative || msi.flag_zero,
        Cond::Greater => !msi.flag_negative && !msi.flag_zero,
        Cond::GreaterEq => !msi.flag_negative,
    }
}

fn alu(op: AluOp, a: i32, b: i32) -> Result<i32, ScrapcodeError> {
    Ok(match op {
        AluOp::Add => a.wrapping_add(b),
        AluOp::Sub => a.wrapping_sub(b),
        AluOp::Mul => a.wrapping_mul(b),
        AluOp::Div => {
            if b == 0 {
                return Err(ScrapcodeError::DivisionByZero);
            }
            a.wrapping_div(b)
        }
        AluOp::Mod => {
            if b == 0 {
                return Err(ScrapcodeError::DivisionByZero);
            }
            a.wrapping_rem(b)
        }
        AluOp::And => a & b,
        AluOp::Or => a | b,
        AluOp::Xor => a ^ b,
        AluOp::Shl => a.wrapping_shl((b & 31) as u32),
        AluOp::Shr => a.wrapping_shr((b & 31) as u32),
    })
}

/// Evaluate a single rite using the MSI's buffered I/O channel.
pub fn evaluate_rite(node: &RiteNode, msi: &mut MSI) -> Result<(), ScrapcodeError> {
    let mut io = std::mem::take(&mut msi.io);
    let result = evaluate_rite_io(node, msi, &mut io);
    msi.io = io;
    result
}

/// Evaluate a single rite. Control-flow rites (jumps, call, return,
/// macro definition/invocation/end) only adjust `msi.pc` /
/// `msi.call_stack` here; the execution loop in
/// `crate::compiler::execute` owns sequencing and macro lookup.
pub fn evaluate_rite_io(
    node: &RiteNode,
    msi: &mut MSI,
    io: &mut dyn MachineIo,
) -> Result<(), ScrapcodeError> {
    match node {
        RiteNode::Revelation(bytes) => {
            msi.reveal(bytes)?;
            msi.adjust_temperament(1);
        }
        RiteNode::Decision(offset) => {
            msi.decide(*offset);
            msi.adjust_temperament(-1);
        }
        RiteNode::Binding(value) => {
            msi.bind(*value);
            msi.set_flags(msi.registers[0]);
        }
        RiteNode::Invocation { id, params } => {
            crate::invoke::engine::invoke_io(msi, *id, params, io)?;
            msi.adjust_temperament(-5);
        }
        RiteNode::Calculation { a, b } => {
            msi.calculate(*a, *b);
            msi.set_flags(msi.registers[0]);
        }
        RiteNode::Continuance(n) => {
            msi.repeat(*n);
            msi.adjust_temperament(-2);
        }
        RiteNode::Purification(code) => {
            msi.purify(*code)?;
            msi.adjust_temperament(5);
        }
        RiteNode::Termination | RiteNode::LegacyHalt => {
            msi.terminate();
        }
        RiteNode::MacroDefinition { .. } => {
            // Skipping the body is the execution loop's job.
            msi.adjust_temperament(-3);
        }
        RiteNode::MacroEnd => {
            // Returning is the execution loop's job.
        }
        RiteNode::MacroInvocation(id) => {
            // The execution loop intercepts this and jumps to the body.
            // Evaluated standalone (no program context), keep the
            // historical behaviour of recording the id in R0.
            msi.registers[0] = *id as i32;
            msi.adjust_temperament(-2);
        }
        RiteNode::Inscription { reg: r, value } => {
            msi.registers[(*r & 0x7) as usize] = *value;
            msi.set_flags(*value);
        }
        RiteNode::Transmutation { op, dst, a, b } => {
            let result = alu(*op, reg(msi, *a), operand_value(msi, *b))?;
            msi.registers[(*dst & 0x7) as usize] = result;
            msi.set_flags(result);
        }
        RiteNode::Discernment { a, b } => {
            let diff = reg(msi, *a).wrapping_sub(operand_value(msi, *b));
            // wrapping_sub can flip the sign on overflow; compare directly.
            msi.flag_zero = reg(msi, *a) == operand_value(msi, *b);
            msi.flag_negative = reg(msi, *a) < operand_value(msi, *b);
            let _ = diff;
        }
        RiteNode::Pilgrimage { target } => {
            msi.pc = *target as usize;
        }
        RiteNode::ConditionalPilgrimage { cond, target } => {
            if cond_holds(*cond, msi) {
                msi.pc = *target as usize;
            } else {
                msi.pc = msi.pc.wrapping_add(1);
            }
        }
        RiteNode::Summoning { target } => {
            if msi.call_stack.len() >= MAX_CALL_DEPTH {
                return Err(ScrapcodeError::StackOverflow);
            }
            msi.call_stack.push(msi.pc.wrapping_add(1));
            msi.pc = *target as usize;
        }
        RiteNode::Return => {
            msi.pc = msi.call_stack.pop().ok_or(ScrapcodeError::StackUnderflow)?;
        }
        RiteNode::Offering { reg: r } => {
            if msi.data_stack.len() >= MAX_DATA_STACK {
                return Err(ScrapcodeError::StackOverflow);
            }
            let value = reg(msi, *r);
            msi.data_stack.push(value);
        }
        RiteNode::Reclamation { reg: r } => {
            let value = msi.data_stack.pop().ok_or(ScrapcodeError::StackUnderflow)?;
            msi.registers[(*r & 0x7) as usize] = value;
            msi.set_flags(value);
        }
        RiteNode::Gaze { reg: r, addr } => {
            let address = (reg(msi, *addr) & 0xFFFF) as usize;
            let value = msi.memory[address] as i32;
            msi.registers[(*r & 0x7) as usize] = value;
            msi.set_flags(value);
        }
        RiteNode::Imprint { reg: r, addr } => {
            let address = (reg(msi, *addr) & 0xFFFF) as usize;
            // A sanctioned rite: no corruption, unlike raw Revelation
            // into sanctified memory.
            msi.memory[address] = reg(msi, *r) as u8;
        }
        RiteNode::Supplication { reg: r, mode } => {
            let idx = (*r & 0x7) as usize;
            match *mode {
                input_mode::BYTE => {
                    let value = io.read_byte().map(|b| b as i32).unwrap_or(-1);
                    msi.registers[idx] = value;
                    msi.set_flags(value);
                }
                input_mode::NUMBER => match io.read_line() {
                    None => {
                        msi.registers[idx] = -1;
                        msi.set_flags(-1);
                    }
                    Some(line) => {
                        let text = String::from_utf8_lossy(&line);
                        let value: i32 = text.trim().parse().map_err(|_| {
                            ScrapcodeError::InputFailed(format!(
                                "expected a number, received {:?}",
                                text.trim()
                            ))
                        })?;
                        msi.registers[idx] = value;
                        msi.set_flags(value);
                    }
                },
                input_mode::LINE => {
                    let address = (msi.registers[idx] & 0xFFFF) as usize;
                    match io.read_line() {
                        None => {
                            msi.registers[idx] = -1;
                            msi.set_flags(-1);
                        }
                        Some(line) => {
                            let room = crate::runtime::msi::MEMORY_SIZE - address;
                            let count = line.len().min(room.saturating_sub(1));
                            msi.memory[address..address + count].copy_from_slice(&line[..count]);
                            if address + count < crate::runtime::msi::MEMORY_SIZE {
                                msi.memory[address + count] = 0;
                            }
                            msi.registers[idx] = count as i32;
                            msi.set_flags(count as i32);
                        }
                    }
                }
                other => {
                    return Err(ScrapcodeError::InvalidOperand(format!(
                        "unknown supplication mode {}",
                        other
                    )));
                }
            }
        }
        RiteNode::Proclamation { reg: r, mode } => match *mode {
            output_mode::CHAR => io.write(&[reg(msi, *r) as u8]),
            output_mode::NUMBER => io.write(reg(msi, *r).to_string().as_bytes()),
            output_mode::NEWLINE => io.write(b"\n"),
            output_mode::STRING => {
                let start = (reg(msi, *r) & 0xFFFF) as usize;
                let mut end = start;
                while end < crate::runtime::msi::MEMORY_SIZE && msi.memory[end] != 0 {
                    end += 1;
                }
                let bytes = msi.memory[start..end].to_vec();
                io.write(&bytes);
            }
            other => {
                return Err(ScrapcodeError::InvalidOperand(format!(
                    "unknown proclamation mode {}",
                    other
                )));
            }
        },
        RiteNode::Stillness => {}
        RiteNode::LegacyCalc { a, b } => {
            msi.calculate(*a, *b);
            msi.set_flags(msi.registers[0]);
        }
        RiteNode::LegacyLoop(n) => {
            msi.repeat(*n);
            msi.adjust_temperament(-2);
        }
    }
    msi.check_corruption()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_revelation_increases_purity() {
        let mut msi = MSI::new();
        evaluate_rite(&RiteNode::Revelation(vec![1, 2, 3]), &mut msi).unwrap();
        assert!(msi.purity > 200);
    }

    #[test]
    fn test_decision_branch() {
        let mut msi = MSI::new();
        msi.bind(1); // R0 = 1
        evaluate_rite(&RiteNode::Decision(3), &mut msi).unwrap();
        assert_eq!(msi.pc, 4); // branched
    }

    #[test]
    fn test_calculation() {
        let mut msi = MSI::new();
        msi.registers[0] = 5;
        msi.registers[1] = 7;
        evaluate_rite(&RiteNode::Calculation { a: 0, b: 1 }, &mut msi).unwrap();
        assert_eq!(msi.registers[0], 12);
    }

    #[test]
    fn test_termination() {
        let mut msi = MSI::new();
        evaluate_rite(&RiteNode::Termination, &mut msi).unwrap();
        assert!(msi.halted);
    }
}
