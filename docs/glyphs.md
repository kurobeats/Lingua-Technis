# Glyph Reference — Lingua-Technis v0.0.1

Complete glyph table aligned with the canonical specification.

## Rite Glyphs (3-character prefixes)

| Glyph   | Unicode          | Rite              | Spec § |
|---------|------------------|-------------------|--------|
| ◊●◊     | U+25CA U+25CF U+25CA | Revelation    | 3.1    |
| ▣◊▣     | U+25A3 U+25CA U+25A3 | Decision      | 3.2    |
| ⌬⌬⌬     | U+232C U+232C U+232C | Binding       | 3.3    |
| ◌▢◌     | U+25CC U+25A2 U+25CC | Invocation    | 3.4    |
| ●◊●     | U+25CF U+25CA U+25CF | Calculation   | 3.5    |
| ⌬◊⌬     | U+232C U+25CA U+232C | Purification  | 3.6    |
| ▢▢▢     | U+25A2 U+25A2 U+25A2 | Continuance   | 3.7    |
| ●●◊     | U+25CF U+25CF U+25CA | Termination   | 3.8    |
| ⌬⌬◊     | U+232C U+232C U+25CA | Macro Def     | 7      |
| ◌◊◌     | U+25CC U+25CA U+25CC | Macro Invoke  | 7      |

## Suffix Glyphs (3-character modifiers)

| Glyph   | Unicode          | Name      | Effect                       |
|---------|------------------|-----------|------------------------------|
| ▣▢▣    | U+25A3 U+25A2 U+25A3 | Sanctify | +3 purity, −2 corruption |
| ⌖◊⌖    | U+2316 U+25CA U+2316 | Bind     | Store in register           |
| ●●●    | U+25CF U+25CF U+25CF | Unleash  | −5 purity, +3 corruption    |

## Legacy Glyphs (single-character, backward compatible)

| Glyph | Unicode  | Rite              |
|-------|----------|-------------------|
| ◊     | U+25CA   | Revelation        |
| ◆     | U+25C6   | Decision          |
| ◎     | U+25CE   | Binding           |
| ⬡     | U+2B21   | Invocation        |
| ⊕     | U+2295   | Calculation       |
| ✦     | U+2726   | Purification      |
| ↻     | U+21BB   | Continuance       |
| ⊘     | U+2298   | Termination       |

## Legacy Suffixes

| Char | Name      |
|------|-----------|
| +    | Sanctify  |
| ~    | Bind      |
| !    | Unleash   |

## Glyph Rules

1. Rite glyphs MUST be 3 characters. Deviations trigger glyph-rot (corruption +15).
2. Suffix glyphs MUST be 3 characters. Unknown suffixes are treated as payload.
3. Macro definition MUST use ⌬⌬◊ — not ⌬ alone, not ⌬◊, not ◊⌬.
4. Legacy single-char glyphs are supported for backward compatibility but deprecated.

## Unicode Input

To type these glyphs, use:
- Compose key sequences (Linux)
- Character map / emoji picker
- Direct Unicode hex input
- Copy-paste from this reference
