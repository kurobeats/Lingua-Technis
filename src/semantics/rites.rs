use crate::parser::ast::RiteNode;
use crate::parser::scrapcode_error::ScrapcodeError;
use crate::runtime::msi::MSI;

/// Evaluate a single Rite AST node against the MSI runtime.
pub fn evaluate_rite(node: &RiteNode, msi: &mut MSI) -> Result<(), ScrapcodeError> {
    match node {
        RiteNode::Revelation(bytes) => {
            msi.reveal(bytes)?;
            msi.adjust_temperament(1); // revelation calms
        }
        RiteNode::Decision(offset) => {
            msi.decide(*offset);
            msi.adjust_temperament(-1); // branching agitates
        }
        RiteNode::Binding(value) => {
            msi.bind(*value);
        }
        RiteNode::Invocation { id, params } => {
            // Call real invocation engine, not the MSI stub
            let _result = crate::invoke::engine::invoke(msi, *id, params)?;
            msi.adjust_temperament(-5);
        }
        RiteNode::Calculation { a, b } => {
            msi.calculate(*a, *b);
        }
        RiteNode::Continuance(n) => {
            msi.repeat(*n);
            msi.adjust_temperament(-2);
        }
        RiteNode::Purification(code) => {
            msi.purify(*code)?;
            msi.adjust_temperament(5); // purification soothes
        }
        RiteNode::Termination => {
            msi.terminate();
        }
        RiteNode::MacroDefinition { id: _, name: _ } => {
            msi.adjust_temperament(-3);
        }
        RiteNode::MacroEnd => {}
        RiteNode::MacroInvocation(id) => {
            msi.registers[0] = *id as i32;
            msi.adjust_temperament(-2);
        }
        // Legacy aliases
        RiteNode::LegacyCalc { a, b } => {
            msi.calculate(*a, *b);
        }
        RiteNode::LegacyLoop(n) => {
            msi.repeat(*n);
            msi.adjust_temperament(-2);
        }
        RiteNode::LegacyHalt => {
            msi.terminate();
        }
    }
    msi.check_corruption()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_revelation_increases_purity() {
        let mut msi = MSI::new();
        evaluate_rite(&RiteNode::Revelation(vec![1, 2, 3]), &mut msi).unwrap();
        assert!(msi.purity > 200);
    }

    #[test]
    fn test_decision_branch() {
        let mut msi = MSI::new();
        msi.bind(1); // R0 = 1
        evaluate_rite(&RiteNode::Decision(3), &mut msi).unwrap();
        assert_eq!(msi.pc, 4); // branched
    }

    #[test]
    fn test_calculation() {
        let mut msi = MSI::new();
        msi.registers[0] = 5;
        msi.registers[1] = 7;
        evaluate_rite(&RiteNode::Calculation { a: 0, b: 1 }, &mut msi).unwrap();
        assert_eq!(msi.registers[0], 12);
    }

    #[test]
    fn test_termination() {
        let mut msi = MSI::new();
        evaluate_rite(&RiteNode::Termination, &mut msi).unwrap();
        assert!(msi.halted);
    }
}
