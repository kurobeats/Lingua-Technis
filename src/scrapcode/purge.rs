use crate::parser::scrapcode_error::ScrapcodeError;
use crate::runtime::msi::{MSI, INITIAL_PURITY, MAX_PURITY};

/// Scrapcode purification engine.
///
/// Implements purification rites at various levels:
/// - Minor purification: cleanses light taint
/// - Major purification: removes significant corruption
/// - Full purge: complete reset of corruption state

/// Attempt a minor purification (code 0x0000).
pub fn minor_purge(msi: &mut MSI) -> Result<(), ScrapcodeError> {
    if msi.corruption > 50 {
        return Err(ScrapcodeError::PurificationFailed(0x0000));
    }
    msi.corruption = (msi.corruption - 5).max(0);
    msi.purity = (msi.purity + 2).min(MAX_PURITY as i32);
    Ok(())
}

/// Attempt a major purification (code 0x0001).
pub fn major_purge(msi: &mut MSI) -> Result<(), ScrapcodeError> {
    if msi.corruption > 80 {
        return Err(ScrapcodeError::PurificationFailed(0x0001));
    }
    msi.corruption = (msi.corruption - 20).max(0);
    msi.purity = (msi.purity + 10).min(MAX_PURITY as i32);
    Ok(())
}

/// Full purge (code 0xFFFF): reset all corruption.
pub fn full_purge(msi: &mut MSI) -> Result<(), ScrapcodeError> {
    msi.corruption = 0;
    msi.purity = INITIAL_PURITY;
    msi.quarantined = false;
    Ok(())
}

/// Purify a specific memory range, undoing corruption patterns.
pub fn purify_memory(msi: &mut MSI, start: u16, len: u16) {
    let start = (start as usize).min(msi.memory.len());
    let end = (start + len as usize).min(msi.memory.len());
    for byte in &mut msi.memory[start..end] {
        // Undo common corruption patterns
        if *byte == 0xAA || *byte == 0x55 {
            *byte = 0;
        }
    }
}

/// Calculate the purity cost of a purification.
pub fn purification_cost(code: u16) -> i32 {
    match code {
        0x0000 => 1,
        0x0001 => 5,
        0xFFFF => 20,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_minor_purge_reduces_corruption() {
        let mut msi = MSI::new();
        msi.corruption = 10;
        minor_purge(&mut msi).unwrap();
        assert_eq!(msi.corruption, 5);
        assert!(msi.purity > 100);
    }

    #[test]
    fn test_minor_purge_too_corrupted() {
        let mut msi = MSI::new();
        msi.corruption = 60;
        assert!(minor_purge(&mut msi).is_err());
    }

    #[test]
    fn test_full_purge_always_works() {
        let mut msi = MSI::new();
        msi.corruption = 99;
        msi.purity = 5;
        msi.quarantined = true;
        full_purge(&mut msi).unwrap();
        assert_eq!(msi.corruption, 0);
        assert_eq!(msi.purity, 200);
        assert!(!msi.quarantined);
    }

    #[test]
    fn test_purify_memory() {
        let mut msi = MSI::new();
        msi.memory[0] = 0xAA;
        msi.memory[1] = 0x55;
        msi.memory[2] = 0x42;
        purify_memory(&mut msi, 0, 3);
        assert_eq!(msi.memory[0], 0);
        assert_eq!(msi.memory[1], 0);
        assert_eq!(msi.memory[2], 0x42); // not a corruption pattern
    }

    #[test]
    fn test_purification_cost() {
        assert_eq!(purification_cost(0x0000), 1);
        assert_eq!(purification_cost(0x0001), 5);
        assert_eq!(purification_cost(0xFFFF), 20);
    }
}
