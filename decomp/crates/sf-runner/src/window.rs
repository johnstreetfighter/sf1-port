//! The window: the game picture at a whole-number scale on black, drawn
//! with wgpu, the keyboard through winit and gamepads through gilrs, and
//! the game stepped at 60 frames a second ([`crate::pacing`]).
//!
//! Adapted from sf1-port's `sf-host` GPU window (see docs/provenance.md),
//! with only its sharp picture: no looks, panels or other aspects.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gilrs::{Axis, Gilrs};
use sf_video::render::{Frame, HEIGHT, WIDTH};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Fullscreen, Window, WindowId};

use crate::controls::{Bindings, PadHeld};
use crate::game::Game;
use crate::pacing::{Pacer, Pacing};
use crate::picture::{picture_rect, window_scale, PictureRect};
use crate::sound::Audio;

/// What the window starts with.
pub struct Settings {
    pub title: String,
    pub scale: u32,
    pub fullscreen: bool,
    pub vsync: bool,
    pub bindings: Bindings,
    /// Close after this long (the start check); None runs until closed.
    pub limit: Option<Duration>,
}

/// What a run did: the frames stepped, and those stepped since the first
/// picture with the time since it.
#[derive(Debug, Clone, Copy)]
pub struct Played {
    pub frames: u32,
    pub since_first_picture: Option<(u32, Duration)>,
}

/// Open the window and play until it is closed or the quit key is pressed.
pub fn run(settings: Settings, game: Game, audio: Option<Audio>) -> Result<Played, String> {
    let event_loop = EventLoop::new().map_err(|e| format!("event loop: {e}"))?;
    event_loop.set_control_flow(ControlFlow::Poll);
    let gilrs = match Gilrs::new() {
        Ok(g) => Some(g),
        Err(e) => {
            eprintln!("sf-runner: gamepads are off: {e}");
            None
        }
    };
    let mut app = App {
        settings,
        game,
        audio,
        gpu: None,
        keys: HashSet::new(),
        gilrs,
        pacer: Pacer::new(Pacing::Clock),
        idle: None,
        refresh_hz: None,
        start: Instant::now(),
        error: None,
        quit: false,
        uploaded: false,
        first_picture: None,
    };
    event_loop.run_app(&mut app).map_err(|e| format!("event loop: {e}"))?;
    match app.error {
        Some(e) => Err(e),
        None => Ok(Played {
            frames: app.game.frame(),
            since_first_picture: app
                .first_picture
                .map(|(frame, at)| (app.game.frame() - frame, at.elapsed())),
        }),
    }
}

struct App {
    settings: Settings,
    game: Game,
    audio: Option<Audio>,
    gpu: Option<Gpu>,
    /// The physical keys held now.
    keys: HashSet<KeyCode>,
    gilrs: Option<Gilrs>,
    pacer: Pacer,
    /// The clock that steps the game while the window cannot present
    /// (minimised); gone once it presents again.
    idle: Option<Pacer>,
    refresh_hz: Option<f64>,
    start: Instant,
    error: Option<String>,
    quit: bool,
    /// The current picture is on the GPU.
    uploaded: bool,
    /// The frame and time of the first picture shown.
    first_picture: Option<(u32, Instant)>,
}

impl App {
    /// The first two connected pads' state (P1, P2), after taking the pads'
    /// events.
    fn pads(&mut self) -> Vec<PadHeld> {
        let Some(gilrs) = &mut self.gilrs else { return Vec::new() };
        while gilrs.next_event().is_some() {}
        let mut pads: Vec<_> = gilrs.gamepads().filter(|(_, pad)| pad.is_connected()).collect();
        pads.sort_by_key(|(id, _)| usize::from(*id));
        pads.into_iter()
            .take(2)
            .map(|(_, pad)| PadHeld {
                buttons: self
                    .settings
                    .bindings
                    .pad
                    .controls
                    .iter()
                    .flatten()
                    .copied()
                    .filter(|&b| pad.is_pressed(b))
                    .collect(),
                stick: (pad.value(Axis::LeftStickX), pad.value(Axis::LeftStickY)),
            })
            .collect()
    }

