//! Reference checks for the translated sound programs: from a reference
//! audio-probe run already read into memory (tap log, hooked device
//! streams), build the sound-latch timeline (reference before a native start
//! frame, a native run's latch after), and run and compare the native
//! sound. Reading the run's files is the caller's (the `sf-audio-check`
//! crate): this library does no file I/O. Test code only, behind the
//! `projection` feature: the live player ([`crate::live`]) is the game's.

use crate::music::RunsOff;
use crate::samples::PortWrite;
use crate::timed_chip::{mame_current_sample, TimedChip};
use crate::{LatchTimeline, SamplesSound, FRAME_HZ, TICK_HZ};

/// A reference audio-probe tap log.
pub struct RefLog {
    /// Sound-latch writes (machine seconds, value).
    pub latch: Vec<(f64, u8)>,
    /// Samples-CPU port writes, attributed to interrupt ticks.
    pub writes: Vec<PortWrite>,
    /// YM2151 writes (machine seconds, address 0/1, data).
    pub opm: Vec<(f64, u8, u8)>,
}

/// A native run's latch writes, to place on a reference timeline.
#[derive(Debug, Clone, Copy)]
pub struct NativeLatch<'a> {
    /// (frame, value, handler cycles) rows.
    pub frames: &'a [(u32, u8, u32)],
    /// The first native frame; the reference's writes before it stay.
    pub from: u32,
    /// The interrupt latency assumed, cycles ([`crate::IRQ_LATENCY_CYCLES`]).
    pub latency: u32,
}

/// The latch timeline: the reference's writes, or with `native` the
/// reference's before its start frame and the native frames' writes (at
/// [`crate::latch_write_time`]) from it on.
pub fn latch_timeline(log: &RefLog, native: Option<NativeLatch>) -> LatchTimeline {
    let Some(NativeLatch {
        frames,
        from,
        latency,
    }) = native
    else {
        return LatchTimeline::new(log.latch.clone());
    };
    let cut = from as f64 / FRAME_HZ as f64;
    let mut tl = LatchTimeline::new(log.latch.iter().copied().filter(|e| e.0 < cut).collect());
    for &(frame, value, cycles) in frames {
        if frame >= from {
            tl.push_frame(frame, value, cycles, latency);
        }
    }
    LatchTimeline::new(tl.into_events())
}

/// The interrupt tick at which frame `frame` starts.
pub fn frame_tick(frame: u32) -> u64 {
    frame as u64 * TICK_HZ as u64 / FRAME_HZ as u64
}

/// Run the samples CPU from power-on through `last` ticks and compare its
/// port writes in `first..last` with the reference's. Ok(count) on a match.
pub fn compare_writes(
    audio2: Vec<u8>,
    mut tl: LatchTimeline,
    reference: &[PortWrite],
    first: u64,
    last: u64,
) -> Result<usize, String> {
    let mut snd = SamplesSound::new(audio2);
    let mut native = power_on_writes();
    while snd.ticks() < last {
        snd.tick(&mut tl, &mut |w| native.push(w));
    }
    let in_range = |w: &PortWrite| w.tick >= first && w.tick < last;
    let native: Vec<PortWrite> = native.into_iter().filter(in_range).collect();
    let reference: Vec<PortWrite> = reference.iter().copied().filter(in_range).collect();
    let n = native.len().min(reference.len());
    if let Some(i) = (0..n).find(|&i| native[i] != reference[i]) {
        let mut msg = format!("write #{i} (tick {}) differs:", reference[i].tick);
        for j in i.saturating_sub(2)..(i + 3).min(n) {
            msg += &format!("\n  reference {:?}   native {:?}", reference[j], native[j]);
        }
        return Err(msg);
    }
    if native.len() != reference.len() {
        return Err(format!(
            "{} reference writes, {} native",
            reference.len(),
            native.len()
        ));
    }
    Ok(n)
}

/// The two power-on writes (0x0000..0x0028: both chips reset), which
/// `SamplesSound::new` makes before any tick, with their times.
fn power_on_writes() -> Vec<PortWrite> {
    let mut v = Vec::new();
    crate::samples::SamplesCpu::power_on(&mut |w| v.push(w));
    v
}

