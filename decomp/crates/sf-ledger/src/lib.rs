//! The coverage ledger and the ROM address index of the three original
//! programs.
//!
//! - **Code map**: `tools/reference/coverage/code-<cpu>.txt` lists every
//!   instruction of a program (address, length); its bytes are the code
//!   bytes, every other byte of the program ROM is data. Written by
//!   `tools/reference/code_map.py` (docs/reference/code-data-split.md).
//! - **Executed coverage**: `tools/reference/coverage/executed-<cpu>.txt`
//!   lists the instructions some MAME recording has executed. Written by
//!   `tools/reference/coverage.py`. Code that is not executed is unrun code.
//! - **ROM address index**: a `/// ROM:` line in the doc comment of the
//!   function that holds an original routine's logic names the routine's
//!   bytes, for example `/// ROM: maincpu 0x3b19a..0x3b1e8`, several ranges
//!   separated by `;`. A range may end in `(pass 1)` or `(pass 2)` once that
//!   pass is done for it; otherwise it is not started. The line moves with
//!   the function, so the index follows the code wherever it goes.
//!
//! - **Subsystems**: `tools/reference/coverage/subsystems-maincpu.txt`
//!   divides the 68000 program into the eight subsystems of docs/lift-plan.md,
//!   as address spans; every index range lies inside one. The ledger reports
//!   each subsystem's code bytes.
//!
//! [`Ledger::load`] reads all of it; `cargo run -p sf-ledger` prints the
//! summary. Nothing here needs the ROM set.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

/// One of the three original programs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Cpu {
    /// The 68000 game program (MAME `:maincpu`).
    Main,
    /// The music Z80 program (`:audiocpu`).
    Music,
    /// The ADPCM Z80 program (`:audio2`).
    Adpcm,
}

impl Cpu {
    pub const ALL: [Cpu; 3] = [Cpu::Main, Cpu::Music, Cpu::Adpcm];

    /// MAME's tag, as the files and the index name it.
    pub fn tag(self) -> &'static str {
        match self {
            Cpu::Main => "maincpu",
            Cpu::Music => "audiocpu",
            Cpu::Adpcm => "audio2",
        }
    }

    pub fn from_tag(tag: &str) -> Option<Cpu> {
        Cpu::ALL.into_iter().find(|c| c.tag() == tag)
    }

    pub fn name(self) -> &'static str {
        match self {
            Cpu::Main => "68000 game program",
            Cpu::Music => "music Z80 program",
            Cpu::Adpcm => "ADPCM Z80 program",
        }
    }

    /// The program ROM as the CPU sees it: the bytes the ledger accounts for.
    pub fn program_bytes(self) -> u32 {
        match self {
            Cpu::Main => 0x60000,
            Cpu::Music | Cpu::Adpcm => 0x8000,
        }
    }
}

impl fmt::Display for Cpu {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.tag())
    }
}

/// How far a code byte has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Pass {
    NotStarted,
    /// In translation shape and checked by differential tests.
    One,
    /// Lifted to idiomatic Rust and checked through the RAM projection.
    Two,
}

impl Pass {
    pub const ALL: [Pass; 3] = [Pass::NotStarted, Pass::One, Pass::Two];

    pub fn name(self) -> &'static str {
        match self {
            Pass::NotStarted => "not started",
            Pass::One => "pass 1",
            Pass::Two => "pass 2",
        }
    }
}

/// One range of the index: original bytes `start..end` of `cpu`, whose logic
/// is in `function`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub cpu: Cpu,
    pub start: u32,
    pub end: u32,
    pub pass: Pass,
    /// The function, as `Type::name` or `name`.
    pub function: String,
    /// Its file, relative to the repository.
    pub file: PathBuf,
    /// The line of its `fn`.
    pub line: usize,
}

impl Entry {
    pub fn contains(&self, addr: u32) -> bool {
        (self.start..self.end).contains(&addr)
    }
}

/// The ROM address index, read from the `/// ROM:` lines.
#[derive(Debug, Clone, Default)]
pub struct Index {
    pub entries: Vec<Entry>,
}

