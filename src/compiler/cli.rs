//! Command-line interface: `lingua-technis` (alias `ltp` in docs).
//!
//! Exit codes: 0 success, 1 usage / file error, 2 parse or runtime
//! (scrapcode) error. Program output goes to stdout; state summaries
//! and traces go to stderr so programs can be piped.

use std::collections::HashSet;
use std::fs;
use std::io::{self, BufRead, IsTerminal, Read, Write};
use std::path::{Path, PathBuf};
use std::process;

use crate::assembly::{assemble, disassemble, emit_glyphs, rite_text};
use crate::compiler::{DEFAULT_MAX_STEPS, ExecuteOptions, StopReason, execute_io, parse};
use crate::debug::Debugger;
use crate::parser::ast::Program;
use crate::runtime::msi::{BufferedIo, MSI, StdIo};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn usage() -> String {
    format!(
        "Lingua-Technis v{} — ritual-binary machine-spirit interfacing\n\
         \n\
         Usage: lingua-technis <command> [options]\n\
         \n\
         Commands:\n\
         \x20 run <file> [--trace] [--state] [--max-steps N]\n\
         \x20                       Execute a .lta (assembly) or .lt/.ltp (glyph) file\n\
         \x20 check <file>          Parse and validate without executing\n\
         \x20 asm <file.lta> [-o out.ltp]\n\
         \x20                       Assemble to canonical glyph form\n\
         \x20 disasm <file> [-o out.lta]\n\
         \x20                       Disassemble glyph (or assembly) to readable .lta\n\
         \x20 debug <file>          Step debugger (break/step/continue/regs/mem)\n\
         \x20 repl                  Litany Shell REPL (glyph or assembly lines)\n\
         \x20 version, --version    Show version\n\
         \x20 help, --help, -h      Show this help\n\
         \n\
         Exit codes: 0 ok, 1 usage/file error, 2 parse/runtime error.\n",
        VERSION
    )
}

pub fn run() {
    let args: Vec<String> = std::env::args().collect();
    let code = run_args(&args[1..]);
    process::exit(code);
}

fn run_args(args: &[String]) -> i32 {
    let Some(command) = args.first() else {
        eprint!("{}", usage());
        return 1;
    };
    match command.as_str() {
        "run" => cmd_run(&args[1..]),
        "check" => cmd_check(&args[1..]),
        "asm" => cmd_asm(&args[1..]),
        "disasm" => cmd_disasm(&args[1..]),
        "debug" => cmd_debug(&args[1..]),
        "repl" => repl(),
        "version" | "--version" | "-V" => {
            println!("lingua-technis {}", VERSION);
            0
        }
        "help" | "--help" | "-h" => {
            print!("{}", usage());
            0
        }
        other => {
            eprintln!("Unknown command: {}\n", other);
            eprint!("{}", usage());
            1
        }
    }
}

/// Load a program from a file: `.lta` is assembly, anything else is
/// glyph source; content sniffing covers extension-less files whose
/// first meaningful line starts with a known mnemonic.
fn load_program(path: &Path) -> Result<Program, (i32, String)> {
    let source = fs::read_to_string(path)
        .map_err(|e| (1, format!("Error reading file {}: {}", path.display(), e)))?;
    parse_source(&source, path)
}

pub fn parse_source(source: &str, path: &Path) -> Result<Program, (i32, String)> {
    let is_assembly = path
        .extension()
        .map(|e| e.eq_ignore_ascii_case("lta"))
        .unwrap_or(false)
        || looks_like_assembly(source);
    let result = if is_assembly {
        assemble(source)
    } else {
        parse(source)
    };
    result.map_err(|e| (2, format!("{}: {}", path.display(), e)))
}

fn looks_like_assembly(source: &str) -> bool {
    const MNEMONICS: &[&str] = &[
        "reveal",
        "decide",
        "bind",
        "invoke",
        "calc",
        "purify",
        "continue",
        "halt",
        "macro",
        "endmacro",
        "callmacro",
        "load",
        "mov",
        "add",
        "sub",
        "mul",
        "div",
        "mod",
        "and",
        "or",
        "xor",
        "shl",
        "shr",
        "cmp",
        "jmp",
        "jz",
        "jnz",
        "jneg",
        "jpos",
        "jlt",
        "jle",
        "jgt",
        "jge",
        "call",
        "ret",
        "push",
        "pop",
        "loadb",
        "storeb",
        "in",
        "out",
        "nop",
        ".equ",
        ".bytes",
        ".ascii",
    ];
    for line in source.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        // label: instruction
        let line = match line.find(':') {
            Some(pos) if !line[..pos].contains(char::is_whitespace) => line[pos + 1..].trim(),
            _ => line,
        };
        if line.is_empty() {
            continue;
        }
        let first = line
            .split(char::is_whitespace)
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        return MNEMONICS.contains(&first.as_str());
    }
    false
}

