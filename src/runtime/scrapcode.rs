/// Runtime scrapcode state machine.
///
/// Tracks corruption spread patterns and emission of scrapcode flags.

pub struct ScrapcodeState {
    /// Number of corruption events detected this execution
    pub events: u32,
    /// Current corruption spread rate (0–10)
    pub spread_rate: u8,
    /// Quarantine flag
    pub quarantined: bool,
}

impl ScrapcodeState {
    pub fn new() -> Self {
        ScrapcodeState {
            events: 0,
            spread_rate: 0,
            quarantined: false,
        }
    }

    /// Record a corruption event. Returns true if quarantine triggered.
    pub fn record_event(&mut self) -> bool {
        self.events += 1;
        // Spread rate increases after every 5 events
        self.spread_rate = ((self.events / 5) as u8).min(10);
        // Quarantine triggers at 15 events
        if self.events >= 15 {
            self.quarantined = true;
        }
        self.quarantined
    }

    /// Check if corruption has spread to a given memory address.
    /// Simulates probabilistic spread based on spread_rate.
    pub fn is_corrupted(&self, addr: u16, event_counter: u32) -> bool {
        if self.spread_rate == 0 {
            return false;
        }
        // Deterministic pseudo-random: XOR of address and event counter
        let hash = (addr as u32) ^ event_counter;
        // Higher spread rate = more addresses considered corrupted
        (hash % 10) < self.spread_rate as u32
    }

    /// Reset scrapcode state (e.g. after purification)
    pub fn reset(&mut self) {
        self.events = 0;
        self.spread_rate = 0;
        self.quarantined = false;
    }
}

impl Default for ScrapcodeState {
    fn default() -> Self {
        ScrapcodeState::new()
    }
}

/// Detect corruption in a glyph+payload combination.
/// Returns the corruption delta.
pub fn detect_corruption(glyph_name: &str, payload: &str) -> i32 {
    // Clean payloads: all valid binary with no anomalous patterns
    if payload.is_empty() {
        return 0;
    }
    // Check for corruption markers: non-binary chars, irregular patterns
    let mut delta = 0;
    for ch in payload.chars() {
        match ch {
            '0' | '1' | '_' => {} // clean
            _ => {
                // Corrupted character found
                delta += 5;
            }
        }
    }
    // Additional heuristics for common corruption patterns
    // ponytail: simple pattern detection, add ML-based detector if needed
    if payload.contains("11111111") || payload.contains("00000000") {
        // Suspicious all-ones or all-zeros byte
        delta += 1;
    }
    let _ = glyph_name; // reserved for glyph-specific checks
    delta
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_corruption_clean() {
        assert_eq!(detect_corruption("Revelation", "01010101"), 0);
    }

    #[test]
    fn test_detect_corruption_dirty() {
        assert!(detect_corruption("Revelation", "01XX0101") > 0);
    }

    #[test]
    fn test_scrapcode_state_new() {
        let state = ScrapcodeState::new();
        assert_eq!(state.events, 0);
        assert_eq!(state.spread_rate, 0);
        assert!(!state.quarantined);
    }

    #[test]
    fn test_scrapcode_quarantine_trigger() {
        let mut state = ScrapcodeState::new();
        for _ in 0..14 {
            assert!(!state.record_event());
        }
        assert!(state.record_event()); // 15th triggers quarantine
    }

    #[test]
    fn test_scrapcode_reset() {
        let mut state = ScrapcodeState::new();
        state.record_event();
        state.reset();
        assert_eq!(state.events, 0);
    }
}
