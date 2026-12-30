use super::ast::RiteSuffix;
use super::scrapcode_error::ScrapcodeError;

/// Recognized 3-char glyph sequences (spec §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Glyph {
    Revelation,      // ◊●◊   §3.1
    Decision,        // ▣◊▣   §3.2
    Binding,         // ⌬⌬⌬   §3.3
    Invocation,      // ◌▢◌   §3.4
    Calculation,     // ●◊●   §3.5
    Purification,    // ⌬◊⌬   §3.6
    Continuance,     // ▢▢▢   §3.7
    Termination,     // ●●◊   §3.8
    MacroDefinition, // ⌬⌬◊   §7
    MacroInvocation, // ◌◊◌   §7
    // Extended rites (v0.2)
    Inscription,           // ⌖⌖⌖
    Transmutation,         // ●▢●
    Discernment,           // ▣●▣
    Pilgrimage,            // ◌●◌
    ConditionalPilgrimage, // ▢◊▢
    Summoning,             // ⌬▢⌬
    Return,                // ◊▢◊
    Offering,              // ▣▣▣
    Reclamation,           // ◌◌◌
    Gaze,                  // ⌖▢⌖
    Imprint,               // ▢●▢
    Supplication,          // ◊◊◊
    Proclamation,          // ⌬●⌬
    Stillness,             // ▢◌▢
}

impl Glyph {
    /// Canonical 3-character glyph text.
    pub fn text(self) -> &'static str {
        match self {
            Glyph::Revelation => "◊●◊",
            Glyph::Decision => "▣◊▣",
            Glyph::Binding => "⌬⌬⌬",
            Glyph::Invocation => "◌▢◌",
            Glyph::Calculation => "●◊●",
            Glyph::Purification => "⌬◊⌬",
            Glyph::Continuance => "▢▢▢",
            Glyph::Termination => "●●◊",
            Glyph::MacroDefinition => "⌬⌬◊",
            Glyph::MacroInvocation => "◌◊◌",
            Glyph::Inscription => "⌖⌖⌖",
            Glyph::Transmutation => "●▢●",
            Glyph::Discernment => "▣●▣",
            Glyph::Pilgrimage => "◌●◌",
            Glyph::ConditionalPilgrimage => "▢◊▢",
            Glyph::Summoning => "⌬▢⌬",
            Glyph::Return => "◊▢◊",
            Glyph::Offering => "▣▣▣",
            Glyph::Reclamation => "◌◌◌",
            Glyph::Gaze => "⌖▢⌖",
            Glyph::Imprint => "▢●▢",
            Glyph::Supplication => "◊◊◊",
            Glyph::Proclamation => "⌬●⌬",
            Glyph::Stillness => "▢◌▢",
        }
    }
}