/// Run the samples CPU from power-on and compare its state, through the RAM
/// projection, with the reference's at the start of each recorded
/// interrupt: `reference` holds the interrupt (tick), its machine time and
/// the projection, in order. Ok(count) on a match; else the first
/// difference, register by register.
pub fn compare_projection(
    audio2: Vec<u8>,
    mut tl: LatchTimeline,
    reference: &[(u64, f64, crate::samples::projection::Projection)],
) -> Result<usize, String> {
    let mut snd = SamplesSound::new(audio2);
    for (n, &(tick, t, want)) in reference.iter().enumerate() {
        if tick == 0 {
            return Err(format!("row {n} at {t:.9} s is before the first interrupt"));
        }
        if snd.ticks() > tick - 1 {
            return Err(format!("row {n} (tick {tick}) is out of order"));
        }
        // Interrupt `tick` has not been taken yet.
        while snd.ticks() < tick - 1 {
            snd.tick(&mut tl, &mut |_| {});
        }
        let have = snd.project();
        if have != want {
            return Err(format!(
                "the state at the start of interrupt {tick} ({t:.9} s, row {n}) differs: {}\n  reference {want:?}\n  native    {have:?}",
                projection_difference(&want, &have)
            ));
        }
    }
    Ok(reference.len())
}

/// The registers that differ between two projections, by name.
fn projection_difference(
    a: &crate::samples::projection::Projection,
    b: &crate::samples::projection::Projection,
) -> String {
    use crate::samples::projection::Set;
    let regs = |s: &Set| [s.a, s.b, s.c, s.d, s.e, s.h, s.l];
    let mut out = Vec::new();
    for (prime, x, y) in [
        ("", &a.machine.main, &b.machine.main),
        ("'", &a.machine.alt, &b.machine.alt),
    ] {
        for ((name, p), q) in ["A", "B", "C", "D", "E", "H", "L"]
            .iter()
            .zip(regs(x))
            .zip(regs(y))
        {
            if p != q {
                out.push(format!("{name}{prime} {p:#04x} / {q:#04x}"));
            }
        }
    }
    let words = [
        ("IX", a.machine.ix, b.machine.ix),
        ("IY", a.machine.iy, b.machine.iy),
        ("I", a.machine.i as u16, b.machine.i as u16),
        ("bank", a.bank as u16, b.bank as u16),
    ];
    for (name, p, q) in words {
        if p != q {
            out.push(format!("{name} {p:#x} / {q:#x}"));
        }
    }
    format!("{} (reference / native)", out.join(", "))
}

/// Run the samples CPU as [`compare_writes`] does and compare each write's
/// modelled time with the reference's logged time: Ok((count, the largest
/// difference in T-states)), or the first write pair whose data differ.
pub fn compare_write_times(
    audio2: Vec<u8>,
    mut tl: LatchTimeline,
    reference: &[PortWrite],
    first: u64,
    last: u64,
) -> Result<(usize, f64), String> {
    let mut snd = SamplesSound::new(audio2);
    let mut native = power_on_writes();
    while snd.ticks() < last {
        snd.tick(&mut tl, &mut |w| native.push(w));
    }
    let in_range = |w: &PortWrite| w.tick >= first && w.tick < last;
    let native: Vec<PortWrite> = native.into_iter().filter(in_range).collect();
    let reference: Vec<PortWrite> = reference.iter().copied().filter(in_range).collect();
    if native.len() != reference.len() {
        return Err(format!(
            "{} reference writes, {} native",
            reference.len(),
            native.len()
        ));
    }
    let mut worst = 0.0f64;
    for (i, (n, r)) in native.iter().zip(&reference).enumerate() {
        if n != r {
            return Err(format!("write #{i} differs: reference {r:?} native {n:?}"));
        }
        let d = (n.t - r.t) * crate::samples::CLOCK_HZ;
        if d.abs() > worst.abs() {
            worst = d;
        }
    }
    Ok((native.len(), worst))
}

