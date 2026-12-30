//! Both sound CPUs and their chips from power-on, mixed as the pinned MAME
//! mixes them (ticket #37): the one implementation behind the measured mix
//! (`check::render_mix`, docs/reference/both-chips.md) and the launcher's
//! live output.
//!
//! Generic MSM5205 step queuing, the background YM2151 lookahead stream,
//! route gains, and stereo clamping come from `cps_audio::mix` (ADR 0060).
//! The translated Z80 sound programs, announcer, and impact mixer stay here.

use std::sync::{mpsc, Arc, Mutex};

use cps_audio::mix::{FmRunner, MsmStepQueue, YmSink, YmStream};
use sf_video::announcer::AnnouncerLine;

use crate::announcer::Announcer;
use crate::check::{idle_loop, LatchFeed, LatchFrame, TimedChip};
use crate::impact::ImpactMixer;
use crate::music::{ExtensionCell, MusicCpu};
use crate::opm::OPM_CLOCK;
use crate::samples::PortWrite;
use crate::score::NativeScore;
use crate::{LatchTimeline, SamplesSound, FRAME_HZ, TICK_HZ};

pub use crate::impact::ImpactAccent;
pub use cps_audio::mix::{MSM_DECODE_DELAY, MSM_ROUTE_GAIN, YM_ROUTE_GAIN};

/// The samples CPU runs to this long before the first unknown write: an
/// interrupt's latch read lies well within its 125 µs tick.
const SAMPLES_MARGIN: f64 = 0.001;
/// How far past the output the music thread may run (seconds).
const LOOKAHEAD: f64 = 0.25;

/// What the host pushes to the music thread, in order: a frame's latch
/// write, or the extended tune table to run with from the next write on.
enum Push {
    Frame(LatchFrame),
    Tunes(Option<Arc<Vec<u8>>>),
}

struct MusicMeta {
    unrecovered: Vec<u16>,
    has_extension: bool,
}

/// The music thread's side of the latch: pushed frames over a channel.
struct ChannelFeed {
    rx: mpsc::Receiver<Push>,
    sink: YmSink,
    feed_lock: Arc<Mutex<()>>,
    /// Where the music CPU looks for its extension: a change pushed between
    /// two frames takes effect as the second frame's write is handed over.
    tunes: ExtensionCell,
}

impl LatchFeed for ChannelFeed {
    fn flush(&mut self, first: u64, left: &mut Vec<f32>, right: &mut Vec<f32>) {
        self.sink.hand_over(first, left, right);
    }

    fn next(&mut self) -> Option<LatchFrame> {
        loop {
            // Check and mark starved under feed_lock so push_frame_with_score
            // never loses a wake-up between try_recv returning empty and
            // set_starved(true).
            {
                let _guard = self.feed_lock.lock().unwrap();
                match self.rx.try_recv() {
                    Ok(Push::Frame(w)) => {
                        self.sink.set_starved(false);
                        return Some(w);
                    }
                    Ok(Push::Tunes(table)) => {
                        *self.tunes.lock().unwrap() = table;
                        continue;
                    }
                    Err(_) => self.sink.set_starved(true),
                }
            }
            match self.rx.recv().ok()? {
                Push::Frame(w) => {
                    self.sink.set_starved(false);
                    return Some(w);
                }
                Push::Tunes(table) => *self.tunes.lock().unwrap() = table,
            }
        }
    }
}

struct MusicRunner {
    cpu: MusicCpu,
    chip: TimedChip,
    meta: Arc<Mutex<MusicMeta>>,
}

impl FmRunner for MusicRunner {
    fn clock(&self) -> u64 {
        self.cpu.t
    }

    fn step_to(&mut self, target_clock: u64, sink: &YmSink) {
        idle_loop(&mut self.cpu, &mut self.chip, target_clock, u64::MAX);
        // The CPU is at or past `target_clock`: every sample before it is final.
        self.chip.sync(target_clock);
        let first = self.chip.opm.samples() - self.chip.out.len() as u64;
        sink.hand_over(first, &mut self.chip.out, &mut self.chip.right);
        self.chip.out.shrink_to(1 << 16);
        self.chip.right.shrink_to(1 << 16);
        let mut meta = self.meta.lock().unwrap();
        meta.unrecovered = self.cpu.unrecovered.iter().copied().collect();
        meta.has_extension = self.cpu.has_extension();
    }
}

/// Both translated sound programs and their chips, from power-on.
pub struct GameSound {
    samples: SamplesSound,
    /// The samples CPU's view of the latch (its own read cursor).
    samples_latch: LatchTimeline,
    /// Per MSM5205 delayed step queue.
    msm: MsmStepQueue<2>,
    /// The announcer's chip, when a voice pack is loaded.
    announcer: Option<Announcer>,
    impacts: ImpactMixer,
    /// The extended tune table the music CPU runs with (ticket #199).
    tunes: ExtensionCell,
    /// The samples CPU's port writes, kept when asked for (a check's).
    port_log: Option<Vec<PortWrite>>,
    /// Every latch write before this time is known (seconds).
    known_until: f64,
    tx: Option<mpsc::Sender<Push>>,
    feed_lock: Arc<Mutex<()>>,
    meta: Arc<Mutex<MusicMeta>>,
    ym: YmStream,
}

