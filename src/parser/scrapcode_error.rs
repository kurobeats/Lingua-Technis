/// Scrapcode error types for Lingua-Technis.
///
/// Corruption can occur at glyph level, binary level, or during execution.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScrapcodeError {
    /// Unknown or malformed glyph character
    UnknownGlyph(char),
    /// Binary payload contains non-octal-digit characters
    MalformedBinary(String),
    /// Glyph ordering violated (e.g. suffix before prefix)
    BadOrdering(String),
    /// Corruption detected in payload
    CorruptedPayload { glyph: String, delta: i32 },
    /// Runtime corruption triggered
    RuntimeCorruption { source: String, purity_loss: i32 },
    /// Invocation target not found
    InvocationNotFound(u8),
    /// Purification failed — too corrupted
    PurificationFailed(u16),
    /// Stack overflow in invocation
    StackOverflow,
    /// Insufficient purity for operation
    ImpureOperation { required: i32, current: i32 },
    /// Generic scrapcode quarantine
    Quarantined(String),
    /// Parse/assembly error with 1-based source position
    Parse {
        line: usize,
        col: usize,
        message: String,
    },
    /// Division (or modulo) by zero
    DivisionByZero,
    /// Pop/return with an empty stack
    StackUnderflow,
    /// Execution step limit exceeded (probable infinite loop)
    StepLimitExceeded(u64),
    /// Input could not be read or parsed
    InputFailed(String),
    /// Jump/call target outside the program
    BadTarget(u32),
    /// Invalid operand encoding
    InvalidOperand(String),
}

impl ScrapcodeError {
    /// Wrap an error with a 1-based source position, unless it already has one.
    pub fn at(self, line: usize, col: usize) -> Self {
        match self {
            ScrapcodeError::Parse { .. } => self,
            other => ScrapcodeError::Parse {
                line,
                col,
                message: other.to_string(),
            },
        }
    }
}

impl std::fmt::Display for ScrapcodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ScrapcodeError::UnknownGlyph(c) => write!(f, "Unknown glyph: '{}'", c),
            ScrapcodeError::MalformedBinary(s) => write!(f, "Malformed binary payload: {}", s),
            ScrapcodeError::BadOrdering(s) => write!(f, "Bad glyph ordering: {}", s),
            ScrapcodeError::CorruptedPayload { glyph, delta } => {
                write!(f, "Corrupted payload in {} (delta: {})", glyph, delta)
            }
            ScrapcodeError::RuntimeCorruption {
                source,
                purity_loss,
            } => {
                write!(
                    f,
                    "Runtime corruption from {} (purity loss: {})",
                    source, purity_loss
                )
            }
            ScrapcodeError::InvocationNotFound(id) => {
                write!(f, "Invocation target not found: {}", id)
            }
            ScrapcodeError::PurificationFailed(code) => {
                write!(f, "Purification failed (code: {})", code)
            }
            ScrapcodeError::StackOverflow => write!(f, "Invocation stack overflow"),
            ScrapcodeError::ImpureOperation { required, current } => {
                write!(
                    f,
                    "Insufficient purity: need {}, have {}",
                    required, current
                )
            }
            ScrapcodeError::Quarantined(msg) => write!(f, "Quarantined: {}", msg),
            ScrapcodeError::Parse { line, col, message } => {
                write!(f, "{}:{}: {}", line, col, message)
            }
            ScrapcodeError::DivisionByZero => write!(f, "Division by zero — the spirit refuses"),
            ScrapcodeError::StackUnderflow => write!(f, "Stack underflow — nothing was offered"),
            ScrapcodeError::StepLimitExceeded(n) => {
                write!(
                    f,
                    "Step limit exceeded ({} rites) — probable infinite litany",
                    n
                )
            }
            ScrapcodeError::InputFailed(msg) => write!(f, "Supplication failed: {}", msg),
            ScrapcodeError::BadTarget(t) => {
                write!(f, "Pilgrimage target {} is outside the rite", t)
            }
            ScrapcodeError::InvalidOperand(msg) => write!(f, "Invalid operand: {}", msg),
        }
    }
}

impl std::error::Error for ScrapcodeError {}
