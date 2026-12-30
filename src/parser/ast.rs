/// Lingua-Technis Abstract Syntax Tree nodes.
///
/// Classic rites use 3-character glyph prefixes; extended rites (v0.2)
/// add real I/O, arithmetic, branches, calls and indirect memory so the
/// language is computationally complete. Every rite has both a glyph
/// form and a readable assembly mnemonic (see `crate::assembly`).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AluOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    And,
    Or,
    Xor,
    Shl,
    Shr,
}

impl AluOp {
    pub fn code(self) -> u8 {
        match self {
            AluOp::Add => 0,
            AluOp::Sub => 1,
            AluOp::Mul => 2,
            AluOp::Div => 3,
            AluOp::Mod => 4,
            AluOp::And => 5,
            AluOp::Or => 6,
            AluOp::Xor => 7,
            AluOp::Shl => 8,
            AluOp::Shr => 9,
        }
    }
    pub fn from_code(code: u8) -> Option<Self> {
        Some(match code {
            0 => AluOp::Add,
            1 => AluOp::Sub,
            2 => AluOp::Mul,
            3 => AluOp::Div,
            4 => AluOp::Mod,
            5 => AluOp::And,
            6 => AluOp::Or,
            7 => AluOp::Xor,
            8 => AluOp::Shl,
            9 => AluOp::Shr,
            _ => return None,
        })
    }
    pub fn mnemonic(self) -> &'static str {
        match self {
            AluOp::Add => "add",
            AluOp::Sub => "sub",
            AluOp::Mul => "mul",
            AluOp::Div => "div",
            AluOp::Mod => "mod",
            AluOp::And => "and",
            AluOp::Or => "or",
            AluOp::Xor => "xor",
            AluOp::Shl => "shl",
            AluOp::Shr => "shr",
        }
    }
}

/// Second operand of an arithmetic / compare rite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operand {
    Reg(u8),
    Imm(i32),
}

/// Branch condition, tested against the flags set by Discernment/ALU.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cond {
    Always,
    Zero,
    NotZero,
    Negative,
    Positive,
    Less,
    LessEq,
    Greater,
    GreaterEq,
}

impl Cond {
    pub fn code(self) -> u8 {
        match self {
            Cond::Always => 0,
            Cond::Zero => 1,
            Cond::NotZero => 2,
            Cond::Negative => 3,
            Cond::Positive => 4,
            Cond::Less => 5,
            Cond::LessEq => 6,
            Cond::Greater => 7,
            Cond::GreaterEq => 8,
        }
    }
    pub fn from_code(code: u8) -> Option<Self> {
        Some(match code {
            0 => Cond::Always,
            1 => Cond::Zero,
            2 => Cond::NotZero,
            3 => Cond::Negative,
            4 => Cond::Positive,
            5 => Cond::Less,
            6 => Cond::LessEq,
            7 => Cond::Greater,
            8 => Cond::GreaterEq,
            _ => return None,
        })
    }
    pub fn mnemonic(self) -> &'static str {
        match self {
            Cond::Always => "jmp",
            Cond::Zero => "jz",
            Cond::NotZero => "jnz",
            Cond::Negative => "jneg",
            Cond::Positive => "jpos",
            Cond::Less => "jlt",
            Cond::LessEq => "jle",
            Cond::Greater => "jgt",
            Cond::GreaterEq => "jge",
        }
    }
}

/// Input mode for Supplication.
pub mod input_mode {
    pub const BYTE: u8 = 0;
    pub const NUMBER: u8 = 1;
    pub const LINE: u8 = 2;
}

