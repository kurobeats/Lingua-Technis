use crate::parser::ast::RiteNode;
use crate::parser::scrapcode_error::ScrapcodeError;
use crate::runtime::msi::MSI;
use crate::semantics::rites::evaluate_rite;
use super::definition::MacroRegistry;

/// Execute a macro by ID, expanding its body into the current execution context.
pub fn execute_macro(
    msi: &mut MSI,
    macro_id: u8,
    registry: &MacroRegistry,
) -> Result<(), ScrapcodeError> {
    let mac = registry
        .lookup(macro_id)
        .ok_or(ScrapcodeError::InvocationNotFound(macro_id))?;

    // Check purity requirements
    if msi.purity < mac.required_purity {
        return Err(ScrapcodeError::ImpureOperation {
            required: mac.required_purity,
            current: msi.purity,
        });
    }

    // Consume purity cost
    msi.purity -= mac.purity_cost;

    // Execute each rite in the macro body
    for rite in &mac.body {
        if msi.halted {
            break;
        }
        evaluate_rite(rite, msi)?;
    }

    Ok(())
}

/// Check if a macro can be invoked given current purity.
pub fn can_invoke(msi: &MSI, registry: &MacroRegistry, macro_id: u8) -> bool {
    registry
        .lookup(macro_id)
        .map(|m| msi.purity >= m.required_purity)
        .unwrap_or(false)
}

/// Validate a macro body for circular references.
/// ponytail: simple depth check, full cycle detection if macros get nested
pub fn validate_macro(body: &[RiteNode], _registry: &MacroRegistry) -> Result<(), ScrapcodeError> {
    if body.is_empty() {
        return Err(ScrapcodeError::Quarantined(
            "Empty macro body".to_string(),
        ));
    }
    // Check for nested macro invocation depth
    let invocation_count = body
        .iter()
        .filter(|r| matches!(r, RiteNode::Invocation { .. }))
        .count();
    if invocation_count > 16 {
        return Err(ScrapcodeError::Quarantined(
            "Too many invocations in macro body".to_string(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::macros::definition::Macro;

    #[test]
    fn test_execute_macro_basic() {
        let mut msi = MSI::new();
        let mut reg = MacroRegistry::new();
        reg.register(Macro::new(1, vec![
            RiteNode::Binding(42),
            RiteNode::Termination,
        ]));
        execute_macro(&mut msi, 1, &reg).unwrap();
        assert_eq!(msi.registers[0], 42);
        assert!(msi.halted);
    }

    #[test]
    fn test_execute_macro_impure() {
        let mut msi = MSI::new();
        msi.purity = 5;
        let mut reg = MacroRegistry::new();
        reg.register(Macro::new(1, vec![RiteNode::Termination]));
        assert!(execute_macro(&mut msi, 1, &reg).is_err());
    }

    #[test]
    fn test_execute_macro_not_found() {
        let mut msi = MSI::new();
        let reg = MacroRegistry::new();
        assert!(execute_macro(&mut msi, 99, &reg).is_err());
    }

    #[test]
    fn test_can_invoke() {
        let mut msi = MSI::new();
        let mut reg = MacroRegistry::new();
        reg.register(Macro::new(1, vec![]));
        assert!(can_invoke(&msi, &reg, 1));
        msi.purity = 0;
        assert!(!can_invoke(&msi, &reg, 1));
    }

    #[test]
    fn test_validate_empty_macro_fails() {
        let reg = MacroRegistry::new();
        assert!(validate_macro(&[], &reg).is_err());
    }
}
