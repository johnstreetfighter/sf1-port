//! GPU window shim over `cps_host::window::run_argb` (ADR 0060).
//!
//! Callers implement [`Driver`] and supply the board's exact [`FrameRate`].

use std::time::Duration;

use sf_engine::front::settings::Aspect;
use sf_engine::front::{LookParam, LookTuning, Panel};
use sf_video::render::{Frame, HEIGHT, WIDTH};

use crate::keys::Keyboard;
use crate::look::{from_cps_param, to_cps_param, LookEvent, LookRequest};
use crate::pacing::FrameRate;
use crate::panel::to_cps_side;
use crate::picture::to_cps_aspect;

pub use cps_host::window::{monitor_hz, WindowState};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VideoMode {
    pub scale: u32,
    pub fullscreen: bool,
    pub aspect: Aspect,
    pub vsync: bool,
    pub frame_delay_ms: u32,
}

/// The game behind the GPU window.
pub trait Driver {
    /// Board refresh rate. Required so no caller defaults to 60 Hz.
    fn frame_rate(&self) -> FrameRate;
    fn step(&mut self, keyboard: &mut Keyboard, window: &WindowState) -> bool;
    fn frame(&self) -> &Frame;
    fn video(&self) -> VideoMode;
    fn note(&mut self, _line: &str) {}
    fn look(&self) -> Option<&LookRequest> {
        None
    }
    fn take_look_reload(&mut self) -> bool {
        false
    }
    fn look_event(&mut self, _event: LookEvent) {}
    fn look_parameters(&mut self, _id: &str, _params: Vec<LookParam>) {}
    fn look_tuning(&self) -> Option<&LookTuning> {
        None
    }
    fn panel(&self) -> Option<&Panel> {
        None
    }
}

struct Adapter<'d> {
    driver: &'d mut dyn Driver,
    tuning: Option<cps_host::look::LookTuning>,
    panel: Option<cps_host::panel::Panel>,
}

impl Adapter<'_> {
    fn sync_overlays(&mut self) {
        self.tuning = self.driver.look_tuning().map(|t| cps_host::look::LookTuning {
            look: t.look.clone(),
            values: t.values.clone(),
        });
        self.panel = self.driver.panel().map(|p| cps_host::panel::Panel {
            side: to_cps_side(p.side),
            width: p.width,
            height: p.height,
            argb: p.argb.clone(),
        });
    }
}

impl cps_host::window::ArgbDriver for Adapter<'_> {
    fn frame_rate(&self) -> FrameRate {
        self.driver.frame_rate()
    }

    fn step(&mut self, keyboard: &mut cps_host::keys::Keyboard, window: &WindowState) -> bool {
        let mut wrapped = Keyboard(std::mem::take(keyboard));
        let keep_going = self.driver.step(&mut wrapped, window);
        *keyboard = wrapped.0;
        self.sync_overlays();
        keep_going
    }

    fn frame(&self) -> cps_host::window::ArgbFrame<'_> {
        let frame = self.driver.frame();
        cps_host::window::ArgbFrame {
            width: WIDTH as u32,
            height: HEIGHT as u32,
            argb: &frame.argb,
            screen: (4, 3),
        }
    }

    fn video(&self) -> cps_host::window::ArgbVideoMode {
        let v = self.driver.video();
        cps_host::window::ArgbVideoMode::arcade(
            v.scale,
            v.fullscreen,
            to_cps_aspect(v.aspect),
            v.vsync,
            v.frame_delay_ms,
        )
    }

    fn note(&mut self, line: &str) {
        self.driver.note(line);
    }

    fn look(&self) -> Option<&LookRequest> {
        self.driver.look()
    }

    fn take_look_reload(&mut self) -> bool {
        self.driver.take_look_reload()
    }

    fn look_event(&mut self, event: LookEvent) {
        self.driver.look_event(event);
    }

    fn look_parameters(&mut self, id: &str, params: Vec<cps_host::look::LookParam>) {
        self.driver
            .look_parameters(id, params.into_iter().map(from_cps_param).collect());
    }

    fn look_tuning(&self) -> Option<&cps_host::look::LookTuning> {
        self.tuning.as_ref()
    }

    fn panel(&self) -> Option<&cps_host::panel::Panel> {
        self.panel.as_ref()
    }
}

pub fn run(
    title: &str,
    video: VideoMode,
    driver: &mut dyn Driver,
    limit: Option<Duration>,
) -> Result<(), String> {
    let argb_video = cps_host::window::ArgbVideoMode::arcade(
        video.scale,
        video.fullscreen,
        to_cps_aspect(video.aspect),
        video.vsync,
        video.frame_delay_ms,
    );
    let mut adapter = Adapter {
        driver,
        tuning: None,
        panel: None,
    };
    adapter.sync_overlays();
    let _ = to_cps_param;
    cps_host::window::run_argb(title, argb_video, &mut adapter, limit, Some("SF1_PORT_ICON"))
}