    /// Step `steps` game frames with the inputs held now.
    fn step(&mut self, steps: u32) {
        if steps == 0 {
            return;
        }
        let pads = self.pads();
        let inputs = self.settings.bindings.inputs(&self.keys, &pads);
        for _ in 0..steps {
            let frame = self.game.step(&inputs);
            if let Some(audio) = &self.audio {
                audio.push(frame);
            }
        }
        self.uploaded = false;
    }

    /// Read the monitor's refresh rate, and choose pacing afresh if it
    /// changed (or `force`).
    fn choose_pacing(&mut self, force: bool) {
        let Some(gpu) = &self.gpu else { return };
        let hz = gpu
            .window
            .current_monitor()
            .and_then(|m| m.refresh_rate_millihertz())
            .and_then(monitor_hz);
        if hz != self.refresh_hz || force {
            self.refresh_hz = hz;
            self.pacer = Pacer::for_display(self.settings.vsync, hz);
            let rate = hz.map_or("an unknown rate".to_owned(), |hz| format!("{hz:.2} Hz"));
            let pacing = match self.pacer.pacing() {
                Pacing::EveryNth(1) => "one game frame per refresh".to_owned(),
                Pacing::EveryNth(n) => format!("one game frame every {n} refreshes"),
                Pacing::Clock => "game frames on a 60 Hz clock".to_owned(),
            };
            eprintln!("sf-runner: display at {rate}: {pacing}");
        }
    }

    fn redraw(&mut self) {
        let Some(gpu) = &mut self.gpu else { return };
        if gpu.config.width == 0 || gpu.config.height == 0 {
            return;
        }
        let texture = match gpu.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                gpu.configure();
                return;
            }
            wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Occluded
            | wgpu::CurrentSurfaceTexture::Validation => {
                // Nothing shown this time: the game keeps time on the clock.
                let idle = self.idle.get_or_insert_with(|| Pacer::new(Pacing::Clock));
                let steps = idle.steps(self.start.elapsed());
                self.step(steps);
                return;
            }
        };
        if self.idle.take().is_some() {
            // Presenting again: pacing starts afresh.
            self.pacer = Pacer::new(self.pacer.pacing());
        }
        let steps = self.pacer.steps(self.start.elapsed());
        self.step(steps);
        let Some(gpu) = &mut self.gpu else { return };
        if !self.uploaded {
            gpu.picture.upload(&gpu.queue, &self.game.picture());
            self.uploaded = true;
        }
        gpu.draw(texture);
        self.first_picture.get_or_insert((self.game.frame(), Instant::now()));
    }

    fn toggle_fullscreen(&mut self) {
        let Some(gpu) = &self.gpu else { return };
        if gpu.window.fullscreen().is_some() {
            gpu.window.set_fullscreen(None);
        } else {
            gpu.window.set_fullscreen(Some(Fullscreen::Borderless(None)));
        }
    }

    fn timed_out(&self) -> bool {
        self.settings.limit.is_some_and(|l| self.start.elapsed() >= l)
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gpu.is_some() {
            return;
        }
        match Gpu::open(event_loop, &self.settings) {
            Ok(gpu) => {
                gpu.window.request_redraw();
                self.gpu = Some(gpu);
                self.choose_pacing(true);
            }
            Err(e) => {
                self.error = Some(e);
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => self.quit = true,
            WindowEvent::Resized(size) => {
                if let Some(gpu) = &mut self.gpu {
                    gpu.resize(size);
                }
                self.choose_pacing(false);
            }
            WindowEvent::Moved(_) | WindowEvent::ScaleFactorChanged { .. } => self.choose_pacing(false),
            // Keys let go while the window was elsewhere would stay held.
            WindowEvent::Focused(false) => self.keys.clear(),
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(code) = event.physical_key {
                    if event.state == ElementState::Pressed {
                        let keyboard = &self.settings.bindings.keyboard;
                        if !event.repeat && keyboard.quit.contains(&code) {
                            self.quit = true;
                        }
                        if !event.repeat && keyboard.fullscreen.contains(&code) {
                            self.toggle_fullscreen();
                        }
                        self.keys.insert(code);
                    } else {
                        self.keys.remove(&code);
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                self.redraw();
                if let Some(gpu) = &self.gpu {
                    gpu.window.request_redraw();
                }
            }
            _ => {}
        }
        if self.quit || self.timed_out() {
            event_loop.exit();
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        // Minimised, the window gets no redraws: the game keeps its 60 Hz
        // clock (and the sound its frames) without spinning.
        let minimised = self.gpu.as_ref().is_some_and(|g| g.config.width == 0 || g.config.height == 0);
        if minimised {
            let idle = self.idle.get_or_insert_with(|| Pacer::new(Pacing::Clock));
            let steps = idle.steps(self.start.elapsed());
            self.step(steps);
            event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(4)));
        } else {
            event_loop.set_control_flow(ControlFlow::Poll);
        }
        if self.quit || self.timed_out() {
            event_loop.exit();
        }
    }
}

