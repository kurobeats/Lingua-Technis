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
            ScrapcodeError::RuntimeCorruption { source, purity_loss } => {
                write!(f, "Runtime corruption from {} (purity loss: {})", source, purity_loss)
            }
            ScrapcodeError::InvocationNotFound(id) => {
                write!(f, "Invocation target not found: {}", id)
            }
            ScrapcodeError::PurificationFailed(code) => {
                write!(f, "Purification failed (code: {})", code)
            }
            ScrapcodeError::StackOverflow => write!(f, "Invocation stack overflow"),
            ScrapcodeError::ImpureOperation { required, current } => {
                write!(f, "Insufficient purity: need {}, have {}", required, current)
            }
            ScrapcodeError::Quarantined(msg) => write!(f, "Quarantined: {}", msg),
        }
    }
}

impl std::error::Error for ScrapcodeError {}