impl GameSound {
    /// Both CPUs at power-on, with the latch writes `latch`, complete
    /// before `known_until` (seconds; `f64::INFINITY` when every write is
    /// in it, otherwise later ones come through [`GameSound::push_frame`]).
    pub fn power_on(
        audio2: Vec<u8>,
        audiocpu: Vec<u8>,
        latch: LatchTimeline,
        known_until: f64,
    ) -> Self {
        let (tx, rx) = if known_until.is_finite() {
            let (tx, rx) = mpsc::channel();
            (Some(tx), Some(rx))
        } else {
            (None, None)
        };
        let horizon = if known_until.is_finite() {
            (known_until * OPM_CLOCK as f64).floor() as u64
        } else {
            u64::MAX
        };
        let thread_latch = latch.clone();
        let tunes = ExtensionCell::default();
        let thread_tunes = tunes.clone();
        let feed_lock = Arc::new(Mutex::new(()));
        let thread_feed_lock = feed_lock.clone();
        let meta = Arc::new(Mutex::new(MusicMeta {
            unrecovered: Vec::new(),
            has_extension: false,
        }));
        let thread_meta = meta.clone();
        let ym = YmStream::spawn("sf-audio music CPU", LOOKAHEAD, move |sink| {
            let mut chip = TimedChip::new(thread_latch, u64::MAX, false);
            if let Some(rx) = rx {
                chip.set_feed(
                    Box::new(ChannelFeed {
                        rx,
                        sink,
                        feed_lock: thread_feed_lock,
                        tunes: thread_tunes.clone(),
                    }),
                    horizon,
                );
            }
            let mut cpu = MusicCpu::new(audiocpu, vec![0; 0x800]).with_extension_cell(thread_tunes);
            cpu.boot(&mut chip);
            Box::new(MusicRunner {
                cpu,
                chip,
                meta: thread_meta,
            })
        });
        GameSound {
            samples: SamplesSound::new(audio2),
            samples_latch: latch,
            msm: MsmStepQueue::new(),
            announcer: None,
            impacts: ImpactMixer::default(),
            tunes,
            port_log: None,
            known_until,
            tx,
            feed_lock,
            meta,
            ym,
        }
    }

    /// Append a frame's latch write (`latency` from
    /// [`crate::IRQ_LATENCY_CYCLES`]); frames in order, each after the
    /// time already known.
    pub fn push_frame(&mut self, frame: u32, value: u8, cycles: u32, latency: u32) {
        self.push_frame_with_score(frame, value, cycles, latency, None);
    }

    /// Append the latch write and the exact score selected for this frame.
    /// The score is pinned through the music queue and both driver slots.
    pub fn push_frame_with_score(
        &mut self,
        frame: u32,
        value: u8,
        cycles: u32,
        latency: u32,
        score: Option<Arc<NativeScore>>,
    ) {
        debug_assert!(
            score.is_none()
                || (crate::music::EXTENDED_FIRST..=crate::music::EXTENDED_LAST).contains(&value)
        );
        let Some(tx) = &self.tx else {
            panic!("push_frame on a sound whose writes were all given at power-on");
        };
        debug_assert!(
            frame as f64 / FRAME_HZ as f64 >= self.known_until - 1e-9,
            "frame {frame} pushed out of order"
        );
        self.samples_latch.push_frame(frame, value, cycles, latency);
        {
            let _guard = self.feed_lock.lock().unwrap();
            // A closed channel means the thread has stopped; nothing to do.
            let _ = tx.send(Push::Frame(LatchFrame {
                frame,
                value,
                cycles,
                latency,
                score,
            }));
            self.ym.clear_starved();
        }
        // The samples CPU's reads never look back.
        self.samples_latch.forget_read();
        self.known_until = (frame + 1) as f64 / FRAME_HZ as f64;
    }

    /// Give the music CPU the extended tune table `table` (the bytes of
    /// [`crate::tunes::ExtendedTunes::image`]), or take it away (`None`: the
    /// ROM alone), from the frames pushed after this call.
    pub fn set_tune_table(&self, table: Option<Arc<Vec<u8>>>) {
        match &self.tx {
            Some(tx) => {
                let _ = tx.send(Push::Tunes(table));
            }
            None => *self.tunes.lock().unwrap() = table,
        }
    }

    /// Whether the music CPU runs with the extended tune table now, as of
    /// the last time it handed output over (for tests and diagnostics).
    pub fn has_tune_table(&self) -> bool {
        self.meta.lock().unwrap().has_extension
    }

    /// Give the mix the announcer's chip (or take it away). His lines are
    /// asked for with [`GameSound::announce`].
    pub fn set_announcer(&mut self, announcer: Option<Announcer>) {
        self.announcer = announcer;
    }

    pub fn announcer(&self) -> Option<&Announcer> {
        self.announcer.as_ref()
    }

    pub fn announcer_mut(&mut self) -> Option<&mut Announcer> {
        self.announcer.as_mut()
    }

