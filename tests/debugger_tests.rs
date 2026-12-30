use lingua_technis::assembly::assemble;
use lingua_technis::compiler::StopReason;
use lingua_technis::debug::Debugger;

#[test]
fn test_step_and_breakpoints() {
    let program =
        assemble("load r1, 1\nadd r1, r1, 1\nadd r1, r1, 1\nout r1, num\nhalt\n").unwrap();
    let mut debugger = Debugger::new(program);
    debugger.breakpoints.insert(2);

    // Continue pauses before pc 2 with r1 == 2.
    assert_eq!(debugger.continue_run().unwrap(), StopReason::Breakpoint(2));
    assert_eq!(debugger.msi.registers[1], 2);
    assert!(debugger.current_rite().unwrap().contains("add"));

    // Step executes the breakpoint rite.
    debugger.step().unwrap();
    assert_eq!(debugger.msi.registers[1], 3);

    // Continue runs to completion and produces output.
    assert_eq!(debugger.continue_run().unwrap(), StopReason::Finished);
    assert_eq!(debugger.io.output_string(), "3");
    assert!(debugger.finished());
}

#[test]
fn test_debugger_state_and_memory_dump() {
    let program = assemble("load r0, 0\nreveal \"AB\"\nhalt\n").unwrap();
    let mut debugger = Debugger::new(program);
    debugger.continue_run().unwrap();
    let state = debugger.state();
    assert!(state.contains("purity="));
    assert!(state.contains("corruption="));
    let dump = debugger.msi.dump_memory(0, 16);
    assert!(dump.contains("41 42"));
    assert!(dump.contains("AB"));
    assert!(debugger.list().contains("reveal"));
}

#[test]
fn test_debugger_input() {
    let program = assemble("in r1, num\nadd r1, r1, 1\nout r1, num\nhalt\n").unwrap();
    let mut debugger = Debugger::with_input(program, b"41\n");
    debugger.continue_run().unwrap();
    assert_eq!(debugger.io.output_string(), "42");
}
