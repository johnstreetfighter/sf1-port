//! Re-export shim over `cps_host::panel` (ADR 0060).

use sf_engine::front::tune::{PANEL_COLS, PANEL_ROWS};
use sf_engine::front::{Panel, PanelSide};

use crate::picture::PictureRect;

/// The tuning panel's size in pixels at 1x.
pub const PANEL_SIZE: (u32, u32) = (PANEL_COLS as u32 * 8, PANEL_ROWS as u32 * 8);

/// A native game frame fits either panel and leaves a strip of the fight.
pub const MIN_SURFACE_SIZE: (u32, u32) = (
    sf_video::render::WIDTH as u32,
    sf_video::render::HEIGHT as u32,
);

pub(crate) fn to_cps_side(side: PanelSide) -> cps_host::panel::PanelSide {
    match side {
        PanelSide::Left => cps_host::panel::PanelSide::Left,
        PanelSide::Right => cps_host::panel::PanelSide::Right,
    }
}

pub(crate) fn from_cps_side(side: cps_host::panel::PanelSide) -> PanelSide {
    match side {
        cps_host::panel::PanelSide::Left => PanelSide::Left,
        cps_host::panel::PanelSide::Right => PanelSide::Right,
    }
}

pub fn panel_place(surface: (u32, u32), size: (u32, u32), side: PanelSide) -> ((i32, i32), u32) {
    cps_host::panel::panel_place(surface, size, to_cps_side(side))
}

pub fn beside_panel(rect: PictureRect, surface_width: u32, side: PanelSide) -> PictureRect {
    cps_host::panel::beside_panel(rect, surface_width, to_cps_side(side))
}

/// Wrapper over [`cps_host::panel::PanelLayer`] accepting `sf_engine::front::Panel`.
pub struct PanelLayer(cps_host::panel::PanelLayer);

impl PanelLayer {
    pub fn new(device: &wgpu::Device, target: wgpu::TextureFormat) -> PanelLayer {
        PanelLayer(cps_host::panel::PanelLayer::new(device, target))
    }

    pub fn side(&self) -> PanelSide {
        from_cps_side(self.0.side())
    }