    /// Ask the announcer for `lines` at frame `frame`'s start.
    pub fn announce(&mut self, frame: u32, lines: &[AnnouncerLine]) {
        if let Some(a) = self.announcer.as_mut() {
            a.call_at_frame(frame, lines);
        }
    }

    /// Play an accent at the start of a presented sound frame.
    pub fn play_impact(&mut self, frame: u32, accent: ImpactAccent) {
        self.impacts.play(frame, accent);
    }

    /// End impacts at a scene boundary, including any that are still queued.
    pub fn clear_impacts(&mut self, frame: u32) {
        self.impacts.clear_at(frame);
    }

    /// Keep the samples CPU's port writes from now on.
    pub fn record_port_writes(&mut self) {
        self.port_log.get_or_insert_with(Vec::new);
    }

    /// The port writes kept since the last call.
    pub fn take_port_writes(&mut self) -> Vec<PortWrite> {
        self.port_log.as_mut().map(std::mem::take).unwrap_or_default()
    }

    /// The board's two MSM5205s' levels as last mixed.
    pub fn chip_levels(&self) -> [f32; 2] {
        self.msm.levels()
    }

    fn samples_ready(&self) -> f64 {
        self.known_until - SAMPLES_MARGIN
    }

    /// The latest time [`GameSound::sample_at`] can serve now (without
    /// waiting); asks the music thread to run on from `t`.
    pub fn ready_until(&self, t: f64) -> f64 {
        self.ym.ready_until(t).min(self.samples_ready())
    }

    /// Wait until output through `t` can be served. False when it cannot
    /// be without more frames (the music thread waits for one).
    pub fn wait_ready(&mut self, t: f64) -> bool {
        if t > self.samples_ready() {
            return false;
        }
        self.ym.wait_ready(t)
    }

    fn run_samples_to(&mut self, t: f64) {
        while (self.samples.ticks() + 1) as f64 / TICK_HZ as f64 <= t {
            let mut written: [Option<f64>; 2] = [None, None];
            let log = &mut self.port_log;
            self.samples
                .tick(&mut self.samples_latch, &mut |w: PortWrite| {
                    if w.port < 2 {
                        written[w.port as usize] = Some(w.t);
                    }
                    if let Some(log) = log.as_mut() {
                        log.push(w);
                    }
                });
            for (chip, wt) in written.into_iter().enumerate() {
                if let Some(wt) = wt {
                    self.msm
                        .push_write(chip, wt, self.samples.chip_output(chip));
                }
            }
        }
    }

    /// The mixed output (left, right) at time `t`, saturated at full scale.
    pub fn sample_at(&mut self, t: f64) -> [f32; 2] {
        self.sample_at_gains(t, 1.0, 1.0)
    }

    /// [`Self::sample_at`] with the YM2151's route scaled by `fm` and both
    /// MSM5205s and the optional impact accents by `samples`.
    pub fn sample_at_gains(&mut self, t: f64, fm: f32, samples: f32) -> [f32; 2] {
        self.sample_at_mix(t, fm, samples, 1.0)
    }

    /// [`Self::sample_at_gains`] with the announcer's chip scaled by `announcer`.
    pub fn sample_at_mix(&mut self, t: f64, fm: f32, samples: f32, announcer: f32) -> [f32; 2] {
        debug_assert!(
            t <= self.samples_ready(),
            "output at {t} s beyond the known writes"
        );
        self.run_samples_to(t);
        let msm = self.msm.level_at(t);
        let mut aux_mono = 0.0f32;
        if let Some(impact) = self.impacts.sample_at(t) {
            aux_mono += impact * samples;
        }
        if let Some(a) = self.announcer.as_mut() {
            // Run even when muted, so turning him up again finds him on time.
            let level = a.output_at(t);
            if announcer != 0.0 {
                aux_mono += MSM_ROUTE_GAIN * level * announcer;
            }
        }
        let ym = self.ym.sample_at(t);
        cps_audio::mix::mix_stereo(msm, ym, fm, samples, aux_mono)
    }

    /// Run to `t` without output (a pre-roll to a fixture frame), waiting
    /// for the music thread; the output before `t` is discarded.
    pub fn skip_to(&mut self, t: f64) -> bool {
        if t > self.samples_ready() {
            return false;
        }
        self.ym.keep_from(t);
        self.run_samples_to(t);
        self.msm.level_at(t);
        if !self.wait_ready(t) {
            return false;
        }
        self.sample_at(t);
        true
    }

    /// The YM2151's own output (left, right; 1/32768 scale) held now.
    pub fn ym_samples(&self) -> (u64, Vec<f32>, Vec<f32>) {
        self.ym.samples()
    }

    /// Untranslated music-CPU branches reached so far.
    pub fn unrecovered(&self) -> Vec<u16> {
        self.meta.lock().unwrap().unrecovered.clone()
    }
}

impl Drop for GameSound {
    fn drop(&mut self) {
        self.ym.stop();
        // Closing the channel wakes a worker waiting inside ChannelFeed::next.
        self.tx = None;
    }
}
