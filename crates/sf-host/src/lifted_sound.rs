//! The lifted engine's sound, live, for the `--lifted` run (DF6, #448):
//! both sound programs from power-on, fed each frame's sound-latch writes
//! as the game steps, mixed as the pinned MAME mixes them and played
//! through the default output device. No ymfm is in this path: the YM2151
//! is the lifted sound library's own.
//!
//! Copied from sf1-decomp's runner (`decomp/crates/sf-runner/src/sound.rs`,
//! v1.2.0), which adapted it from this crate's `audio` module, without the
//! sounds the 1987 board does not have.
//!
//! - The music CPU and its YM2151 run on their own thread
//!   ([`lifted_audio::live::LiveMusic`]). When the CPU reaches a time the
//!   writes pushed so far do not cover, its feed waits for the next frame,
//!   so its output is the batch run's, by construction.
//! - The samples CPU ([`lifted_audio::SamplesSound`]) runs in the output
//!   callback, only to a millisecond before the first unknown write (its
//!   handler is far shorter than the music CPU's). Each MSM5205's output is
//!   a step function that changes [`MSM_DECODE_DELAY`] after a write.
//! - sf.cpp routes the YM2151's two outputs to the speaker's two channels
//!   at [`YM_ROUTE_GAIN`] and each MSM5205 to both at [`MSM_ROUTE_GAIN`];
//!   the mix saturates at full scale.
//!
//! The output never runs ahead of the game: when the game has not pushed
//! the frame the output needs, it holds. To keep the delay short without
//! clicks, the output's clock runs up to 0.5% fast or slow to stay
//! [`TARGET_LAG`] behind the newest frame (the display and the sound
//! device keep slightly different time); after a long stall it jumps.

use std::collections::VecDeque;
use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::thread::JoinHandle;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use lifted_audio::live::{LatchFeed, LatchFrame, LiveMusic};
use lifted_audio::music::RunsOff;
use lifted_audio::ym2151;
use lifted_audio::samples::PortWrite;
use lifted_audio::{
    LatchTimeline, SamplesSound, FRAME_HZ, MSM_DECODE_DELAY, MSM_ROUTE_GAIN, TICK_HZ,
    YM_ROUTE_GAIN,
};

/// The samples CPU runs to this long before the first unknown write: an
/// interrupt's latch read lies well within its 125 µs tick.
const SAMPLES_MARGIN: f64 = 0.001;
/// How far past the output the music thread may run (seconds).
const LOOKAHEAD: f64 = 0.25;
/// The music thread hands its output over at least this often (chip
/// clocks; 0.1 s).
const HAND_OVER: u64 = ym2151::CLOCK as u64 / 10;
/// How far behind the newest pushed frame the output aims to play.
pub const TARGET_LAG: f64 = 0.040;
/// Further behind than this, the output jumps forward to [`TARGET_LAG`].
const MAX_LAG: f64 = 0.250;
/// The most the output's clock is sped up or slowed down to hold the lag.
const MAX_DRIFT: f64 = 0.005;

/// The music thread's output and the consumer's demand.
struct YmOut {
    /// One past the last sample index handed over.
    end: u64,
    left: VecDeque<f32>,
    right: VecDeque<f32>,
    /// The music CPU runs to this chip clock at most.
    target: u64,
    /// The thread is waiting for the next frame's writes.
    starved: bool,
    stop: bool,
    ran_off: Vec<RunsOff>,
}

impl YmOut {
    fn base(&self) -> u64 {
        self.end - self.left.len() as u64
    }
}

struct Shared {
    out: Mutex<YmOut>,
    cv: Condvar,
}

/// The music thread's side of the latch: pushed frames over a channel.
struct ChannelFeed {
    rx: mpsc::Receiver<LatchFrame>,
    shared: Arc<Shared>,
}

