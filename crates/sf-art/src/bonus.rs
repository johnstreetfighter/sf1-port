//! Bonus Challengers in the art pipeline (spec #26, BC9).
//!
//! A Bonus Challenger such as M. Bison has no ROM art and no ROM palette, so
//! the tools cannot take his pens from a real fight. His file,
//! `art/bonus/<name>.json`, gives them:
//!
//! ```json
//! { "fighter": "bison", "host": "sagat", "pens": ["#...", ... 15 colours] }
//! ```
//!
//! - **pens** are his 15 opaque colours, pen 0 to 14; pen 15 stays
//!   transparent. Palette RAM is 12-bit (`xRGB_444`), so each colour must be
//!   one the hardware can show: every channel a doubled hex digit (`#cc2233`).
//! - **host** is the ROM fighter whose place he takes on the review page: the
//!   fight frame is the host's, with the host's palette slot holding his pens.

use std::path::Path;

use serde::Deserialize;
use sf_engine::roster::TournamentFighter;

/// A Bonus Challenger's art file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bonus {
    pub name: String,
    pub host: TournamentFighter,
    /// His 16 pens (ARGB); pen 15 is transparent.
    pub colours: [u32; 16],
}

#[derive(Deserialize)]
struct File {
    fighter: String,
    host: String,
    pens: Vec<String>,
}

/// `#rrggbb` as opaque ARGB, refused unless 12-bit.
fn colour(text: &str) -> Result<u32, String> {
    let hex = text.strip_prefix('#').filter(|h| h.len() == 6).ok_or_else(|| format!("{text}: not #rrggbb"))?;
    let v = u32::from_str_radix(hex, 16).map_err(|_| format!("{text}: not #rrggbb"))?;
    for shift in [16, 8, 0] {
        let c = (v >> shift) & 0xff;
        if c >> 4 != c & 0xf {
            return Err(format!("{text}: palette RAM is 12-bit, so each channel must be a doubled digit"));
        }
    }
    Ok(0xff00_0000 | v)
}

impl Bonus {
    /// Parse a Bonus Challenger's file.
    pub fn parse(text: &str) -> Result<Bonus, String> {
        let f: File = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if f.pens.len() != 15 {
            return Err(format!("{}: {} pens, not 15", f.fighter, f.pens.len()));
        }
        let host = TournamentFighter::from_name(&f.host)?;
        let mut colours = [0u32; 16];
        for (pen, text) in f.pens.iter().enumerate() {
            colours[pen] = colour(text).map_err(|e| format!("{} pen {pen}: {e}", f.fighter))?;
        }
        Ok(Bonus { name: f.fighter.to_ascii_lowercase(), host, colours })
    }

    /// `art/bonus/<name>.json` under `art`.
    pub fn load(art: &Path, name: &str) -> Result<Bonus, String> {
        let path = art.join("bonus").join(format!("{}.json", name.to_ascii_lowercase()));
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let bonus = Bonus::parse(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        if bonus.name != name.to_ascii_lowercase() {
            return Err(format!("{}: names {}, not {name}", path.display(), bonus.name));
        }
        Ok(bonus)
    }

    /// His pens as palette RAM words (`xRGB_444`), pen 15 left as the host's.
    pub fn words(&self) -> [u16; 15] {
        std::array::from_fn(|pen| {
            let c = self.colours[pen];
            ((((c >> 20) & 0xf) << 8) | (((c >> 12) & 0xf) << 4) | ((c >> 4) & 0xf)) as u16
        })
    }

    /// Write his pens over sprite palette `slot` in palette RAM.
    pub fn paint(&self, paletteram: &mut [u8], slot: u16) {
        let base = (512 + slot as usize * 16) * 2;
        for (pen, w) in self.words().iter().enumerate() {
            paletteram[base + pen * 2..base + pen * 2 + 2].copy_from_slice(&w.to_be_bytes());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PENS: &str = r##"["#000000","#111111","#222222","#333333","#444444","#555555","#666666","#777777","#888888","#999999","#aaaaaa","#bbbbbb","#cc2233","#dddddd","#eeeeee"]"##;

    #[test]
    fn parses_twelve_bit_pens_and_paints_them() {
        let b = Bonus::parse(&format!(r#"{{"fighter":"Bison","host":"sagat","pens":{PENS}}}"#)).unwrap();
        assert_eq!(b.name, "bison");
        assert_eq!(b.host, TournamentFighter::Sagat);
        assert_eq!(b.colours[12], 0xffcc2233);
        assert_eq!(b.words()[12], 0x0c23);
        let mut ram = vec![0u8; 2048];
        b.paint(&mut ram, 2);
        let at = (512 + 2 * 16 + 12) * 2;
        assert_eq!(&ram[at..at + 2], &[0x0c, 0x23]);
        assert_eq!(&ram[at + 6..at + 8], &[0, 0], "pen 15 is left alone");
    }

    #[test]
    fn refuses_colours_the_hardware_cannot_show() {
        let bad = PENS.replace("#cc2233", "#cd2233");
        let e = Bonus::parse(&format!(r#"{{"fighter":"bison","host":"sagat","pens":{bad}}}"#)).unwrap_err();
        assert!(e.contains("12-bit"), "{e}");
    }
}
