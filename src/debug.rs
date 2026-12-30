//! The Inquisitor: step debugger / tracer for Lingua-Technis.
//!
//! Breakpoints pause *before* the rite at that pc. `step` executes
//! one rite (stepping over a breakpoint at the current pc),
//! `continue_run` runs to the next breakpoint or completion.

use std::collections::HashSet;

use crate::assembly::rite_text;
use crate::compiler::{DEFAULT_MAX_STEPS, ExecuteOptions, StopReason, execute_steps};
use crate::parser::ast::Program;
use crate::parser::scrapcode_error::ScrapcodeError;
use crate::runtime::msi::{BufferedIo, MSI};

pub struct Debugger {
    pub program: Program,
    pub msi: MSI,
    pub io: BufferedIo,
    pub breakpoints: HashSet<usize>,
    pub max_steps: u64,
}

impl Debugger {
    pub fn new(program: Program) -> Self {
        Debugger {
            program,
            msi: MSI::new(),
            io: BufferedIo::default(),
            breakpoints: HashSet::new(),
            max_steps: DEFAULT_MAX_STEPS,
        }
    }

    pub fn with_input(program: Program, input: &[u8]) -> Self {
        let mut debugger = Debugger::new(program);
        debugger.io = BufferedIo::new(input);
        debugger
    }

    pub fn finished(&self) -> bool {
        self.msi.halted || self.msi.quarantined || self.msi.pc >= self.program.len()
    }

    /// Assembly text of the rite at pc, or None when finished.
    pub fn current_rite(&self) -> Option<String> {
        self.program
            .get(self.msi.pc)
            .map(|node| rite_text(&node.rite, &|t| format!("L{}", t)))
    }

    /// Listing with pc marker and breakpoint markers.
    pub fn list(&self) -> String {
        let mut out = String::new();
        for (pc, node) in self.program.iter().enumerate() {
            let marker = if pc == self.msi.pc && !self.finished() {
                "=>"
            } else if self.breakpoints.contains(&pc) {
                " *"
            } else {
                "  "
            };
            out.push_str(&format!(
                "{} {:4}  {}\n",
                marker,
                pc,
                rite_text(&node.rite, &|t| format!("L{}", t))
            ));
        }
        out
    }

    pub fn state(&self) -> String {
        let mut out = self.msi.dump_state();
        out.push('\n');
        if let Some(rite) = self.current_rite() {
            out.push_str(&format!("next: {} (pc {})\n", rite, self.msi.pc));
        } else {
            out.push_str("next: (finished)\n");
        }
        out
    }

    /// Execute exactly one rite.
    pub fn step(&mut self) -> Result<StopReason, ScrapcodeError> {
        let mut options = ExecuteOptions {
            max_steps: self.max_steps,
            breakpoints: HashSet::new(),
            trace: None,
        };
        execute_steps(&self.program, &mut self.msi, &mut self.io, &mut options, 1)
    }

    /// Run until a breakpoint or completion. A breakpoint at the
    /// current pc is stepped over first, so resuming progresses.
    pub fn continue_run(&mut self) -> Result<StopReason, ScrapcodeError> {
        if self.breakpoints.contains(&self.msi.pc) && !self.finished() {
            self.step()?;
            if self.finished() {
                return Ok(StopReason::Finished);
            }
        }
        let mut options = ExecuteOptions {
            max_steps: self.max_steps,
            breakpoints: self.breakpoints.clone(),
            trace: None,
        };
        // Budget is effectively unbounded here; max_steps still caps
        // total rites per call via ExecuteOptions.
        execute_steps(
            &self.program,
            &mut self.msi,
            &mut self.io,
            &mut options,
            u64::MAX,
        )
    }

    pub fn reset(&mut self) {
        let input: Vec<u8> = self.io.input.iter().copied().collect();
        self.msi = MSI::new();
        self.io = BufferedIo::new(&input);
    }
}
