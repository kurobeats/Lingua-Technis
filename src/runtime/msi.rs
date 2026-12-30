/// Machine-Spirit Instance (MSI) — Lingua-Technis virtual machine.
///
/// Per spec §5, all ranges are 0–255.
///
/// Tracks:
/// - **Purity**: spiritual health (0–255). Starts at 200.
/// - **Corruption**: scrapcode taint (0–255). Triggers quarantine at 128.
/// - **Temperament**: execution disposition (0–255). 128 = neutral.
use std::collections::VecDeque;
use std::io::{BufRead, Read, Write};

use crate::parser::scrapcode_error::ScrapcodeError;

/// I/O channel between a program and the outside world.
/// Supplication reads from it; Proclamation writes to it.
pub trait MachineIo {
    /// Next input byte, or None at end of input.
    fn read_byte(&mut self) -> Option<u8>;
    /// Next input line (without the newline), or None at end of input.
    /// A final line without a trailing newline still counts.
    fn read_line(&mut self) -> Option<Vec<u8>>;
    fn write(&mut self, bytes: &[u8]);
}

/// In-memory I/O: feed `input`, collect `output`. Used by tests,
/// the REPL, the debugger and `compile()`.
#[derive(Debug, Default, Clone)]
pub struct BufferedIo {
    pub input: VecDeque<u8>,
    pub output: Vec<u8>,
}

impl BufferedIo {
    pub fn new(input: &[u8]) -> Self {
        BufferedIo {
            input: input.iter().copied().collect(),
            output: Vec::new(),
        }
    }
    pub fn output_string(&self) -> String {
        String::from_utf8_lossy(&self.output).into_owned()
    }
}

impl MachineIo for BufferedIo {
    fn read_byte(&mut self) -> Option<u8> {
        self.input.pop_front()
    }
    fn read_line(&mut self) -> Option<Vec<u8>> {
        if self.input.is_empty() {
            return None;
        }
        let mut line = Vec::new();
        while let Some(b) = self.input.pop_front() {
            if b == b'\n' {
                break;
            }
            line.push(b);
        }
        if line.last() == Some(&b'\r') {
            line.pop();
        }
        Some(line)
    }
    fn write(&mut self, bytes: &[u8]) {
        self.output.extend_from_slice(bytes);
    }
}

/// Real stdin/stdout I/O for the CLI. Reads are line-buffered so
/// prompts appear before input is requested; output is flushed
/// after every write.
pub struct StdIo {
    stdin: std::io::BufReader<std::io::Stdin>,
    pending: VecDeque<u8>,
}

impl Default for StdIo {
    fn default() -> Self {
        Self::new()
    }
}

impl StdIo {
    pub fn new() -> Self {
        StdIo {
            stdin: std::io::BufReader::new(std::io::stdin()),
            pending: VecDeque::new(),
        }
    }
}

impl MachineIo for StdIo {
    fn read_byte(&mut self) -> Option<u8> {
        if let Some(b) = self.pending.pop_front() {
            return Some(b);
        }
        let mut buf = [0u8; 1];
        match self.stdin.read(&mut buf) {
            Ok(1) => Some(buf[0]),
            _ => None,
        }
    }
    fn read_line(&mut self) -> Option<Vec<u8>> {
        let mut line: Vec<u8> = self.pending.drain(..).collect();
        if !line.contains(&b'\n') {
            let mut rest = Vec::new();
            match self.stdin.read_until(b'\n', &mut rest) {
                Ok(0) if line.is_empty() => return None,
                Ok(_) => line.extend_from_slice(&rest),
                Err(_) if line.is_empty() => return None,
                Err(_) => {}
            }
        }
        // Anything after the first newline goes back to the pending queue.
        if let Some(pos) = line.iter().position(|&b| b == b'\n') {
            let tail: Vec<u8> = line.drain(pos + 1..).collect();
            line.pop(); // the newline itself
            self.pending = tail.into();
        }
        if line.last() == Some(&b'\r') {
            line.pop();
        }
        Some(line)
    }
    fn write(&mut self, bytes: &[u8]) {
        let mut out = std::io::stdout().lock();
        let _ = out.write_all(bytes);
        let _ = out.flush();
    }
}

