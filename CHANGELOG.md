# Changelog

## v0.2.0 — The Litany Made Plain

Fundamental improvement pass: the language is now computationally
complete and actually talks to the outside world.

### Added
- **Readable assembly syntax (`.lta`)**: mnemonics for every rite
  and suffix, labels, comments, numbers (dec/hex/binary/negative),
  character and string literals, `.equ` constants. `asm` assembles
  to canonical glyph form; `disasm` converts back. Both directions
  round-trip tested.
- **Real I/O**: Supplication (read byte / number / line) and
  Proclamation (write char / number / string / newline).
- **Extended rites**: Inscription (32-bit load), Transmutation
  (add/sub/mul/div/mod/and/or/xor/shl/shr), Discernment (compare +
  flags), Pilgrimage/conditional jumps to labels, Summoning/Return
  (call stack), Offering/Reclamation (data stack), Gaze/Imprint
  (indirect memory load/store), Stillness (nop).
- **Examples in both forms**: hello, fib, fizzbuzz, cat, guess —
  `examples/*.lta` and `examples/glyph/*.ltp`, identical programs
  and output, asserted by tests.
- **Debugger** (`debug`): step, breakpoints, continue, list, regs,
  memory hex dump, reset. **Trace mode** (`run --trace`), `--state`,
  `--max-steps`.
- **REPL upgrades**: assembly lines, `:help`, `:regs`, `:mem`,
  `:load`, `:disasm`, `:history`, `!!`; EOF no longer spins.
- System spirits 0x04–0x0F implemented (Herald, Listener, Gaze,
  Imprint, dormant blessings) instead of erroring.
- CI workflow (fmt, clippy `-D warnings`, tests, examples).
- Errors carry `file:line:col`; exit codes 0/1/2; `--help`/`--version`.
- Fuzz-ish robustness tests: random glyph/assembly soup never panics.

### Fixed (behaviour changes)
- **Macros are real**: a definition body is skipped until invoked,
  and invocation executes it. Previously the body ran inline where
  defined and invocation merely stored the macro id in R0.
  Invoking an undefined macro is now an error.
- `examples/hello_world.ltp` overwrote its own greeting at address
  0 ("World"); it now writes sequentially and proclaims it.
- Execution step limit (default 100M rites): infinite loops error
  instead of hanging. Division by zero, stack underflow and call
  depth are errors, not panics.
- Clippy error + 22 warnings cleaned; unused `thiserror` dependency
  removed; Cargo license corrected to GPL-3.0 to match LICENSE;
  version strings unified (CLI claimed v1.0, crate was 0.1.0).
- Program output goes to stdout alone; state summaries moved behind
  `--state` (stderr) so programs can be piped.

## v0.1.1 — The Awakening

Glyph parser, MSI runtime, scrapcode engine, invocation and macro
registries, Litany Shell REPL.
