use std::fs;
use std::path::PathBuf;
use std::process;

use crate::compiler::compile;

/// CLI entry point for the `ltp` tool.
pub fn run() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        eprintln!("Lingua-Technis Compiler (ltp) v1.0");
        eprintln!("Usage: ltp <command> [options]");
        eprintln!();
        eprintln!("Commands:");
        eprintln!("  run <file>       Compile and execute a .lt source file");
        eprintln!("  check <file>     Parse and validate without executing");
        eprintln!("  repl             Start the Litany Shell REPL");
        eprintln!("  version          Show version information");
        eprintln!("  help             Show this help");
        process::exit(1);
    }

    let command = &args[1];

    match command.as_str() {
        "run" => {
            if args.len() < 3 {
                eprintln!("Error: no source file specified");
                eprintln!("Usage: ltp run <file>");
                process::exit(1);
            }
            let path = PathBuf::from(&args[2]);
            run_file(&path);
        }
        "check" => {
            if args.len() < 3 {
                eprintln!("Error: no source file specified");
                process::exit(1);
            }
            let path = PathBuf::from(&args[2]);
            check_file(&path);
        }
        "repl" => {
            repl();
        }
        "version" => {
            println!("ltp v1.0.0 — Lingua-Technis Compiler");
            println!("Machine-Spirit Runtime: MSI v1.0");
        }
        "help" | "--help" | "-h" => {
            println!("Lingua-Technis Compiler (ltp) v1.0");
            println!("Usage: ltp <command> [options]");
            println!();
            println!("Commands:");
            println!("  run <file>       Compile and execute a .lt source file");
            println!("  check <file>     Parse and validate without executing");
            println!("  repl             Start the Litany Shell REPL");
            println!("  version          Show version information");
        }
        _ => {
            eprintln!("Unknown command: {}", command);
            process::exit(1);
        }
    }
}

/// Compile and execute a source file.
fn run_file(path: &PathBuf) {
    let source = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Error reading file {}: {}", path.display(), e);
            process::exit(1);
        }
    };

    match compile(&source) {
        Ok(msi) => {
            println!("Execution complete.");
            println!("  Purity:      {}", msi.purity);
            println!("  Corruption:  {}", msi.corruption);
            println!("  Temperament: {}", msi.temperament);
            println!("  R0:          {}", msi.registers[0]);
            if msi.halted {
                println!("  Status:      HALTED");
            }
            if msi.quarantined {
                println!("  Status:      QUARANTINED");
            }
        }
        Err(e) => {
            eprintln!("Scrapcode Error: {}", e);
            process::exit(2);
        }
    }
}

/// Parse and validate without execution.
fn check_file(path: &PathBuf) {
    let source = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Error reading file {}: {}", path.display(), e);
            process::exit(1);
        }
    };

    match crate::compiler::parse(&source) {
        Ok(program) => {
            println!("Parse successful: {} rite(s)", program.len());
        }
        Err(e) => {
            eprintln!("Parse error: {}", e);
            process::exit(2);
        }
    }
}

/// Litany Shell REPL.
fn repl() {
    use std::io::{self, Write};

    println!("Litany Shell — Lingua-Technis REPL v1.0");
    println!("Enter rites or ':q' to quit, ':h' for help.");
    println!();

    let mut msi = crate::runtime::msi::MSI::new();

    loop {
        print!("λ> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            break;
        }

        let input = input.trim();

        match input {
            ":q" | ":quit" => {
                println!("The Machine-Spirit rests.");
                break;
            }
            ":h" | ":help" => {
                println!("REPL Commands:");
                println!("  :q, :quit    Exit the REPL");
                println!("  :h, :help    Show this help");
                println!("  :s, :state   Show MSI state");
                println!("  :r, :reset   Reset MSI to initial state");
                println!();
                println!("Enter any Lingua-Technis glyph line to execute it.");
                println!("Format: <glyph> <payload> <suffix>");
                println!("  Glyphs: ◊ ◆ ◎ ⬡ ⊕ ↻ ✦ ⊘");
                println!("  Suffixes: + (sanctify) ~ (bind) ! (unleash)");
                continue;
            }
            ":s" | ":state" => {
                println!("MSI State:");
                println!("  Purity:      {}", msi.purity);
                println!("  Corruption:  {}", msi.corruption);
                println!("  Temperament: {}", msi.temperament);
                println!(
                    "  Registers:   [{} {} {} {} {} {} {} {}]",
                    msi.registers[0],
                    msi.registers[1],
                    msi.registers[2],
                    msi.registers[3],
                    msi.registers[4],
                    msi.registers[5],
                    msi.registers[6],
                    msi.registers[7]
                );
                println!("  PC:          {}", msi.pc);
                println!("  Halted:      {}", msi.halted);
                println!("  Quarantined: {}", msi.quarantined);
                continue;
            }
            ":r" | ":reset" => {
                msi = crate::runtime::msi::MSI::new();
                println!("MSI reset to initial state.");
                continue;
            }
            "" => continue,
            _ => {}
        }

        // Parse and execute single line
        match crate::compiler::parse(input) {
            Ok(program) => {
                // Reset PC for REPL execution
                msi.pc = 0;
                match crate::compiler::execute(&program, &mut msi) {
                    Ok(()) => {
                        println!("  → Ok (purity={}, corruption={})", msi.purity, msi.corruption);
                    }
                    Err(e) => {
                        eprintln!("  → Scrapcode: {}", e);
                    }
                }
            }
            Err(e) => {
                eprintln!("  → Parse error: {}", e);
            }
        }
    }
}