impl LatchFeed for ChannelFeed {
    fn flush(&mut self, first: u64, left: &mut Vec<f32>, right: &mut Vec<f32>) {
        // The samples arrive in order, each batch from where the last ended.
        let n = left.len() as u64;
        let mut o = self.shared.out.lock().unwrap();
        o.left.extend(left.drain(..));
        o.right.extend(right.drain(..));
        o.end = first + n;
        drop(o);
        self.shared.cv.notify_all();
    }

    fn next(&mut self) -> Option<LatchFrame> {
        // The check and the flag under the lock `push` sends under: a
        // consumer that sees `starved` knows no frame is on its way.
        {
            let mut o = self.shared.out.lock().unwrap();
            match self.rx.try_recv() {
                Ok(frame) => return Some(frame),
                Err(_) => o.starved = true,
            }
        }
        self.shared.cv.notify_all();
        self.rx.recv().ok()
    }
}

fn music_thread(rom: Vec<u8>, rx: mpsc::Receiver<LatchFrame>, shared: Arc<Shared>) {
    let feed = ChannelFeed { rx, shared: shared.clone() };
    let mut music = LiveMusic::power_on(rom, 1, Box::new(feed));
    loop {
        let target = {
            let mut o = shared.out.lock().unwrap();
            loop {
                if o.stop {
                    return;
                }
                if o.target > music.clock() {
                    break o.target;
                }
                o = shared.cv.wait(o).unwrap();
            }
        };
        music.run_to(target.min(music.clock() + HAND_OVER));
        shared.out.lock().unwrap().ran_off = music.ran_off();
        shared.cv.notify_all();
    }
}

/// Both sound programs and their chips, from power-on.
pub struct GameSound {
    samples: SamplesSound,
    /// The samples CPU's view of the latch.
    samples_latch: LatchTimeline,
    /// Per MSM5205: output steps (time, level) not yet reached, and the
    /// level reached.
    steps: [VecDeque<(f64, f32)>; 2],
    level: [f32; 2],
    /// Every latch write before this time is known (seconds).
    known_until: f64,
    tx: Option<mpsc::Sender<LatchFrame>>,
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
    /// The places in the music program already reported.
    reported: Vec<RunsOff>,
}

impl GameSound {
    /// Both CPUs at power-on; frames come through [`GameSound::push`],
    /// starting with frame 1.
    pub fn power_on(audio2: Vec<u8>, audiocpu: Vec<u8>) -> Self {
        let shared = Arc::new(Shared {
            out: Mutex::new(YmOut {
                end: 0,
                left: VecDeque::new(),
                right: VecDeque::new(),
                target: 0,
                starved: false,
                stop: false,
                ran_off: Vec::new(),
            }),
            cv: Condvar::new(),
        });
        let (tx, rx) = mpsc::channel();
        let thread_shared = shared.clone();
        let thread = std::thread::Builder::new()
            .name("music CPU".into())
            .spawn(move || music_thread(audiocpu, rx, thread_shared))
            .expect("start the music CPU thread");
        GameSound {
            samples: SamplesSound::new(audio2),
            samples_latch: LatchTimeline::default(),
            steps: [VecDeque::new(), VecDeque::new()],
            level: [0.0; 2],
            known_until: 1.0 / FRAME_HZ as f64,
            tx: Some(tx),
            shared,
            thread: Some(thread),
            reported: Vec::new(),
        }
    }

    /// Push the next frame's latch writes (frames in order from 1).
    pub fn push(&mut self, frame: LatchFrame) {
        for &(value, cycles) in &frame.writes {
            self.samples_latch.push_frame(frame.frame, value, cycles, frame.latency);
        }
        self.known_until = (frame.frame + 1) as f64 / FRAME_HZ as f64;
        {
            let mut o = self.shared.out.lock().unwrap();
            if let Some(tx) = &self.tx {
                // A closed channel means the thread has stopped.
                let _ = tx.send(frame);
            }
            o.starved = false;
        }
        // The samples CPU's reads never look back.
        self.samples_latch.forget_read();
    }

    /// Every latch write before this time is known (seconds).
    pub fn known_until(&self) -> f64 {
        self.known_until
    }

    fn samples_ready(&self) -> f64 {
        self.known_until - SAMPLES_MARGIN
    }

