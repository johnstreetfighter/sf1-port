//! sf-audio-check: the file side of the sound checks. Reads a reference
//! audio-probe run (written by tools/reference/run_audio_probe.py) into the
//! in-memory forms `sf_audio::check` compares against, and re-exports those
//! comparisons, so a sound test imports from one place. Test support only:
//! the sound library itself does no file I/O.

use std::path::Path;

pub use sf_audio::check::*;
use sf_audio::music::projection::Projection as MusicState;
use sf_audio::samples::projection::{Machine, Projection, Set};
use sf_audio::samples::PortWrite;
use sf_audio::TICK_HZ;

/// Read an `audio_taps.tsv` written by tools/reference/run_audio_probe.py.
/// The music program's state at a reference checkpoint: the state region
/// of `ram_{frame:06}_music.bin` in `dir`.
pub fn read_music_state(dir: &Path, frame: u32) -> std::io::Result<MusicState> {
    let ram = std::fs::read(dir.join(format!("ram_{frame:06}_music.bin")))?;
    Ok(MusicState::from_ram(&ram))
}

/// The bytes where the translation's music state differs from the
/// reference's, one line each.
pub fn music_state_differences(native: &MusicState, reference: &MusicState) -> Vec<String> {
    native
        .differences(reference)
        .into_iter()
        .map(|(a, n, r)| format!("{a:04x}: native {n:02x} reference {r:02x}"))
        .collect()
}

pub fn read_taps(path: &Path) -> std::io::Result<RefLog> {
    let text = std::fs::read_to_string(path)?;
    let mut latch = Vec::new();
    let mut writes = Vec::new();
    let mut opm = Vec::new();
    for line in text.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 5 {
            continue;
        }
        let t: f64 = f[0].parse().unwrap_or(0.0);
        let addr = u32::from_str_radix(f[3], 16).unwrap_or(0);
        let data = u32::from_str_radix(f[4], 16).unwrap_or(0);
        match f[2] {
            "latch" => latch.push((t, (data & 0xff) as u8)),
            "s2io" => {
                // A chip write belongs to its channel's tick parity (port 0
                // odd, port 1 even): the long sample-start path can finish its
                // reset write just past the next tick.
                let mut tick = (t * TICK_HZ as f64).floor() as u64;
                if addr < 2 && tick > 0 && (tick % 2 == 1) != (addr == 0) {
                    tick -= 1;
                }
                writes.push(PortWrite {
                    tick,
                    port: addr as u8,
                    data: data as u8,
                    t,
                });
            }
            "opm" => opm.push((t, addr as u8 & 1, data as u8)),
            _ => {}
        }
    }
    // A bank select (port 2) precedes the chip write of the same service
    // (0x012b / 0x017b, and the start path's reset): when that chip write
    // was moved back to its channel's tick, the bank select belongs there
    // too.
    for i in 0..writes.len().saturating_sub(1) {
        if writes[i].port == 2 && writes[i + 1].port < 2 && writes[i + 1].tick < writes[i].tick {
            writes[i].tick = writes[i + 1].tick;
        }
    }
    Ok(RefLog { latch, writes, opm })
}

/// Read the reference's hooked MSM5205 streams (`hook_msm1.f32`,
/// `hook_msm2.f32`) and their window from `hook_index.tsv`.
pub fn read_hook(dir: &Path) -> std::io::Result<Hook> {
    let index = std::fs::read_to_string(dir.join("hook_index.tsv"))?;
    let (mut start, mut end) = (f64::MAX, 0.0f64);
    for line in index.lines().skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        if c.get(2) != Some(&":msm1") {
            continue;
        }
        let t: f64 = c[1].parse().unwrap_or(0.0);
        let n: f64 = c[4].parse().unwrap_or(0.0);
        start = start.min(t - n / 384_000.0);
        end = end.max(t);
    }
    let read = |name: &str| -> std::io::Result<Vec<f32>> {
        let b = std::fs::read(dir.join(name))?;
        Ok(b.as_chunks::<4>()
            .0
            .iter()
            .map(|c| f32::from_le_bytes(*c))
            .collect())
    };
    Ok(Hook {
        start,
        end,
        msm: [read("hook_msm1.f32")?, read("hook_msm2.f32")?],
    })
}

/// A hooked device stream of the reference (first output channel).
pub struct DeviceStream {
    pub start: f64,
    pub rate: f64,
    pub samples: Vec<f32>,
    /// The index of `samples[0]` in the device's output: MAME's stream
    /// update at time T delivers the samples with index <= floor(T x rate),
    /// so the hook's first update (time T1, n1 samples) begins at
    /// floor(T1 x rate) + 1 - n1. A replay of a capture's register writes
    /// ([`replay_opm`]) matches its hooked stream exactly at this offset
    /// (the fraction of T1 x rate decides whether it is one above or equal
    /// to round(start x rate)).
    pub first: u64,
}

impl DeviceStream {
    /// The index of the stream's first sample in the device's output.
    pub fn first_sample(&self) -> u64 {
        self.first
    }
}

