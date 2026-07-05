/// Lingua-Technis Abstract Syntax Tree nodes.
///
/// Rites use 3-character glyph prefixes as defined in the canonical spec.
/// Payloads follow as underscore-delimited 4/8-bit binary groups.
/// Suffixes are 3-character modifiers (▣▢▣, ⌖◊⌖, ●●●).

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RiteNode {
    /// ◊●◊ — reveal raw data into memory
    Revelation(Vec<u8>),
    /// ▣◊▣ — branch on register state (spec §3.2)
    Decision(u8),
    /// ⌬⌬⌬ — bind value to R0 (spec §3.3)
    Binding(u16),
    /// ◌▢◌ — invoke sub-spirit by id with params (spec §3.4)
    Invocation { id: u8, params: Vec<u8> },
    /// ●◊● — arithmetic on two registers (spec §3.5)
    Calculation { a: u8, b: u8 },
    /// ⌬◊⌬ — purification by code (spec §3.6)
    Purification(u16),
    /// ▢▢▢ — loop N times (spec §3.7)
    Continuance(u8),
    /// ●●◊ — halt execution or close macro (spec §3.8)
    Termination,
    /// ⌬⌬◊ — begin macro definition (spec §7)
    MacroDefinition { id: u8, name: Vec<u8> },
    /// ●●◊ 00000000 — end macro definition (spec §7)
    MacroEnd,
    /// ◌◊◌ — invoke a previously defined macro (spec §7)
    MacroInvocation(u8),
    // Legacy single-char aliases (backward compat)
    /// Legacy: ⊕
    LegacyCalc { a: u8, b: u8 },
    /// Legacy: ↻
    LegacyLoop(u8),
    /// Legacy: ⊘
    LegacyHalt,
}

/// Suffix modifier attached to a rite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiteSuffix {
    /// ▣▢▣ — sanctify: safe execution, +purity, -corruption
    Sanctify,
    /// ⌖◊⌖ — bind: persistent state, memory writes, attentive temperament
    Bind(u8),
    /// ●●● — unleash: raw execution, -purity, +corruption
    Unleash,
    /// No suffix
    None,
    // Legacy ASCII suffixes (backward compat)
    LegacySanctify,
    LegacyUnleash,
    LegacyBind,
}

/// A complete glyph node: prefix rite + optional payload + suffix
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlyphNode {
    pub rite: RiteNode,
    pub suffix: RiteSuffix,
}

/// Top-level AST: a sequence of glyph nodes
pub type Program = Vec<GlyphNode>;