struct RunFlags {
    trace: bool,
    state: bool,
    max_steps: u64,
    file: Option<PathBuf>,
}

fn parse_run_flags(args: &[String]) -> Result<RunFlags, String> {
    let mut flags = RunFlags {
        trace: false,
        state: false,
        max_steps: DEFAULT_MAX_STEPS,
        file: None,
    };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--trace" => flags.trace = true,
            "--state" => flags.state = true,
            "--max-steps" => {
                i += 1;
                let value = args
                    .get(i)
                    .ok_or("--max-steps expects a number")?
                    .parse::<u64>()
                    .map_err(|_| "--max-steps expects a number".to_string())?;
                flags.max_steps = value;
            }
            other if other.starts_with("--") => {
                return Err(format!("unknown option {}", other));
            }
            other => {
                if flags.file.is_some() {
                    return Err(format!("unexpected extra argument {:?}", other));
                }
                flags.file = Some(PathBuf::from(other));
            }
        }
        i += 1;
    }
    Ok(flags)
}

fn cmd_run(args: &[String]) -> i32 {
    let flags = match parse_run_flags(args) {
        Ok(flags) => flags,
        Err(message) => {
            eprintln!(
                "Error: {}\nUsage: lingua-technis run <file> [--trace] [--state] [--max-steps N]",
                message
            );
            return 1;
        }
    };
    let Some(path) = flags.file else {
        eprintln!("Error: no source file specified\nUsage: lingua-technis run <file>");
        return 1;
    };
    let program = match load_program(&path) {
        Ok(program) => program,
        Err((code, message)) => {
            eprintln!("{}", message);
            return code;
        }
    };

    let mut msi = MSI::new();
    let mut io = StdIo::new();
    let mut trace = |event: &crate::compiler::TraceEvent| {
        eprintln!(
            "[{:4}] {:<28} R={:?} purity={} corruption={}",
            event.pc,
            rite_text(&event.rite, &|t| format!("L{}", t)),
            event.registers,
            event.purity,
            event.corruption
        );
    };
    let mut options = ExecuteOptions {
        max_steps: flags.max_steps,
        breakpoints: HashSet::new(),
        trace: if flags.trace { Some(&mut trace) } else { None },
    };
    match execute_io(&program, &mut msi, &mut io, &mut options) {
        Ok(_) => {
            if flags.state {
                eprintln!("Execution complete.");
                eprintln!("{}", msi.dump_state());
            }
            0
        }
        Err(e) => {
            eprintln!("Scrapcode Error: {}", e);
            2
        }
    }
}

fn cmd_check(args: &[String]) -> i32 {
    let Some(path) = args.first() else {
        eprintln!("Error: no source file specified");
        return 1;
    };
    match load_program(Path::new(path)) {
        Ok(program) => {
            println!("Parse successful: {} rite(s)", program.len());
            0
        }
        Err((code, message)) => {
            eprintln!("{}", message);
            code
        }
    }
}

fn output_target(args: &[String]) -> Result<(PathBuf, Option<PathBuf>), String> {
    let mut input = None;
    let mut output = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--output" => {
                i += 1;
                output = Some(PathBuf::from(
                    args.get(i).ok_or("-o expects an output file")?,
                ));
            }
            other if other.starts_with('-') => return Err(format!("unknown option {}", other)),
            other => {
                if input.is_some() {
                    return Err(format!("unexpected extra argument {:?}", other));
                }
                input = Some(PathBuf::from(other));
            }
        }
        i += 1;
    }
    let input = input.ok_or("no input file specified")?;
    Ok((input, output))
}

fn emit(text: &str, output: Option<PathBuf>) -> i32 {
    match output {
        Some(path) => match fs::write(&path, text) {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("Error writing {}: {}", path.display(), e);
                1
            }
        },
        None => {
            print!("{}", text);
            let _ = io::stdout().flush();
            0
        }
    }
}

fn cmd_asm(args: &[String]) -> i32 {
    let (input, output) = match output_target(args) {
        Ok(pair) => pair,
        Err(message) => {
            eprintln!(
                "Error: {}\nUsage: lingua-technis asm <file.lta> [-o out.ltp]",
                message
            );
            return 1;
        }
    };
    let source = match fs::read_to_string(&input) {
        Ok(source) => source,
        Err(e) => {
            eprintln!("Error reading file {}: {}", input.display(), e);
            return 1;
        }
    };
    match assemble(&source) {
        Ok(program) => emit(&emit_glyphs(&program), output),
        Err(e) => {
            eprintln!("{}: {}", input.display(), e);
            2
        }
    }
}

