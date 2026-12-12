//! Fighter-attached effects for the Overhaul preview.

use crate::compositor::IndexedSprite;

use super::{bonus::bonus_accent, kicks::kick_accent, power::power_accent, roster::roster_accent};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccentKind {
    JaguarKick,
    JaguarRevolver,
    JaguarRise,
    ShippuKick,
    ShippuSpiral,
    DragonlashFlame,
    Shinryuken,
    GurenSweep,
    BirdieRush,
    BirdieSuper,
    /// Birdie's Break Time snacks (ES12, #17), held by his chin and at his
    /// mouth, each with his fist drawn over it.
    BirdieDonut,
    BirdieDonutBitten,
    BirdieCan,
    BirdieCanTipped,
    BirdieBanana,
    BirdieBananaPeeled,
    /// His Break Time leftovers on the floor (#279): the peel lying flat
    /// and the can rolling on its side.
    BirdieFloorPeel,
    BirdieFloorCan,
    EagleStrike,
    EagleSuper,
    RetsuKick,
    RetsuKiai,
    LeePalm,
    MikePunch,
    JoeKick,
    GekiShuriken,
    GekiShurikenImpact,
    GekiVanish,
    SatsuiGlide,
    SatsuiImpact,
    /// M. Bison's Psycho Crusher flame round his torpedo (BC9, #35).
    BisonCrusher,
    /// The same flame turned upside down with his spinning torpedo.
    BisonCrusherTurned,
    ShinRise,
    MetsuRise,
    TigerKnee,
    TigerRise,
    DriveImpact,
    DriveImpactSwing,
    DriveRush,
    FocusInk,
}

pub fn accent_frame(kind: AccentKind, age: u8, x: i32, y: i32, flip: bool) -> Vec<IndexedSprite> {
    use AccentKind::*;

    match kind {
        JaguarKick | JaguarRevolver | JaguarRise | ShippuKick | ShippuSpiral | DragonlashFlame
        | Shinryuken | GurenSweep => kick_accent(kind, age, x, y, flip),
        BirdieRush | BirdieSuper | BirdieDonut | BirdieDonutBitten | BirdieCan | BirdieCanTipped
        | BirdieBanana | BirdieBananaPeeled | BirdieFloorPeel | BirdieFloorCan | EagleStrike | EagleSuper | RetsuKick | RetsuKiai | LeePalm
        | MikePunch | JoeKick => roster_accent(kind, age, x, y, flip),
        GekiShuriken | GekiShurikenImpact | GekiVanish | SatsuiGlide | SatsuiImpact | BisonCrusher
        | BisonCrusherTurned => {
            bonus_accent(kind, age, x, y, flip)
        }
        ShinRise | MetsuRise | TigerKnee | TigerRise | DriveImpact | DriveImpactSwing
        | DriveRush | FocusInk => power_accent(kind, age, x, y, flip),
    }
}
