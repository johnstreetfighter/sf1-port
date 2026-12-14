//! M. Bison's SF1+ extras in play (BC4b, #345): the Psycho Shot (`236` +
//! a punch), the Psycho Blast (`236` + a kick), the Psycho Inferno (`214`
//! + a punch) and the Bison Warp (`623` or `421` + three punches or three
//! kicks). Their headers are his bank slot's ([`crate::data_bank::bison`]'s
//! `extras`); the strength byte (`+0x34`) picks the light and medium ones
//! from his command-normal area, as his Crusher's are picked.
//!
//! They come out where his command normals do: SF1+ (and every what-if
//! style); the 1987 style keeps his SF1 kit. His table's specials are all
//! charges, so the 1987 motion trackers are no use to him: each player
//! keeps the four motions here, made relative to his facing, and the
//! buttons the cabinet read this frame (three at once is the warp's).
//! Every other fighter's state stays at its default, so nothing of theirs
//! hashes differently.

use super::{sext8, Bus};
use crate::data_bank::bison::extras::{BLAST, INFERNO, SHOT, WARP_BACK, WARP_FORWARD};
use crate::data_bank::command_normals::CommandNormal;

/// The motions, relative to his facing (1 forward, 2 back, 4 down, 5
/// down-forward, 6 down-back): `236`, `214`, `623`, `421`.
const MOTIONS: [[u8; 3]; 4] = [[4, 5, 1], [4, 6, 2], [1, 4, 5], [2, 4, 6]];
const QUARTER_FORWARD: usize = 0;
const QUARTER_BACK: usize = 1;
const DRAGON_FORWARD: usize = 2;
const DRAGON_BACK: usize = 3;
/// Frames a finished motion waits for its button, within the tracker's
/// window.
const GRACE: u8 = 10;
/// The cabinet's buttons as the era styles read them: punches in bits 0
/// to 2, kicks in bits 3 to 5.
const PUNCHES: u8 = 0b000111;
const KICKS: u8 = 0b111000;
/// The 1987 strength tables of the punch and kick latches.
const PUNCH_LEVELS: u32 = 0x405b6;
/// The screen's ends in the fighters' coordinates: beyond the walls the
/// frame's clamp (`0x60` to `0x1a0` at the most) puts him back against.
const SCREEN_LEFT: i16 = 0x40;
const SCREEN_RIGHT: i16 = 0x1c0;
const KICK_LEVELS: u32 = 0x405be;

/// Each player's motions (stage, age) and buttons (this frame's, the last
/// frame's), by player slot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct BisonExtrasState {
    motions: [[[u8; 2]; 4]; 3],
    buttons: [[u8; 2]; 3],
}

crate::canonical::canonical_struct!(BisonExtrasState, "bison-extras/v1", { motions, buttons });