/// Output mode for Proclamation.
pub mod output_mode {
    pub const CHAR: u8 = 0;
    pub const NUMBER: u8 = 1;
    pub const NEWLINE: u8 = 2;
    pub const STRING: u8 = 3;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RiteNode {
    /// ◊●◊ — reveal raw data into memory at R0
    Revelation(Vec<u8>),
    /// ▣◊▣ — legacy: skip `offset` rites if R0 != 0
    Decision(u8),
    /// ⌬⌬⌬ — bind 16-bit value to R0
    Binding(u16),
    /// ◌▢◌ — invoke sub-spirit by id with params
    Invocation {
        id: u8,
        params: Vec<u8>,
    },
    /// ●◊● — legacy: R0 = R[a] + R[b]
    Calculation {
        a: u8,
        b: u8,
    },
    /// ⌬◊⌬ — purification by code
    Purification(u16),
    /// ▢▢▢ — legacy loop counter (see docs; prefer jmp)
    Continuance(u8),
    /// ●●◊ — halt execution
    Termination,
    /// ⌬⌬◊ — begin macro definition (body is skipped until invoked)
    MacroDefinition {
        id: u8,
        name: Vec<u8>,
    },
    /// ●●◊ 00000000 — end macro definition / return from macro
    MacroEnd,
    /// ◌◊◌ — invoke a previously defined macro
    MacroInvocation(u8),
    // ---- Extended rites (v0.2) ----
    /// ⌖⌖⌖ — Inscription: R[reg] = value (full i32)
    Inscription {
        reg: u8,
        value: i32,
    },
    /// ●▢● — Transmutation: R[dst] = R[a] <op> operand; sets flags
    Transmutation {
        op: AluOp,
        dst: u8,
        a: u8,
        b: Operand,
    },
    /// ▣●▣ — Discernment: compare R[a] with operand; sets flags
    Discernment {
        a: u8,
        b: Operand,
    },
    /// ◌●◌ — Pilgrimage: unconditional jump to rite index
    Pilgrimage {
        target: u32,
    },
    /// ▢◊▢ — conditional jump to rite index
    ConditionalPilgrimage {
        cond: Cond,
        target: u32,
    },
    /// ⌬▢⌬ — Summoning: call rite index (pushes return address)
    Summoning {
        target: u32,
    },
    /// ◊▢◊ — Return from call/macro
    Return,
    /// ▣▣▣ — Offering: push R[reg] on the data stack
    Offering {
        reg: u8,
    },
    /// ◌◌◌ — Reclamation: pop data stack into R[reg]
    Reclamation {
        reg: u8,
    },
    /// ⌖▢⌖ — Gaze: R[reg] = memory[R[addr] & 0xFFFF]
    Gaze {
        reg: u8,
        addr: u8,
    },
    /// ▢●▢ — Imprint: memory[R[addr] & 0xFFFF] = R[reg] as u8
    Imprint {
        reg: u8,
        addr: u8,
    },
    /// ◊◊◊ — Supplication: read input into R[reg] (see input_mode)
    Supplication {
        reg: u8,
        mode: u8,
    },
    /// ⌬●⌬ — Proclamation: write R[reg] to output (see output_mode)
    Proclamation {
        reg: u8,
        mode: u8,
    },
    /// ▢◌▢ — Stillness: no operation
    Stillness,
    // Legacy single-char aliases (kept for API compatibility; the
    // parser canonicalises legacy glyphs to the rites above)
    LegacyCalc {
        a: u8,
        b: u8,
    },
    LegacyLoop(u8),
    LegacyHalt,
}

/// Suffix modifier attached to a rite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiteSuffix {
    /// ▣▢▣ — sanctify: +purity, -corruption
    Sanctify,
    /// ⌖◊⌖ / ~N — bind: copy R0 into R[N]
    Bind(u8),
    /// ●●● — unleash: -purity, +corruption, unleash memory block
    Unleash,
    None,
    LegacySanctify,
    LegacyUnleash,
    LegacyBind,
}

/// A complete glyph node: rite + suffix
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlyphNode {
    pub rite: RiteNode,
    pub suffix: RiteSuffix,
}

impl GlyphNode {
    pub fn new(rite: RiteNode) -> Self {
        GlyphNode {
            rite,
            suffix: RiteSuffix::None,
        }
    }
}

/// Top-level AST: a sequence of glyph nodes
pub type Program = Vec<GlyphNode>;
