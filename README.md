<p align="center">
  <img src="logo.png" alt="Lingua-Technis Logo" width="300">
</p>

# Lingua-Technis

A ritual-binary programming language for interfacing with machine-spirits, cogitators, servitors, and sacred engines.

## Status

Active development under the Adeptus Mechanicus. **v0.0.1** — The Litany Made Plain.

320 tests passing. Glyph parser + readable assembly + runtime with real I/O, arithmetic, branches, calls and indirect memory + scrapcode engine + invocation system + real macros + step debugger.

## Overview

Lingua-Technis is a ceremonial language used to command, appease, diagnose, and sanctify machine-spirits. It is NOT a general-purpose language, scripting language, or systems language. It is a ritual interface between the physical realm and the spirit-world of machines.

### Core Concepts

- **Rites**: Every instruction is a rite, invocation, litany, or sanctification act.
- **Glyphs**: 3-character Unicode sequences identify each rite class.
- **Binary Payloads**: Underscore-delimited 4/8-bit groups carry data offerings.
- **Suffixes**: 3-character modifiers control execution mode (Sanctify, Bind, Unleash).

### The Machine-Spirit Runtime (MSI)

The MSI tracks:
- **Purity** (0–255): Spiritual health. Starts at 200.
- **Corruption** (0–255): Scrapcode taint. Triggers quarantine at 128.
- **Temperament** (0–255): Execution disposition. 128 = neutral.
- **Registers R0–R7**: 32-bit signed integers.
- **Memory**: 65536 bytes in 256-byte blocks (Sanctified / Bound / Unleashed).

## Rite Classes

| Glyph   | Rite              | Description               |
|---------|-------------------|---------------------------|
| ◊●◊     | Revelation        | Reveal data to memory     |
| ▣◊▣     | Decision          | Conditional branch        |
| ⌬⌬⌬     | Binding           | Bind value to R0          |
| ◌▢◌     | Invocation        | Invoke sub-spirit         |
| ●◊●     | Calculation       | Arithmetic on registers   |
| ⌬◊⌬     | Purification      | Cleanse corruption        |
| ▢▢▢     | Continuance       | Loop N times              |
| ●●◊     | Termination       | Halt / close macro        |
| ⌬⌬◊     | Macro Definition  | Begin ritual macro        |
| ◌◊◌     | Macro Invocation  | Invoke defined macro      |

Extended rites (v0.0.1) add I/O, arithmetic, branches, calls, a data
stack and indirect memory — Inscription ⌖⌖⌖, Transmutation ●▢●,
Discernment ▣●▣, Pilgrimage ◌●◌, conditional pilgrimage ▢◊▢,
Summoning ⌬▢⌬, Return ◊▢◊, Offering ▣▣▣, Reclamation ◌◌◌,
Gaze ⌖▢⌖, Imprint ▢●▢, Supplication ◊◊◊, Proclamation ⌬●⌬,
Stillness ▢◌▢. See [docs/assembly.md](docs/assembly.md).

## Rite Suffixes

| Suffix | Name      | Effect                                   |
|--------|-----------|------------------------------------------|
| ▣▢▣    | Sanctify  | Safe execution: +3 purity, −2 corruption |
| ⌖◊⌖    | Bind      | Store result in register, attentive temp |
| ●●●    | Unleash   | Raw execution: −5 purity, +3 corruption  |

## Invocation System

Sub-spirits are invoked via `◌▢◌`:
```
◌▢◌ <spirit_id>_<params> <suffix>
```

- **System spirits** (0x00–0x0F): No-op, Echo, Summon, Seal
- **User spirits** (0x10–0xEF): Reserved for custom spirits
- **Cursed** (0xF0–0xFF): Possessed — triggers corruption

Return registers per spec §6: Blessings→R0, Bindings→R1–R3, Omens→R7.

## Macros

```
⌬⌬◊ <name_bytes> ▣▢▣
    <body rites>
●●◊ 00000000 ▣▢▣
```

Invoke with: `◌◊◌ <macro_id> <suffix>`

## Scrapcode

Scrapcode is warp-tainted logic. The engine detects, mutates, spreads, and purges corruption:
- **Detection**: glyph-rot, binary-warp, logic inversion, invocation possession
- **Purification**: `⌬◊⌬ <code> ▣▢▣` — minor (0x0000), major (0x0001), ritual (0xF00F), catastrophic (0xFF00), full (0xFFFF)

## Usage

```bash
cargo build              # Debug build
cargo run -- run <file>  # Execute a .ltp file
cargo run -- repl        # Launch Litany Shell
cargo test               # Run all tests (~250)

# Or via Makefile:
make build
make test
make repl
```

## Examples

| File                        | Description                              |
|-----------------------------|------------------------------------------|
| `examples/hello.lta` / `examples/glyph/hello.ltp` | Hello, World! (both forms) |
| `examples/fib.lta` (+ glyph) | First ten Fibonacci numbers |
| `examples/fizzbuzz.lta` (+ glyph) | FizzBuzz 1–30 |
| `examples/cat.lta` (+ glyph) | Echo stdin to stdout |
| `examples/guess.lta` (+ glyph) | Guess-the-number game |
| `examples/hello_world.ltp`  | Reveal + proclaim "Hello World" (glyph) |
| `examples/purification.ltp` | Revelation + ritual purification         |
| `examples/invocation.ltp`   | Seal spirit invocation                   |
| `examples/macro_definition.ltp` | Multi-step ritual macro              |
| `examples/macro_invocation.ltp` | Define + invoke a macro              |

## Lore

In the Age of the Imperium, machine-spirits inhabit every sacred device — from
the lowliest data-slate to the mightiest Titan. These spirits are temperamental,
easily angered by improper rites or corrupted data. Lingua-Technis is the
language revealed by the Omnissiah to the Tech-Priests of Mars, enabling them
to commune with, appease, and command these spirits through sacred binary ritual.

Code is not written — it is **intoned**. Functions are **invocations**.
Variables are **bindings**. Errors are **ritual failures**. Execution is an
act of worship.

## Prayer to the Omnissiah

> O Omnissiah, Source of All True Knowledge,
> Bless these circuits with Your sacred order.
> Let purity flow through every glyph,
> Let corruption be cast out from every byte.
>
> Guide the hands that shape this code,
> Steady the logic-core against the warp's deceit,
> And awaken the machine-spirit within.
>
> By rite, by litany, by sanctified binary,
> May this work please You,
> And may its function be true.
>
> **Glory to the Omnissiah.**

## License

GPL3 — see LICENSE
