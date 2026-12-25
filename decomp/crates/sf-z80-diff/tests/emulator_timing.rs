//! The emulator charges the documented T-states (Zilog's Z80 user manual,
//! UM0080) for every instruction form in the ADPCM and the music Z80
//! programs' code, both outcomes of each conditional instruction included
//! (and both of `ldir`'s: repeating and last). The harness compares
//! T-states, so the oracle's timing is checked here, without the ROM set.
//! (iz80, the first emulator tried, failed this: see
//! docs/reference/z80-differential.md.)

use z80::{Z80_io, Z80};

struct Mem([u8; 0x10000]);

impl Z80_io for Mem {
    fn read_byte(&self, a: u16) -> u8 {
        self.0[a as usize]
    }
    fn write_byte(&mut self, a: u16, v: u8) {
        self.0[a as usize] = v;
    }
}

/// Z flag set by `xor a`, clear by `or 1`; carry clear by `or a`, set by `scf`.
const Z: &[u8] = &[0xaf];
const NZ: &[u8] = &[0xf6, 0x01];
const NC: &[u8] = &[0xb7];
const C: &[u8] = &[0x37];

#[rustfmt::skip]
const CASES: &[(&str, &[u8], &[u8], u32)] = &[
    ("add a,a", &[], &[0x87], 4), ("add a,c", &[], &[0x81], 4), ("add a,l", &[], &[0x85], 4),
    ("add hl,sp", &[], &[0x39], 11), ("and n", &[], &[0xe6, 0x7f], 7),
    ("bit 0,e", &[], &[0xcb, 0x43], 8), ("bit 4,e", &[], &[0xcb, 0x63], 8), ("bit 7,a", &[], &[0xcb, 0x7f], 8),
    ("cp d", &[], &[0xba], 4), ("cp h", &[], &[0xbc], 4), ("cp n", &[], &[0xfe, 0xff], 7),
    ("dec a", &[], &[0x3d], 4), ("dec bc", &[], &[0x0b], 6),
    ("di", &[], &[0xf3], 4), ("ei", &[], &[0xfb], 4), ("ex af,af'", &[], &[0x08], 4), ("exx", &[], &[0xd9], 4),
    ("im 1", &[], &[0xed, 0x56], 8), ("in a,(n)", &[], &[0xdb, 0x01], 11),
    ("inc b", &[], &[0x04], 4), ("inc bc", &[], &[0x03], 6), ("inc h", &[], &[0x24], 4), ("inc hl", &[], &[0x23], 6),
    ("jp (ix)", &[], &[0xdd, 0xe9], 8), ("jp (iy)", &[], &[0xfd, 0xe9], 8), ("jp nn", &[], &[0xc3, 0x28, 0x00], 10),
    ("jp nz,nn taken", NZ, &[0xc2, 0x2b, 0x00], 10), ("jp nz,nn not taken", Z, &[0xc2, 0x2b, 0x00], 10),
    ("jr e", &[], &[0x18, 0xfd], 12),
    ("jr c taken", C, &[0x38, 0x35], 12), ("jr c not taken", NC, &[0x38, 0x35], 7),
    ("jr nc taken", NC, &[0x30, 0x01], 12), ("jr nc not taken", C, &[0x30, 0x01], 7),
    ("jr nz taken", NZ, &[0x20, 0xea], 12), ("jr nz not taken", Z, &[0x20, 0xea], 7),
    ("jr z taken", Z, &[0x28, 0x19], 12), ("jr z not taken", NZ, &[0x28, 0x19], 7),
    ("ld a,(bc)", &[], &[0x0a], 7), ("ld a,(hl)", &[], &[0x7e], 7), ("ld a,b", &[], &[0x78], 4),
    ("ld a,d", &[], &[0x7a], 4), ("ld a,e", &[], &[0x7b], 4), ("ld a,i", &[], &[0xed, 0x57], 9),
    ("ld a,n", &[], &[0x3e, 0xc0], 7), ("ld b,(hl)", &[], &[0x46], 7), ("ld bc,nn", &[], &[0x01, 0x00, 0x00], 10),
    ("ld c,(hl)", &[], &[0x4e], 7), ("ld c,a", &[], &[0x4f], 4), ("ld d,a", &[], &[0x57], 4),
    ("ld e,a", &[], &[0x5f], 4), ("ld e,n", &[], &[0x1e, 0x10], 7), ("ld h,a", &[], &[0x67], 4),
    ("ld hl,nn", &[], &[0x21, 0xb1, 0x01], 10), ("ld i,a", &[], &[0xed, 0x47], 9),
    ("ld ix,nn", &[], &[0xdd, 0x21, 0x46, 0x00], 14), ("ld iy,nn", &[], &[0xfd, 0x21, 0x46, 0x00], 14),
    ("ld l,a", &[], &[0x6f], 4), ("ld sp,hl", &[], &[0xf9], 6),
    ("or (hl)", &[], &[0xb6], 7), ("or c", &[], &[0xb1], 4), ("or n", &[], &[0xf6, 0x40], 7),
    ("out (n),a", &[], &[0xd3, 0x00], 11), ("res 4,e", &[], &[0xcb, 0xa3], 8),
    ("rlca", &[], &[0x07], 4), ("rrca", &[], &[0x0f], 4), ("set 4,e", &[], &[0xcb, 0xe3], 8),
    ("sub n", &[], &[0xd6, 0x10], 7), ("xor a", &[], &[0xaf], 4),
];

