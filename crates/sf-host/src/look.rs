//! CRT Look shim over `cps_host::look` (ADR 0060).
//!
//! SF1's vendored shader tests stay here.

use std::path::Path;
use std::time::Duration;

use librashader::runtime::wgpu::FilterChain;
use sf_engine::front::LookParam;
use sf_video::render::{Frame, HEIGHT, WIDTH};

pub use cps_host::look::{first_line, load, wanted_features, LookEvent, LookRequest, PictureRect};

pub(crate) fn from_cps_param(p: cps_host::look::LookParam) -> LookParam {
    LookParam {
        id: p.id,
        description: p.description,
        initial: p.initial,
        min: p.min,
        max: p.max,
        step: p.step,
    }
}

pub(crate) fn to_cps_param(p: &LookParam) -> cps_host::look::LookParam {
    cps_host::look::LookParam {
        id: p.id.clone(),
        description: p.description.clone(),
        initial: p.initial,
        min: p.min,
        max: p.max,
        step: p.step,
    }
}

pub fn parameters(preset: &Path) -> Result<Vec<LookParam>, String> {
    cps_host::look::parameters(preset).map(|list| list.into_iter().map(from_cps_param).collect())
}

type Loaded = (String, Result<FilterChain, String>, Duration);

#[derive(Default)]
pub struct Loader(cps_host::look::Loader);

impl Loader {
    pub fn request(
        &mut self,
        request: &LookRequest,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        adapter: &wgpu::AdapterInfo,
    ) {
        self.0.request(request, device, queue, adapter);
    }

    pub fn cancel(&mut self) {
        self.0.cancel();
    }

    pub fn loading(&self) -> bool {
        self.0.loading()
    }

    pub fn poll(&mut self) -> Option<Loaded> {
        self.0.poll()
    }

    pub fn wait(&mut self) -> Option<Loaded> {
        self.0.wait()
    }

    pub fn take_parameters(&mut self) -> Option<(String, Vec<LookParam>)> {
        self.0
            .take_parameters()
            .map(|(id, params)| (id, params.into_iter().map(from_cps_param).collect()))
    }
}

/// Wrapper over [`cps_host::look::Look`] accepting `sf_video::render::Frame`.
pub struct Look {
    pub id: String,
    inner: cps_host::look::Look,
    pending_argb: Option<Vec<u32>>,
}

impl Look {
    pub fn new(
        id: &str,
        chain: FilterChain,
        device: &wgpu::Device,
        target: wgpu::TextureFormat,
    ) -> Look {
        Look {
            id: id.to_owned(),
            inner: cps_host::look::Look::new(id, chain, device, target),
            pending_argb: None,
        }
    }

    pub fn set_defaults(&mut self, params: &[LookParam]) {
        let converted: Vec<_> = params.iter().map(to_cps_param).collect();
        self.inner.set_defaults(&converted);
    }

    pub fn tune(&mut self, values: &[(String, f32)]) {
        self.inner.tune(values);
    }

    pub fn parameter(&self, id: &str) -> Option<f32> {
        self.inner.parameter(id)
    }

    pub fn upload(&mut self, _queue: &wgpu::Queue, frame: &Frame) {
        self.pending_argb = Some(frame.argb.clone());
    }

