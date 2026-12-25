//! Where the picture goes in the window: the 384x224 frame at the largest
//! whole-number scale that fits, centred on black. Pure.

use sf_video::render::{HEIGHT, WIDTH};

/// The picture's place in a window, in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PictureRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// The largest whole-number scale at which the picture fits `width` x
/// `height` (at least 1, so a tiny window still shows a corner of it).
pub fn fit_scale(width: u32, height: u32) -> u32 {
    (width / WIDTH as u32).min(height / HEIGHT as u32).max(1)
}

/// The picture at [`fit_scale`], centred in the window.
pub fn picture_rect(width: u32, height: u32) -> PictureRect {
    let scale = fit_scale(width, height);
    let (w, h) = (WIDTH as u32 * scale, HEIGHT as u32 * scale);
    PictureRect {
        x: width.saturating_sub(w) / 2,
        y: height.saturating_sub(h) / 2,
        width: w,
        height: h,
    }
}

/// The window scale to open at: `scale` from the config, or with 0 the
/// largest that fits a screen of `screen` pixels, leaving room for the
/// window's frame and the taskbar.
pub fn window_scale(scale: u32, screen: Option<(u32, u32)>) -> u32 {
    if scale > 0 {
        return scale;
    }
    match screen {
        Some((w, h)) => fit_scale(w.saturating_sub(64), h.saturating_sub(128)),
        None => 3,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_picture_takes_the_largest_whole_scale_that_fits_centred() {
        assert_eq!(fit_scale(384, 224), 1);
        assert_eq!(fit_scale(1920, 1080), 4);
        assert_eq!(fit_scale(2560, 1440), 6);
        assert_eq!(fit_scale(100, 100), 1);
        assert_eq!(
            picture_rect(1920, 1080),
            PictureRect { x: 192, y: 92, width: 1536, height: 896 }
        );
        assert_eq!(picture_rect(768, 448), PictureRect { x: 0, y: 0, width: 768, height: 448 });
    }

    #[test]
    fn scale_0_opens_the_largest_window_that_fits_the_screen() {
        assert_eq!(window_scale(2, Some((1920, 1080))), 2);
        assert_eq!(window_scale(0, Some((1920, 1080))), 4);
        assert_eq!(window_scale(0, Some((1366, 768))), 2);
        assert_eq!(window_scale(0, None), 3);
    }
}
