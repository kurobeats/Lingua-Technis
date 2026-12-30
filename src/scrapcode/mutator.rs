use crate::parser::ast::RiteNode;
use crate::runtime::msi::MSI;

/// Scrapcode mutation engine.
///
/// When corruption is detected, mutates runtime state in unpredictable ways:
/// - Flips register bits randomly
/// - Swaps memory blocks
/// - Inverts rite semantics (e.g. Revelation → Termination)
///
/// Mutate a register by flipping a random bit based on corruption level.
pub fn mutate_register(msi: &mut MSI, reg: u8, corruption: i32) {
    if corruption <= 0 {
        return;
    }
    let reg_idx = (reg as usize) % 8;
    // Bit to flip derived from corruption value
    let bit = (corruption as u32) % 32;
    msi.registers[reg_idx] ^= 1i32 << bit;
}

/// Mutate memory at a given address.
pub fn mutate_memory(msi: &mut MSI, addr: u16, corruption: i32) {
    if corruption <= 0 {
        return;
    }
    let addr = (addr as usize) % msi.memory.len();
    let flip_byte = (corruption as u8).wrapping_mul(13);
    msi.memory[addr] ^= flip_byte;
}

/// Logic inversion: flip a RiteNode into its opposite.
/// Only applies when corruption is severe.
pub fn invert_rite(node: &RiteNode, corruption: i32) -> Option<RiteNode> {
    if corruption < 20 {
        return None;
    }
    // ponytail: simple inversion table, expand if needed
    match node {
        RiteNode::Termination => Some(RiteNode::Revelation(vec![0xFF])),
        RiteNode::Purification(code) => Some(RiteNode::Binding(*code)),
        RiteNode::Revelation(_) => Some(RiteNode::Termination),
        _ => None, // other rites don't invert
    }
}

/// Spread corruption to adjacent memory regions.
pub fn spread_corruption(msi: &mut MSI, origin: u16, corruption: i32) {
    let spread_radius = (corruption as usize).min(16);
    let base = origin as usize;
    for offset in 0..spread_radius {
        let idx = (base + offset) % msi.memory.len();
        msi.memory[idx] ^= 0xAA; // corruption pattern
        if offset > 0 {
            let idx2 = base.wrapping_sub(offset) % msi.memory.len();
            msi.memory[idx2] ^= 0x55;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mutate_register() {
        let mut msi = MSI::new();
        msi.registers[0] = 0;
        mutate_register(&mut msi, 0, 5);
        // Bit 5 flipped: 0 → 32
        assert_eq!(msi.registers[0], 32);
    }

    #[test]
    fn test_mutate_memory() {
        let mut msi = MSI::new();
        msi.memory[0] = 0xFF;
        mutate_memory(&mut msi, 0, 7);
        // 7 * 13 = 91 = 0x5B, 0xFF ^ 0x5B = 0xA4
        assert_eq!(msi.memory[0], 0xA4);
    }

    #[test]
    fn test_invert_rite() {
        let node = RiteNode::Termination;
        let inverted = invert_rite(&node, 25);
        assert!(inverted.is_some());
        assert!(matches!(inverted.unwrap(), RiteNode::Revelation(_)));
    }

    #[test]
    fn test_no_invert_low_corruption() {
        let node = RiteNode::Termination;
        assert!(invert_rite(&node, 10).is_none());
    }
}