/// Compare the two MSM5205 DAC outputs with the reference's hooked streams
/// at every channel tick of the hooked window. Ok((ticks, non-silent)).
pub fn compare_dac(
    audio2: Vec<u8>,
    mut tl: LatchTimeline,
    hook: &Hook,
) -> Result<(u64, u64), String> {
    let mut snd = SamplesSound::new(audio2);
    let first_tick = (hook.start * TICK_HZ as f64).ceil() as u64 + 1;
    // The last tick whose sample time (two ticks on, plus 5 us) is still
    // inside the hooked data.
    let last_tick = (hook.end * TICK_HZ as f64).floor() as u64 - 3;
    let (mut compared, mut active) = (0u64, 0u64);
    while snd.ticks() < last_tick {
        snd.tick(&mut tl, &mut |_| {});
        let k = snd.ticks();
        if k < first_tick {
            continue;
        }
        // Chip c changes only on its channel's ticks (chip 0 odd, chip 1
        // even); a tick's writes (decoded 15.6 us after each) finish before
        // that channel's next tick, even on the long sample-start path.
        // Sample the reference 5 us after the channel's next tick, before
        // its next write lands.
        let chip = if k % 2 == 1 { 0 } else { 1 };
        let t = (k + 2) as f64 / TICK_HZ as f64 + 5.0e-6;
        let r = stream_at(&hook.msm[chip], hook.start, 384_000.0, t);
        let n = snd.chip_output(chip);
        if (r - n).abs() > 1e-7 {
            return Err(format!(
                "tick {k} (t = {t:.6} s), chip {chip}: reference {r} native {n}"
            ));
        }
        if n != 0.0 {
            active += 1;
        }
        compared += 1;
    }
    Ok((compared, active))
}

/// The reference's hooked MSM5205 streams: contiguous 384 kHz buffers from
/// `start` to `end` (seconds).
pub struct Hook {
    pub start: f64,
    pub end: f64,
    pub msm: [Vec<f32>; 2],
}

pub fn stream_at(stream: &[f32], start: f64, rate: f64, t: f64) -> f32 {
    let i = ((t - start) * rate).floor();
    if i < 0.0 {
        return 0.0;
    }
    stream.get(i as usize).copied().unwrap_or(0.0)
}

/// Replay the reference's YM2151 writes (machine seconds) into the chip
/// model from power-on, with MAME's stream updates before each write, and
/// return the left output (scaled like MAME's streams, 1/32768) for samples
/// `0..count`. `delta` shifts the write/sample comparison in sample units.
pub fn replay_opm(writes: &[(f64, u8, u8)], count: usize, delta: f64) -> Vec<f32> {
    let mut opm = crate::ym2151::Ym2151::new();
    let rate = crate::ym2151::RATE as f64;
    let targets: Vec<u64> = writes
        .iter()
        .map(|w| {
            let clock = ((w.0 + delta / rate) * crate::ym2151::CLOCK as f64).round() as u64;
            mame_current_sample(clock) + 1
        })
        .collect();
    let mut next = 0;
    let mut out = Vec::with_capacity(count);
    for n in 0..count {
        while next < writes.len() && targets[next] <= n as u64 {
            opm.at_clock((writes[next].0 * crate::ym2151::CLOCK as f64) as u64);
            opm.write(writes[next].1, writes[next].2);
            next += 1;
        }
        out.push(opm.sample()[0] as f32 / 32768.0);
    }
    out
}

/// One YM2151 register write of a run: output sample index, register, data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpmWrite {
    pub sample: u64,
    pub reg: u8,
    pub data: u8,
    /// The write's chip clock (exact for the reference's, the model's for
    /// the native writes).
    pub clock: u64,
}

/// The reference's YM2151 writes as (sample index, register, data), the
/// sample being the first not yet generated when the device write occurs.
pub fn reference_opm_writes(log: &RefLog) -> Vec<OpmWrite> {
    let mut reg = 0u8;
    let mut out = Vec::new();
    for &(t, addr, data) in &log.opm {
        if addr == 0 {
            reg = data;
        } else {
            let clock = (t * crate::ym2151::CLOCK as f64).round() as u64;
            out.push(OpmWrite {
                sample: mame_current_sample(clock) + 1,
                reg,
                data,
                clock,
            });
        }
    }
    out
}

/// A music run from power-on: the chip from its reset state
/// and the CPU from its reset vector at clock 0 — the boot code, then the
/// idle loop — with `latch`'s writes (the reference's, or the native
/// engine's) as NMIs and reads from the start. No RAM fixture, no fitted
/// idle phase: the loop's phase follows from the boot code's T-states.
/// Returns the writes, the left output for samples `0..count`, the
/// places the original runs off its program and the final RAM.
pub fn run_music_from_power_on(rom: Vec<u8>, latch: LatchTimeline, count: u64) -> MusicRun {
    run_music_from_power_on_with_fault(rom, latch, count, crate::music::MusicFault::default())
}

/// [`run_music_from_power_on`] with an optional [crate::music::MusicFault]
/// injected for negative control verification.
pub fn run_music_from_power_on_with_fault(
    rom: Vec<u8>,
    latch: LatchTimeline,
    count: u64,
    fault: crate::music::MusicFault,
) -> MusicRun {
    run_power_on(
        rom,
        TimedChip::new(latch, count).keeping_log(),
        count,
        fault,
    )
}