    fn ym_ready(o: &YmOut) -> f64 {
        o.end.saturating_sub(2) as f64 / ym2151::RATE as f64
    }

    /// Ask the music thread to run to `t` plus the lookahead.
    fn demand(&self, o: &mut YmOut, t: f64) {
        let target = ((t + LOOKAHEAD) * ym2151::CLOCK as f64).ceil() as u64;
        if target > o.target {
            o.target = target;
            self.shared.cv.notify_all();
        }
    }

    /// The latest time [`GameSound::sample_at`] can serve now, without
    /// waiting; asks the music thread to run on from `t`.
    pub fn ready_until(&self, t: f64) -> f64 {
        let mut o = self.shared.out.lock().unwrap();
        self.demand(&mut o, t);
        Self::ym_ready(&o).min(self.samples_ready())
    }

    /// Wait until output through `t` can be served. False when it cannot be
    /// without more frames.
    pub fn wait_ready(&mut self, t: f64) -> bool {
        if t > self.samples_ready() {
            return false;
        }
        let mut o = self.shared.out.lock().unwrap();
        self.demand(&mut o, t);
        loop {
            if Self::ym_ready(&o) >= t {
                return true;
            }
            if o.starved {
                return false;
            }
            o = self.shared.cv.wait(o).unwrap();
        }
    }

    fn run_samples_to(&mut self, t: f64) {
        while (self.samples.ticks() + 1) as f64 / TICK_HZ as f64 <= t {
            let mut written: [Option<f64>; 2] = [None, None];
            self.samples.tick(&mut self.samples_latch, &mut |w: PortWrite| {
                if w.port < 2 {
                    written[w.port as usize] = Some(w.t);
                }
            });
            for (chip, wt) in written.into_iter().enumerate() {
                if let Some(wt) = wt {
                    let v = self.samples.chip_output(chip);
                    let last = self.steps[chip].back().map(|s| s.1).unwrap_or(self.level[chip]);
                    if v != last {
                        self.steps[chip].push_back((wt + MSM_DECODE_DELAY, v));
                    }
                }
            }
        }
    }

    fn msm_at(&mut self, t: f64) -> f32 {
        let mut msm = 0.0f32;
        for chip in 0..2 {
            while let Some(&(st, v)) = self.steps[chip].front() {
                if st > t {
                    break;
                }
                self.level[chip] = v;
                self.steps[chip].pop_front();
            }
            msm += MSM_ROUTE_GAIN * self.level[chip];
        }
        msm
    }

    /// The mixed output (left, right) at time `t` (non-decreasing, at most
    /// [`GameSound::ready_until`]), saturated at full scale. Output before
    /// `t` is discarded.
    pub fn sample_at(&mut self, t: f64) -> [f32; 2] {
        self.run_samples_to(t);
        let msm = self.msm_at(t);
        let x = t * ym2151::RATE as f64;
        let mut o = self.shared.out.lock().unwrap();
        let k = (x.floor() as u64).max(o.base());
        while o.base() < k && !o.left.is_empty() {
            o.left.pop_front();
            o.right.pop_front();
        }
        let f = (x - k as f64).clamp(0.0, 1.0) as f32;
        let at = |v: &VecDeque<f32>, i: usize| v.get(i).or(v.back()).copied().unwrap_or(0.0);
        let (l0, l1, r0, r1) = (at(&o.left, 0), at(&o.left, 1), at(&o.right, 0), at(&o.right, 1));
        self.demand(&mut o, t);
        drop(o);
        let (l, r) = (l0 + (l1 - l0) * f, r0 + (r1 - r0) * f);
        [
            (msm + YM_ROUTE_GAIN * l).clamp(-1.0, 1.0),
            (msm + YM_ROUTE_GAIN * r).clamp(-1.0, 1.0),
        ]
    }