impl Index {
    /// Read every `.rs` file under `crates/*/src`.
    pub fn load(root: &Path) -> Result<Index, String> {
        let mut files = Vec::new();
        let crates = root.join("crates");
        for krate in read_dir(&crates)? {
            let src = krate.join("src");
            if src.is_dir() {
                rust_files(&src, &mut files)?;
            }
        }
        files.sort();
        let mut entries = Vec::new();
        for file in files {
            let text = fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
            let rel = file.strip_prefix(root).unwrap_or(&file).to_path_buf();
            entries.extend(parse_source(&text, &rel)?);
        }
        Ok(Index { entries })
    }

    /// The entry holding `addr` of `cpu`.
    pub fn resolve(&self, cpu: Cpu, addr: u32) -> Option<&Entry> {
        self.entries
            .iter()
            .find(|e| e.cpu == cpu && e.contains(addr))
    }

    pub fn of(&self, cpu: Cpu) -> impl Iterator<Item = &Entry> {
        self.entries.iter().filter(move |e| e.cpu == cpu)
    }
}

fn read_dir(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut out: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    out.sort();
    Ok(out)
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    for p in read_dir(dir)? {
        if p.is_dir() {
            rust_files(&p, out)?;
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
    Ok(())
}

const MARKER: &str = "/// ROM:";

/// The index entries of one source file.
pub fn parse_source(text: &str, file: &Path) -> Result<Vec<Entry>, String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for (n, line) in lines.iter().enumerate() {
        let Some(rest) = line.trim_start().strip_prefix(MARKER) else {
            continue;
        };
        let at = format!("{}:{}", file.display(), n + 1);
        let (fn_line, function) = item_after(&lines, n)
            .ok_or_else(|| format!("{at}: a ROM: line must be in the doc comment of a function"))?;
        for part in rest.split(';') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            let (part, pass) = match part.strip_suffix("(pass 1)") {
                Some(p) => (p.trim(), Pass::One),
                None => match part.strip_suffix("(pass 2)") {
                    Some(p) => (p.trim(), Pass::Two),
                    None => (part, Pass::NotStarted),
                },
            };
            let (tag, range) = part
                .split_once(' ')
                .ok_or_else(|| format!("{at}: expected `cpu 0xSTART..0xEND`, got `{part}`"))?;
            let cpu = Cpu::from_tag(tag).ok_or_else(|| format!("{at}: unknown program `{tag}`"))?;
            let (a, b) = range
                .trim()
                .split_once("..")
                .ok_or_else(|| format!("{at}: expected a range, got `{range}`"))?;
            let start = hex(a).ok_or_else(|| format!("{at}: bad address `{a}`"))?;
            let end = hex(b).ok_or_else(|| format!("{at}: bad address `{b}`"))?;
            if start >= end || end > cpu.program_bytes() {
                return Err(format!("{at}: bad range {part}"));
            }
            out.push(Entry {
                cpu,
                start,
                end,
                pass,
                function: function.clone(),
                file: file.to_path_buf(),
                line: fn_line,
            });
        }
    }
    Ok(out)
}

fn hex(s: &str) -> Option<u32> {
    u32::from_str_radix(s.trim().strip_prefix("0x")?, 16).ok()
}

/// The function a doc comment at `n` belongs to: its `fn` line (1-based) and
/// name, with the `impl` type it is in.
fn item_after(lines: &[&str], n: usize) -> Option<(usize, String)> {
    let mut i = n + 1;
    while i < lines.len() {
        let t = lines[i].trim_start();
        if t.starts_with("///") || t.starts_with("#[") || t.starts_with("//") {
            i += 1;
            continue;
        }
        let name = fn_name(t)?;
        let indent = lines[i].len() - t.len();
        let owner = (indent > 0)
            .then(|| impl_type(&lines[..i], indent))
            .flatten();
        return Some((
            i + 1,
            match owner {
                Some(ty) => format!("{ty}::{name}"),
                None => name,
            },
        ));
    }
    None
}

fn fn_name(t: &str) -> Option<String> {
    let mut t = t;
    for prefix in [
        "pub(crate) ",
        "pub(super) ",
        "pub ",
        "const ",
        "unsafe ",
        "extern \"C\" ",
    ] {
        t = t.strip_prefix(prefix).unwrap_or(t);
    }
    let rest = t.strip_prefix("fn ")?;
    let name: String = rest
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    (!name.is_empty()).then_some(name)
}