fn run_power_on(
    rom: Vec<u8>,
    mut chip: TimedChip,
    count: u64,
    fault: crate::music::MusicFault,
) -> MusicRun {
    let rate = crate::ym2151::RATE as f64;
    let clock = crate::ym2151::CLOCK as f64;
    let mut cpu = crate::music::MusicCpu::new(rom, vec![0; 0x800]);
    cpu.fault = fault;
    cpu.power_on(&mut chip);
    let end = (count as f64 / rate * clock) as u64;
    cpu.idle(&mut chip, end, end);
    finish(chip, cpu, count)
}

/// One frame end's music-CPU state: (frame, the CPU idle there, the state
/// through the RAM projection).
pub type FrameRam = (u32, bool, crate::music::projection::Projection);

/// The music CPU's RAM at frame ends (the milestone audit): run
/// from power-on on `latch` as [`run_music_from_power_on`] does, its idle
/// loop stopped at the end of each frame of `frames` ((F + 1) / 60 s, the
/// instant of the reference's dump of frame F) and resumed (the loop stops
/// only at its top, so stopping changes nothing). Returns, per frame,
/// whether the CPU was idle there — the loop stopped at most 16 T-states
/// past the instant, so at the instant the CPU was in the idle loop or in
/// a handler's last 16 T-states (the timer handler's `ei; reti`, 18; the
/// NMI's `pop af; retn`, 24), which store nothing, so the RAM is the
/// instant's — and the state through the RAM projection, with the
/// places the original runs off its program.
pub fn music_ram_at_frame_ends(
    rom: Vec<u8>,
    latch: LatchTimeline,
    frames: &[u32],
) -> (Vec<FrameRam>, Vec<RunsOff>) {
    music_ram_at_frame_ends_with_fault(rom, latch, frames, crate::music::MusicFault::default())
}

/// [music_ram_at_frame_ends] with an optional [crate::music::MusicFault]
/// injected for negative control verification.
pub fn music_ram_at_frame_ends_with_fault(
    rom: Vec<u8>,
    latch: LatchTimeline,
    frames: &[u32],
    fault: crate::music::MusicFault,
) -> (Vec<FrameRam>, Vec<RunsOff>) {
    let clock = crate::ym2151::CLOCK as f64;
    let mut chip = TimedChip::new(latch, u64::MAX);
    let mut cpu = crate::music::MusicCpu::new(rom, vec![0; 0x800]);
    cpu.fault = fault;
    cpu.power_on(&mut chip);
    let mut out = Vec::with_capacity(frames.len());
    for &f in frames {
        let end = ((f + 1) as f64 / FRAME_HZ as f64 * clock).ceil() as u64;
        cpu.idle(&mut chip, end, u64::MAX);
        out.push((f, cpu.t - end <= 16, cpu.project()));
        chip.out.clear();
    }
    (out, cpu.ran_off.iter().copied().collect())
}

/// Generate the run's remaining samples and collect the result.
fn finish(mut chip: TimedChip, cpu: crate::music::MusicCpu, count: u64) -> MusicRun {
    let end = (count as f64 / crate::ym2151::RATE as f64 * crate::ym2151::CLOCK as f64) as u64;
    chip.sync(end);
    while (chip.out.len() as u64) < count {
        chip.push_sample();
    }
    let log = chip.log.unwrap_or_default();
    let ran_off = cpu.ran_off.iter().copied().collect();
    let observations = cpu.observations;
    MusicRun {
        writes: log.writes,
        left: chip.out,
        mix: log.mix,
        ran_off,
        observations,
    }
}

/// The result of [`run_music_from_power_on`].
pub struct MusicRun {
    /// The native YM2151 writes.
    pub writes: Vec<OpmWrite>,
    /// Left output per sample (1/32768 scale), the reference hook's channel.
    pub left: Vec<f32>,
    /// (left + right) / 2 per sample.
    pub mix: Vec<f32>,
    /// Where the original would have run off its program.
    pub ran_off: Vec<RunsOff>,
    /// Reached branches that reference RAM alone cannot distinguish.
    pub observations: crate::music::MusicObservations,
}

/// How many of the native writes land on the reference's exact chip clock
/// (paired in order up to the shorter list).
pub fn exact_clock_matches(native: &[OpmWrite], reference: &[OpmWrite]) -> usize {
    native
        .iter()
        .zip(reference)
        .filter(|(n, r)| n.clock == r.clock && n.reg == r.reg && n.data == r.data)
        .count()
}
