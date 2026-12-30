# Rite Reference — Lingua-Technis v0.0.1

Detailed semantics for each Rite-Class.

## Revelation (◊)

**Purpose**: Reveal raw binary data into the Machine-Spirit's memory.

**Payload**: Sequence of 8-bit binary groups (underscore-delimited).

**Behavior**:
1. Decodes binary payload into byte sequence.
2. Writes each byte to memory starting at address in R0.
3. Increments purity by 1.
4. Adjusts temperament +1 (calming).

**Memory Effect**: Each write to sanctified memory causes +1 corruption.

**Suffix Interactions**:
- `+` Sanctify: +1 additional purity.
- `~N` Bind: Store bytes-revealed count in register N.
- `!` Unleash: Memory block becomes unleashed.

---

## Decision (◆)

**Purpose**: Conditional branching based on R0.

**Payload**: Single u8 — relative jump offset (number of rites to skip).

**Behavior**:
1. If R0 ≠ 0: jump forward by offset+1 rites (skip `offset` rites).
2. If R0 = 0: continue to next rite.
3. Adjusts temperament -1 (agitating).

**Note**: Offset is 0-based relative. `◆ 00000000` skips 0 rites (i.e., always continues to next rite, regardless of R0).

---

## Binding (◎)

**Purpose**: Store a constant value in R0.

**Payload**: 16-bit big-endian unsigned integer.

**Behavior**: Sets R0 to the given value.

**Suffix Interactions**:
- `~N` Bind: After setting R0, copies R0 to register N.
- Other suffixes have no special effect.

---

## Invocation (⬡)

**Purpose**: Invoke a sub-spirit (built-in or user-defined).

**Payload**: First byte = spirit ID. Remaining bytes = parameters.

**Spirit Table**:

| ID   | Name   | Description                                      |
|------|--------|--------------------------------------------------|
| 0x00 | No-op  | Returns empty blessing                            |
| 0x01 | Echo   | Returns parameters unchanged                      |
| 0x02 | Summon | Sums all param bytes, stores in R0               |
| 0x03 | Seal   | Writes params to memory at R0 address             |
| 0x10–0xEF | User | User-defined spirits (returns Omen until registered) |
| 0xF0–0xFF | Cursed | Possessed — triggers corruption                   |

**Behavior**:
1. Check for possession (ID ≥ 240).
2. Dispatch to spirit handler.
3. Adjusts temperament -5.

**Corruption Risk**: Possessed invocations add +10 corruption.

---

## Calculation (⊕)

**Purpose**: Arithmetic addition of two registers.

**Payload**: Two register indices (0–7).

**Behavior**: R0 = R[payload[0]] + R[payload[1]] (wrapping add).

**Example**: `⊕ 00000001_00000010` → R0 = R1 + R2.

---

## Continuance (↻)

**Purpose**: Loop execution.

**Payload**: Iteration count (u8).

**Behavior**:
1. Sets R7 to N (iteration count).
2. Pushes current position to loop stack.
3. On each iteration: decrements R7, jumps back to loop start.
4. When R7 reaches 0: exits loop, pops loop stack.
5. Adjusts temperament -2.

**Note**: On re-entry (loop-back), the rite does not reset the counter.

---

## Purification (✦)

**Purpose**: Cleanse corruption from the Machine-Spirit.

**Payload**: 16-bit purification code.

| Code   | Corruption  | Purity | Quarantine | Name  |
|--------|-------------|--------|------------|-------|
| 0x0000 | -5          | +2     | —          | Minor |
| 0x0001 | -20         | +10    | —          | Major |
| 0xFFFF | Reset to 0  | 200    | Cleared    | Full  |

**Behavior**:
1. Applies purification based on code.
2. Adjusts temperament +5 (soothing).

**Failure**: Minor purge fails if corruption > 50. Major fails if > 80. Full always succeeds.

---

## Termination (⊘)

**Purpose**: Halt execution.

**Payload**: None.

**Behavior**: Sets MSI halted flag. The Machine-Spirit rests.