/// The type of the nearest `impl` block above, at a smaller indent.
fn impl_type(above: &[&str], indent: usize) -> Option<String> {
    for line in above.iter().rev() {
        let t = line.trim_start();
        let ind = line.len() - t.len();
        if ind < indent && t.starts_with("impl") {
            let head = t.split('{').next()?.trim();
            let head = head.rsplit(" for ").next()?;
            let head = head.trim_start_matches("impl").trim();
            let head = if head.starts_with('<') {
                head.split_once('>')?.1.trim()
            } else {
                head
            };
            let ty: String = head
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            return (!ty.is_empty()).then_some(ty);
        }
        if ind < indent
            && (t.starts_with("mod ")
                || t.starts_with("pub mod ")
                || t.starts_with("trait ")
                || t.starts_with("pub trait "))
        {
            return None;
        }
    }
    None
}

/// A program's instructions: address -> length.
#[derive(Debug, Clone, Default)]
pub struct CodeMap {
    pub insns: BTreeMap<u32, u32>,
}

impl CodeMap {
    pub fn load(root: &Path, cpu: Cpu) -> Result<CodeMap, String> {
        let path = coverage_dir(root).join(format!("code-{cpu}.txt"));
        let mut insns = BTreeMap::new();
        for (n, line) in lines(&path)? {
            let (a, len) = line
                .split_once(' ')
                .ok_or_else(|| format!("{}:{n}: expected `address length`", path.display()))?;
            let a = u32::from_str_radix(a, 16)
                .map_err(|_| format!("{}:{n}: bad address", path.display()))?;
            let len: u32 = len
                .parse()
                .map_err(|_| format!("{}:{n}: bad length", path.display()))?;
            insns.insert(a, len);
        }
        Ok(CodeMap { insns })
    }

    /// The instruction holding byte `addr`, as (start, length).
    pub fn instruction(&self, addr: u32) -> Option<(u32, u32)> {
        let (&a, &len) = self.insns.range(..=addr).next_back()?;
        (addr < a + len).then_some((a, len))
    }

    pub fn code_bytes(&self) -> u32 {
        self.insns.values().sum()
    }
}

/// The instruction addresses some recording executed.
pub fn executed(root: &Path, cpu: Cpu) -> Result<BTreeSet<u32>, String> {
    let path = coverage_dir(root).join(format!("executed-{cpu}.txt"));
    lines(&path)?
        .into_iter()
        .map(|(n, l)| {
            u32::from_str_radix(&l, 16).map_err(|_| format!("{}:{n}: bad address", path.display()))
        })
        .collect()
}

pub fn coverage_dir(root: &Path) -> PathBuf {
    root.join("tools").join("reference").join("coverage")
}

fn lines(path: &Path) -> Result<Vec<(usize, String)>, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(text
        .lines()
        .enumerate()
        .map(|(n, l)| (n + 1, l.trim().to_owned()))
        .filter(|(_, l)| !l.is_empty() && !l.starts_with('#'))
        .collect())
}

/// The eight subsystems of the 68000 lift (docs/lift-plan.md), in the
/// order their translations were made: each one's key in the span map, and what
/// it covers.
pub const SUBSYSTEMS: [(&str, &str); 8] = [
    ("scheduler", "the task scheduler, vblank and power-on"),
    ("inputs", "inputs, coins, DIP settings and the random state"),
    ("flow", "game flow"),
    ("display", "the display"),
    ("fighters", "fighters"),
    ("hits", "hits"),
    ("opponent", "the CPU opponent"),
    ("rest", "the rest"),
];

/// One span of the subsystem map: bytes `start..end` belong to subsystem
/// `subsystem` (an index into [`SUBSYSTEMS`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: u32,
    pub end: u32,
    pub subsystem: usize,
}

/// A program's subsystem map, read from `subsystems-<cpu>.txt`.
#[derive(Debug, Clone, Default)]
pub struct Subsystems {
    pub spans: Vec<Span>,
}

