use crate::parser::ast::RiteNode;

/// A Lingua-Technis ritual macro.
///
/// Macros are defined with ⌬ glyph and have:
/// - A unique 8-bit ID
/// - A body consisting of `RiteNode`s
/// - A required purity level for invocation
/// - A purity cost for invocation

#[derive(Debug, Clone)]
pub struct Macro {
    pub id: u8,
    pub body: Vec<RiteNode>,
    /// Minimum purity required to invoke this macro
    pub required_purity: i32,
    /// Purity consumed when invoking this macro
    pub purity_cost: i32,
}

impl Macro {
    pub fn new(id: u8, body: Vec<RiteNode>) -> Self {
        Macro {
            id,
            body,
            required_purity: 10,
            purity_cost: 3,
        }
    }

    /// Create a macro with custom purity constraints.
    pub fn with_purity(id: u8, body: Vec<RiteNode>, required: i32, cost: i32) -> Self {
        Macro {
            id,
            body,
            required_purity: required,
            purity_cost: cost,
        }
    }

    /// Number of rites in the macro body.
    pub fn len(&self) -> usize {
        self.body.len()
    }

    /// Check if macro body is empty.
    pub fn is_empty(&self) -> bool {
        self.body.is_empty()
    }
}

/// Macro registry: stores all defined macros.
#[derive(Debug, Clone, Default)]
pub struct MacroRegistry {
    macros: Vec<Macro>,
}

impl MacroRegistry {
    pub fn new() -> Self {
        MacroRegistry { macros: Vec::new() }
    }

    /// Register a new macro. Overwrites if ID already exists.
    pub fn register(&mut self, m: Macro) {
        if let Some(existing) = self.macros.iter_mut().find(|x| x.id == m.id) {
            *existing = m;
        } else {
            self.macros.push(m);
        }
    }

    /// Look up a macro by ID.
    pub fn lookup(&self, id: u8) -> Option<&Macro> {
        self.macros.iter().find(|m| m.id == id)
    }

    /// Number of registered macros.
    pub fn count(&self) -> usize {
        self.macros.len()
    }

    /// Remove a macro by ID.
    pub fn remove(&mut self, id: u8) -> Option<Macro> {
        if let Some(pos) = self.macros.iter().position(|m| m.id == id) {
            Some(self.macros.remove(pos))
        } else {
            None
        }
    }

    /// Clear all macros (emergency purge).
    pub fn clear(&mut self) {
        self.macros.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_macro_definition() {
        let m = Macro::new(1, vec![]);
        assert_eq!(m.id, 1);
        assert!(m.is_empty());
    }

    #[test]
    fn test_macro_registry_register_lookup() {
        let mut reg = MacroRegistry::new();
        reg.register(Macro::new(1, vec![RiteNode::Termination]));
        assert!(reg.lookup(1).is_some());
        assert!(reg.lookup(2).is_none());
    }

    #[test]
    fn test_macro_registry_remove() {
        let mut reg = MacroRegistry::new();
        reg.register(Macro::new(1, vec![]));
        assert_eq!(reg.count(), 1);
        reg.remove(1);
        assert_eq!(reg.count(), 0);
    }
}
