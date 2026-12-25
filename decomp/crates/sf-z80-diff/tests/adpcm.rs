//! Pass 1 of the ADPCM Z80 program: every routine's
//! translation matches the original over synthesized states, every
//! instruction of the program runs in some state (bar one proved dead), and
//! broken copies of the original fail with their first difference.

use std::path::Path;

use sf_audio::samples::seam::Routine;
use sf_z80_diff::adpcm;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const CODE_MAP: &str = include_str!("../../../tools/reference/coverage/code-audio2.txt");
const STATES: usize = 20_000;

fn region() -> Option<Vec<u8>> {
    if !Path::new(ROMS).exists() {
        eprintln!("skipping: no ROM set in {ROMS}");
        return None;
    }
    Some(
        sf_romset::load(Path::new(ROMS))
            .expect("the ROM set loads")
            .audio2,
    )
}

fn check(routine: Routine, seed: u64) {
    let Some(region) = region() else { return };
    adpcm::check(routine, &region, CODE_MAP, seed, STATES, |_| {})
        .unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn power_on() {
    check(Routine::PowerOn, 1);
}

#[test]
fn the_idle_loop_and_the_interrupt_that_leaves_it() {
    let Some(region) = region() else { return };
    adpcm::check_idle(&region, CODE_MAP, 2, STATES, 400).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn dispatch() {
    check(Routine::Dispatch, 3);
}

#[test]
fn poll() {
    check(Routine::Poll, 4);
}

#[test]
fn start() {
    check(Routine::Start, 5);
}

#[test]
fn release() {
    check(Routine::Release, 6);
}

#[test]
fn play() {
    check(Routine::Play, 7);
}

/// Every code byte of the program belongs to a routine checked here.
#[test]
fn the_routines_cover_the_whole_program() {
    let mut code = Vec::new();
    for line in CODE_MAP
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
    {
        let mut it = line.split_whitespace();
        let a = u16::from_str_radix(it.next().unwrap(), 16).unwrap();
        let n: u16 = it.next().unwrap().parse().unwrap();
        code.extend(a..a + n);
    }
    let covered: Vec<u16> = adpcm::all_code()
        .into_iter()
        .flat_map(|(s, e)| s..e)
        .collect();
    let mut sorted = covered.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), covered.len(), "two routines share code");
    let missing: Vec<String> = code
        .iter()
        .filter(|a| !sorted.contains(a))
        .map(|a| format!("{a:#06x}"))
        .collect();
    let extra: Vec<String> = sorted
        .iter()
        .filter(|a| !code.contains(a))
        .map(|a| format!("{a:#06x}"))
        .collect();
    assert!(missing.is_empty(), "code in no routine: {missing:?}");
    assert!(
        extra.is_empty(),
        "routine bytes that are not code: {extra:?}"
    );
}

fn broken(routine: Routine, at: u16, was: u8, now: u8, expect: &str) {
    let Some(region) = region() else { return };
    assert_eq!(region[at as usize], was, "the byte at {at:#06x}");
    let err = adpcm::check(routine, &region, CODE_MAP, 0x5eed, STATES, |m| {
        m.patch(at, now)
    })
    .expect_err("the broken copy must differ");
    println!("{err}");
    assert!(
        err.contains(&format!("first difference: {expect}")),
        "{err}"
    );
}

/// `and $0f` at 0x0138 made `and $07`: the low nibble loses bit 3.
#[test]
fn a_broken_play_fails_on_its_port_write() {
    broken(Routine::Play, 0x0139, 0x0f, 0x07, "port write 2 differs");
}

/// `ld a,$01` at 0x0142 made `ld a,$02`: the countdown.
#[test]
fn a_broken_play_fails_on_its_register() {
    broken(Routine::Play, 0x0143, 0x01, 0x02, "A differs");
}

/// `cp $1c` at 0x00c1 made `cp $1d`: command 0x1c picks the wrong range.
#[test]
fn a_broken_start_fails() {
    broken(Routine::Start, 0x00c2, 0x1c, 0x1d, "port write 1 differs");
}

/// `bit 7,a` at 0x0048 made `bit 6,a`: the poll misreads the latch.
#[test]
fn a_broken_poll_fails() {
    broken(Routine::Poll, 0x0049, 0x7f, 0x77, "port write 1 differs");
}

/// `ld a,$03` at 0x0012 made `ld a,$04`: channel 0's first countdown,
/// swapped into the alternate set.
#[test]
fn a_broken_power_on_fails() {
    broken(Routine::PowerOn, 0x0013, 0x03, 0x04, "A' differs");
}

/// `bit 0,e` at 0x003e made `bit 1,e`: the wrong continuation register.
#[test]
fn a_broken_dispatch_fails() {
    broken(Routine::Dispatch, 0x003f, 0x43, 0x4b, "the exit differs");
}

/// `ld a,$02` at 0x0122 made `ld a,$03`: the countdown to the first nibble.
#[test]
fn a_broken_release_fails() {
    broken(Routine::Release, 0x0123, 0x02, 0x03, "A differs");
}