impl Subsystems {
    /// The map of `cpu`, or `None` if it has none (only the 68000 does).
    /// The spans must be in order and apart, and name known subsystems.
    pub fn load(root: &Path, cpu: Cpu) -> Result<Option<Subsystems>, String> {
        let path = coverage_dir(root).join(format!("subsystems-{cpu}.txt"));
        if !path.exists() {
            return Ok(None);
        }
        let mut spans: Vec<Span> = Vec::new();
        for (n, line) in lines(&path)? {
            let at = format!("{}:{n}", path.display());
            let mut words = line.split_whitespace();
            let (Some(a), Some(b), Some(name)) = (words.next(), words.next(), words.next()) else {
                return Err(format!("{at}: expected `start end subsystem`"));
            };
            let start = u32::from_str_radix(a, 16).map_err(|_| format!("{at}: bad start"))?;
            let end = u32::from_str_radix(b, 16).map_err(|_| format!("{at}: bad end"))?;
            let subsystem = SUBSYSTEMS
                .iter()
                .position(|(key, _)| *key == name)
                .ok_or_else(|| format!("{at}: unknown subsystem `{name}`"))?;
            if start >= end || end > cpu.program_bytes() {
                return Err(format!("{at}: bad span"));
            }
            if spans.last().is_some_and(|s| s.end > start) {
                return Err(format!("{at}: out of order or overlapping"));
            }
            spans.push(Span {
                start,
                end,
                subsystem,
            });
        }
        Ok(Some(Subsystems { spans }))
    }

    /// The span holding `addr`.
    pub fn span(&self, addr: u32) -> Option<&Span> {
        let i = self.spans.partition_point(|s| s.end <= addr);
        self.spans.get(i).filter(|s| s.start <= addr)
    }
}

/// One program's ledger.
#[derive(Debug, Clone)]
pub struct Program {
    pub cpu: Cpu,
    pub code: CodeMap,
    pub executed: BTreeSet<u32>,
    /// Each code byte's state, by address.
    pub state: BTreeMap<u32, Pass>,
    /// The code bytes some index entry holds.
    pub indexed: BTreeSet<u32>,
    /// The subsystem map, for the 68000.
    pub subsystems: Option<Subsystems>,
}

/// Byte counts: code bytes split by state, each executed or unrun.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {
    pub executed: u32,
    pub unrun: u32,
}

impl Counts {
    pub fn total(self) -> u32 {
        self.executed + self.unrun
    }
}

impl Program {
    /// Whether the code byte `addr` belongs to an executed instruction.
    pub fn byte_executed(&self, addr: u32) -> bool {
        self.code
            .instruction(addr)
            .is_some_and(|(a, _)| self.executed.contains(&a))
    }

    /// Every code byte with its state and whether it ran.
    pub fn bytes(&self) -> impl Iterator<Item = (u32, Pass, bool)> + '_ {
        self.state
            .iter()
            .map(|(&a, &p)| (a, p, self.byte_executed(a)))
    }

    pub fn code(&self) -> Counts {
        self.count(|_, _| true)
    }

    pub fn in_state(&self, pass: Pass) -> Counts {
        self.count(|_, p| p == pass)
    }

    pub fn indexed(&self) -> Counts {
        self.count(|a, _| self.indexed.contains(&a))
    }

    /// The code bytes of subsystem `k` (an index into [`SUBSYSTEMS`]) in
    /// `pass`, or in any state with `None`.
    pub fn in_subsystem(&self, k: usize, pass: Option<Pass>) -> Counts {
        let Some(map) = &self.subsystems else {
            return Counts::default();
        };
        self.count(|a, p| {
            map.span(a).is_some_and(|s| s.subsystem == k) && pass.is_none_or(|q| q == p)
        })
    }

    fn count(&self, keep: impl Fn(u32, Pass) -> bool) -> Counts {
        let mut c = Counts::default();
        for (a, p, ran) in self.bytes() {
            if keep(a, p) {
                if ran {
                    c.executed += 1;
                } else {
                    c.unrun += 1;
                }
            }
        }
        c
    }

    pub fn data_bytes(&self) -> u32 {
        self.cpu.program_bytes() - self.code.code_bytes()
    }
}

/// The three programs' ledgers and the index.
#[derive(Debug, Clone)]
pub struct Ledger {
    pub programs: Vec<Program>,
    pub index: Index,
}