fn cmd_disasm(args: &[String]) -> i32 {
    let (input, output) = match output_target(args) {
        Ok(pair) => pair,
        Err(message) => {
            eprintln!(
                "Error: {}\nUsage: lingua-technis disasm <file> [-o out.lta]",
                message
            );
            return 1;
        }
    };
    match load_program(&input) {
        Ok(program) => emit(&disassemble(&program), output),
        Err((code, message)) => {
            eprintln!("{}", message);
            code
        }
    }
}

fn cmd_debug(args: &[String]) -> i32 {
    let Some(path) = args.first() else {
        eprintln!("Error: no source file specified\nUsage: lingua-technis debug <file>");
        return 1;
    };
    let program = match load_program(Path::new(path)) {
        Ok(program) => program,
        Err((code, message)) => {
            eprintln!("{}", message);
            return code;
        }
    };
    // In the debugger, program input comes from the same terminal
    // only via buffered stdin when piped; interactively the debug
    // commands own stdin, so Supplication reads EOF unless input was
    // piped in before the session (documented in docs/assembly.md).
    let mut debugger = Debugger::new(program);
    if !io::stdin().is_terminal() {
        let mut input = Vec::new();
        let _ = io::stdin().read_to_end(&mut input);
        debugger.io = BufferedIo::new(&input);
        // Piped stdin: run to completion (breakpoints cannot be set).
        return match debugger.continue_run() {
            Ok(_) => {
                print!("{}", debugger.io.output_string());
                eprintln!("{}", debugger.state());
                0
            }
            Err(e) => {
                print!("{}", debugger.io.output_string());
                eprintln!("Scrapcode Error: {}", e);
                2
            }
        };
    }

    println!("Inquisitor — Lingua-Technis debugger. Type 'help'.");
    println!("{}", debugger.list());
    let stdin = io::stdin();
    loop {
        print!("(inquisitor) ");
        let _ = io::stdout().flush();
        let mut line = String::new();
        match stdin.lock().read_line(&mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        let Some(command) = parts.first() else {
            continue;
        };
        let shown_output = debugger.io.output.len();
        let result = match *command {
            "help" | "h" | "?" => {
                println!("  step|s            execute one rite");
                println!("  continue|c|run    run to breakpoint/end");
                println!("  break|b <pc>      set breakpoint");
                println!("  clear <pc>        clear breakpoint");
                println!("  list|l            list rites");
                println!("  regs|state        registers, purity, corruption, flags");
                println!("  mem <addr> [len]  hex dump memory");
                println!("  reset             restart program");
                println!("  quit|q            leave the Inquisitor");
                Ok(())
            }
            "step" | "s" => debugger.step().map(|_| ()),
            "continue" | "c" | "run" | "r" => debugger.continue_run().map(|_| ()),
            "break" | "b" => match parts.get(1).and_then(|p| p.parse::<usize>().ok()) {
                Some(pc) => {
                    debugger.breakpoints.insert(pc);
                    println!("breakpoint set at {}", pc);
                    Ok(())
                }
                None => {
                    println!("usage: break <pc>");
                    Ok(())
                }
            },
            "clear" => match parts.get(1).and_then(|p| p.parse::<usize>().ok()) {
                Some(pc) => {
                    debugger.breakpoints.remove(&pc);
                    println!("breakpoint cleared at {}", pc);
                    Ok(())
                }
                None => {
                    println!("usage: clear <pc>");
                    Ok(())
                }
            },
            "list" | "l" => {
                print!("{}", debugger.list());
                Ok(())
            }
            "regs" | "state" => {
                print!("{}", debugger.state());
                Ok(())
            }
            "mem" => {
                let addr = parts.get(1).and_then(|p| parse_usize(p)).unwrap_or(0);
                let len = parts.get(2).and_then(|p| parse_usize(p)).unwrap_or(64);
                print!("{}", debugger.msi.dump_memory(addr, len));
                Ok(())
            }
            "reset" => {
                debugger.reset();
                println!("program restarted");
                Ok(())
            }
            "quit" | "q" => break,
            other => {
                println!("unknown command {:?} — type 'help'", other);
                Ok(())
            }
        };
        if debugger.io.output.len() > shown_output {
            print!(
                "{}",
                String::from_utf8_lossy(&debugger.io.output[shown_output..])
            );
            let _ = io::stdout().flush();
        }
        match result {
            Ok(()) => {
                if matches!(*command, "step" | "s" | "continue" | "c" | "run" | "r") {
                    print!("{}", debugger.state());
                }
            }
            Err(e) => eprintln!("Scrapcode Error: {}", e),
        }
    }
    0
}

fn parse_usize(text: &str) -> Option<usize> {
    if let Some(hex) = text.strip_prefix("0x") {
        usize::from_str_radix(hex, 16).ok()
    } else {
        text.parse().ok()
    }
}

/// Litany Shell REPL: glyph lines and assembly lines both execute
/// against a persistent MSI. History is kept in-session (`:history`,
/// `!!` repeats the last line).
fn repl() -> i32 {
    println!("Litany Shell — Lingua-Technis REPL v{}", VERSION);
    println!("Enter rites (glyph or assembly) or ':help'.");
    println!();

    let mut msi = MSI::new();
    let mut history: Vec<String> = Vec::new();
    let stdin = io::stdin();

    loop {
        print!("λ> ");
        let _ = io::stdout().flush();
        let mut input = String::new();
        match stdin.lock().read_line(&mut input) {
            Ok(0) | Err(_) => break, // EOF: rest, do not spin
            Ok(_) => {}
        }
        let input = input.trim().to_string();
        if input.is_empty() {
            continue;
        }
        let input = if input == "!!" {
            match history.last() {
                Some(last) => {
                    println!("{}", last);
                    last.clone()
                }
                None => {
                    println!("(no history yet)");
                    continue;
                }
            }
        } else {
            input
        };
        history.push(input.clone());

        if let Some(command) = input.strip_prefix(':') {
            let mut parts = command.splitn(2, char::is_whitespace);
            let name = parts.next().unwrap_or("");
            let arg = parts.next().unwrap_or("").trim();
            match name {
                "q" | "quit" => {
                    println!("The Machine-Spirit rests.");
                    break;
                }
                "h" | "help" => {
                    println!("REPL Commands:");
                    println!("  :help            this help");
                    println!("  :regs / :state   registers, purity, corruption, flags");
                    println!("  :mem [addr] [len] hex dump memory");
                    println!("  :load <file>     load and run a .lta/.lt/.ltp file");
                    println!("  :run <file>      same as :load");
                    println!("  :disasm <file>   show a file as assembly");
                    println!("  :history         lines entered this session");
                    println!("  :reset           reset the MSI");
                    println!("  :quit            exit");
                    println!("  !!               repeat the last line");
                    println!();
                    println!("Assembly:  load r1, 42   add r1, r1, 1   out r1, num   out newline");
                    println!("Glyphs:    ◊●◊ … ▣▢▣     Suffixes: @sanctify @unleash @bind rN");
                }
                "regs" | "state" | "s" => print!("{}", msi.dump_state()),
                "mem" => {
                    let mut iter = arg.split_whitespace();
                    let addr = iter.next().and_then(parse_usize).unwrap_or(0);
                    let len = iter.next().and_then(parse_usize).unwrap_or(64);
                    print!("{}", msi.dump_memory(addr, len));
                }
                "load" | "run" => {
                    if arg.is_empty() {
                        println!("usage: :load <file>");
                    } else {
                        run_in_repl(&mut msi, Path::new(arg));
                    }
                }
                "disasm" => match load_program(Path::new(arg)) {
                    Ok(program) => print!("{}", disassemble(&program)),
                    Err((_, message)) => eprintln!("{}", message),
                },
                "history" => {
                    for (i, entry) in history.iter().enumerate() {
                        println!("{:4}  {}", i + 1, entry);
                    }
                }
                "reset" | "r" => {
                    msi = MSI::new();
                    println!("MSI reset to initial state.");
                }
                other => println!("unknown REPL command :{} — try :help", other),
            }
            continue;
        }

        // A rite line: assembly if it looks like assembly, else glyph.
        let program = if looks_like_assembly(&input) {
            assemble(&input)
        } else {
            parse(&input)
        };
        match program {
            Ok(program) => {
                msi.pc = 0;
                msi.halted = false;
                let shown = msi.io.output.len();
                match execute_io(
                    &program,
                    &mut msi,
                    &mut StdIo::new(),
                    &mut ExecuteOptions::default(),
                ) {
                    Ok(StopReason::Finished) | Ok(StopReason::Breakpoint(_)) => {
                        let _ = shown;
                        println!(
                            "  → Ok (purity={}, corruption={}, R0={})",
                            msi.purity, msi.corruption, msi.registers[0]
                        );
                    }
                    Err(e) => eprintln!("  → Scrapcode: {}", e),
                }
            }
            Err(e) => eprintln!("  → Parse error: {}", e),
        }
    }
    0
}

fn run_in_repl(msi: &mut MSI, path: &Path) {
    match load_program(path) {
        Ok(program) => {
            msi.pc = 0;
            msi.halted = false;
            match execute_io(
                &program,
                msi,
                &mut StdIo::new(),
                &mut ExecuteOptions::default(),
            ) {
                Ok(_) => println!(
                    "  → Ok (purity={}, corruption={}, R0={})",
                    msi.purity, msi.corruption, msi.registers[0]
                ),
                Err(e) => eprintln!("  → Scrapcode: {}", e),
            }
        }
        Err((_, message)) => eprintln!("{}", message),
    }
}
