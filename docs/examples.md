# Lingua-Technis Examples

## Hello World

Reveal "Hello World" into memory, bind 42 to R0.

```
# hello.lt
◊ 01001000_01100101_01101100_01101100_01101111_00100000_01010111_01101111_01110010_01101100_01100100+
◎ 00000000_00101010
⊘
```

Run: `ltp run examples/hello.lt`

Output: Purity=102, Corruption=11, R0=42, HALTED.

---

## Arithmetic

Add two numbers: 5 + 3 = 8.

```
# arithmetic.lt
◎ 00000000_00000101~1    # R0=5, store in R1
◎ 00000000_00000011~2    # R0=3, store in R2
⊕ 00000001_00000010      # R0 = R1 + R2
⊘
```

Run: `ltp run examples/arithmetic.lt`

Output: Purity=200, R0=8, HALTED.

---

## Loop with Purification

Loop 3 times, purifying on each iteration.

```
# loop.lt
◎ 00000000_00000011      # Set R0 to 3
↻ 00000011               # Loop 3 times
✦ 00000000_00000000      # Minor purification
⊘
```

---

## Invocation (Echo Spirit)

Invoke the Echo spirit with parameters.

```
# invoke.lt
⬡ 00000001_00001010_00010100_00011110   # Echo spirit with params [10, 20, 30]
⊘
```

---

## Conditional Branch

Skip termination if R0 is zero.

```
# branch.lt
◎ 00000000_00000000      # R0 = 0
◆ 00000001               # Skip 1 rite if R0≠0 (not taken since R0=0)
⊘                         # Halt
◎ 00000000_00101010      # This would set R0=42, but we halt first
```

---

## Full Purification

Rescue a corrupted Machine-Spirit.

```
# purge.lt
✦ 11111111_11111111      # Full purge (0xFFFF)
⊘
```

---

## REPL Session

```
λ> ◎ 00000000_00101010     # R0 = 42
  → Ok (purity=200, corruption=0)
λ> ⊕ 00000000_00000000     # R0 = R0 + R0 = 84
  → Ok (purity=200, corruption=0)
λ> :state
MSI State:
  Purity:      200
  Corruption:  0
  Registers:   [84 0 0 0 0 0 0 0]
  Halted:      false
λ> ⊘
  → Ok (purity=200, corruption=0)
```