    /// The YM2151's own output (left, right; 1/32768 scale) held now, from
    /// the sample index returned (for the tests).
    pub fn ym_samples(&self) -> (u64, Vec<f32>, Vec<f32>) {
        let o = self.shared.out.lock().unwrap();
        (o.base(), o.left.iter().copied().collect(), o.right.iter().copied().collect())
    }

    /// Where the original music program would have run off its code since
    /// the last call. Past such a place the music is no longer the
    /// original's.
    pub fn newly_ran_off(&mut self) -> Vec<RunsOff> {
        let all = self.shared.out.lock().unwrap().ran_off.clone();
        let new: Vec<RunsOff> = all.into_iter().filter(|at| !self.reported.contains(at)).collect();
        self.reported.extend(&new);
        new
    }
}

impl Drop for GameSound {
    fn drop(&mut self) {
        self.shared.out.lock().unwrap().stop = true;
        self.shared.cv.notify_all();
        // Closing the channel releases a thread waiting for a frame.
        self.tx = None;
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// The output clock: where the device is in the sound's time, and how far
/// one device sample moves it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OutputClock {
    /// The sound time of the next device sample (seconds).
    pub t: f64,
}

impl OutputClock {
    /// The step for one device sample at `rate`, given the newest time the
    /// game has made known (`known`): faster when the output lags further
    /// than [`TARGET_LAG`] behind it, slower when it is closer, by at most
    /// [`MAX_DRIFT`].
    pub fn step(&self, rate: f64, known: f64) -> f64 {
        let lag = known - self.t;
        let drift = ((lag - TARGET_LAG) * 0.1).clamp(-MAX_DRIFT, MAX_DRIFT);
        (1.0 + drift) / rate
    }

    /// After a long stall the output jumps forward instead of catching up
    /// slowly. Returns whether it jumped.
    pub fn catch_up(&mut self, known: f64) -> bool {
        if known - self.t > MAX_LAG {
            self.t = known - TARGET_LAG;
            return true;
        }
        false
    }
}

struct Playing {
    sound: GameSound,
    clock: OutputClock,
}

/// The sound device playing [`GameSound`].
pub struct Audio {
    playing: Arc<Mutex<Playing>>,
    _stream: cpal::Stream,
}

impl Audio {
    /// Open the default output device. The error says why sound is off.
    pub fn open(sound: GameSound) -> Result<Audio, String> {
        let host = cpal::default_host();
        let device = host.default_output_device().ok_or("no sound output device")?;
        let config = device.default_output_config().map_err(|e| e.to_string())?;
        if config.sample_format() != cpal::SampleFormat::F32 {
            return Err(format!("the output device takes {:?} samples, not f32", config.sample_format()));
        }
        let rate = config.sample_rate().0 as f64;
        let channels = config.channels() as usize;
        let playing = Arc::new(Mutex::new(Playing { sound, clock: OutputClock { t: 0.0 } }));
        let cb = playing.clone();
        let stream = device
            .build_output_stream(
                &config.into(),
                move |data: &mut [f32], _| fill(&cb, data, channels, rate),
                |e| eprintln!("sf-game: sound stream error: {e}"),
                None,
            )
            .map_err(|e| e.to_string())?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(Audio { playing, _stream: stream })
    }

