# Lingua-Technis Reference Manual v0.0.1

Lingua-Technis is the sacred language of the Machine-Spirit. It is a glyph-based
esoteric programming language designed for communing with machine intelligences.

## Overview

Lingua-Technis programs consist of **Rites** — glyph characters that represent
operations on a virtual machine called the **Machine-Spirit Instance (MSI)**.
Each rite may carry a binary payload and a suffix modifier.

## The Machine-Spirit Instance (MSI)

The MSI is a virtual machine with:

| Component    | Description                                   |
|-------------|-----------------------------------------------|
| Purity      | Spiritual health (0–255, starts at 200)       |
| Corruption  | Accumulated taint (triggers quarantine at 128)  |
| Temperament | Execution disposition (0–255, 128 neutral)                   |
| Registers   | R0–R7, 32-bit signed integers                  |
| Memory      | 65536 bytes, organized in 256-byte blocks       |

### Memory Modes

- **Sanctified**: Default. Reads allowed, writes cause +1 corruption.
- **Bound**: Fast access, bound to a specific register.
- **Unleashed**: Full read/write, but corruption-prone (+2 on unleash).

## Rite Classes

### ◊ Revelation
Reveal data into memory. Payload is a sequence of binary bytes written starting
at the address in R0.

```
◊ 01001000_01100101+   # Reveal "He" at R0 address, with Sanctify
```

Effects: +1 purity, +1 temperament (calming).

### ◆ Decision
Branch if R0 ≠ 0. Payload is the relative offset to jump (number of rites to skip).

```
◆ 00000011   # If R0≠0, skip 3 rites forward
```

Effects: -1 temperament (agitating).

### ◎ Binding
Bind a 16-bit value to R0. Payload is a big-endian u16.

```
◎ 00000000_00101010   # R0 = 42
```

### ⬡ Invocation
Invoke a sub-spirit by ID. First payload byte = spirit ID, rest = parameters.

```
⬡ 00000001_00001010   # Invoke spirit 1 with param 10
```

Effects: -5 temperament. Possessed invocations (ID ≥ 240) trigger corruption.

### ⊕ Calculation
Add two registers. Payload: two register indices. Result stored in R0.

```
⊕ 00000000_00000001   # R0 = R0 + R1
```

### ↻ Continuance
Loop N times. Payload: iteration count. R7 tracks remaining iterations.

```
↻ 00001010   # Loop 10 times
```

Effects: -2 temperament.

### ✦ Purification
Purge corruption. Payload is a purification code:

| Code   | Effect                          |
|--------|---------------------------------|
| 0x0000 | Minor purge (-5 corruption)     |
| 0x0001 | Major purge (-20 corruption)    |
| 0xFFFF | Full purge (reset all)          |

```
✦ 00000000_00000001   # Major purification
```

Effects: +5 temperament (soothing).

### ⊘ Termination
Halt execution. No payload.

```
⊘   # Halt
```

## Suffixes

Suffixes modify how a rite's result is handled. Appended after the payload.

| Suffix | Name      | Effect                                 |
|--------|-----------|----------------------------------------|
| +      | Sanctify  | Execute immediately, +1 purity          |
| ~N     | Bind      | Store result in register N              |
| !      | Unleash   | Free associated memory (+2 corruption)  |
| (none) | —         | Plain execution                         |

## Scrapcode

Scrapcode is the Machine-Spirit's manifestation of corruption. Sources:

- Writing to sanctified memory
- Malformed binary payloads
- Unknown glyphs
- Possessed invocations (ID ≥ 240)
- Unleashing memory

Corruption threshold is 128. Exceeding it triggers **Quarantine Mode**,
halting all operations until purified.

## Program Format

Each line contains one rite:
```
<glyph> <payload> <suffix>
```

- Lines starting with `#` are comments
- Blank lines are ignored
- Payloads use underscore-delimited 8-bit binary groups

## Example

```
# Hello World
◊ 01001000_01100101_01101100_01101100_01101111_00100000_01010111_01101111_01110010_01101100_01100100+

# Store 42 in R0
◎ 00000000_00101010

# Halt
⊘
```

## CLI Tool (`ltp`)

```
ltp run <file>      Compile and execute a .lt source file
ltp check <file>    Parse and validate without executing
ltp repl            Start the Litany Shell REPL
ltp version         Show version
ltp help            Show help
```

## Litany Shell (REPL)

```
λ> ◊ 01000001+         # Reveal 'A'
  → Ok (purity=101, corruption=1)
λ> :state              # Show MSI state
MSI State:
  Purity:      101
  Corruption:  1
  Registers:   [0 0 0 0 0 0 0 0]
  Halted:      false
λ> :reset              # Reset MSI
MSI reset to initial state.
λ> :q                  # Quit
The Machine-Spirit rests.
```

## Assembly, I/O and the extended rites (v0.0.1)

Readable assembly (`.lta`), real input/output, full arithmetic,
compare/branch with labels, call/return, a data stack and indirect
memory are documented in [assembly.md](assembly.md). Every rite has
a mnemonic and a glyph form; `asm` and `disasm` convert between
them with round-trip fidelity.
