.PHONY: all build run test clean repl

all: build

build:
	cargo build

run:
	cargo run

test:
	cargo test

clean:
	cargo clean

repl:
	cargo run -- repl

asm:
	cargo run -- asm examples/fib.lta

disasm:
	cargo run -- disasm examples/glyph/fib.ltp

debug:
	cargo run -- debug examples/fib.lta
