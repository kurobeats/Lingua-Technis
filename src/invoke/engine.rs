use crate::parser::scrapcode_error::ScrapcodeError;
use crate::runtime::msi::{MSI, MachineIo};
use crate::scrapcode::detector::detect_invocation_possession;

/// Invocation return types.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvocationResult {
    /// Success with blessing (data returned)
    Blessing(Vec<u8>),
    /// Success with binding (register update)
    Binding { register: u8, value: u8 },
    /// Omen: warning or partial failure
    Omen(String),
}

/// Invocation engine: dispatches sub-spirit calls.
///
/// Invocations are identified by an 8-bit ID and a parameter vector.
/// Possessed invocations (ID >= 240) trigger corruption.
pub fn invoke(msi: &mut MSI, id: u8, params: &[u8]) -> Result<InvocationResult, ScrapcodeError> {
    let mut io = std::mem::take(&mut msi.io);
    let result = invoke_io(msi, id, params, &mut io);
    msi.io = io;
    result
}

pub fn invoke_io(
    msi: &mut MSI,
    id: u8,
    params: &[u8],
    io: &mut dyn MachineIo,
) -> Result<InvocationResult, ScrapcodeError> {
    // Depth tracking (spec §8: recursion > 16 = scrapcode)
    msi.invocation_depth += 1;
    if msi.invocation_depth > 16 {
        msi.invocation_depth -= 1;
        return Err(ScrapcodeError::StackOverflow);
    }
    let result = invoke_inner(msi, id, params, io);
    msi.invocation_depth -= 1;
    result
}

/// Inner dispatch — real spirit logic.
fn invoke_inner(
    msi: &mut MSI,
    id: u8,
    params: &[u8],
    io: &mut dyn MachineIo,
) -> Result<InvocationResult, ScrapcodeError> {
    // Check for invocation possession
    if detect_invocation_possession(id) {
        msi.corruption += 10;
        msi.purity -= 5;
        msi.check_corruption()?;
        return Err(ScrapcodeError::RuntimeCorruption {
            source: format!("Possessed invocation id={}", id),
            purity_loss: 5,
        });
    }

    // Dispatch to sub-spirit based on ID range.
    // Return registers per spec §6: Blessings→R0, Bindings→R1-R3, Omens→R7
    match id {
        0x00 => {
            msi.registers[0] = 0;
            Ok(InvocationResult::Blessing(vec![]))
        }
        0x01 => {
            if let Some(&first) = params.first() {
                msi.registers[0] = first as i32;
            }
            Ok(InvocationResult::Blessing(params.to_vec()))
        }
        0x02 => {
            let sum: u8 = params.iter().copied().fold(0u8, u8::wrapping_add);
            msi.registers[1] = sum as i32;
            Ok(InvocationResult::Binding {
                register: 1,
                value: sum,
            })
        }
        0x03 => {
            let addr = msi.registers[0] as u16;
            let count = params.len() as i32;
            for (i, &b) in params.iter().enumerate() {
                msi.write_byte(addr.wrapping_add(i as u16), b)?;
            }
            msi.registers[2] = count;
            Ok(InvocationResult::Binding {
                register: 2,
                value: count as u8,
            })
        }
        // 0x04 Herald: proclaim params as raw bytes.
        0x04 => {
            io.write(params);
            msi.registers[0] = params.len() as i32;
            Ok(InvocationResult::Blessing(params.to_vec()))
        }
        // 0x05 Listener: supplicate one byte into R0 (-1 at end).
        0x05 => {
            let value = io.read_byte().map(|b| b as i32).unwrap_or(-1);
            msi.registers[0] = value;
            Ok(InvocationResult::Blessing(vec![]))
        }
        // 0x06 Herald of Numbers: proclaim R0 in decimal.
        0x06 => {
            io.write(msi.registers[0].to_string().as_bytes());
            Ok(InvocationResult::Blessing(vec![]))
        }
        // 0x07 Gaze: R0 = memory[R0 & 0xFFFF].
        0x07 => {
            let value = msi.memory[(msi.registers[0] & 0xFFFF) as usize] as i32;
            msi.registers[0] = value;
            Ok(InvocationResult::Blessing(vec![value as u8]))
        }
        // 0x08 Imprint: memory[R0 & 0xFFFF] = first param (or R1).
        0x08 => {
            let addr = (msi.registers[0] & 0xFFFF) as usize;
            let value = params.first().copied().unwrap_or(msi.registers[1] as u8);
            msi.memory[addr] = value;
            Ok(InvocationResult::Binding { register: 1, value })
        }
        // Remaining system spirits are named but dormant: a blessing
        // of silence rather than an error.
        0x09..=0x0F => Ok(InvocationResult::Blessing(vec![])),
        0x10..=0xEF => {
            msi.purity -= 1;
            msi.registers[7] = id as i32;
            Ok(InvocationResult::Omen(format!(
                "Unregistered spirit id={}",
                id
            )))
        }
        _ => Err(ScrapcodeError::InvocationNotFound(id)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_invocation() {
        let mut msi = MSI::new();
        let result = invoke(&mut msi, 0x00, &[10]).unwrap();
        assert_eq!(result, InvocationResult::Blessing(vec![]));
    }

    #[test]
    fn test_echo_spirit() {
        let mut msi = MSI::new();
        let result = invoke(&mut msi, 0x01, &[1, 2, 3]).unwrap();
        assert_eq!(result, InvocationResult::Blessing(vec![1, 2, 3]));
    }

    #[test]
    fn test_summon_spirit() {
        let mut msi = MSI::new();
        invoke(&mut msi, 0x02, &[10, 20, 30]).unwrap();
        // binding → R1 per spec §6
        assert_eq!(msi.registers[1], 60);
    }

    #[test]
    fn test_seal_spirit() {
        let mut msi = MSI::new();
        msi.registers[0] = 100;
        invoke(&mut msi, 0x03, &[0x42]).unwrap();
        assert_eq!(msi.memory[100], 0x42);
        assert_eq!(msi.registers[2], 1); // binding count → R2
    }

    #[test]
    fn test_possessed_invocation() {
        let mut msi = MSI::new();
        assert!(invoke(&mut msi, 255, &[]).is_err());
        assert!(msi.corruption > 0);
    }

    #[test]
    fn test_user_spirit_omen() {
        let mut msi = MSI::new();
        let result = invoke(&mut msi, 0x20, &[]).unwrap();
        assert!(matches!(result, InvocationResult::Omen(_)));
    }
}
