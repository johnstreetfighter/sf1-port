//! What the emulator tests share: a bus whose memory is seeded noise
//! under what a test sets, and the form table.

#![allow(dead_code)]

pub mod forms;
pub mod reference;

use m68k::AddressBus;
use std::collections::{BTreeMap, HashMap};

/// splitmix64: the tests' random numbers.
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        mix(self.0)
    }
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

pub fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// 24-bit memory: what the instruction wrote, else what a test set, else
/// noise from the seed (a quarter of it the edge values 0x00, 0x7f, 0x80
/// and 0xff).
#[derive(Clone, Default)]
pub struct Bus {
    pub seed: u64,
    pub set: HashMap<u32, u8>,
    pub written: BTreeMap<u32, u8>,
}

impl Bus {
    pub fn new(seed: u64) -> Self {
        Bus {
            seed,
            ..Bus::default()
        }
    }
    pub fn set_word(&mut self, at: u32, value: u16) {
        let [h, l] = value.to_be_bytes();
        self.set.insert(at & 0xff_ffff, h);
        self.set.insert((at + 1) & 0xff_ffff, l);
    }
    pub fn set_long(&mut self, at: u32, value: u32) {
        self.set_word(at, (value >> 16) as u16);
        self.set_word(at + 2, value as u16);
    }
}

impl AddressBus for Bus {
    fn read_byte(&mut self, a: u32) -> u8 {
        let a = a & 0xff_ffff;
        if let Some(v) = self.written.get(&a).or_else(|| self.set.get(&a)) {
            return *v;
        }
        let h = mix(self.seed ^ (a as u64).wrapping_mul(0x1000_0001));
        if h.is_multiple_of(4) {
            [0x00, 0x7f, 0x80, 0xff][(h >> 8) as usize % 4]
        } else {
            (h >> 16) as u8
        }
    }
    fn write_byte(&mut self, a: u32, v: u8) {
        self.written.insert(a & 0xff_ffff, v);
    }
    fn read_word(&mut self, a: u32) -> u16 {
        u16::from_be_bytes([self.read_byte(a), self.read_byte(a.wrapping_add(1))])
    }
    fn write_word(&mut self, a: u32, v: u16) {
        let [h, l] = v.to_be_bytes();
        self.write_byte(a, h);
        self.write_byte(a.wrapping_add(1), l);
    }
    fn read_long(&mut self, a: u32) -> u32 {
        ((self.read_word(a) as u32) << 16) | self.read_word(a.wrapping_add(2)) as u32
    }
    fn write_long(&mut self, a: u32, v: u32) {
        self.write_word(a, (v >> 16) as u16);
        self.write_word(a.wrapping_add(2), v as u16);
    }
}