    pub fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, panel: &Panel) {
        let converted = cps_host::panel::Panel {
            side: to_cps_side(panel.side),
            width: panel.width,
            height: panel.height,
            argb: panel.argb.clone(),
        };
        self.0.upload(device, queue, &converted);
    }

    pub fn size(&self) -> (u32, u32) {
        self.0.size()
    }

    pub fn place(&self, queue: &wgpu::Queue, surface: (u32, u32)) {
        self.0.place(queue, surface);
    }

    pub fn draw(&self, encoder: &mut wgpu::CommandEncoder, view: &wgpu::TextureView) {
        self.0.draw(encoder, view);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::picture::picture_rect;
    use sf_engine::front::moves::{MOVES_COLS, MOVES_ROWS};
    use sf_engine::front::settings::Aspect;

    #[test]
    fn moves_are_readable_and_inside_supported_windows() {
        let size = ((MOVES_COLS * 8) as u32, (MOVES_ROWS * 8) as u32);
        for (surface, minimum_scale) in [
            (MIN_SURFACE_SIZE, 1),
            ((768, 672), 2),
            ((896, 672), 2),
            ((1920, 1080), 3),
            ((3200, 2000), 6),
        ] {
            let ((x, y), scale) = panel_place(surface, size, PanelSide::Left);
            assert!(scale >= minimum_scale);
            assert!(x >= 0 && y >= 0);
            assert!(x as u32 + size.0 * scale <= surface.0);
            assert!(y as u32 + size.1 * scale <= surface.1);
            assert!(surface.0 - size.0 * scale >= surface.0 / 6);
        }
    }

    #[test]
    fn panel_placement_moves_picture_to_opposite_edge() {
        assert_eq!(panel_place((3200, 2000), PANEL_SIZE, PanelSide::Right), ((1920, 440), 5));
        let rect = beside_panel(picture_rect((3200, 2000), Aspect::True4x3), 3200, PanelSide::Right);
        assert_eq!((rect.origin, rect.size), ((0, 104), (2389, 1792)));
        let rect = beside_panel(picture_rect((3200, 2000), Aspect::True4x3), 3200, PanelSide::Left);
        assert_eq!((rect.origin, rect.size), ((811, 104), (2389, 1792)));
    }

    #[test]
    fn the_panel_is_drawn_sharp_over_the_look_with_the_picture_at_the_left() {
        use crate::look::{load, wanted_features, Look};
        use sf_video::render::{Frame, HEIGHT, WIDTH};
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN | wgpu::Backends::DX12,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        let Ok(adapter) = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())) else {
            eprintln!("skipping: no graphics adapter");
            return;
        };
        let mut limits = wgpu::Limits::default();
        limits.max_inter_stage_shader_variables = adapter.limits().max_inter_stage_shader_variables;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("panel test"),
            required_features: wanted_features() & adapter.features(),
            required_limits: limits,
            ..wgpu::DeviceDescriptor::default()
        }))
        .expect("a device");
        let preset = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shaders/looks/arcade-cabinet.slangp");
        let chain = load(&preset, &device, &queue, &adapter.get_info()).expect("ARCADE CABINET loads");
        let format = wgpu::TextureFormat::Bgra8Unorm;
        let mut look = Look::new("arcade_cabinet", chain, &device, format);
        look.upload(&queue, &Frame { argb: vec![0xffc0_8040; WIDTH * HEIGHT] });
        let mut seed = 99u32;
        let panel = Panel {
            side: PanelSide::Right,
            width: PANEL_SIZE.0 as usize,
            height: PANEL_SIZE.1 as usize,
            argb: (0..PANEL_SIZE.0 * PANEL_SIZE.1)
                .map(|_| {
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    0xff00_0000 | (seed >> 8)
                })
                .collect(),
        };
        let mut layer = PanelLayer::new(&device, format);
        layer.upload(&device, &queue, &panel);
        let (w, h) = (832u32, 500u32);
        layer.place(&queue, (w, h));
        let rect = beside_panel(picture_rect((w, h), Aspect::True4x3), w, PanelSide::Right);
        assert_eq!((rect.origin, rect.size), ((0, 26), (597, 448)));
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("target"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("readback"),
            size: u64::from(w * h * 4),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        look.draw(&device, &queue, &mut encoder, &view, rect).expect("the look draws");
        layer.draw(&mut encoder, &view);
        encoder.copy_texture_to_buffer(
            target.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: Some(h) },
            },
            target.size(),
        );
        queue.submit([encoder.finish()]);
        readback.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("map the readback"));
        device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None }).unwrap();
        let bytes = readback.slice(..).get_mapped_range().expect("the mapped readback").to_vec();
        let at = |x: u32, y: u32| {
            let i = ((y * w + x) * 4) as usize;
            u32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], 0xff])
        };
        let ((px, py), scale) = panel_place((w, h), PANEL_SIZE, PanelSide::Right);
        assert_eq!(((px, py), scale), ((576, 138), 1));
        let (mut wrong, mut lit_left, mut stray) = (0, 0, 0);
        for y in 0..h {
            for x in 0..w {
                let (dx, dy) = (x as i32 - px, y as i32 - py);
                let in_panel = dx >= 0 && dy >= 0 && (dx as u32) < PANEL_SIZE.0 && (dy as u32) < PANEL_SIZE.1;
                let in_picture = x < 597 && (26..26 + 448).contains(&y);
                if in_panel {
                    wrong += usize::from(at(x, y) != panel.argb[(dy as u32 * PANEL_SIZE.0 + dx as u32) as usize]);
                } else if in_picture {
                    lit_left += usize::from(x < 117 && at(x, y) != 0xff00_0000);
                } else {
                    stray += usize::from(at(x, y) != 0xff00_0000);
                }
            }
        }
        assert_eq!(wrong, 0, "every panel pixel is the panel's own");
        assert!(lit_left > 117 * 448 / 2, "the picture starts at the left edge ({lit_left} lit left of x = 117)");
        assert_eq!(stray, 0, "black outside the picture and the panel");
    }
}