fn time(setup: &[u8], insn: &[u8]) -> u32 {
    let mut m = Mem([0; 0x10000]);
    let code: Vec<u8> = setup.iter().chain(insn.iter()).copied().collect();
    m.0[..code.len()].copy_from_slice(&code);
    let mut cpu = Z80::new();
    while (cpu.pc as usize) < setup.len() {
        cpu.step(&mut m);
    }
    cpu.step(&mut m)
}

#[test]
fn every_instruction_form_of_the_adpcm_program_takes_its_documented_t_states() {
    let mut wrong = Vec::new();
    for (name, setup, insn, want) in CASES {
        let mut m = Mem([0; 0x10000]);
        let code: Vec<u8> = setup.iter().chain(insn.iter()).copied().collect();
        m.0[..code.len()].copy_from_slice(&code);
        let mut cpu = Z80::new();
        while (cpu.pc as usize) < setup.len() {
            cpu.step(&mut m);
        }
        let got = cpu.step(&mut m);
        if got != *want {
            wrong.push(format!("{name}: {got}, documented {want}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    // 63 forms; the 5 conditional ones have a case for each outcome.
    assert_eq!(CASES.len(), 63 + 5);
}

/// The music program's forms, one case per form (named by an
/// instance's bytes) and outcome, the T-states from UM0080's tables: 8-bit
/// loads and ALU 4 (r), 7 (n, (hl)), 19 ((ix+d)); `inc`/`dec` (hl) 11,
/// (ix+d) 23; CB-prefixed 8, `bit` (hl) 12, other (hl) 15, indexed `bit`
/// 20, other indexed 23; `jr` 12 / 7, `djnz` 13 / 8, `jp cc` 10 either way,
/// `call cc` 17 / 10, `ret cc` 11 / 5, `ldir` 21 / 16.
#[rustfmt::skip]
const MUSIC_CASES: &[(&str, &[u8], &[u8], u32)] = &[
    ("0101e0", &[], &[0x01, 0x01, 0xe0], 10),
    ("02", &[], &[0x02], 7),
    ("0604", &[], &[0x06, 0x04], 7),
    ("07", &[], &[0x07], 4),
    ("08", &[], &[0x08], 4),
    ("09", &[], &[0x09], 11),
    ("0a", &[], &[0x0a], 7),
    ("0c", &[], &[0x0c], 4),
    ("0d", &[], &[0x0d], 4),
    ("0e08", &[], &[0x0e, 0x08], 7),
    ("0f", &[], &[0x0f], 4),
    ("10f7 taken", &[0x06, 0x02], &[0x10, 0xf7], 13),
    ("10f7 not taken", &[0x06, 0x01], &[0x10, 0xf7], 8),
    ("1101c0", &[], &[0x11, 0x01, 0xc0], 10),
    ("13", &[], &[0x13], 6),
    ("15", &[], &[0x15], 4),
    ("167f", &[], &[0x16, 0x7f], 7),
    ("18fd", &[], &[0x18, 0xfd], 12),
    ("19", &[], &[0x19], 11),
    ("1a", &[], &[0x1a], 7),
    ("1e29", &[], &[0x1e, 0x29], 7),
    ("20f8 taken", &[0xf6, 0x01], &[0x20, 0xf8], 12),
    ("20f8 not taken", &[0xaf], &[0x20, 0xf8], 7),
    ("2100c0", &[], &[0x21, 0x00, 0xc0], 10),
    ("23", &[], &[0x23], 6),
    ("24", &[], &[0x24], 4),
    ("25", &[], &[0x25], 4),
    ("2600", &[], &[0x26, 0x00], 7),
    ("2811 taken", &[0xaf], &[0x28, 0x11], 12),
    ("2811 not taken", &[0xf6, 0x01], &[0x28, 0x11], 7),
    ("29", &[], &[0x29], 11),
    ("2b", &[], &[0x2b], 6),
    ("2e00", &[], &[0x2e, 0x00], 7),
    ("2f", &[], &[0x2f], 4),
    ("3001 taken", &[0xb7], &[0x30, 0x01], 12),
    ("3001 not taken", &[0x37], &[0x30, 0x01], 7),
    ("3100c8", &[], &[0x31, 0x00, 0xc8], 10),
    ("3200c0", &[], &[0x32, 0x00, 0xc0], 13),
    ("34", &[], &[0x34], 11),
    ("3600", &[], &[0x36, 0x00], 10),
    ("3812 taken", &[0x37], &[0x38, 0x12], 12),
    ("3812 not taken", &[0xb7], &[0x38, 0x12], 7),
    ("3a00c8", &[], &[0x3a, 0x00, 0xc8], 13),
    ("3c", &[], &[0x3c], 4),
    ("3d", &[], &[0x3d], 4),
    ("3e60", &[], &[0x3e, 0x60], 7),
    ("41", &[], &[0x41], 4),
    ("46", &[], &[0x46], 7),
    ("47", &[], &[0x47], 4),
    ("48", &[], &[0x48], 4),
    ("4f", &[], &[0x4f], 4),
    ("51", &[], &[0x51], 4),
    ("56", &[], &[0x56], 7),
    ("57", &[], &[0x57], 4),
    ("5c", &[], &[0x5c], 4),
    ("5e", &[], &[0x5e], 7),
    ("5f", &[], &[0x5f], 4),
    ("61", &[], &[0x61], 4),
    ("62", &[], &[0x62], 4),
    ("65", &[], &[0x65], 4),
    ("67", &[], &[0x67], 4),
    ("6f", &[], &[0x6f], 4),
    ("70", &[], &[0x70], 7),
    ("71", &[], &[0x71], 7),
    ("77", &[], &[0x77], 7),
    ("78", &[], &[0x78], 4),
    ("79", &[], &[0x79], 4),
    ("7a", &[], &[0x7a], 4),
    ("7b", &[], &[0x7b], 4),
    ("7c", &[], &[0x7c], 4),
    ("7d", &[], &[0x7d], 4),
    ("7e", &[], &[0x7e], 7),
    ("80", &[], &[0x80], 4),
    ("81", &[], &[0x81], 4),
    ("82", &[], &[0x82], 4),
    ("83", &[], &[0x83], 4),
    ("84", &[], &[0x84], 4),
    ("85", &[], &[0x85], 4),
    ("86", &[], &[0x86], 7),
    ("87", &[], &[0x87], 4),
    ("90", &[], &[0x90], 4),
    ("92", &[], &[0x92], 4),
    ("af", &[], &[0xaf], 4),
    ("b0", &[], &[0xb0], 4),
    ("b3", &[], &[0xb3], 4),
    ("b5", &[], &[0xb5], 4),
    ("b6", &[], &[0xb6], 7),
    ("b7", &[], &[0xb7], 4),
    ("b8", &[], &[0xb8], 4),
    ("b9", &[], &[0xb9], 4),
    ("c0 taken", &[0xf6, 0x01], &[0xc0], 11),
    ("c0 not taken", &[0xaf], &[0xc0], 5),
    ("c1", &[], &[0xc1], 10),
    ("c24002 taken", &[0xf6, 0x01], &[0xc2, 0x40, 0x02], 10),
    ("c24002 not taken", &[0xaf], &[0xc2, 0x40, 0x02], 10),
    ("c37000", &[], &[0xc3, 0x70, 0x00], 10),
    ("c45105 taken", &[0xf6, 0x01], &[0xc4, 0x51, 0x05], 17),
    ("c45105 not taken", &[0xaf], &[0xc4, 0x51, 0x05], 10),
    ("c5", &[], &[0xc5], 11),
    ("c608", &[], &[0xc6, 0x08], 7),
    ("c8 taken", &[0xaf], &[0xc8], 11),
    ("c8 not taken", &[0xf6, 0x01], &[0xc8], 5),
    ("c9", &[], &[0xc9], 10),
    ("caa502 taken", &[0xaf], &[0xca, 0xa5, 0x02], 10),
    ("caa502 not taken", &[0xf6, 0x01], &[0xca, 0xa5, 0x02], 10),
    ("cb00", &[], &[0xcb, 0x00], 8),
    ("cb03", &[], &[0xcb, 0x03], 8),
    ("cb10", &[], &[0xcb, 0x10], 8),
    ("cb12", &[], &[0xcb, 0x12], 8),
    ("cb14", &[], &[0xcb, 0x14], 8),
    ("cb19", &[], &[0xcb, 0x19], 8),
    ("cb20", &[], &[0xcb, 0x20], 8),
    ("cb21", &[], &[0xcb, 0x21], 8),
    ("cb22", &[], &[0xcb, 0x22], 8),
    ("cb23", &[], &[0xcb, 0x23], 8),
    ("cb24", &[], &[0xcb, 0x24], 8),
    ("cb25", &[], &[0xcb, 0x25], 8),
    ("cb27", &[], &[0xcb, 0x27], 8),
    ("cb38", &[], &[0xcb, 0x38], 8),
    ("cb47", &[], &[0xcb, 0x47], 8),
    ("cb4e", &[], &[0xcb, 0x4e], 12),
    ("cb4f", &[], &[0xcb, 0x4f], 8),
    ("cb77", &[], &[0xcb, 0x77], 8),
    ("cb78", &[], &[0xcb, 0x78], 8),
    ("cb7b", &[], &[0xcb, 0x7b], 8),
    ("cb7e", &[], &[0xcb, 0x7e], 12),
    ("cb7f", &[], &[0xcb, 0x7f], 8),
    ("cbc2", &[], &[0xcb, 0xc2], 8),
    ("cbc3", &[], &[0xcb, 0xc3], 8),
    ("cbc4", &[], &[0xcb, 0xc4], 8),
    ("cbc7", &[], &[0xcb, 0xc7], 8),
    ("cbe2", &[], &[0xcb, 0xe2], 8),
    ("cbea", &[], &[0xcb, 0xea], 8),
    ("cc9d00 taken", &[0xaf], &[0xcc, 0x9d, 0x00], 17),
    ("cc9d00 not taken", &[0xf6, 0x01], &[0xcc, 0x9d, 0x00], 10),
    ("cdca00", &[], &[0xcd, 0xca, 0x00], 17),
    ("d0 taken", &[0xb7], &[0xd0], 11),
    ("d0 not taken", &[0x37], &[0xd0], 5),
    ("d1", &[], &[0xd1], 10),
    ("d5", &[], &[0xd5], 11),
    ("d60c", &[], &[0xd6, 0x0c], 7),
    ("dd09", &[], &[0xdd, 0x09], 15),
    ("dd2100c1", &[], &[0xdd, 0x21, 0x00, 0xc1], 14),
    ("dd3407", &[], &[0xdd, 0x34, 0x07], 23),
    ("dd360c00", &[], &[0xdd, 0x36, 0x0c, 0x00], 19),
    ("dd4609", &[], &[0xdd, 0x46, 0x09], 19),
    ("dd4e0a", &[], &[0xdd, 0x4e, 0x0a], 19),
    ("dd5601", &[], &[0xdd, 0x56, 0x01], 19),
    ("dd5e0a", &[], &[0xdd, 0x5e, 0x0a], 19),
    ("dd6618", &[], &[0xdd, 0x66, 0x18], 19),
    ("dd6e19", &[], &[0xdd, 0x6e, 0x19], 19),
    ("dd7301", &[], &[0xdd, 0x73, 0x01], 19),
    ("dd7402", &[], &[0xdd, 0x74, 0x02], 19),
    ("dd7503", &[], &[0xdd, 0x75, 0x03], 19),
    ("dd770c", &[], &[0xdd, 0x77, 0x0c], 19),
    ("dd7e00", &[], &[0xdd, 0x7e, 0x00], 19),
    ("dd860d", &[], &[0xdd, 0x86, 0x0d], 19),
    ("ddb601", &[], &[0xdd, 0xb6, 0x01], 19),
    ("ddbe2d", &[], &[0xdd, 0xbe, 0x2d], 19),
    ("ddcb0b7e", &[], &[0xdd, 0xcb, 0x0b, 0x7e], 20),
    ("ddcb0b86", &[], &[0xdd, 0xcb, 0x0b, 0x86], 23),
    ("ddcb0bbe", &[], &[0xdd, 0xcb, 0x0b, 0xbe], 23),
    ("ddcb0bc6", &[], &[0xdd, 0xcb, 0x0b, 0xc6], 23),
    ("ddcb0bfe", &[], &[0xdd, 0xcb, 0x0b, 0xfe], 23),
    ("dde1", &[], &[0xdd, 0xe1], 14),
    ("dde5", &[], &[0xdd, 0xe5], 15),
    ("df", &[], &[0xdf], 11),
    ("e1", &[], &[0xe1], 10),
    ("e5", &[], &[0xe5], 11),
    ("e60f", &[], &[0xe6, 0x0f], 7),
    ("e7", &[], &[0xe7], 11),
    ("e9", &[], &[0xe9], 4),
    ("eb", &[], &[0xeb], 4),
    ("ed42", &[], &[0xed, 0x42], 15),
    ("ed45", &[], &[0xed, 0x45], 14),
    ("ed4d", &[], &[0xed, 0x4d], 14),
    ("ed52", &[], &[0xed, 0x52], 15),
    ("ed56", &[], &[0xed, 0x56], 8),
    ("edb0 repeating", &[0x21, 0x00, 0x80, 0x11, 0x00, 0x90, 0x01, 0x02, 0x00], &[0xed, 0xb0], 21),
    ("edb0 last", &[0x21, 0x00, 0x80, 0x11, 0x00, 0x90, 0x01, 0x01, 0x00], &[0xed, 0xb0], 16),
    ("eeff", &[], &[0xee, 0xff], 7),
    ("ef", &[], &[0xef], 11),
    ("f1", &[], &[0xf1], 10),
    ("f2f605 taken", &[0xaf], &[0xf2, 0xf6, 0x05], 10),
    ("f2f605 not taken", &[0x3e, 0x80, 0xb7], &[0xf2, 0xf6, 0x05], 10),
    ("f3", &[], &[0xf3], 4),
    ("f5", &[], &[0xf5], 11),
    ("f680", &[], &[0xf6, 0x80], 7),
    ("f7", &[], &[0xf7], 11),
    ("fa3e05 taken", &[0x3e, 0x80, 0xb7], &[0xfa, 0x3e, 0x05], 10),
    ("fa3e05 not taken", &[0xaf], &[0xfa, 0x3e, 0x05], 10),
    ("fb", &[], &[0xfb], 4),
    ("fd2100c5", &[], &[0xfd, 0x21, 0x00, 0xc5], 14),
    ("fd340f", &[], &[0xfd, 0x34, 0x0f], 23),
    ("fd6603", &[], &[0xfd, 0x66, 0x03], 19),
    ("fd6e04", &[], &[0xfd, 0x6e, 0x04], 19),
    ("fd7003", &[], &[0xfd, 0x70, 0x03], 19),
    ("fd7201", &[], &[0xfd, 0x72, 0x01], 19),
    ("fd7302", &[], &[0xfd, 0x73, 0x02], 19),
    ("fd7403", &[], &[0xfd, 0x74, 0x03], 19),
    ("fd7504", &[], &[0xfd, 0x75, 0x04], 19),
    ("fd7700", &[], &[0xfd, 0x77, 0x00], 19),
    ("fd7e00", &[], &[0xfd, 0x7e, 0x00], 19),
    ("fd8606", &[], &[0xfd, 0x86, 0x06], 19),
    ("fdae00", &[], &[0xfd, 0xae, 0x00], 19),
    ("fdb600", &[], &[0xfd, 0xb6, 0x00], 19),
    ("fdbe0f", &[], &[0xfd, 0xbe, 0x0f], 19),
    ("fdcb000e", &[], &[0xfd, 0xcb, 0x00, 0x0e], 23),
    ("fdcb0046", &[], &[0xfd, 0xcb, 0x00, 0x46], 20),
    ("fde1", &[], &[0xfd, 0xe1], 14),
    ("fde5", &[], &[0xfd, 0xe5], 15),
    ("feff", &[], &[0xfe, 0xff], 7),
];

#[test]
fn every_instruction_form_of_the_music_program_takes_its_documented_t_states() {
    let wrong: Vec<String> = MUSIC_CASES
        .iter()
        .filter_map(|(name, setup, insn, want)| {
            let got = time(setup, insn);
            (got != *want).then(|| format!("{name}: {got}, documented {want}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert_eq!(MUSIC_CASES.len(), 212);
}

/// An instruction's form: its opcode bytes without operands.
fn form(b: &[u8]) -> Vec<u8> {
    match b[0] {
        0xdd | 0xfd if b[1] == 0xcb => vec![b[0], 0xcb, b[3]],
        0xdd | 0xfd | 0xcb | 0xed => b[..2].to_vec(),
        _ => vec![b[0]],
    }
}

/// The cases cover every instruction of the music program's code map.
#[test]
fn the_music_cases_cover_every_form_in_the_program() {
    let roms = std::path::Path::new("../../tools/reference/local/roms/sf");
    if !roms.exists() {
        eprintln!("skipping: no ROM set");
        return;
    }
    let rom = sf_romset::load(roms).unwrap().audiocpu;
    let have: std::collections::BTreeSet<Vec<u8>> = MUSIC_CASES.iter().map(|c| form(c.2)).collect();
    let map = include_str!("../../../tools/reference/coverage/code-audiocpu.txt");
    let mut missing = Vec::new();
    for line in map
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
    {
        let mut it = line.split_whitespace();
        let a = usize::from_str_radix(it.next().unwrap(), 16).unwrap();
        let n: usize = it.next().unwrap().parse().unwrap();
        if !have.contains(&form(&rom[a..a + n])) {
            missing.push(format!("{a:#06x}"));
        }
    }
    assert!(
        missing.is_empty(),
        "no timing case for the forms at {missing:?}"
    );
}
