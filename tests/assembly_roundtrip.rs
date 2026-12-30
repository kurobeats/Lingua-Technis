//! Assembly <-> glyph <-> assembly round-trips, and every example
//! in both forms producing identical output.
use lingua_technis::assembly::{assemble, disassemble, emit_glyphs};
use lingua_technis::compiler::{execute, parse};
use lingua_technis::runtime::msi::{BufferedIo, MSI};

fn run_program(program: &lingua_technis::parser::ast::Program, input: &[u8]) -> String {
    let mut msi = MSI::new();
    msi.io = BufferedIo::new(input);
    execute(program, &mut msi).unwrap();
    msi.io.output_string()
}

#[test]
fn test_every_mnemonic_round_trips() {
    let source = "\
.equ ANSWER, 42
        reveal \"Hi\\n\"
        decide 1
        bind 7
        invoke 4, 65, 66
        calc r1, r2
        purify 0x0001
        continue 3
        macro 9, \"RITE\"
        load r1, ANSWER
        endmacro
        callmacro 9
        load r1, -12345
        mov r2, r1
        mov r3, 'A'
        add r1, r1, r2
        sub r1, r1, 1
        mul r1, r1, 2
        div r1, r1, 3
        mod r1, r1, 5
        and r1, r1, 0xff
        or r1, r1, 0b1010
        xor r1, r1, r2
        shl r1, r1, 2
        shr r1, r1, 1
        cmp r1, 100
        jmp skip
        jz skip
        jnz skip
        jneg skip
        jpos skip
        jlt skip
        jle skip
        jgt skip
        jge skip
skip:   call sub
        push r1
        pop r2
        loadb r3, [r2]
        storeb r3, [r2]
        in r4, byte
        in r4, num
        in r4, line
        out r4, char
        out r4, num
        out r4, str
        out newline
        nop @sanctify
        nop @unleash
        nop @bind r5
        halt
sub:    ret
";
    let program = assemble(source).unwrap();

    // assembly -> glyphs -> parse == same program
    let glyphs = emit_glyphs(&program);
    let reparsed = parse(&glyphs).unwrap();
    assert_eq!(program, reparsed, "glyph round-trip\n{}", glyphs);

    // assembly -> disassembly -> assemble == same program
    let text = disassemble(&program);
    let reassembled = assemble(&text).unwrap();
    assert_eq!(program, reassembled, "disassembly round-trip\n{}", text);

    // glyphs -> disassembly -> glyphs stable
    let glyphs2 = emit_glyphs(&reassembled);
    assert_eq!(glyphs, glyphs2);
}

#[test]
fn test_labels_comments_and_numbers() {
    let program = assemble(
        "; comment\nstart: load r1, 0x10 # hex\n load r2, 0b101\n cmp r1, r2\n jgt start\n",
    )
    .unwrap();
    assert_eq!(program.len(), 4);
    match &program[3].rite {
        lingua_technis::parser::ast::RiteNode::ConditionalPilgrimage { target, .. } => {
            assert_eq!(*target, 0)
        }
        other => panic!("expected conditional jump, got {:?}", other),
    }
}

#[test]
fn test_assembly_errors_have_line_numbers() {
    let err = assemble("load r1, 1\nfrobnicate r2\n").unwrap_err();
    assert!(err.to_string().starts_with("2:"), "{}", err);
    let err = assemble("jmp nowhere\n").unwrap_err();
    assert!(err.to_string().contains("unknown label"), "{}", err);
    let err = assemble("load r9, 1\n").unwrap_err();
    assert!(err.to_string().contains("r0-r7"), "{}", err);
    let err = assemble("dup: nop\ndup: nop\n").unwrap_err();
    assert!(err.to_string().contains("duplicate label"), "{}", err);
}

#[test]
fn test_examples_both_forms_identical() {
    let cases: &[(&str, &[u8], &str)] = &[
        ("hello", b"", "Hello, World!\n"),
        ("fib", b"", "0\n1\n1\n2\n3\n5\n8\n13\n21\n34\n"),
        ("cat", b"echo this\n", "echo this\n"),
        (
            "guess",
            b"10\n99\n42\n",
            "I am thinking of a number. Guess: Too low.\n\
             I am thinking of a number. Guess: Too high.\n\
             I am thinking of a number. Guess: Correct. The Omnissiah is pleased.\n",
        ),
    ];
    for (name, input, expected) in cases {
        let asm = std::fs::read_to_string(format!("examples/{}.lta", name)).unwrap();
        let glyph = std::fs::read_to_string(format!("examples/glyph/{}.ltp", name)).unwrap();
        let asm_program = assemble(&asm).unwrap();
        let glyph_program = parse(&glyph).unwrap();
        assert_eq!(asm_program, glyph_program, "{}: forms differ", name);
        assert_eq!(
            run_program(&asm_program, input),
            *expected,
            "{} assembly",
            name
        );
        assert_eq!(
            run_program(&glyph_program, input),
            *expected,
            "{} glyph",
            name
        );
    }

    // FizzBuzz checked in full.
    let asm = std::fs::read_to_string("examples/fizzbuzz.lta").unwrap();
    let glyph = std::fs::read_to_string("examples/glyph/fizzbuzz.ltp").unwrap();
    let expected: String = (1..=30)
        .map(|i| match (i % 3, i % 5) {
            (0, 0) => "FizzBuzz".to_string(),
            (0, _) => "Fizz".to_string(),
            (_, 0) => "Buzz".to_string(),
            _ => i.to_string(),
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    assert_eq!(run_program(&assemble(&asm).unwrap(), b""), expected);
    assert_eq!(run_program(&parse(&glyph).unwrap(), b""), expected);
}

#[test]
fn test_call_return_and_stack() {
    // Double 21 via a subroutine, using the data stack to preserve r2.
    let source = "\
        load r1, 21
        load r2, 7
        call double
        out r1, num
        out newline
        out r2, num
        halt
double: push r2
        add r1, r1, r1
        load r2, 99
        pop r2
        ret
";
    let program = assemble(source).unwrap();
    assert_eq!(run_program(&program, b""), "42\n7");
}

#[test]
fn test_indirect_memory() {
    // Store "ABC" via a pointer, read it back.
    let source = "\
        load r1, 100
        load r2, 'A'
        storeb r2, [r1]
        add r1, r1, 1
        load r2, 'B'
        storeb r2, [r1]
        load r1, 100
        loadb r3, [r1]
        out r3, char
        add r1, r1, 1
        loadb r3, [r1]
        out r3, char
        halt
";
    assert_eq!(run_program(&assemble(source).unwrap(), b""), "AB");
}