/// Lex a multi-char glyph prefix. Returns (glyph, char_count).
pub fn lex_glyph_seq(input: &str) -> Result<(Glyph, usize), ScrapcodeError> {
    let trimmed = input.trim_start();
    if trimmed.is_empty() {
        return Err(ScrapcodeError::BadOrdering("Empty input".to_string()));
    }
    let chars: Vec<char> = trimmed.chars().take(3).collect();
    if chars.len() < 3 {
        return try_legacy_glyph(chars.first().copied());
    }
    match (chars[0], chars[1], chars[2]) {
        ('◊', '●', '◊') => Ok((Glyph::Revelation, 3)),
        ('▣', '◊', '▣') => Ok((Glyph::Decision, 3)),
        ('⌬', '⌬', '⌬') => Ok((Glyph::Binding, 3)),
        ('◌', '▢', '◌') => Ok((Glyph::Invocation, 3)),
        ('●', '◊', '●') => Ok((Glyph::Calculation, 3)),
        ('⌬', '◊', '⌬') => Ok((Glyph::Purification, 3)),
        ('▢', '▢', '▢') => Ok((Glyph::Continuance, 3)),
        ('●', '●', '◊') => Ok((Glyph::Termination, 3)),
        ('⌬', '⌬', '◊') => Ok((Glyph::MacroDefinition, 3)),
        ('◌', '◊', '◌') => Ok((Glyph::MacroInvocation, 3)),
        ('⌖', '⌖', '⌖') => Ok((Glyph::Inscription, 3)),
        ('●', '▢', '●') => Ok((Glyph::Transmutation, 3)),
        ('▣', '●', '▣') => Ok((Glyph::Discernment, 3)),
        ('◌', '●', '◌') => Ok((Glyph::Pilgrimage, 3)),
        ('▢', '◊', '▢') => Ok((Glyph::ConditionalPilgrimage, 3)),
        ('⌬', '▢', '⌬') => Ok((Glyph::Summoning, 3)),
        ('◊', '▢', '◊') => Ok((Glyph::Return, 3)),
        ('▣', '▣', '▣') => Ok((Glyph::Offering, 3)),
        ('◌', '◌', '◌') => Ok((Glyph::Reclamation, 3)),
        ('⌖', '▢', '⌖') => Ok((Glyph::Gaze, 3)),
        ('▢', '●', '▢') => Ok((Glyph::Imprint, 3)),
        ('◊', '◊', '◊') => Ok((Glyph::Supplication, 3)),
        ('⌬', '●', '⌬') => Ok((Glyph::Proclamation, 3)),
        ('▢', '◌', '▢') => Ok((Glyph::Stillness, 3)),
        _ => try_legacy_glyph(Some(chars[0])),
    }
}

/// Legacy single-char fallback.
fn try_legacy_glyph(ch: Option<char>) -> Result<(Glyph, usize), ScrapcodeError> {
    match ch {
        Some('⊕') => Ok((Glyph::Calculation, 1)),
        Some('↻') => Ok((Glyph::Continuance, 1)),
        Some('⊘') => Ok((Glyph::Termination, 1)),
        Some('◊') => Ok((Glyph::Revelation, 1)),
        Some('◆') => Ok((Glyph::Decision, 1)),
        Some('◎') => Ok((Glyph::Binding, 1)),
        Some('⬡') => Ok((Glyph::Invocation, 1)),
        Some('✦') => Ok((Glyph::Purification, 1)),
        Some(c) => Err(ScrapcodeError::UnknownGlyph(c)),
        None => Err(ScrapcodeError::BadOrdering("Empty input".to_string())),
    }
}

/// Legacy single-char glyph lexer.
pub fn lex_glyph(ch: char) -> Result<Glyph, ScrapcodeError> {
    match ch {
        '◊' => Ok(Glyph::Revelation),
        '◆' => Ok(Glyph::Decision),
        '◎' => Ok(Glyph::Binding),
        '⬡' => Ok(Glyph::Invocation),
        '⊕' => Ok(Glyph::Calculation),
        '↻' => Ok(Glyph::Continuance),
        '✦' => Ok(Glyph::Purification),
        '⊘' => Ok(Glyph::Termination),
        _ => Err(ScrapcodeError::UnknownGlyph(ch)),
    }
}

/// Parse 3-char suffix from end of string.
pub fn lex_suffix_seq(suffix_str: &str) -> Option<(RiteSuffix, usize)> {
    let chars: Vec<char> = suffix_str.chars().collect();
    if chars.len() < 3 {
        return None;
    }
    let n = chars.len();
    match (chars[n - 3], chars[n - 2], chars[n - 1]) {
        ('▣', '▢', '▣') => Some((RiteSuffix::Sanctify, 3)),
        ('⌖', '◊', '⌖') => Some((RiteSuffix::Bind(0), 3)),
        ('●', '●', '●') => Some((RiteSuffix::Unleash, 3)),
        _ => None,
    }
}

/// Legacy single-char suffix lexer.
pub fn lex_suffix(ch: char) -> Result<RiteSuffix, ScrapcodeError> {
    match ch {
        '+' => Ok(RiteSuffix::LegacySanctify),
        '!' => Ok(RiteSuffix::LegacyUnleash),
        '~' => Ok(RiteSuffix::LegacyBind),
        _ => Err(ScrapcodeError::BadOrdering(format!(
            "Unknown suffix: '{}'",
            ch
        ))),
    }
}