/// Read the reference's hooked stream of `device` (`ymsnd`, `msm1`, ...).
pub fn read_device_stream(dir: &Path, device: &str, rate: f64) -> std::io::Result<DeviceStream> {
    let index = std::fs::read_to_string(dir.join("hook_index.tsv"))?;
    let tag = format!(":{device}");
    let mut start = f64::MAX;
    let mut first = i64::MAX;
    for line in index.lines().skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        if c.get(2) != Some(&tag.as_str()) {
            continue;
        }
        let t: f64 = c[1].parse().unwrap_or(0.0);
        let n: f64 = c[4].parse().unwrap_or(0.0);
        start = start.min(t - n / rate);
        first = first.min((t * rate).floor() as i64 + 1 - n as i64);
    }
    let b = std::fs::read(dir.join(format!("hook_{device}.f32")))?;
    let samples = b
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| f32::from_le_bytes(*c))
        .collect();
    Ok(DeviceStream {
        start,
        rate,
        samples,
        first: first.max(0) as u64,
    })
}

/// Read a `samples_state.tsv` written by `run_audio_probe.py --samples-state`
/// (the samples CPU's registers at the start of an interrupt) into the RAM
/// projection's layout: each row's interrupt (tick k is requested at
/// k / 8000 s), its machine time and the projection. The bank register is
/// not a CPU register: it is the last port 2 write before the row in
/// `writes` (0 before any).
pub fn read_samples_state(
    path: &Path,
    writes: &[PortWrite],
) -> std::io::Result<Vec<(u64, f64, Projection)>> {
    let text = std::fs::read_to_string(path)?;
    let mut rows = Vec::new();
    let mut banks = writes.iter().filter(|w| w.port == 2).peekable();
    let mut bank = 0u8;
    for line in text.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 14 {
            continue;
        }
        let bad = |e: String| std::io::Error::new(std::io::ErrorKind::InvalidData, e);
        let t: f64 = f[0].parse().map_err(|e| bad(format!("{line}: {e}")))?;
        let r = |i: usize| u16::from_str_radix(f[i], 16).map_err(|e| bad(format!("{line}: {e}")));
        let set = |af: u16, bc: u16, de: u16, hl: u16| {
            let ([b, c], [d, e], [h, l]) = (bc.to_be_bytes(), de.to_be_bytes(), hl.to_be_bytes());
            Set {
                a: (af >> 8) as u8,
                b,
                c,
                d,
                e,
                h,
                l,
            }
        };
        while let Some(w) = banks.next_if(|w| w.t < t) {
            bank = w.data;
        }
        let machine = Machine {
            main: set(r(1)?, r(2)?, r(3)?, r(4)?),
            alt: set(r(5)?, r(6)?, r(7)?, r(8)?),
            ix: r(9)?,
            iy: r(10)?,
            i: r(12)? as u8,
        };
        rows.push((
            (t * TICK_HZ as f64).floor() as u64,
            t,
            Projection { machine, bank },
        ));
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh scratch folder under the system temp folder.
    fn scratch(name: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("sf-audio-check-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn taps_are_split_by_kind_and_chip_writes_keep_their_channel_tick() {
        let dir = scratch("taps");
        let path = dir.join("audio_taps.tsv");
        // Tick 3 (odd) at 3.5 / 8000 s; a port-1 write there belongs to tick
        // 2, and the bank select just before it follows it back.
        let t = 3.5 / 8000.0;
        let text = format!(
            "t\tframe\tkind\taddr\tdata\n\
             0.1\t6\tlatch\t0\t12\n\
             {t}\t0\ts2io\t2\t1\n\
             {t}\t0\ts2io\t1\t8\n\
             0.2\t12\topm\t1\t7f\n"
        );
        std::fs::write(&path, text).unwrap();
        let log = read_taps(&path).unwrap();
        assert_eq!(log.latch, vec![(0.1, 0x12)]);
        assert_eq!(log.opm, vec![(0.2, 1, 0x7f)]);
        let ticks: Vec<(u8, u64)> = log.writes.iter().map(|w| (w.port, w.tick)).collect();
        assert_eq!(ticks, vec![(2, 2), (1, 2)]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_device_stream_starts_at_the_first_updates_sample_index() {
        let dir = scratch("stream");
        // First update at T1 = 1.0 s with 4 samples at 10 Hz: indices 7..=10.
        std::fs::write(
            dir.join("hook_index.tsv"),
            "n\tt\tdevice\tch\tsamples\n0\t1.0\t:ymsnd\t0\t4\n1\t1.5\t:ymsnd\t0\t5\n",
        )
        .unwrap();
        let bytes: Vec<u8> = [0.5f32, -0.25]
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect();
        std::fs::write(dir.join("hook_ymsnd.f32"), bytes).unwrap();
        let stream = read_device_stream(&dir, "ymsnd", 10.0).unwrap();
        assert_eq!(stream.first_sample(), 7);
        assert_eq!(stream.samples, vec![0.5, -0.25]);
        assert!((stream.start - 0.6).abs() < 1e-12);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
