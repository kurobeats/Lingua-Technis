# Scrapcode Reference — Lingua-Technis v0.0.1

Scrapcode is the corruption that afflicts Machine-Spirits when improper rites
are performed or malformed data enters the system.

## Corruption Sources

| Source                          | Corruption Delta |
|--------------------------------|-----------------|
| Writing to sanctified memory   | +1 per byte     |
| Unleashing memory (!)          | +2              |
| Unknown glyph                  | Error           |
| Malformed binary payload       | Error           |
| Possessed invocation (ID ≥ 240)| +10             |
| Corrupted payload patterns     | 2–25            |

## Corruption Levels

| Level      | Threshold | Effect                              |
|------------|-----------|-------------------------------------|
| Clean      | 0         | Normal operation                    |
| Tainted    | 1–24      | Minor instability, no visible effect |
| Corrupted  | 25–74     | Random register bit flips possible   |
| Quarantined| 75+       | Execution halted until purified      |

## Corruption Spread

When corruption accumulates, it can spread to memory:

- **Spread rate** = events / 5 (capped at 10)
- Each memory access checks if the address is corrupted (deterministic hash)
- Higher spread rate = more addresses considered corrupted
- Quarantine triggers at 15 scrapcode events

## Corruption Patterns

The detection engine scans for these patterns:

| Pattern        | Detection                         | Delta |
|---------------|-----------------------------------|-------|
| All-ones byte | `11111111` repeated > 3 times     | +2    |
| All-zeros byte| `00000000` repeated > 3 times     | +2    |
| Non-binary    | Characters other than `0`, `1`, `_`| +5–25 |
| Glyph-rot     | Unknown rite name                 | +15   |

## Mutations

When corruption is active, the mutator can:

1. **Register bit flips**: Random bits in registers flipped (bit = corruption % 32)
2. **Memory byte flips**: Bytes at addresses XOR'd with corruption-derived patterns
3. **Logic inversion**: At corruption ≥ 20:
   - Termination → Revelation(0xFF)
   - Purification → Binding
   - Revelation → Termination

## Purification

Purification cleanses corruption. See [rites.md](rites.md) for purification codes.

### Purification Costs

| Code   | Purity Cost | Max Corruption |
|--------|-------------|----------------|
| 0x0000 | 1           | 50             |
| 0x0001 | 5           | 80             |
| 0xFFFF | 20          | Any            |

### Memory Purification

`purify_memory(start, len)` undoes common corruption patterns (0xAA, 0x55) in memory ranges.

## Quarantine Mode

When corruption reaches 75:
- All operations halt
- `msi.quarantined` flag is set
- Only Full Purge (0xFFFF) can escape quarantine

## Best Practices

1. Use Sanctify (`+`) suffix on Revelations to offset corruption.
2. Purify regularly with `✦ 00000000_00000000` (minor) in long programs.
3. Avoid unleashing memory unless necessary.
4. Keep invocation IDs below 240.
5. Validate binary payloads — no hex, no text, only `0`/`1`/`_`.
