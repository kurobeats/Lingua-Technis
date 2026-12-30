use crate::parser::scrapcode_error::ScrapcodeError;

/// Invocation stack frame.
#[derive(Debug, Clone)]
pub struct InvocationFrame {
    /// Spirit ID invoked
    pub spirit_id: u8,
    /// Return address (program counter before invocation)
    pub return_pc: usize,
    /// Saved register state
    pub saved_registers: [i32; 8],
    /// Parameters passed to the spirit
    pub params: Vec<u8>,
}

/// Invocation call stack.
///
/// Max depth: 64 frames. Exceeding this triggers StackOverflow.
pub const MAX_INVOCATION_DEPTH: usize = 64;

#[derive(Debug, Clone)]
pub struct InvocationStack {
    frames: Vec<InvocationFrame>,
}

impl InvocationStack {
    pub fn new() -> Self {
        InvocationStack { frames: Vec::new() }
    }

    /// Push a new invocation frame.
    pub fn push(&mut self, frame: InvocationFrame) -> Result<(), ScrapcodeError> {
        if self.frames.len() >= MAX_INVOCATION_DEPTH {
            return Err(ScrapcodeError::StackOverflow);
        }
        self.frames.push(frame);
        Ok(())
    }

    /// Pop the top frame. Returns None if stack is empty.
    pub fn pop(&mut self) -> Option<InvocationFrame> {
        self.frames.pop()
    }

    /// Peek at the top frame.
    pub fn peek(&self) -> Option<&InvocationFrame> {
        self.frames.last()
    }

    /// Current depth.
    pub fn depth(&self) -> usize {
        self.frames.len()
    }

    /// Check if stack is empty.
    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    /// Clear all frames (emergency purge).
    pub fn clear(&mut self) {
        self.frames.clear();
    }
}

impl Default for InvocationStack {
    fn default() -> Self {
        InvocationStack::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_push_pop() {
        let mut stack = InvocationStack::new();
        let frame = InvocationFrame {
            spirit_id: 1,
            return_pc: 42,
            saved_registers: [0; 8],
            params: vec![1, 2, 3],
        };
        stack.push(frame.clone()).unwrap();
        assert_eq!(stack.depth(), 1);
        let popped = stack.pop().unwrap();
        assert_eq!(popped.spirit_id, 1);
        assert_eq!(popped.return_pc, 42);
    }

    #[test]
    fn test_stack_overflow() {
        let mut stack = InvocationStack::new();
        for i in 0..64 {
            stack
                .push(InvocationFrame {
                    spirit_id: i as u8,
                    return_pc: i,
                    saved_registers: [0; 8],
                    params: vec![],
                })
                .unwrap();
        }
        assert!(
            stack
                .push(InvocationFrame {
                    spirit_id: 64,
                    return_pc: 64,
                    saved_registers: [0; 8],
                    params: vec![],
                })
                .is_err()
        );
    }

    #[test]
    fn test_clear() {
        let mut stack = InvocationStack::new();
        stack
            .push(InvocationFrame {
                spirit_id: 1,
                return_pc: 0,
                saved_registers: [0; 8],
                params: vec![],
            })
            .unwrap();
        stack.clear();
        assert!(stack.is_empty());
    }
}