/// A monitor's refresh rate in hertz from winit's millihertz. Windows
/// reports whole hertz and rounds the NTSC rates down (59.94 Hz as 59), so a
/// whole number one short of a multiple of 60 is taken as that multiple
/// times 1000/1001.
pub fn monitor_hz(millihertz: u32) -> Option<f64> {
    if millihertz == 0 {
        return None;
    }
    if millihertz % 1000 == 0 && (millihertz / 1000 + 1) % 60 == 0 {
        return Some(f64::from(millihertz / 1000 + 1) * 1000.0 / 1001.0);
    }
    Some(f64::from(millihertz) / 1000.0)
}

struct Gpu {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    picture: Picture,
}

impl Gpu {
    fn open(event_loop: &ActiveEventLoop, settings: &Settings) -> Result<Gpu, String> {
        let mut attributes = Window::default_attributes()
            .with_title(&settings.title)
            .with_min_inner_size(PhysicalSize::new(WIDTH as u32, HEIGHT as u32));
        attributes = if settings.fullscreen {
            attributes.with_fullscreen(Some(Fullscreen::Borderless(None)))
        } else {
            let screen = event_loop.primary_monitor().map(|m| (m.size().width, m.size().height));
            let scale = window_scale(settings.scale, screen);
            attributes.with_inner_size(PhysicalSize::new(WIDTH as u32 * scale, HEIGHT as u32 * scale))
        };
        let window = Arc::new(event_loop.create_window(attributes).map_err(|e| format!("window: {e}"))?);
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN | wgpu::Backends::DX12,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        let surface = instance.create_surface(window.clone()).map_err(|e| format!("surface: {e}"))?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .map_err(|e| format!("graphics adapter: {e}"))?;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("sf-runner"),
            ..wgpu::DeviceDescriptor::default()
        }))
        .map_err(|e| format!("graphics device: {e}"))?;
        let caps = surface.get_capabilities(&adapter);
        // A plain (not sRGB) surface format, so the game's colours go out as
        // they are; with only sRGB ones, the frame texture is sRGB too and
        // the two conversions cancel.
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| !f.is_srgb())
            .or_else(|| caps.formats.first().copied())
            .ok_or("the surface offers no format")?;
        let size = window.inner_size();
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space: Default::default(),
            width: size.width,
            height: size.height,
            present_mode: present_mode(settings.vsync, &caps.present_modes),
            desired_maximum_frame_latency: 2,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
        };
        let picture = Picture::new(&device, format);
        let mut gpu = Gpu { window, surface, device, queue, config, picture };
        gpu.configure();
        Ok(gpu)
    }

    fn resize(&mut self, size: PhysicalSize<u32>) {
        self.config.width = size.width;
        self.config.height = size.height;
        self.configure();
    }

    fn configure(&mut self) {
        if self.config.width > 0 && self.config.height > 0 {
            self.surface.configure(&self.device, &self.config);
            self.picture.place(&self.queue, picture_rect(self.config.width, self.config.height));
        }
    }

    fn draw(&mut self, texture: wgpu::SurfaceTexture) {
        let view = texture.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder =
            self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("picture") });
        self.picture.draw(&mut encoder, &view);
        self.queue.submit([encoder.finish()]);
        self.window.pre_present_notify();
        self.queue.present(texture);
    }
}

/// The present mode for vsync on or off among the `modes` the surface
/// offers: `Fifo` (always offered) on vsync; off, `Immediate`, else
/// `Mailbox`, else `Fifo`.
fn present_mode(vsync: bool, modes: &[wgpu::PresentMode]) -> wgpu::PresentMode {
    if vsync {
        return wgpu::PresentMode::Fifo;
    }
    [wgpu::PresentMode::Immediate, wgpu::PresentMode::Mailbox]
        .into_iter()
        .find(|m| modes.contains(m))
        .unwrap_or(wgpu::PresentMode::Fifo)
}