pub const MEMORY_SIZE: usize = 65536;
pub const MAX_PURITY: i32 = 255;
pub const INITIAL_PURITY: i32 = 200;
pub const CORRUPTION_QUARANTINE_THRESHOLD: i32 = 128;
pub const NEUTRAL_TEMPERAMENT: i32 = 128;
pub const MAX_INVOCATION_DEPTH: u32 = 16; // spec §8: recursion > 16 = scrapcode
/// Number of 256-byte blocks in memory.
pub const BLOCK_COUNT: usize = MEMORY_SIZE / 256;

/// Memory block mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryMode {
    Sanctified,
    Bound(u8),
    Unleashed,
}

#[derive(Debug, Clone)]
pub struct MSI {
    pub purity: i32,
    pub corruption: i32,
    pub temperament: i32,
    pub registers: [i32; 8],
    pub memory: Vec<u8>,
    pub memory_modes: Vec<MemoryMode>,
    pub halted: bool,
    pub quarantined: bool,
    pub pc: usize,
    pub loop_stack: Vec<usize>,
    pub invocation_depth: u32,
    /// Comparison flags set by Discernment and Transmutation.
    pub flag_zero: bool,
    pub flag_negative: bool,
    /// Return addresses for Summoning / macro invocation.
    pub call_stack: Vec<usize>,
    /// Data stack for Offering / Reclamation.
    pub data_stack: Vec<i32>,
    /// Buffered I/O used when no explicit channel is supplied.
    pub io: BufferedIo,
}

impl MSI {
    pub fn new() -> Self {
        MSI {
            purity: INITIAL_PURITY,
            corruption: 0,
            temperament: NEUTRAL_TEMPERAMENT,
            registers: [0; 8],
            memory: vec![0; MEMORY_SIZE],
            memory_modes: vec![MemoryMode::Sanctified; 256],
            halted: false,
            quarantined: false,
            pc: 0,
            loop_stack: Vec::new(),
            invocation_depth: 0,
            flag_zero: false,
            flag_negative: false,
            call_stack: Vec::new(),
            data_stack: Vec::new(),
            io: BufferedIo::default(),
        }
    }

    pub fn read_byte(&self, addr: u16) -> Result<u8, ScrapcodeError> {
        let addr = addr as usize;
        if addr >= MEMORY_SIZE {
            return Err(ScrapcodeError::Quarantined(format!(
                "Memory address {} out of bounds",
                addr
            )));
        }
        let _block = addr / 256;
        Ok(self.memory[addr])
    }

    pub fn write_byte(&mut self, addr: u16, value: u8) -> Result<(), ScrapcodeError> {
        let addr = addr as usize;
        if addr >= MEMORY_SIZE {
            return Err(ScrapcodeError::Quarantined(format!(
                "Memory address {} out of bounds",
                addr
            )));
        }
        let block = addr / 256;
        match self.memory_modes[block] {
            MemoryMode::Sanctified => {
                self.corruption = (self.corruption + 1).min(MAX_PURITY);
                self.memory[addr] = value;
                self.check_corruption()?;
            }
            MemoryMode::Bound(_) | MemoryMode::Unleashed => {
                self.memory[addr] = value;
            }
        }
        Ok(())
    }

    /// Reveal data into memory at address derived from R0.
    pub fn reveal(&mut self, bytes: &[u8]) -> Result<(), ScrapcodeError> {
        let base_addr = self.registers[0] as u16;
        for (i, &byte) in bytes.iter().enumerate() {
            let addr = base_addr.wrapping_add(i as u16);
            self.write_byte(addr, byte)?;
        }
        self.purity = (self.purity + 1).min(MAX_PURITY);
        Ok(())
    }

    /// Decision: branch if R0 != 0.
    pub fn decide(&mut self, offset: u8) -> bool {
        if self.registers[0] != 0 {
            self.pc = self.pc.wrapping_add(offset as usize + 1);
            true
        } else {
            self.pc = self.pc.wrapping_add(1);
            false
        }
    }