impl Ledger {
    /// Read the code maps, the executed coverage and the index from the
    /// repository at `root`.
    pub fn load(root: &Path) -> Result<Ledger, String> {
        let index = Index::load(root)?;
        let mut programs = Vec::new();
        for cpu in Cpu::ALL {
            let code = CodeMap::load(root, cpu)?;
            let executed = executed(root, cpu)?;
            let subsystems = Subsystems::load(root, cpu)?;
            let mut state = BTreeMap::new();
            let mut indexed = BTreeSet::new();
            for (&a, &len) in &code.insns {
                for b in a..a + len {
                    let entry = index.resolve(cpu, b);
                    state.insert(b, entry.map_or(Pass::NotStarted, |e| e.pass));
                    if entry.is_some() {
                        indexed.insert(b);
                    }
                }
            }
            programs.push(Program {
                cpu,
                code,
                executed,
                state,
                indexed,
                subsystems,
            });
        }
        Ok(Ledger { programs, index })
    }

    pub fn program(&self, cpu: Cpu) -> &Program {
        self.programs
            .iter()
            .find(|p| p.cpu == cpu)
            .expect("every program is loaded")
    }

    /// The summary, one block per program.
    pub fn summary(&self) -> String {
        let mut s = String::new();
        for p in &self.programs {
            let code = p.code();
            let indexed = p.indexed();
            s += &format!(
                "{} ({}): {} bytes, {} code and {} data\n",
                p.cpu.name(),
                p.cpu,
                p.cpu.program_bytes(),
                code.total(),
                p.data_bytes()
            );
            s += &format!(
                "  code: {} executed, {} unrun ({})\n",
                code.executed,
                code.unrun,
                percent(code.unrun, code.total())
            );
            s += &format!(
                "  in the index: {} ({} executed, {} unrun); not in it: {}\n",
                indexed.total(),
                indexed.executed,
                indexed.unrun,
                code.total() - indexed.total()
            );
            for pass in Pass::ALL {
                let c = p.in_state(pass);
                s += &format!(
                    "  {}: {} ({} executed, {} unrun)\n",
                    pass.name(),
                    c.total(),
                    c.executed,
                    c.unrun
                );
            }
            if p.subsystems.is_some() {
                s += "  by subsystem (docs/lift-plan.md):\n";
                for (k, (key, what)) in SUBSYSTEMS.iter().enumerate() {
                    let c = p.in_subsystem(k, None);
                    s += &format!(
                        "    {} {key} ({what}): {} ({} executed, {} unrun); pass 1: {}, pass 2: {}\n",
                        k + 1,
                        c.total(),
                        c.executed,
                        c.unrun,
                        p.in_subsystem(k, Some(Pass::One)).total(),
                        p.in_subsystem(k, Some(Pass::Two)).total()
                    );
                }
            }
        }
        s
    }
}

fn percent(part: u32, whole: u32) -> String {
    if whole == 0 {
        return "0%".into();
    }
    format!("{:.1}% of the code", 100.0 * part as f64 / whole as f64)
}

/// The repository root, from this crate's folder.
pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rom_lines_name_their_function_and_ranges() {
        let src = "impl Scheduler {\n    /// The main loop.\n    ///\n    /// ROM: maincpu 0x3b19a..0x3b1e8; maincpu 0x3b1e8..0x3b20a (pass 1)\n    #[inline]\n    pub fn run(&mut self) {}\n}\n\n/// ROM: audio2 0x0038..0x0046 (pass 2)\nfn interrupt() {}\n";
        let e = parse_source(src, Path::new("x.rs")).unwrap();
        assert_eq!(e.len(), 3);
        assert_eq!(
            (e[0].cpu, e[0].start, e[0].end, e[0].pass),
            (Cpu::Main, 0x3b19a, 0x3b1e8, Pass::NotStarted)
        );
        assert_eq!(e[0].function, "Scheduler::run");
        assert_eq!(e[0].line, 6);
        assert_eq!(e[1].pass, Pass::One);
        assert_eq!(
            (e[2].cpu, e[2].function.as_str(), e[2].pass),
            (Cpu::Adpcm, "interrupt", Pass::Two)
        );
        assert!(parse_source("/// ROM: maincpu 0x10..0x8\nfn f() {}", Path::new("x.rs")).is_err());
        assert!(parse_source("/// ROM: maincpu 0x10..0x18\nstruct S;", Path::new("x.rs")).is_err());
        assert!(parse_source("/// ROM: z80 0x10..0x18\nfn f() {}", Path::new("x.rs")).is_err());
    }
}