/// The picture shader: a triangle over the whole surface; each pixel inside
/// the picture shows the game pixel under it (the scale is a whole number,
/// so every game pixel is a square of surface pixels), the rest black.
const SHADER: &str = r#"
struct Picture { rect: vec4<f32> };
@group(0) @binding(0) var frame: texture_2d<f32>;
@group(0) @binding(1) var<uniform> picture: Picture;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let x = f32(i32(i & 1u) * 4 - 1);
    let y = f32(i32(i & 2u) * 2 - 1);
    return vec4<f32>(x, y, 0.0, 1.0);
}

@fragment
fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(frame));
    let p = floor(at.xy) - picture.rect.xy;
    if (any(p < vec2<f32>(0.0)) || any(p >= picture.rect.zw)) {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    // Sampled at the pixel's centre, so a division a hair off never tips a
    // whole-number result over an edge.
    let texel = vec2<i32>(floor((p + vec2<f32>(0.5)) * size / picture.rect.zw));
    return vec4<f32>(textureLoad(frame, texel, 0).rgb, 1.0);
}
"#;

/// The game frame on the GPU and the pass that draws it.
struct Picture {
    pipeline: wgpu::RenderPipeline,
    bind_group: wgpu::BindGroup,
    frame: wgpu::Texture,
    uniform: wgpu::Buffer,
    bytes: Vec<u8>,
}

impl Picture {
    fn new(device: &wgpu::Device, target: wgpu::TextureFormat) -> Picture {
        let format =
            if target.is_srgb() { wgpu::TextureFormat::Bgra8UnormSrgb } else { wgpu::TextureFormat::Bgra8Unorm };
        let frame = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("game frame"),
            size: wgpu::Extent3d { width: WIDTH as u32, height: HEIGHT as u32, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("picture"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("picture"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("picture"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: target,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let view = frame.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("picture"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) },
                wgpu::BindGroupEntry { binding: 1, resource: uniform.as_entire_binding() },
            ],
        });
        Picture { pipeline, bind_group, frame, uniform, bytes: vec![0; WIDTH * HEIGHT * 4] }
    }

    /// Place the picture at `rect` on the target.
    fn place(&self, queue: &wgpu::Queue, rect: PictureRect) {
        let values = [rect.x as f32, rect.y as f32, rect.width as f32, rect.height as f32];
        let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        queue.write_buffer(&self.uniform, 0, &bytes);
    }

    /// Copy the game frame (ARGB words, so B, G, R, A in memory) to the GPU.
    fn upload(&mut self, queue: &wgpu::Queue, frame: &Frame) {
        for (out, px) in self.bytes.chunks_exact_mut(4).zip(&frame.argb) {
            out.copy_from_slice(&px.to_le_bytes());
        }
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.frame,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &self.bytes,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(WIDTH as u32 * 4),
                rows_per_image: Some(HEIGHT as u32),
            },
            wgpu::Extent3d { width: WIDTH as u32, height: HEIGHT as u32, depth_or_array_layers: 1 },
        );
    }

    /// Draw the picture centred on black over all of `view`.
    fn draw(&self, encoder: &mut wgpu::CommandEncoder, view: &wgpu::TextureView) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("picture"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind_group, &[]);
        pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_whole_hertz_ntsc_rates_are_read_as_ntsc() {
        assert!((monitor_hz(59_000).unwrap() - 59.94).abs() < 0.01);
        assert!((monitor_hz(119_000).unwrap() - 119.88).abs() < 0.01);
        assert_eq!(monitor_hz(60_000), Some(60.0));
        assert_eq!(monitor_hz(144_000), Some(144.0));
        assert_eq!(monitor_hz(0), None);
    }

    #[test]
    fn vsync_off_takes_the_fastest_present_mode_the_surface_offers() {
        use wgpu::PresentMode::*;
        assert_eq!(present_mode(true, &[Fifo, Immediate]), Fifo);
        assert_eq!(present_mode(false, &[Fifo, Mailbox, Immediate]), Immediate);
        assert_eq!(present_mode(false, &[Fifo, Mailbox]), Mailbox);
        assert_eq!(present_mode(false, &[Fifo]), Fifo);
    }
}