    /// Bind: set R0 to a value.
    pub fn bind(&mut self, value: u16) {
        self.registers[0] = value as i32;
    }

    /// Calculate: R0 = R[a] + R[b].
    pub fn calculate(&mut self, op_a: u8, op_b: u8) {
        let a = self.registers[(op_a & 0x7) as usize];
        let b = self.registers[(op_b & 0x7) as usize];
        self.registers[0] = a.wrapping_add(b);
    }

    /// Continuance: set up a loop of N iterations.
    pub fn repeat(&mut self, n: u8) {
        if self.loop_stack.last() == Some(&self.pc) {
            return; // already looping
        }
        if n > 0 {
            self.loop_stack.push(self.pc);
            self.registers[7] = n as i32;
        }
    }

    /// Purification: attempt to cleanse corruption.
    pub fn purify(&mut self, code: u16) -> Result<(), ScrapcodeError> {
        match code {
            0x0000 => {
                self.corruption = (self.corruption - 5).max(0);
                self.purity = (self.purity + 2).min(MAX_PURITY);
            }
            0x0001 => {
                self.corruption = (self.corruption - 20).max(0);
                self.purity = (self.purity + 10).min(MAX_PURITY);
            }
            0xFF00 => {
                // Catastrophic failure purge (spec §8)
                self.corruption = (self.corruption - 10).max(0);
                self.purity = (self.purity + 5).min(MAX_PURITY);
            }
            0xF00F => {
                // Ritual purification (full cleanse, spec §8 example)
                self.corruption = (self.corruption - 30).max(0);
                self.purity = (self.purity + 10).min(MAX_PURITY);
            }
            0xFFFF => {
                self.corruption = 0;
                self.purity = INITIAL_PURITY;
                self.quarantined = false;
            }
            _ => {
                return Err(ScrapcodeError::PurificationFailed(code));
            }
        }
        Ok(())
    }

    /// Terminate execution.
    pub fn terminate(&mut self) {
        self.halted = true;
    }

    /// Check corruption and trigger quarantine if needed.
    pub fn check_corruption(&mut self) -> Result<(), ScrapcodeError> {
        if self.corruption >= CORRUPTION_QUARANTINE_THRESHOLD {
            self.quarantined = true;
            return Err(ScrapcodeError::Quarantined(format!(
                "Corruption threshold reached: {}",
                self.corruption
            )));
        }
        if self.purity <= 0 {
            return Err(ScrapcodeError::ImpureOperation {
                required: 1,
                current: self.purity,
            });
        }
        Ok(())
    }

    /// Record comparison flags for a result value.
    pub fn set_flags(&mut self, value: i32) {
        self.flag_zero = value == 0;
        self.flag_negative = value < 0;
    }

    /// Human-readable state dump (debugger / REPL / trace).
    pub fn dump_state(&self) -> String {
        format!(
            "pc={} purity={} corruption={} temperament={} flags[zero={} negative={}] halted={} quarantined={}\nregisters: R0={} R1={} R2={} R3={} R4={} R5={} R6={} R7={}\ncall_stack={:?} data_stack={:?}",
            self.pc,
            self.purity,
            self.corruption,
            self.temperament,
            self.flag_zero,
            self.flag_negative,
            self.halted,
            self.quarantined,
            self.registers[0],
            self.registers[1],
            self.registers[2],
            self.registers[3],
            self.registers[4],
            self.registers[5],
            self.registers[6],
            self.registers[7],
            self.call_stack,
            self.data_stack,
        )
    }