    /// Push the next frame's latch writes, and say so if the music program
    /// ran off its code.
    pub fn push(&self, frame: LatchFrame) {
        let new = {
            let mut playing = self.playing.lock().unwrap();
            playing.sound.push(frame);
            playing.sound.newly_ran_off()
        };
        for at in new {
            eprintln!(
                "sf-game: the music program ran off its code: {at}. The music may be wrong from here."
            );
        }
    }
}

fn fill(playing: &Arc<Mutex<Playing>>, data: &mut [f32], channels: usize, rate: f64) {
    let mut p = playing.lock().unwrap();
    let Playing { sound, clock } = &mut *p;
    let known = sound.known_until();
    clock.catch_up(known);
    let ready = sound.ready_until(clock.t);
    for out in data.chunks_mut(channels) {
        let next = clock.t + clock.step(rate, known);
        if next <= ready {
            clock.t = next;
        } // else the game is behind: hold until it catches up
        let [l, r] = sound.sample_at(clock.t);
        match out.len() {
            1 => out[0] = (l + r) / 2.0,
            _ => {
                out[0] = l;
                out[1] = r;
                for extra in out[2..].iter_mut() {
                    *extra = (l + r) / 2.0;
                }
            }
        }
    }
}

/// The frames the game steps, on their way to the sound, so that the
/// sound follows a restore (ADR-0044). A frame waits `hold` frames behind
/// the newest before the sound hears it. A restore drops the frames after
/// it that the sound has not heard, for the replay makes them again; a
/// replayed frame the sound has already heard is not heard twice, as what
/// came out of the speakers stays. The sound hears each frame once, in
/// order. The newest `hold` frames wait until the game steps on.
#[derive(Debug)]
pub struct LatchHold {
    hold: u32,
    waiting: VecDeque<LatchFrame>,
    /// The last frame the sound heard, once it has heard one.
    heard: Option<u32>,
}

impl LatchHold {
    pub fn new(hold: u32) -> Self {
        LatchHold { hold, waiting: VecDeque::new(), heard: None }
    }

    /// A frame the game stepped; the frames the sound hears now, in order.
    pub fn push(&mut self, frame: LatchFrame) -> Vec<LatchFrame> {
        if self.heard.is_some_and(|heard| frame.frame <= heard) {
            return Vec::new();
        }
        let newest = frame.frame;
        self.waiting.push_back(frame);
        let mut heard = Vec::new();
        while self.waiting.front().is_some_and(|f| f.frame + self.hold <= newest) {
            let f = self.waiting.pop_front().expect("a waiting frame");
            self.heard = Some(f.frame);
            heard.push(f);
        }
        heard
    }

    /// The game went back to `frame`, the frame it stands at.
    pub fn restore(&mut self, frame: u32) {
        self.waiting.retain(|f| f.frame <= frame);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(n: u32, value: u8) -> LatchFrame {
        LatchFrame { frame: n, writes: vec![(value, 0)], latency: 0 }
    }

    #[test]
    fn a_hold_gives_frames_behind_the_newest_and_a_restore_takes_back_only_those_unheard() {
        let mut hold = LatchHold::new(2);
        let heard: Vec<u32> = (1..=5).flat_map(|n| hold.push(frame(n, 1))).map(|f| f.frame).collect();
        assert_eq!(heard, [1, 2, 3], "each frame two behind the newest");
        // Back to frame 2, and a replay that differs: 3 was heard and stays;
        // 4 and 5 were not, and are the replay's.
        hold.restore(2);
        let replay: Vec<LatchFrame> = (3..=7).flat_map(|n| hold.push(frame(n, 2))).collect();
        let seen: Vec<(u32, u8)> = replay.iter().map(|f| (f.frame, f.writes[0].0)).collect();
        assert_eq!(seen, [(4, 2), (5, 2)], "the unheard frames are the replay's, and none is heard twice");
    }

    #[test]
    fn the_output_clock_drifts_toward_the_target_lag_by_at_most_half_a_percent() {
        let rate = 48_000.0;
        let on_target = OutputClock { t: 1.0 - TARGET_LAG };
        assert!((on_target.step(rate, 1.0) - 1.0 / rate).abs() < 1e-15);
        let far = OutputClock { t: 0.8 };
        assert!((far.step(rate, 1.0) - (1.0 + MAX_DRIFT) / rate).abs() < 1e-15);
        let ahead = OutputClock { t: 1.0 };
        assert!(ahead.step(rate, 1.0) < 1.0 / rate);
        assert!(ahead.step(rate, 1.0) >= (1.0 - MAX_DRIFT) / rate);
    }

    #[test]
    fn after_a_long_stall_the_output_jumps_to_the_target_lag() {
        let mut clock = OutputClock { t: 1.0 };
        assert!(!clock.catch_up(1.2));
        assert!(clock.catch_up(2.0));
        assert!((clock.t - (2.0 - TARGET_LAG)).abs() < 1e-12);
    }
}
