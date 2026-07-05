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