    /// Hex dump of a memory range, clamped to memory bounds.
    pub fn dump_memory(&self, start: usize, len: usize) -> String {
        let start = start.min(MEMORY_SIZE);
        let end = start.saturating_add(len).min(MEMORY_SIZE);
        let mut out = String::new();
        for chunk_start in (start..end).step_by(16) {
            let chunk_end = (chunk_start + 16).min(end);
            let hex: Vec<String> = self.memory[chunk_start..chunk_end]
                .iter()
                .map(|b| format!("{:02x}", b))
                .collect();
            let ascii: String = self.memory[chunk_start..chunk_end]
                .iter()
                .map(|&b| {
                    if (0x20..0x7f).contains(&b) {
                        b as char
                    } else {
                        '.'
                    }
                })
                .collect();
            out.push_str(&format!(
                "{:04x}: {:<47}  {}\n",
                chunk_start,
                hex.join(" "),
                ascii
            ));
        }
        if out.is_empty() {
            out.push_str("(empty range)\n");
        }
        out
    }

    /// Adjust temperament within 0–255.
    pub fn adjust_temperament(&mut self, delta: i32) {
        self.temperament = (self.temperament + delta).clamp(0, MAX_PURITY);
    }
}

impl Default for MSI {
    fn default() -> Self {
        MSI::new()
    }
}

/// Set memory mode for a range of blocks.
pub fn set_memory_mode(
    modes: &mut [MemoryMode],
    start_block: usize,
    count: usize,
    mode: MemoryMode,
) {
    for block in modes.iter_mut().skip(start_block).take(count) {
        *block = mode;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_msi_initial_state() {
        let msi = MSI::new();
        assert_eq!(msi.purity, 200);
        assert_eq!(msi.corruption, 0);
        assert_eq!(msi.temperament, 128);
        assert_eq!(msi.registers, [0; 8]);
        assert!(!msi.halted);
        assert!(!msi.quarantined);
    }

    #[test]
    fn test_revelation_increases_purity() {
        let mut msi = MSI::new();
        msi.reveal(&[1, 2, 3]).unwrap();
        assert!(msi.purity > INITIAL_PURITY);
    }

    #[test]
    fn test_corruption_threshold() {
        let mut msi = MSI::new();
        msi.corruption = 127;
        assert!(msi.check_corruption().is_ok());
        msi.corruption = 128;
        assert!(msi.check_corruption().is_err());
    }

    #[test]
    fn test_purification_reduces_corruption() {
        let mut msi = MSI::new();
        msi.corruption = 30;
        msi.purify(0x0000).unwrap();
        assert_eq!(msi.corruption, 25);
        msi.purify(0x0001).unwrap();
        assert_eq!(msi.corruption, 5);
    }

    #[test]
    fn test_full_purge() {
        let mut msi = MSI::new();
        msi.corruption = 50;
        msi.purity = 20;
        msi.quarantined = true;
        msi.purify(0xFFFF).unwrap();
        assert_eq!(msi.corruption, 0);
        assert_eq!(msi.purity, INITIAL_PURITY);
        assert!(!msi.quarantined);
    }

    #[test]
    fn test_catastrophic_purge() {
        let mut msi = MSI::new();
        msi.corruption = 30;
        msi.purify(0xFF00).unwrap();
        assert_eq!(msi.corruption, 20);
        assert_eq!(msi.purity, 205);
    }

    #[test]
    fn test_bind_and_decide() {
        let mut msi = MSI::new();
        msi.bind(42);
        assert_eq!(msi.registers[0], 42);
        let branched = msi.decide(3);
        assert!(branched);
    }

    #[test]
    fn test_calculate() {
        let mut msi = MSI::new();
        msi.registers[0] = 10;
        msi.registers[1] = 20;
        msi.calculate(0, 1);
        assert_eq!(msi.registers[0], 30);
    }

    #[test]
    fn test_terminate() {
        let mut msi = MSI::new();
        msi.terminate();
        assert!(msi.halted);
    }

    #[test]
    fn test_set_memory_mode() {
        let mut modes = vec![MemoryMode::Sanctified; 4];
        set_memory_mode(&mut modes, 1, 2, MemoryMode::Unleashed);
        assert_eq!(modes[0], MemoryMode::Sanctified);
        assert_eq!(modes[1], MemoryMode::Unleashed);
        assert_eq!(modes[2], MemoryMode::Unleashed);
        assert_eq!(modes[3], MemoryMode::Sanctified);
    }
}
