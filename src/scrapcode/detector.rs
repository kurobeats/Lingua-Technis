/// Scrapcode detection engine.
///
/// Scans glyphs and payloads for corruption patterns:
/// - **Glyph-rot**: unknown or malformed glyph characters
/// - **Binary-warp**: corrupted binary payload (non-binary chars, wrong length)
/// - **Logic inversion**: suspicious patterns that may invert operations
/// - **Invocation possession**: corrupted invocation IDs
///
/// Corruption severity levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CorruptionLevel {
    Clean = 0,
    Tainted = 1,
    Corrupted = 2,
    Possessed = 3,
}

/// Analyze a glyph character for corruption.
pub fn analyze_glyph(ch: char) -> CorruptionLevel {
    // Valid glyphs in Lingua-Technis
    const VALID_GLYPHS: &[char] = &['◊', '◆', '◎', '⬡', '⊕', '↻', '✦', '⊘', '+', '~', '!', '_'];
    if VALID_GLYPHS.contains(&ch) {
        CorruptionLevel::Clean
    } else if ch.is_ascii_graphic() {
        // Common ASCII — possibly tainted
        CorruptionLevel::Tainted
    } else {
        // Unknown Unicode — corrupted
        CorruptionLevel::Corrupted
    }
}

/// Analyze a binary payload string for corruption.
pub fn analyze_payload(payload: &str) -> CorruptionLevel {
    if payload.is_empty() {
        return CorruptionLevel::Clean;
    }
    let mut bad_chars = 0u32;
    let mut total_chars = 0u32;
    let mut all_ones_count = 0u32;
    let mut all_zeros_count = 0u32;

    for group in payload.split('_') {
        total_chars += 1;
        match group {
            "11111111" => all_ones_count += 1,
            "00000000" => all_zeros_count += 1,
            _ => {}
        }
        for ch in group.chars() {
            if ch != '0' && ch != '1' {
                bad_chars += 1;
            }
        }
    }

    if bad_chars > 0 {
        if bad_chars > total_chars / 2 {
            CorruptionLevel::Possessed
        } else {
            CorruptionLevel::Corrupted
        }
    } else if all_ones_count > 3 || all_zeros_count > 3 {
        CorruptionLevel::Tainted
    } else {
        CorruptionLevel::Clean
    }
}

/// Full corruption detection: glyph + payload → corruption delta.
pub fn detect_corruption(glyph_name: &str, payload: &str) -> i32 {
    let mut delta = 0;
    // Analyze payload
    match analyze_payload(payload) {
        CorruptionLevel::Clean => {}
        CorruptionLevel::Tainted => delta += 2,
        CorruptionLevel::Corrupted => delta += 10,
        CorruptionLevel::Possessed => delta += 25,
    }
    // Glyph-rot: check for invalid glyph names
    if !matches!(
        glyph_name,
        "Revelation"
            | "Decision"
            | "Binding"
            | "Invocation"
            | "Calculation"
            | "Continuance"
            | "Purification"
            | "Termination"
            | "MacroDefinition"
            | "MacroEnd"
            | "MacroInvocation"
    ) {
        delta += 15;
    }
    delta
}

/// Check if a payload triggers invocation possession (corrupted invocation target).
pub fn detect_invocation_possession(id: u8) -> bool {
    // Possessed if ID is in reserved/cursed range
    id >= 240
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_corruption_clean() {
        assert_eq!(detect_corruption("Revelation", "01010101"), 0);
    }

    #[test]
    fn test_detect_corruption_tainted() {
        assert_eq!(
            detect_corruption("Revelation", "11111111_11111111_11111111_11111111"),
            2
        );
    }

    #[test]
    fn test_detect_corruption_possessed() {
        assert!(detect_corruption("Revelation", "01XX01XX_01XX01XX") >= 10);
    }

    #[test]
    fn test_detect_glyph_rot() {
        assert!(detect_corruption("UnknownRite", "01010101") > 0);
    }

    #[test]
    fn test_analyze_glyph_clean() {
        assert_eq!(analyze_glyph('◊'), CorruptionLevel::Clean);
    }

    #[test]
    fn test_analyze_glyph_tainted() {
        assert_eq!(analyze_glyph('A'), CorruptionLevel::Tainted);
    }

    #[test]
    fn test_invocation_possession() {
        assert!(detect_invocation_possession(255));
        assert!(!detect_invocation_possession(10));
    }
}
