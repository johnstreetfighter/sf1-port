//! The committed coverage data and the ROM address index agree with each
//! other. None of this needs the ROM set, so it runs in the automated builds.

use sf_ledger::{Cpu, Ledger};

fn ledger() -> Ledger {
    Ledger::load(&sf_ledger::repo_root()).expect("the ledger loads")
}

#[test]
fn the_code_map_is_whole_instructions_inside_each_program() {
    let l = ledger();
    for p in &l.programs {
        let mut end = 0;
        for (&a, &len) in &p.code.insns {
            assert!(
                a >= end,
                "{}: the instruction at {a:#x} overlaps the one before",
                p.cpu
            );
            assert!((1..=10).contains(&len), "{}: {a:#x} is {len} bytes", p.cpu);
            end = a + len;
        }
        assert!(
            end <= p.cpu.program_bytes(),
            "{}: code past the program ROM",
            p.cpu
        );
        assert_eq!(p.code().total() + p.data_bytes(), p.cpu.program_bytes());
    }
}

#[test]
fn every_executed_instruction_is_in_the_code_map() {
    let l = ledger();
    for p in &l.programs {
        assert!(!p.executed.is_empty(), "{}: no executed coverage", p.cpu);
        let missing: Vec<String> = p
            .executed
            .iter()
            .filter(|a| !p.code.insns.contains_key(a))
            .map(|a| format!("{a:#x}"))
            .collect();
        assert!(
            missing.is_empty(),
            "{}: executed but not code: {missing:?}",
            p.cpu
        );
    }
}

/// sf1-port's translation covers every executed instruction, so every
/// executed address must lead to the function holding it.
#[test]
fn every_executed_instruction_resolves_through_the_index() {
    let l = ledger();
    for p in &l.programs {
        let missing: Vec<String> = p
            .executed
            .iter()
            .filter(|&&a| l.index.resolve(p.cpu, a).is_none())
            .map(|a| format!("{a:#x}"))
            .collect();
        assert!(
            missing.is_empty(),
            "{}: {} executed addresses not in the index: {:?}",
            p.cpu,
            missing.len(),
            &missing[..missing.len().min(20)]
        );
    }
}

#[test]
fn index_ranges_are_whole_instructions_and_never_overlap() {
    let l = ledger();
    for cpu in Cpu::ALL {
        let code = &l.program(cpu).code;
        let mut entries: Vec<_> = l.index.of(cpu).collect();
        entries.sort_by_key(|e| e.start);
        for e in &entries {
            let at = format!(
                "{} {}:{} ({cpu} {:#x}..{:#x})",
                e.function,
                e.file.display(),
                e.line,
                e.start,
                e.end
            );
            assert!(
                code.insns.contains_key(&e.start),
                "{at}: does not start at an instruction"
            );
            let (a, len) = code
                .instruction(e.end - 1)
                .unwrap_or_else(|| panic!("{at}: does not end in code"));
            assert_eq!(a + len, e.end, "{at}: ends inside an instruction");
        }
        for w in entries.windows(2) {
            assert!(
                w[0].end <= w[1].start,
                "{cpu}: {} ({:#x}..{:#x}) overlaps {} ({:#x}..{:#x})",
                w[0].function,
                w[0].start,
                w[0].end,
                w[1].function,
                w[1].start,
                w[1].end
            );
        }
    }
}

#[test]
fn the_summary_reports_each_program() {
    let l = ledger();
    let s = l.summary();
    println!("{s}");
    for cpu in Cpu::ALL {
        let p = l.program(cpu);
        assert!(s.contains(&format!("{} ({cpu})", cpu.name())), "{s}");
        let code = p.code();
        assert_eq!(code.total(), p.code.code_bytes());
        let by_state: u32 = sf_ledger::Pass::ALL
            .iter()
            .map(|&x| p.in_state(x).total())
            .sum();
        assert_eq!(by_state, code.total());
    }
}

