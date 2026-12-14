//! Contacts and sprite anchors for Definitive Overhaul's move effects.

use sf_video::callouts::Side;
use sf_video::move_effects::signature::{ImpactKind, ProjectileKind};
use sf_video::render::{HEIGHT, VISAREA_X, VISAREA_Y, WIDTH};

use super::{sext8, Bus, CAMERA, GAME_MODE};
use crate::combo::{class_of, level, Class};
use crate::config::RulesetPreset;
use crate::data_bank::{GROUND, SF2_SUPER_SLOT};
use crate::era::EraFamily;
use crate::fight_reader::{
    player_struct, FighterAccent, MoveEffectCues, SignatureFlight, SignatureImpact, FIGHTER_SLOTS,
};
use crate::roster::TournamentFighter;

mod bonus;
mod denjin;
mod kicks;
mod power;
mod roster;

const ZANEI: u8 = 0x29;

impl Bus<'_> {
    fn move_effects_enabled(&self) -> bool {
        self.preset == RulesetPreset::DefinitiveOverhaul && self.dramatic_rules().is_none()
    }

    /// A cue follows the style of the fighter that produces it, even when it
    /// lands on an opponent using a different style.
    pub(crate) fn move_effects_for(&self, player_struct: u32) -> bool {
        self.move_effects_enabled()
            && self
                .era_state(player_struct)
                .is_some_and(|fighter| fighter.style.family != EraFamily::Sf1987)
    }

    fn effect_fighter(&self, side: Side) -> Option<u16> {
        let entity = self.rw(player_struct(side, self.rb(GAME_MODE)) + 0x10);
        (FIGHTER_SLOTS[..2].contains(&entity) && matches!(self.eb(entity, 8), 1 | 2 | 8))
            .then_some(entity)
    }

    fn effect_fighter_side(&self, entity: u16) -> Option<usize> {
        Side::BOTH
            .into_iter()
            .position(|side| self.effect_fighter(side) == Some(entity))
    }

    /// Measure the bottom of the presented pose against the shared stage floor.
    fn pose_above_floor(&self, entity: u16) -> bool {
        let cell = if self.is_big(entity) { 32 } else { 16 };
        let bottom =
            i32::from(self.ew(entity, 4) as i16) + (i32::from(self.eb(entity, 0xc)) + 1) * cell;
        bottom < GROUND - 4
    }

    pub(crate) fn begin_move_effects(&mut self, in_fight: bool) -> [Option<bool>; 2] {
        let native_sparks = self.toggle_state.era.move_effects.native_sparks;
        let bison_bursts = self.toggle_state.era.move_effects.bison_bursts;
        self.toggle_state.era.move_effects = MoveEffectCues::default();
        if !self.move_effects_enabled() {
            return [None; 2];
        }
        self.toggle_state.era.move_effects.native_sparks = native_sparks;
        self.toggle_state.era.move_effects.bison_bursts = bison_bursts;
        if !in_fight {
            return [None; 2];
        }
        Side::BOTH.map(|side| {
            self.effect_fighter(side)
                .filter(|&entity| self.move_effects_for(self.el(entity, 0x38)))
                .map(|entity| self.pose_above_floor(entity))
        })
    }

    pub(crate) fn finish_move_effects(&mut self, in_fight: bool, settling_knockout: bool, before: [Option<bool>; 2]) {
        let capes = if self.move_effects_enabled() { self.throw_capes() } else { [None; 2] };
        if !self.move_effects_enabled() || !(in_fight || settling_knockout) {
            // Before the fight loop only an intro's cape is drawn.
            let camera = i32::from(self.rw(CAMERA));
            let camera_x = if *self.flip_screen { -camera } else { camera };
            self.toggle_state.era.move_effects = MoveEffectCues { capes, camera_x, ..MoveEffectCues::default() };
            self.toggle_state.era.pending_slam_dust = [false; 2];
            return;
        }
        let mut cues = self.toggle_state.era.move_effects;
        cues.capes = capes;
        let camera = i32::from(self.rw(CAMERA));
        let flipped = *self.flip_screen;
        cues.camera_x = if flipped { -camera } else { camera };
        if !in_fight {
            // Keep replacements for native slots that are still alive while the
            // wrapper finishes the existing sparks. Only new slam dust is drawn.
            cues = MoveEffectCues {
                slam_dust: cues.slam_dust,
                native_sparks: cues.native_sparks,
                camera_x: cues.camera_x,
                ..MoveEffectCues::default()
            };
        }
        for side in Side::BOTH {
            let index = side.index();
            let entity = self.effect_fighter(side);
            if !entity.is_some_and(|entity| self.eb(entity, 0xa) >= 0x30) {
                self.toggle_state.era.pending_slam_dust[index] = false;
            }
            if !in_fight {
                continue;
            }
            cues.sf3_parry[index] =
                cues.sf3_parry[index].map(|(x, y)| self.effect_screen_point(x - camera, y));
            let Some(entity) = entity else {
                continue;
            };
            let cx = i32::from(self.center_x(entity) as i16);
            let cy = i32::from(self.center_y(entity) as i16);
            let facing_left = self.eb(entity, 0x37) & 4 != 0;
            let (x, y) = self.effect_screen_point(cx, cy);
            cues.fighter_anchors[index] = Some((x, y, facing_left ^ flipped));
            if !self.move_effects_for(self.el(entity, 0x38)) {
                continue;
            }
            if before[index] == Some(true) && !self.pose_above_floor(entity)
                && self.eb(entity, 0xa) < 0x30 && cues.slam_dust[index].is_none()
            {
                cues.landing[index] = Some(self.effect_screen_point(cx, GROUND - 1));
            }
            if let Some((dx, dy)) = self.ken_fire_anchor(entity) {
                let (x, y) =
                    self.effect_screen_point(cx + if facing_left { -dx } else { dx }, cy + dy);
                cues.ken_fire[index] = Some((x, y, facing_left ^ flipped));
            }
            self.collect_denjin_fighter(&mut cues, index, entity);
            cues.accents[index] = self.collect_accent(entity);
            // Zan'ei's opening advance is invulnerable; its palm strikes clear that bit.
            cues.zanei_rush[index] = self.is_zanei(entity) && self.eb(entity, 0xf) & 0x08 != 0;
        }
        if in_fight {
            cues.floor = self.collect_floor(flipped);
        }
        for (index, spark) in cues.native_sparks.iter_mut().enumerate() {
            *spark &= self.eb(0x100 + 0x40 * index as u16, 8) != 0;
        }
        let bison_bursts = std::mem::take(&mut cues.bison_bursts);
        for (index, kind) in self
            .toggle_state
            .era
            .signature_projectiles
            .into_iter()
            .enumerate()
        {
            let slot = 0x100 + 0x40 * index as u16;
            // M. Bison's Blast and Inferno strike unseen: his burst and
            // pillar are drawn over them (BC4b, #345).
            let kind = kind.or_else(|| {
                self.bison_strike_kind(slot).filter(|_| self.move_effects_for(self.el(slot, 0x20)))
            });
            let Some(kind) = kind.filter(|_| self.eb(slot, 8) != 0) else {
                continue;
            };
            // His Psycho Shot's ball takes the place of the Hadoken's tiles
            // it flies with.
            if kind == ProjectileKind::BisonShot {
                cues.native_sparks[index] = true;
            }
            let (x, y) = self.effect_centre(slot);
            let (x, y) = self.effect_screen_point(i32::from(x as i16), i32::from(y as i16));
            let flip = (self.ew(slot, 2) & 0x100 != 0) ^ flipped;
            cues.signature_flights[index] = Some(SignatureFlight { kind, x, y, flip });
        }
        // His Blast or Inferno strike that hit turned into its spark: the
        // burst or pillar burns on, under the spark, for the active frames
        // it had left ([`Self::keep_bison_burst`]).
        for (index, burst) in bison_bursts.into_iter().enumerate() {
            let Some((flight, left)) = burst.filter(|&(_, left)| left > 0) else { continue };
            if cues.signature_flights[index].is_some() {
                continue;
            }
            let x = flight.x - cues.camera_x;
            cues.signature_flights[index] = Some(SignatureFlight { x, ..flight });
            cues.bison_bursts[index] = Some((flight, left - 1));
        }
        // Contacts are captured before a projectile can transform or the camera can move.
        for impact in cues
            .signature_impacts
            .iter_mut()
            .chain(&mut cues.melee_hits)
            .chain(&mut cues.zanei_hits)
            .chain(&mut cues.drive_impact_contacts)
            .chain(&mut cues.slam_dust)
            .flatten()
        {
            let (x, y) = self.effect_screen_point(impact.world_x - camera, impact.y);
            impact.world_x = x + cues.camera_x;
            impact.y = y;
            impact.flip ^= flipped;
        }
        self.toggle_state.era.move_effects = cues;
    }

    /// The capes thrown this frame (BC9, #35): a side playing the table of
    /// the roster fighter whose cape the bank holds (M. Bison's, at his
    /// roster slot) throws it on the first frame his intro
    /// (move 0) shows the pose it leaves his hand on, from where his throw
    /// pose holds it. Each round's intro throws it once.
    fn throw_capes(&mut self) -> [Option<SignatureImpact>; 2] {
        let mut out = [None; 2];
        let Some(cape) = self.data_bank.and_then(|bank| bank.cape()) else {
            return out;
        };
        let table = crate::data_bank::roster_table_address(cape.fighter);
        let camera = i32::from(self.rw(CAMERA));
        let camera_x = if *self.flip_screen { -camera } else { camera };
        for side in Side::BOTH {
            let index = side.index();
            let Some(entity) = self.effect_fighter(side) else { continue };
            let ps = self.el(entity, 0x38);
            if self.rl(ps + 0x12) != table || self.eb(entity, 0xa) != 0 {
                continue;
            }
            // The grid's first entry: the pose's first code, or facing left
            // the end of its first row.
            let span = u16::from(self.eb(entity, 0xd)) << u8::from(self.is_big(entity));
            let first = self.ew(entity, 0);
            if first != cape.release && first != cape.release.wrapping_add(span) {
                self.toggle_state.era.cape_thrown[index] = false;
                continue;
            }
            if std::mem::replace(&mut self.toggle_state.era.cape_thrown[index], true) || !self.move_effects_for(ps) {
                continue;
            }
            let facing_left = self.eb(entity, 0x37) & 4 != 0;
            let (dx, dy) = (i32::from(cape.from_centre.0), i32::from(cape.from_centre.1));
            let cx = i32::from(self.center_x(entity) as i16) + if facing_left { -dx } else { dx };
            let cy = i32::from(self.center_y(entity) as i16) + dy;
            let (x, y) = self.effect_screen_point(cx, cy);
            out[index] = Some(SignatureImpact {
                kind: ImpactKind::BisonCape,
                world_x: x + camera_x,
                y,
                flip: facing_left ^ *self.flip_screen,
            });
        }
        out
    }

    /// Keep the attacker's style until the victim reaches the mat.
    pub(super) fn arm_slam_dust(&mut self, source: u32, victim: u16) {
        if !self.move_effects_enabled() {
            return;
        }
        let Some(side) = self.effect_fighter_side(victim) else { return };
        self.toggle_state.era.pending_slam_dust[side] = self.move_effects_for(source);
    }

    pub(super) fn finish_slam_dust(&mut self, victim: u16) {
        if !self.move_effects_enabled() {
            return;
        }
        let Some(side) = self.effect_fighter_side(victim) else { return };
        if std::mem::take(&mut self.toggle_state.era.pending_slam_dust[side]) {
            let (world_x, y) = self.contact_point(self.center_x(victim), (GROUND - 1) as u16);
            self.toggle_state.era.move_effects.slam_dust[side] = Some(SignatureImpact {
                kind: ImpactKind::SlamDust, world_x, y, flip: false,
            });
        }
    }

    fn collect_accent(&self, entity: u16) -> Option<FighterAccent> {
        self.collect_kick_effects(entity)
            .or_else(|| self.collect_roster_effect(entity))
            .or_else(|| self.collect_bonus_effect(entity))
            .or_else(|| self.collect_power_effect(entity))
    }

    fn move_accent_anchor(&self, entity: u16, dx: i32, dy: i32) -> (i32, i32, bool) {
        let facing_left = self.ew(entity, 2) & 0x100 != 0;
        let cx = i32::from(self.center_x(entity) as i16);
        let cy = i32::from(self.center_y(entity) as i16);
        let (x, y) = self.effect_screen_point(cx + if facing_left { -dx } else { dx }, cy + dy);
        (x, y, facing_left ^ *self.flip_screen)
    }

    fn attack_accent_anchor(&self, entity: u16) -> (i32, i32, bool) {
        // The stored attack-box x offset already reflects the fighter's facing.
        let x = self
            .center_x(entity)
            .wrapping_add(sext8(self.eb(entity, 0x24)));
        let y = self
            .center_y(entity)
            .wrapping_sub(sext8(self.eb(entity, 0x22)));
        let (x, y) = self.effect_screen_point(i32::from(x as i16), i32::from(y as i16));
        (x, y, (self.ew(entity, 2) & 0x100 != 0) ^ *self.flip_screen)
    }

    pub(crate) fn signature_projectile_kind(&self, ps: u32, move_id: u8) -> Option<ProjectileKind> {
        if !self.move_effects_for(ps) {
            return None;
        }
        if self.mark_denjin_projectile(ps, move_id) {
            return Some(ProjectileKind::Denjin);
        }
        if self.is_geki_shuriken(ps, move_id) {
            return Some(ProjectileKind::GekiShuriken);
        }
        if self.is_bison_shot(ps, move_id) {
            return Some(ProjectileKind::BisonShot);
        }
        self.power_projectile(ps, move_id)
    }

    pub(crate) fn record_signature_projectile_contact(&mut self, slot: u16) {
        let Some(index) = crate::era_fight::projectile_index(slot) else {
            return;
        };
        let Some(&Some(kind)) = self.toggle_state.era.signature_projectiles.get(index) else {
            return;
        };
        let kind = match kind {
            ProjectileKind::Denjin => ImpactKind::Denjin,
            ProjectileKind::TigerCannon => ImpactKind::TigerCannon,
            ProjectileKind::GekiShuriken => ImpactKind::GekiShuriken,
            ProjectileKind::Shinku => ImpactKind::Shinku,
            ProjectileKind::Metsu => ImpactKind::Metsu,
            ProjectileKind::Shakunetsu => ImpactKind::Shakunetsu,
            // His Psycho Shot breaks up in the heavy hit's spark; his Blast
            // and Inferno strikes have no signature of their own.
            ProjectileKind::BisonShot => ImpactKind::HeavyHit,
            ProjectileKind::BisonBlast | ProjectileKind::BisonInferno => return,
        };
        self.record_signature_impact(slot, index, kind);
    }

    pub(super) fn record_demon_spark(&mut self, owner: u32, slot: u16) {
        if self.move_effects_for(owner) {
            if let Some(index) = crate::era_fight::projectile_index(slot) {
                self.record_signature_impact(slot, index, ImpactKind::Satsui);
            }
        }
    }

    fn record_signature_impact(&mut self, slot: u16, index: usize, kind: ImpactKind) {
        let (x, y) = self.effect_centre(slot);
        let (world_x, y) = self.contact_point(x, y);
        let flip = self.ew(slot, 2) & 0x100 != 0;
        self.toggle_state.era.move_effects.signature_impacts[index] = Some(SignatureImpact {
            kind,
            world_x,
            y,
            flip,
        });
    }

    pub(crate) fn projectile_hit_spark(
        &self,
        owner: u32,
        move_id: u8,
        strength: u8,
    ) -> Option<ImpactKind> {
        self.move_effects_for(owner).then(|| {
            let strength = if move_id >= 0x29 { 3 } else { strength };
            hit_spark(strength)
        })
    }

    pub(super) fn projectile_spark(&self, slot: u16) -> Option<ImpactKind> {
        let index = crate::era_fight::projectile_index(slot)?;
        self.toggle_state.era.projectile_sparks[index]
    }

    pub(super) fn record_projectile_hit_spark(
        &mut self,
        slot: u16,
        spark: Option<ImpactKind>,
        transformed: bool,
    ) {
        let Some(index) = crate::era_fight::projectile_index(slot) else {
            return;
        };
        let has_signature = self.toggle_state.era.move_effects.signature_impacts[index].is_some();
        if let Some(kind) = spark.filter(|_| !has_signature) {
            self.record_signature_impact(slot, index, kind);
        }
        if transformed && (has_signature || spark.is_some()) {
            self.hide_move_effect_spark(Some(slot));
        }
    }

    fn is_zanei(&self, entity: u16) -> bool {
        let slot = self.eb(entity, 0xa);
        self.era_state(self.el(entity, 0x38)).is_some_and(|era| {
            era.fighter == Some(TournamentFighter::Gen)
                && ((era.is_alpha() && slot == ZANEI && era.alpha_super_level(slot) != 0)
                    || (era.is_sf4()
                        && matches!(slot, ZANEI | 0x2a)
                        && era.alpha_move_active(slot))
                    || (era.what_if_active()
                        && matches!(
                            era.style.family,
                            EraFamily::Sf2 | EraFamily::Sf3 | EraFamily::Sf5 | EraFamily::Sf6
                        )
                        && slot == ZANEI
                        && era.alpha_move_active(slot)))
        })
    }

    pub(super) fn record_zanei_hit(&mut self, attacker: u16) {
        if !self.move_effects_for(self.el(attacker, 0x38)) || !self.is_zanei(attacker) {
            return;
        }
        let Some(side) = self.effect_fighter_side(attacker) else {
            return;
        };
        let x = self
            .center_x(attacker)
            .wrapping_add(sext8(self.eb(attacker, 0x24)));
        let y = self
            .center_y(attacker)
            .wrapping_sub(sext8(self.eb(attacker, 0x22)));
        let (world_x, y) = self.contact_point(x, y);
        let flip = self.ew(attacker, 2) & 0x100 != 0;
        self.toggle_state.era.move_effects.zanei_hits[side] = Some(SignatureImpact {
            kind: ImpactKind::Zanei,
            world_x,
            y,
            flip,
        });
    }

    pub(super) fn effect_screen_point(&self, x: i32, y: i32) -> (i32, i32) {
        let x = x - VISAREA_X as i32;
        let y = y - VISAREA_Y as i32;
        if *self.flip_screen {
            (WIDTH as i32 - 1 - x, HEIGHT as i32 - 1 - y)
        } else {
            (x, y)
        }
    }

    fn contact_point(&self, x: u16, y: u16) -> (i32, i32) {
        (
            i32::from(x as i16) + i32::from(self.rw(CAMERA)),
            i32::from(y as i16),
        )
    }

    /// Keep drawing M. Bison's Blast or Inferno strike in effect slot `s`
    /// (centred at `centre`) for the `left` frames of it to come, the one
    /// that hit included, once the hit has turned it into its spark (BC4b,
    /// #345).
    pub(super) fn keep_bison_burst(&mut self, s: u16, kind: ProjectileKind, left: u8, centre: (u16, u16)) {
        let Some(index) = crate::era_fight::projectile_index(s) else { return };
        let camera = i32::from(self.rw(CAMERA));
        let flipped = *self.flip_screen;
        let camera_x = if flipped { -camera } else { camera };
        let (x, y) = self.effect_screen_point(i32::from(centre.0 as i16), i32::from(centre.1 as i16));
        let flip = (self.ew(s, 2) & 0x100 != 0) ^ flipped;
        let flight = SignatureFlight { kind, x: x + camera_x, y, flip };
        self.toggle_state.era.move_effects.bison_bursts[index] = Some((flight, left));
    }

    pub(super) fn hide_move_effect_spark(&mut self, slot: Option<u16>) {
        if let Some(index) = slot.and_then(crate::era_fight::projectile_index) {
            self.toggle_state.era.move_effects.native_sparks[index] = true;
        }
    }

    pub(super) fn spawn_melee_hit_effect(&mut self, attacker: u16, template: u32) {
        let slot = self.spawn_contact_effect(attacker, template, false);
        let owner = self.el(attacker, 0x38);
        if !self.move_effects_for(owner) {
            return;
        }
        let Some(side) = self.effect_fighter_side(attacker) else {
            return;
        };
        if self.has_drive_impact_contact(attacker) || self.is_zanei(attacker) {
            self.hide_move_effect_spark(slot);
            return;
        }
        let move_id = self.eb(attacker, 0xa);
        let strength = level(self.eb(attacker, 0x34));
        let era = self.era_state(owner);
        let kind = if era.is_some_and(|era| {
            era.alpha_super_level(move_id) != 0 || (era.is_sf2() && move_id == SF2_SUPER_SLOT)
        }) {
            ImpactKind::HeavyHit
        } else if era.is_some_and(|era| era.alpha_move_active(move_id)) {
            hit_spark(strength)
        } else {
            match class_of(move_id, strength) {
                Class::Light | Class::Jump(1) => ImpactKind::LightHit,
                Class::Heavy | Class::Sweep | Class::Jump(3) => ImpactKind::HeavyHit,
                Class::Special => hit_spark(strength),
                _ => ImpactKind::MediumHit,
            }
        };
        let (x, y) = slot.map_or_else(
            || {
                let x = self
                    .center_x(attacker)
                    .wrapping_add(sext8(self.eb(attacker, 0x24)));
                let y = self
                    .center_y(attacker)
                    .wrapping_sub(sext8(self.eb(attacker, 0x22)));
                (x, y)
            },
            |slot| self.effect_centre(slot),
        );
        let (world_x, y) = self.contact_point(x, y);
        let flip = self.ew(attacker, 2) & 0x100 != 0;
        self.toggle_state.era.move_effects.melee_hits[side] = Some(SignatureImpact {
            kind,
            world_x,
            y,
            flip,
        });
        self.hide_move_effect_spark(slot);
    }

    pub(crate) fn record_sf3_parry(&mut self, side: usize, contact: (u16, u16)) {
        if side < 2 && self.move_effects_for(player_struct(Side::BOTH[side], self.rb(GAME_MODE))) {
            let point = self.contact_point(contact.0, contact.1);
            self.toggle_state.era.move_effects.sf3_parry[side] = Some(point);
        }
    }

    fn ken_fire_anchor(&self, entity: u16) -> Option<(i32, i32)> {
        let era = self.era_state(self.el(entity, 0x38))?;
        if era.fighter != Some(TournamentFighter::Ken) {
            return None;
        }
        let slot = self.eb(entity, 0xa);
        let eligible = match (era.style.family, slot) {
            (EraFamily::SfZ, 0x19) if era.is_alpha() => level(self.eb(entity, 0x34)) == 3,
            // The shared Shoryureppa / Shinryu Reppa finisher uses this strike entry.
            (EraFamily::SfZ, SF2_SUPER_SLOT) if era.is_alpha() => {
                era.alpha_super_level(SF2_SUPER_SLOT) == 3 && self.el(entity, 0x28) == 0x45f04
            }
            (EraFamily::Sf6, 0x2b) => {
                era.alpha_move_active(slot) && self.el(entity, 0x28) == 0x45f04
            }
            _ => false,
        };
        if !eligible {
            return None;
        }
        // Measured from the two 1987 fist poses, both reused by the banked finisher.
        // A flipped 32 px grid starts at its right-hand column's tile code.
        match (self.ew(entity, 0) & !2, self.eb(entity, 0xc)) {
            (0x0d04, 2) => Some((25, -28)),
            (0x0c8c, 3) => Some((8, -50)),
            _ => None,
        }
    }

    pub(super) fn record_ken_burn(&mut self, attacker: u16, defender: u16) {
        if self.move_effects_for(self.el(attacker, 0x38))
            && self.ken_fire_anchor(attacker).is_some()
        {
            if let Some(side) = self.effect_fighter_side(defender) {
                self.toggle_state.era.move_effects.ken_burn[side] = true;
            }
        }
    }
}

fn hit_spark(strength: u8) -> ImpactKind {
    match strength {
        1 => ImpactKind::LightHit,
        2 => ImpactKind::MediumHit,
        _ => ImpactKind::HeavyHit,
    }
}
