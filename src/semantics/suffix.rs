use crate::parser::ast::RiteSuffix;
use crate::parser::scrapcode_error::ScrapcodeError;
use crate::runtime::msi::{MAX_PURITY, MSI};

/// Apply suffix semantics per spec §4.
///
/// - **Sanctify (▣▢▣)**: Safe execution. Purity increases, corruption decreases.
/// - **Bind (⌖◊⌖)**: Persistent state. Memory writes allowed, temperament attentive.
/// - **Unleash (●●●)**: Raw execution. Purity decreases, corruption increases.
pub fn apply_suffix(msi: &mut MSI, suffix: RiteSuffix) -> Result<(), ScrapcodeError> {
    match suffix {
        RiteSuffix::Sanctify | RiteSuffix::LegacySanctify => {
            msi.purity = (msi.purity + 3).min(MAX_PURITY);
            msi.corruption = (msi.corruption - 2).max(0);
            msi.temperament = (msi.temperament - 5).max(0); // calms
            Ok(())
        }
        RiteSuffix::Bind(reg) => {
            let val = msi.registers[0];
            msi.registers[(reg as usize) % 8] = val;
            msi.temperament = (msi.temperament + 3).min(MAX_PURITY); // attentive
            Ok(())
        }
        RiteSuffix::LegacyBind => {
            // Legacy bind has no target register: R0 stays bound to itself.
            msi.temperament = (msi.temperament + 3).min(MAX_PURITY);
            Ok(())
        }
        RiteSuffix::Unleash | RiteSuffix::LegacyUnleash => {
            use crate::runtime::msi::{BLOCK_COUNT, MemoryMode, set_memory_mode};
            let current_block = (msi.registers[0] as usize) / 256;
            if current_block < BLOCK_COUNT {
                set_memory_mode(
                    &mut msi.memory_modes,
                    current_block,
                    1,
                    MemoryMode::Unleashed,
                );
            }
            msi.purity = (msi.purity - 5).max(0);
            msi.corruption = (msi.corruption + 3).min(MAX_PURITY);
            msi.temperament = (msi.temperament + 10).min(MAX_PURITY); // rises
            msi.check_corruption()?;
            Ok(())
        }
        RiteSuffix::None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanctify_boosts_purity_reduces_corruption() {
        let mut msi = MSI::new();
        msi.corruption = 10;
        let before_purity = msi.purity;
        apply_suffix(&mut msi, RiteSuffix::Sanctify).unwrap();
        assert!(msi.purity > before_purity);
        assert!(msi.corruption < 10);
    }

    #[test]
    fn test_bind_stores_result() {
        let mut msi = MSI::new();
        msi.registers[0] = 42;
        apply_suffix(&mut msi, RiteSuffix::Bind(3)).unwrap();
        assert_eq!(msi.registers[3], 42);
    }

    #[test]
    fn test_unleash_increases_corruption_decreases_purity() {
        let mut msi = MSI::new();
        msi.registers[0] = 0;
        let before_purity = msi.purity;
        apply_suffix(&mut msi, RiteSuffix::Unleash).unwrap();
        assert!(msi.corruption > 0);
        assert!(msi.purity < before_purity);
    }

    #[test]
    fn test_none_noop() {
        let mut msi = MSI::new();
        let purity = msi.purity;
        apply_suffix(&mut msi, RiteSuffix::None).unwrap();
        assert_eq!(msi.purity, purity);
    }
}