impl Bus<'_> {
    /// Whether `ps` plays M. Bison's table in a style with his extras, from
    /// a bank that holds them.
    fn bison_extras_on(&self, ps: u32) -> bool {
        self.bank_fighter(ps) == Some(super::command_normals::BISON)
            && self.command_normal_style(ps)
            && self.data_bank.is_some_and(|bank| {
                bank.command_normal_header(CommandNormal::BisonLightPsychoShot)
                    .is_some()
            })
    }

    /// The buttons the cabinet read for `ps` this frame (punches in bits 0
    /// to 2, kicks in 3 to 5).
    pub(crate) fn bison_read_buttons(&mut self, ps: u32, buttons: u8) {
        let Some(slot) = self
            .player_slot_index(ps)
            .filter(|_| self.bison_extras_on(ps))
        else {
            return;
        };
        let held = &mut self.toggle_state.bison_extras.buttons[slot];
        *held = [buttons, held[0]];
    }

    /// One frame of his four motions, from the stick `pad` (the 1987 input
    /// byte's bits: right, left, down, up).
    pub(super) fn track_bison_extras(&mut self, ps: u32, me: u16, pad: u8) {
        let Some(slot) = self
            .player_slot_index(ps)
            .filter(|_| self.bison_extras_on(ps))
        else {
            return;
        };
        let direction = self.relative_directions(me, pad) & 7;
        let window = self.toggles.command_tracker_window;
        for (pattern, motion) in MOTIONS
            .iter()
            .zip(&mut self.toggle_state.bison_extras.motions[slot])
        {
            if motion[0] != 0 {
                motion[1] = motion[1].saturating_add(1);
            }
            if motion[1] >= window {
                *motion = [0, 0];
            }
            if let Some(&next) = pattern.get(usize::from(motion[0])) {
                if next == direction {
                    motion[0] += 1;
                    if motion[0] == 3 {
                        motion[1] = motion[1].max(window.saturating_sub(GRACE));
                    }
                }
            }
        }
    }

    /// Start the extra his motion and buttons make, when he is free on the
    /// ground. True when one started.
    pub(super) fn try_bison_extra(&mut self, ps: u32, me: u16) -> bool {
        let Some(slot) = self
            .player_slot_index(ps)
            .filter(|_| self.bison_extras_on(ps))
        else {
            return false;
        };
        if self.era_airborne(me)
            || self.eb(me, 8) != 2
            || self.is_in_recovery_or_stun(me)
            || self.toggle_state.combo.blockstun[self.combo_slot(me)] != 0
        {
            return false;
        }
        let state = self.toggle_state.bison_extras;
        let ready = |motion: usize| state.motions[slot][motion][0] == 3;
        let [held, previous] = state.buttons[slot];
        let pressed = held & !previous;
        let all = |group: u8| held & group == group && pressed & group != 0;
        // Three punches: the table's warp (strength 3); three kicks: the
        // area's (strength 1).
        let warp = if all(PUNCHES) {
            Some(3)
        } else if all(KICKS) {
            Some(1)
        } else {
            None
        };
        let punch = self.latched_strength(ps, PUNCH_LEVELS);
        let kick = self.latched_strength(ps + 1, KICK_LEVELS);
        let (mv, strength) = match (warp, punch, kick) {
            (Some(s), ..) if ready(DRAGON_FORWARD) => (WARP_FORWARD, s),
            (Some(s), ..) if ready(DRAGON_BACK) => (WARP_BACK, s),
            (_, Some(s), _) if ready(QUARTER_FORWARD) => (SHOT, s),
            (_, _, Some(s)) if ready(QUARTER_FORWARD) => (BLAST, s),
            (_, Some(s), _) if ready(QUARTER_BACK) => (INFERNO, s),
            _ => return false,
        };
        // A full back charge fires his Crusher or Knee Press on the
        // forward, though a `236` rolled into it (`1 2 3 6`) completes too.
        if matches!(mv, SHOT | BLAST) && self.bison_back_charged(ps) {
            return false;
        }
        // One Psycho Shot of his on the screen at a time: the press is the
        // normal it would be without the motion.
        if mv == SHOT && self.bison_shot_out(ps) {
            return false;
        }
        self.toggle_state.bison_extras.motions[slot] = [[0; 2]; 4];
        self.clear_all_trackers(ps);
        self.clear_recovery_buffer(ps);
        self.clear_neg_edge_latches_for_player(ps);
        self.ww(ps, 0);
        self.set_eb(me, 0x34, strength);
        self.start_move(me, ps, mv);
        true
    }

    /// Whether a Psycho Shot `ps` threw is still flying: a live projectile
    /// effect (`+0xe` bit `0x20`) of his.
    fn bison_shot_out(&self, ps: u32) -> bool {
        (0..12u16)
            .map(|k| 0x100 + 0x40 * k)
            .any(|s| self.eb(s, 8) != 0 && self.eb(s, 0xe) & 0x20 != 0 && self.el(s, 0x20) == ps)
    }

    /// [`crate::data_bank::ROUTINE_BISON_WARP`] at `r`: `me` moves, and
    /// turns to face `other` if he crossed over.
    pub(super) fn bison_warp(&mut self, me: u16, other: u16, r: u32) {
        let mode = self.rb(r + 1);
        let distance = self.rw(r + 2) as i16;
        let facing_right = (self.eb(me, 0x37) as i8) < 4;
        let ahead = if facing_right { distance } else { -distance };
        let from = if mode == 0 {
            self.center_x(other)
        } else {
            self.center_x(me)
        };
        // Never past the screen's ends, where the position would wrap: the
        // frame's wall clamp then stops him at the wall.
        let target = (from as i16)
            .saturating_sub(ahead)
            .clamp(SCREEN_LEFT, SCREEN_RIGHT) as u16;
        self.shift_grid_x(me, target.wrapping_sub(self.center_x(me)));
        let other_right = self.center_x(other) as i16 >= self.center_x(me) as i16;
        if other_right != facing_right {
            // As a crossing throw turns its thrower: his origin stays where
            // it is under the turned pose's x-offset.
            let origin = self.center_x(me).wrapping_sub(sext8(self.eb(me, 0x26)));
            if other_right {
                self.set_eb(me, 0x37, 2);
                self.face_right(me);
            } else {
                self.set_eb(me, 0x37, 4);
                self.face_left(me);
            }
            let now = self.center_x(me).wrapping_sub(sext8(self.eb(me, 0x26)));
            self.shift_grid_x(me, origin.wrapping_sub(now));
        }
    }

    /// The move effect drawn over one of his unseen Blast or Inferno strikes
    /// (effect slot `s`), by the tile it draws.
    pub(super) fn bison_strike_kind(
        &self,
        s: u16,
    ) -> Option<sf_video::move_effects::signature::ProjectileKind> {
        use crate::data_bank::bison::extras::{BLAST_TILE, INFERNO_TILE};
        use sf_video::move_effects::signature::ProjectileKind;
        let ps = self.el(s, 0x20);
        if self.bank_fighter(ps) != Some(super::command_normals::BISON)
            || self.eb(s, 0xe) & 0x80 == 0
        {
            return None;
        }
        match self.ew(s, 0) {
            BLAST_TILE => Some(ProjectileKind::BisonBlast),
            INFERNO_TILE => Some(ProjectileKind::BisonInferno),
            _ => None,
        }
    }

    /// Whether his Inferno strike `s` may hit `t` though `t` still reels
    /// from the strike before (BC4b, #345): under the era styles' combo
    /// rules each pillar strike juggles an opponent it knocked into the
    /// air, one hit a strike; under the 1987 rules (no era side) a reeling
    /// fighter stays untouchable.
    pub(super) fn bison_inferno_juggles(&self, s: u16, t: u16) -> bool {
        use sf_video::move_effects::signature::ProjectileKind;
        self.bison_strike_kind(s) == Some(ProjectileKind::BisonInferno)
            && self.era_side(self.el(t, 0x38)).is_some()
            && self.airborne_reaction(t)
    }

    /// His Inferno strike hit `other` (`hit`): under the era styles' combo
    /// rules the pillar holds him where it caught him, as SFV's does, his
    /// reaction's push back stopped, so the strikes after it reach him.
    pub(super) fn bison_strike_landed(&mut self, other: u16, kind: sf_video::move_effects::signature::ProjectileKind, hit: bool) {
        use sf_video::move_effects::signature::ProjectileKind;
        if hit && kind == ProjectileKind::BisonInferno && self.era_side(self.el(other, 0x38)).is_some() {
            self.set_eb(other, 0x15, 0);
        }
    }

    /// His Blast or Inferno strike `s` met the opponent (BC4b, #345): under
    /// the move effects its burst or pillar burns its `left` active frames
    /// on, hit or guarded, and a hit (`hit`, with whether the strike turned
    /// into its spark) sparks as his other heavy hits do, the overhaul's
    /// heavy spark in place of the ROM's.
    pub(super) fn record_bison_strike_contact(
        &mut self,
        s: u16,
        kind: sf_video::move_effects::signature::ProjectileKind,
        left: u8,
        centre: (u16, u16),
        hit: Option<bool>,
    ) {
        if !self.move_effects_for(self.el(s, 0x20)) {
            return;
        }
        self.keep_bison_burst(s, kind, left, centre);
        if let Some(transformed) = hit {
            self.record_projectile_hit_spark(s, Some(sf_video::move_effects::signature::ImpactKind::HeavyHit), transformed);
        }
    }

    /// Whether `ps` holds a full back charge (or one let go of within its
    /// window): forward and a button then fire his Psycho Crusher or Double
    /// Knee Press, which win over a `236` rolled into the forward.
    fn bison_back_charged(&self, ps: u32) -> bool {
        self.player_slot_index(ps).is_some_and(|i| {
            let c = self.toggle_state.charge[i];
            c.back >= crate::data_bank::CHARGE_FRAMES || c.back_left > 0
        })
    }

    /// Whether `move_id` of `ps` is his Psycho Shot.
    pub(super) fn is_bison_shot(&self, ps: u32, move_id: u8) -> bool {
        move_id == SHOT && self.bison_extras_on(ps)
    }
}
