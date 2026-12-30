//! Malformed input must error, never panic or hang.
use lingua_technis::assembly::{assemble, disassemble, emit_glyphs};
use lingua_technis::compiler::{execute, parse};
use lingua_technis::runtime::msi::MSI;

/// Deterministic pseudo-random source (LCG) — no external crates.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
}

#[test]
fn test_random_glyph_soup_never_panics() {
    let alphabet: Vec<char> = "◊●▢▣⌬◌⌖◆◎⬡⊕↻✦⊘01_ +!~#\nabcdefXYZ\t".chars().collect();
    let mut rng = Lcg(0x5eed);
    for _ in 0..2000 {
        let len = (rng.next() % 200) as usize;
        let source: String = (0..len)
            .map(|_| alphabet[(rng.next() as usize) % alphabet.len()])
            .collect();
        if let Ok(program) = parse(&source) {
            // Round-trip whatever parsed, and execute with a cap.
            let _ = parse(&emit_glyphs(&program));
            let _ = assemble(&disassemble(&program));
            let mut msi = MSI::new();
            let mut options = lingua_technis::compiler::ExecuteOptions {
                max_steps: 10_000,
                ..Default::default()
            };
            let mut io = lingua_technis::runtime::msi::BufferedIo::new(b"1\n2\nhello\n");
            let _ = lingua_technis::compiler::execute_io(&program, &mut msi, &mut io, &mut options);
        }
    }
}

#[test]
fn test_random_assembly_soup_never_panics() {
    let tokens = [
        "load",
        "r1,",
        "42",
        "jmp",
        "loop:",
        "out",
        "num",
        "\"str\"",
        "'A'",
        "@sanctify",
        "add",
        "r9,",
        "0xzz",
        "-999999999999999999",
        "in",
        "byte",
        ";comment",
        ".equ",
        "X,",
        "[r1]",
        "macro",
        "endmacro",
        "callmacro",
        "purify",
        "0x10000",
        "@bind",
        "r3",
        "\n",
    ];
    let mut rng = Lcg(0xbeef);
    for _ in 0..2000 {
        let len = (rng.next() % 40) as usize;
        let source: String = (0..len)
            .map(|_| tokens[(rng.next() as usize) % tokens.len()])
            .collect::<Vec<_>>()
            .join(" ");
        if let Ok(program) = assemble(&source) {
            let _ = parse(&emit_glyphs(&program));
            let mut msi = MSI::new();
            let mut options = lingua_technis::compiler::ExecuteOptions {
                max_steps: 10_000,
                ..Default::default()
            };
            let mut io = lingua_technis::runtime::msi::BufferedIo::new(b"1\nhello\n");
            let _ = lingua_technis::compiler::execute_io(&program, &mut msi, &mut io, &mut options);
        }
    }
}

#[test]
fn test_division_by_zero_is_error_not_panic() {
    let program = assemble("load r1, 1\ndiv r1, r1, 0\nhalt\n").unwrap();
    let mut msi = MSI::new();
    assert!(execute(&program, &mut msi).is_err());
}

#[test]
fn test_infinite_loop_hits_step_limit() {
    let program = assemble("loop: jmp loop\n").unwrap();
    let mut msi = MSI::new();
    let mut options = lingua_technis::compiler::ExecuteOptions {
        max_steps: 1000,
        ..Default::default()
    };
    let mut io = lingua_technis::runtime::msi::BufferedIo::default();
    let result = lingua_technis::compiler::execute_io(&program, &mut msi, &mut io, &mut options);
    assert!(result.is_err());
}

#[test]
fn test_stack_underflow_and_bad_jump() {
    let program = assemble("pop r1\n").unwrap();
    assert!(execute(&program, &mut MSI::new()).is_err());
    let program = assemble("ret\n").unwrap();
    assert!(execute(&program, &mut MSI::new()).is_err());
    let program = assemble("jmp 9999\n").unwrap();
    // Jumping past the end simply ends the program.
    assert!(execute(&program, &mut MSI::new()).is_ok());
}

#[test]
fn test_parse_errors_have_positions() {
    let err = parse("◊●◊ 01000001 ▣▢▣\nX 0101\n").unwrap_err();
    assert!(err.to_string().starts_with("2:"), "{}", err);
    let err = parse("●●◊ 00000000 ▣▢▣\n").unwrap_err();
    assert!(err.to_string().contains("macro end"), "{}", err);
}

#[test]
fn test_input_eof_and_bad_number() {
    let program = assemble("in r1, byte\nout r1, num\nhalt\n").unwrap();
    let mut msi = MSI::new();
    execute(&program, &mut msi).unwrap();
    assert_eq!(msi.io.output_string(), "-1");

    let program = assemble("in r1, num\nhalt\n").unwrap();
    let mut msi = MSI::new();
    msi.io = lingua_technis::runtime::msi::BufferedIo::new(b"banana\n");
    assert!(execute(&program, &mut msi).is_err());
}
