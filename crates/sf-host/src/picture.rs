//! Re-export shim over `cps_host::picture` (ADR 0060).

use sf_engine::front::settings::Aspect;

pub use cps_host::picture::PictureRect;

pub(crate) fn to_cps_aspect(aspect: Aspect) -> cps_host::picture::Aspect {
    match aspect {
        Aspect::True4x3 => cps_host::picture::Aspect::True4x3,
        Aspect::Integer4x3 => cps_host::picture::Aspect::Integer4x3,
        Aspect::Square => cps_host::picture::Aspect::Square,
        Aspect::Fill => cps_host::picture::Aspect::Fill,
    }
}

pub fn fit_scale(monitor: Option<(u32, u32)>, aspect: Aspect) -> u32 {
    cps_host::picture::fit_scale(monitor, to_cps_aspect(aspect))
}

pub fn picture_width(scale: u32, aspect: Aspect) -> u32 {
    cps_host::picture::picture_width(scale, to_cps_aspect(aspect))
}

pub fn picture_rect(surface: (u32, u32), aspect: Aspect) -> PictureRect {
    cps_host::picture::picture_rect(surface, to_cps_aspect(aspect))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sf_engine::front::settings::MAX_SCALE;
    use sf_video::render::HEIGHT;

    fn rect(surface: (u32, u32), aspect: Aspect) -> ((u32, u32), (i32, i32), u32) {
        let r = picture_rect(surface, aspect);
        (r.size, r.origin, r.scale)
    }

    #[test]
    fn common_resolutions_match_cps_host() {
        assert_eq!(rect((3200, 2000), Aspect::True4x3), ((2389, 1792), (405, 104), 8));
        assert_eq!(rect((3200, 2000), Aspect::Integer4x3), ((2304, 1792), (448, 104), 8));
        assert_eq!(rect((3200, 2000), Aspect::Square), ((3072, 1792), (64, 104), 8));
        assert_eq!(rect((1920, 1080), Aspect::Fill), ((1440, 1080), (240, 0), 4));
        assert_eq!(fit_scale(Some((3200, 2000)), Aspect::True4x3), 8);
        assert_eq!(fit_scale(Some((30000, 30000)), Aspect::Square), u32::from(MAX_SCALE));
        assert_eq!(rect((0, 0), Aspect::True4x3).2, 1);
    }

    #[test]
    fn always_centred_with_a_whole_vertical_scale() {
        for aspect in Aspect::ALL.into_iter().filter(|&a| a != Aspect::Fill) {
            for surface in [(3200, 2000), (1920, 1080), (2560, 1440), (3840, 2160), (1366, 768)] {
                let r = picture_rect(surface, aspect);
                assert_eq!(r.size.1, HEIGHT as u32 * r.scale);
                assert!(r.size.0 <= surface.0 && r.size.1 <= surface.1);
                if aspect != Aspect::True4x3 {
                    assert!(r.crisp());
                }
            }
        }
    }
}