    pub fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        rect: PictureRect,
    ) -> Result<(), String> {
        if let Some(argb) = self.pending_argb.take() {
            self.inner
                .upload_argb(device, queue, (WIDTH as u32, HEIGHT as u32), &argb);
        }
        self.inner.draw(device, queue, encoder, target, rect)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn repo_shaders() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shaders")
    }

    fn gpu() -> Option<(wgpu::Device, wgpu::Queue, wgpu::AdapterInfo)> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN | wgpu::Backends::DX12,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        let Ok(adapter) =
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
        else {
            eprintln!("skipping: no graphics adapter");
            return None;
        };
        let mut limits = wgpu::Limits::default();
        limits.max_inter_stage_shader_variables = adapter.limits().max_inter_stage_shader_variables;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("look test"),
            required_features: wanted_features() & adapter.features(),
            required_limits: limits,
            ..wgpu::DeviceDescriptor::default()
        }))
        .expect("a device");
        Some((device, queue, adapter.get_info()))
    }

    fn draw_offscreen(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        look: &mut Look,
        rect: PictureRect,
    ) -> Vec<[u8; 3]> {
        let (w, h) = (832u32, 500u32);
        let frame = Frame {
            argb: (0..WIDTH * HEIGHT)
                .map(|i| {
                    let (x, y) = (i % WIDTH, i / WIDTH);
                    if x % 16 == 0 || y % 16 == 0 {
                        0xffff_ffff
                    } else {
                        [0xffe0_2020, 0xff20_e020, 0xff20_20e0, 0xffe0_e020][x * 4 / WIDTH]
                    }
                })
                .collect(),
        };
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("target"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Bgra8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("readback"),
            size: u64::from(w * h * 4),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        look.upload(queue, &frame);
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder =
            device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        look.draw(device, queue, &mut encoder, &view, rect)
            .expect("the look draws");
        encoder.copy_texture_to_buffer(
            target.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(w * 4),
                    rows_per_image: Some(h),
                },
            },
            target.size(),
        );
        queue.submit([encoder.finish()]);
        readback
            .slice(..)
            .map_async(wgpu::MapMode::Read, |r| r.expect("map the readback"));
        device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .unwrap();
        let bytes = readback
            .slice(..)
            .get_mapped_range()
            .expect("the mapped readback")
            .to_vec();
        bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| [p[2], p[1], p[0]])
            .collect()
    }

    #[test]
    fn every_built_in_look_loads_and_draws() {
        let Some((device, queue, info)) = gpu() else {
            return;
        };
        for b in &crate::shaders::BUILT_IN {
            let chain = load(&repo_shaders().join(b.preset), &device, &queue, &info)
                .unwrap_or_else(|e| panic!("{} loads: {e}", b.name));
            let mut look = Look::new(b.id, chain, &device, wgpu::TextureFormat::Bgra8Unorm);
            let rect = PictureRect {
                origin: (117, 26),
                size: (597, 448),
                scale: 2,
            };
            let pixels = draw_offscreen(&device, &queue, &mut look, rect);
            let inside = |i: usize| {
                (117..117 + 597).contains(&(i % 832)) && (26..26 + 448).contains(&(i / 832))
            };
            let outside_lit = pixels
                .iter()
                .enumerate()
                .filter(|&(i, p)| !inside(i) && *p != [0, 0, 0])
                .count();
            assert_eq!(outside_lit, 0, "{}: black around the picture", b.name);
            let sum: u64 = pixels
                .iter()
                .enumerate()
                .filter(|&(i, _)| inside(i))
                .map(|(_, p)| p.iter().map(|&c| u64::from(c)).sum::<u64>())
                .sum();
            let mean = sum as f64 / (597.0 * 448.0 * 3.0);
            assert!(mean > 20.0, "{}: the picture is lit (mean {mean:.1})", b.name);
        }
    }

    #[test]
    fn every_value_a_built_in_look_sets_is_a_real_parameter() {
        let pass_key = |k: &str| {
            [
                "shader",
                "alias",
                "wrap_mode",
                "mipmap_input",
                "filter_linear",
                "float_framebuffer",
                "srgb_framebuffer",
                "scale",
                "frame_count_mod",
                "textures",
            ]
            .iter()
            .any(|p| k.starts_with(p))
        };
        for b in &crate::shaders::BUILT_IN {
            let path = repo_shaders().join(b.preset);
            let text = std::fs::read_to_string(&path).unwrap();
            let params = parameters(&path).unwrap_or_else(|e| panic!("{}: {e}", b.name));
            let lines: Vec<(&str, &str)> = text
                .lines()
                .map(str::trim)
                .filter(|l| !l.starts_with('#') && l.contains('='))
                .map(|l| l.split_once('=').unwrap())
                .map(|(k, v)| (k.trim(), v.trim().trim_matches('"')))
                .collect();
            let textures: Vec<&str> = lines
                .iter()
                .filter(|(k, _)| *k == "textures")
                .flat_map(|(_, v)| v.split(';'))
                .map(str::trim)
                .collect();
            let texture_key = |k: &str| {
                textures.iter().any(|t| {
                    k == *t || k.strip_prefix(t).is_some_and(|rest| rest.starts_with('_'))
                })
            };
            for &(key, value) in &lines {
                if pass_key(key) || texture_key(key) {
                    continue;
                }
                let param = params
                    .iter()
                    .find(|p| p.id == key)
                    .unwrap_or_else(|| panic!("{}: {key} is not a parameter", b.name));
                assert_eq!(param.initial, value.parse::<f32>().unwrap(), "{}: {key}", b.name);
            }
        }
    }

    #[test]
    fn the_first_line_of_an_error_is_its_first_non_empty_line() {
        assert_eq!(
            first_line("\n  a.slangp: shader compile error\n  at line 3\n"),
            "a.slangp: shader compile error"
        );
        assert_eq!(first_line("one"), "one");
    }
}
