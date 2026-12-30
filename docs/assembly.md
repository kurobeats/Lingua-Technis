# Assembly Syntax (.lta) — the litany in plain speech

Glyph form is the sacred text; assembly is how you write it without
going mad. Both assemble/parse to the identical program, and the
tools convert freely:

```bash
lingua-technis asm examples/fib.lta -o fib.ltp     # assembly -> glyphs
lingua-technis disasm examples/glyph/fib.ltp       # glyphs -> assembly
lingua-technis run examples/fib.lta                # either form runs
lingua-technis run --trace examples/fib.lta        # trace to stderr
lingua-technis debug examples/fib.lta              # step debugger
```

## Syntax

- One instruction per line. `;` and `#` start comments.
- Labels: `loop:` on its own line or before an instruction.
- Registers `r0`–`r7` (32-bit signed). Numbers: decimal, `0x` hex,
  `0b` binary, negative, `_` separators, character literals `'A'`,
  `'\n'`.
- Strings `"..."` with `\n \t \r \0 \\ \" \' \xNN` escapes.
- Constants: `.equ SECRET, 42` then use `SECRET` as a number.
- Suffixes trail the instruction: `@sanctify` (+3 purity,
  −2 corruption), `@unleash` (−5 purity, +3 corruption, unleashes
  the memory block under R0), `@bind rN` (copy R0 into rN).

## Instructions

### Classic rites

| Assembly | Glyph | Meaning |
|----------|-------|---------|
| `reveal "text"` / `reveal 65, 66` | ◊●◊ | write bytes to memory at R0 (+1 corruption/byte into sanctified memory) |
| `decide offset` | ▣◊▣ | legacy: skip `offset` rites if R0 ≠ 0 |
| `bind value` | ⌬⌬⌬ | R0 = 16-bit value |
| `invoke id[, params...]` | ◌▢◌ | invoke sub-spirit (see below) |
| `calc ra, rb` | ●◊● | legacy: R0 = Ra + Rb |
| `purify code` | ⌬◊⌬ | purification: 0x0000 minor, 0x0001 major, 0xF00F ritual, 0xFF00 catastrophic, 0xFFFF full |
| `continue n` | ▢▢▢ | legacy loop counter (prefer `jmp`) |
| `halt` | ●●◊ | stop |
| `macro id[, "name"]` … `endmacro` | ⌬⌬◊ … ●●◊ | define macro (body skipped until invoked) |
| `callmacro id` | ◌◊◌ | invoke defined macro (costs 3 purity, needs 10) |

### Extended rites (v0.0.1)

| Assembly | Glyph | Meaning |
|----------|-------|---------|
| `load rN, value` | ⌖⌖⌖ | Inscription: rN = full 32-bit value |
| `mov rN, rM\|value` | ●▢● / ⌖⌖⌖ | copy register or load value |
| `add/sub/mul/div/mod/and/or/xor/shl/shr rD, rA, rB\|value` | ●▢● | Transmutation; sets flags; div/mod by zero is an error |
| `cmp rA, rB\|value` | ▣●▣ | Discernment: set zero/negative flags |
| `jmp label` | ◌●◌ | Pilgrimage: unconditional jump |
| `jz/jnz/jneg/jpos/jlt/jle/jgt/jge label` | ▢◊▢ | conditional jump on flags |
| `call label` / `ret` | ⌬▢⌬ / ◊▢◊ | Summoning / Return (call stack, max 1024) |
| `push rN` / `pop rN` | ▣▣▣ / ◌◌◌ | Offering / Reclamation (data stack) |
| `loadb rN, [rAddr]` | ⌖▢⌖ | Gaze: rN = memory[rAddr & 0xFFFF] |
| `storeb rN, [rAddr]` | ▢●▢ | Imprint: memory[rAddr & 0xFFFF] = rN as byte (no corruption) |
| `in rN, byte` | ◊◊◊ | Supplication: read one byte, −1 at end of input |
| `in rN, num` | ◊◊◊ | read a line, parse a signed number (−1 at end) |
| `in rN, line` | ◊◊◊ | read a line into memory at rN; rN = length (−1 at end) |
| `out rN, char` | ⌬●⌬ | Proclamation: write rN as a byte |
| `out rN, num` | ⌬●⌬ | write rN in decimal |
| `out rN, str` | ⌬●⌬ | write NUL-terminated string at memory address rN |
| `out newline` | ⌬●⌬ | write `\n` |
| `nop` | ▢◌▢ | Stillness |

## Sub-spirits (`invoke`)

| ID | Spirit | Effect |
|----|--------|--------|
| 0x00 | Silence | R0 = 0 |
| 0x01 | Echo | R0 = first param |
| 0x02 | Summon | R1 = wrapping sum of params |
| 0x03 | Seal | write params to memory at R0, R2 = count |
| 0x04 | Herald | proclaim params as raw bytes, R0 = count |
| 0x05 | Listener | read one byte into R0 (−1 at end) |
| 0x06 | Herald of Numbers | proclaim R0 in decimal |
| 0x07 | Gaze | R0 = memory[R0 & 0xFFFF] |
| 0x08 | Imprint | memory[R0 & 0xFFFF] = first param (or R1) |
| 0x09–0x0F | Dormant | blessing of silence |
| 0x10–0xEF | Unregistered | omen: R7 = id, −1 purity |
| 0xF0–0xFF | Possessed | corruption, error |

## The machine

- Purity 0–255 (starts 200), corruption 0–255 (quarantine at 128),
  temperament 0–255 (128 neutral), registers r0–r7, memory 64 KiB.
- Writing raw bytes into sanctified memory with `reveal` costs
  +1 corruption per byte; `@sanctify` (−2) and `purify` offset it.
  `storeb` is a sanctioned rite and costs nothing.
- Execution is capped (default 100M rites, `--max-steps N`) so an
  infinite litany errors instead of hanging.
- Errors carry `file:line:col`. Exit codes: 0 ok, 1 usage/file,
  2 parse/runtime. Program output is stdout; `--state` and
  `--trace` write to stderr.

## Debugger

`lingua-technis debug file` opens the Inquisitor: `step`, `continue`,
`break <pc>`, `clear <pc>`, `list`, `regs`, `mem <addr> [len]`,
`reset`, `quit`. Breakpoints pause before the rite at that pc.
Program input in the debugger comes from piped stdin (which runs to
completion); interactively Supplication reads end-of-input, since
the terminal belongs to the debugger.

## REPL

`lingua-technis repl` accepts glyph or assembly lines against a
persistent machine: `:help`, `:regs`, `:mem`, `:load file`,
`:disasm file`, `:history`, `!!`, `:reset`, `:quit`.