pub fn lex_suffix_with_reg(ch: char, _reg: Option<u8>) -> Result<RiteSuffix, ScrapcodeError> {
    lex_suffix(ch)
}

/// Canonicalize legacy suffixes to current forms.
pub fn canonicalize_suffix(s: RiteSuffix) -> RiteSuffix {
    match s {
        RiteSuffix::LegacySanctify => RiteSuffix::Sanctify,
        RiteSuffix::LegacyBind => RiteSuffix::Bind(0),
        RiteSuffix::LegacyUnleash => RiteSuffix::Unleash,
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lex_glyph_seq_revelation() {
        let (g, n) = lex_glyph_seq("◊●◊ 0101").unwrap();
        assert!(matches!(g, Glyph::Revelation));
        assert_eq!(n, 3);
    }

    #[test]
    fn test_lex_glyph_seq_decision() {
        let (g, _) = lex_glyph_seq("▣◊▣ 0001").unwrap();
        assert!(matches!(g, Glyph::Decision));
    }

    #[test]
    fn test_lex_glyph_seq_binding() {
        let (g, _) = lex_glyph_seq("⌬⌬⌬ 0001").unwrap();
        assert!(matches!(g, Glyph::Binding));
    }

    #[test]
    fn test_lex_glyph_seq_invocation() {
        let (g, _) = lex_glyph_seq("◌▢◌ 0011").unwrap();
        assert!(matches!(g, Glyph::Invocation));
    }

    #[test]
    fn test_lex_glyph_seq_calculation() {
        let (g, _) = lex_glyph_seq("●◊● 0001_0010").unwrap();
        assert!(matches!(g, Glyph::Calculation));
    }

    #[test]
    fn test_lex_glyph_seq_purification() {
        let (g, _) = lex_glyph_seq("⌬◊⌬ 1111").unwrap();
        assert!(matches!(g, Glyph::Purification));
    }

    #[test]
    fn test_lex_glyph_seq_continuance() {
        let (g, _) = lex_glyph_seq("▢▢▢ 0011").unwrap();
        assert!(matches!(g, Glyph::Continuance));
    }

    #[test]
    fn test_lex_glyph_seq_termination() {
        let (g, _) = lex_glyph_seq("●●◊").unwrap();
        assert!(matches!(g, Glyph::Termination));
    }

    #[test]
    fn test_lex_glyph_seq_macro_definition() {
        let (g, _) = lex_glyph_seq("⌬⌬◊ 0101").unwrap();
        assert!(matches!(g, Glyph::MacroDefinition));
    }

    #[test]
    fn test_lex_glyph_seq_macro_invocation() {
        let (g, _) = lex_glyph_seq("◌◊◌ 1110").unwrap();
        assert!(matches!(g, Glyph::MacroInvocation));
    }

    #[test]
    fn test_lex_glyph_legacy() {
        assert!(lex_glyph('⊕').is_ok());
        assert!(lex_glyph('⊘').is_ok());
    }

    #[test]
    fn test_lex_glyph_invalid() {
        assert!(lex_glyph('A').is_err());
    }

    #[test]
    fn test_lex_suffix_seq_sanctify() {
        let (s, _) = lex_suffix_seq("0101 ▣▢▣").unwrap();
        assert_eq!(s, RiteSuffix::Sanctify);
    }

    #[test]
    fn test_lex_suffix_seq_bind() {
        let (s, _) = lex_suffix_seq("0101 ⌖◊⌖").unwrap();
        assert_eq!(s, RiteSuffix::Bind(0));
    }

    #[test]
    fn test_lex_suffix_seq_unleash() {
        let (s, _) = lex_suffix_seq("0101 ●●●").unwrap();
        assert_eq!(s, RiteSuffix::Unleash);
    }
}