/// Every code byte of the ADPCM Z80 program, unrun ones
/// included, is in pass 2. It is lifted into idiomatic Rust, checked through
/// the RAM projection (`crates/sf-audio-check/tests/samples_state.rs`), and
/// still by the differential harness (`crates/sf-z80-diff/tests/adpcm.rs`).
#[test]
fn the_adpcm_program_is_all_pass_2() {
    let l = ledger();
    let p = l.programs.iter().find(|p| p.cpu == Cpu::Adpcm).unwrap();
    let not: Vec<String> = p
        .bytes()
        .filter(|&(_, pass, _)| pass != sf_ledger::Pass::Two)
        .map(|(a, pass, _)| format!("{a:#06x} ({})", pass.name()))
        .collect();
    assert!(not.is_empty(), "ADPCM code bytes not in pass 2: {not:?}");
    assert_eq!(
        p.in_state(sf_ledger::Pass::Two).total(),
        p.code.code_bytes()
    );
}

/// Every code byte of every program, unrun ones included, is in
/// the ROM address index, so some function holds it.
#[test]
fn every_code_byte_is_in_the_index() {
    let l = ledger();
    for p in &l.programs {
        let missing: Vec<String> = p
            .bytes()
            .filter(|(a, _, _)| !p.indexed.contains(a))
            .map(|(a, _, _)| format!("{a:#x}"))
            .collect();
        assert!(
            missing.is_empty(),
            "{}: {} code bytes not in the index, from {:?}",
            p.cpu,
            missing.len(),
            &missing[..missing.len().min(10)]
        );
    }
}

/// Every 68000 index range lies inside one span of the
/// subsystem map, every subsystem has code, and the subsystems' bytes add
/// up to the program's code.
#[test]
fn every_68000_index_range_belongs_to_one_subsystem() {
    let l = ledger();
    let p = l.program(Cpu::Main);
    let map = p
        .subsystems
        .as_ref()
        .expect("the 68000 has a subsystem map");
    for e in l.index.of(Cpu::Main) {
        let span = map.span(e.start);
        assert!(
            span.is_some_and(|s| e.end <= s.end),
            "{} {}:{} ({:#x}..{:#x}) is not inside one subsystem span: {span:?}",
            e.function,
            e.file.display(),
            e.line,
            e.start,
            e.end
        );
    }
    let mut total = 0;
    for (k, (key, _)) in sf_ledger::SUBSYSTEMS.iter().enumerate() {
        let c = p.in_subsystem(k, None).total();
        assert!(c > 0, "subsystem {key} has no code");
        total += c;
    }
    assert_eq!(total, p.code().total(), "code outside every subsystem span");
    for cpu in [Cpu::Music, Cpu::Adpcm] {
        assert!(
            l.program(cpu).subsystems.is_none(),
            "{cpu}: a subsystem map"
        );
    }
}

/// The subsystem table in docs/lift-plan.md gives the ledger's
/// counts. Its rows start `| N | `key` |` and end with the code bytes,
/// executed and unrun.
#[test]
fn the_lift_plan_lists_each_subsystems_bytes() {
    let l = ledger();
    let p = l.program(Cpu::Main);
    let plan = std::fs::read_to_string(sf_ledger::repo_root().join("docs/lift-plan.md")).unwrap();
    for (k, (key, _)) in sf_ledger::SUBSYSTEMS.iter().enumerate() {
        let head = format!("| {} | `{key}` |", k + 1);
        let rows: Vec<&str> = plan.lines().filter(|r| r.starts_with(&head)).collect();
        assert_eq!(
            rows.len(),
            1,
            "docs/lift-plan.md: one row starting `{head}`"
        );
        let cells: Vec<u32> = rows[0]
            .split('|')
            .map(|c| c.trim().replace(',', ""))
            .filter_map(|c| c.parse().ok())
            .collect();
        let c = p.in_subsystem(k, None);
        assert_eq!(
            cells[cells.len() - 3..],
            [c.total(), c.executed, c.unrun],
            "docs/lift-plan.md, {key}: code bytes, executed, unrun"
        );
    }
}
