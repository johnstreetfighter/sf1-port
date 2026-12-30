//! What a player's stick and buttons make the fighter do.

use crate::fighter_data::{Buttons, Fires};
use crate::fighter::Bus;
use crate::fighters::player::{Button, PlayerId};
use crate::fighters::state::FighterSlot;
use crate::fighters::values::{Action, Facing, Move};
use crate::flow::state::{GameMode, Scene};
use crate::scheduler::state::Mode;

/// The stick's bits, once turned to 1 for held.
pub(crate) mod pad {
    pub(crate) const RIGHT: u8 = 1;
    pub(crate) const LEFT: u8 = 2;
    pub(crate) const DOWN: u8 = 4;
    pub(crate) const UP: u8 = 8;
    pub(crate) const ALL: u8 = 0xf;

    pub(crate) const DOWN_RIGHT: u8 = DOWN | RIGHT;
    pub(crate) const DOWN_LEFT: u8 = DOWN | LEFT;
    pub(crate) const UP_RIGHT: u8 = UP | RIGHT;
    pub(crate) const UP_LEFT: u8 = UP | LEFT;
}

/// The attract mode's fight is recorded: the stick's byte and both of P1's
/// strengths a frame.
const RECORDED_INPUT: u32 = 0x3cebf;
const RECORDED_SIZE: u16 = 3;
const RECORDED_END: u32 = 0x3cebc;

/// The bonus stages, where a fighter turns by the stick and has no
/// specials.
const TURNING_SCENES: [Scene; 2] = [Scene::BONUS, Scene::BONUS_FIGHT];

/// What a fighter that cannot begin a move does: it attacks,
/// is hit, or rises in a jump.
///
/// Kept deliberately (the fix is `interruptible_walk_cycle`): some of a
/// walk's frames have [`Action::RISING`] too. On those no move begins; a button
/// pressed waits for the next frame that can.
const CANNOT_ACT: Action = Action::ATTACKING.with(Action::HIT).with(Action::RISING);

impl Bus<'_> {
    /// A frame of the fight's inputs: each player's, or the player's and
    /// what the CPU decides.
    pub fn drive_fight_inputs(&mut self) {
        self.rules_inputs_begin();
        if let Some(lineup) = self.game.lineup {
            return self.drive_lineup(lineup);
        }
        match self.game.play.mode {
            GameMode::P1VsCpu => {
                self.input_handler(PlayerId::P1);
                self.cpu_decide();
            }
            GameMode::P2VsCpu => {
                self.input_handler(PlayerId::P2);
                self.cpu_decide();
            }
            _ => {
                self.input_handler(PlayerId::P1);
                self.input_handler(PlayerId::P2);
            }
        }
    }

    /// The directions held, a bit each (the port has 0 for held).
    pub(crate) fn pad_directions(&self, id: PlayerId) -> u8 {
        !self.input_byte(self.player(id).stick) & pad::ALL
    }

    /// A frame of a player's input.
    ///
    /// ROM: maincpu 0x402f8..0x40360 (pass 2); maincpu 0x4050c..0x4052c (pass 2)
    pub fn input_handler(&mut self, id: PlayerId) {
        let (me, other) = self.player_entities(id);
        if self.game.system.mode == Mode::Attract {
            self.play_recorded_input(id);
        }
        if self.fighter(me).is_knocked_out() {
            self.rules_knocked_out(id);
        } else {
            let held = self.pad_directions(id);
            self.act_on_input(id, me, other, held);
        }
        // A turn is pending for one frame only. A button pressed in an attack
        // is lost, kept deliberately (the rule `recovery_input_buffer` keeps
        // it, and with `cancels` a special's can cut a normal short); one
        // pressed while the fighter is hit is not, and comes out after, but
        // for the rule `positive_edge_attacks`.
        let facing = &mut self.fighter_mut(me).facing;
        *facing = facing.without(Facing::TURN);
        let action = self.fighter(me).action;
        if action.has(Action::BUSY) && action.has(Action::ATTACKING) {
            self.clear_latches(id);
        } else {
            self.rules_input_done(id, me);
        }
    }

    /// The recorded fight's next frame. Kept deliberately: the strengths
    /// are always P1's, whichever player's input this is.
    fn play_recorded_input(&mut self, id: PlayerId) {
        let at = self.game.play.recorded_at;
        let record = RECORDED_INPUT.wrapping_add_signed(i32::from(at as i16));
        self.set_input_byte(self.player(id).stick, self.rb(record));
        for button in Button::BOTH {
            let strength = self.rb(record + 1 + button as u32);
            *self.player_mut(PlayerId::P1).strength_mut(button) = strength;
        }
        let next = at.wrapping_add(RECORDED_SIZE);
        let over = next as i16 >= self.rw(RECORDED_END) as i16;
        self.game.play.recorded_at = if over { 0 } else { next };
    }

    /// Follow the commands, and begin a move if the fighter can.
    ///
    /// ROM: maincpu 0x403d4..0x40418 (pass 2); maincpu 0x404b4..0x404cc (pass 2)
    fn act_on_input(&mut self, id: PlayerId, me: FighterSlot, other: FighterSlot, held: u8) {
        let turns_by_stick = TURNING_SCENES.contains(&self.game.play.scene);
        if !turns_by_stick {
            self.track_commands(id, me, held);
        }
        self.rules_commands_followed(id, me, held);
        if self.rules_holds_guard(id, me, held) {
            return;
        }
        if self.rules_input_before_acting(id, me, other, held) {
            return;
        }
        let action = self.fighter(me).action;
        let free = !action.has(Action::BUSY.with(Action::ATTACKING))
            || matches!(self.fighter(me).mv, Move::ENTER | Move::VICTORY);
        if free {
            if !turns_by_stick {
                self.keep_facing(me, other);
            } else if self.turn_by_stick(me, held) {
                return;
            }
        }
        let can_act = action != Action::BUSY && (free || !action.has(CANNOT_ACT));
        if !can_act && !self.rules_walk_may_end(me, other, held) {
            self.rules_cannot_act(id, me, held);
            return;
        }
        let toward = self.rules_can_act(id, me, held);
        self.act_toward(id, me, other, toward);
        self.rules_has_acted(id);
    }

    /// Begin what the stick's direction `toward` and the buttons begin.
    pub(crate) fn act_toward(&mut self, id: PlayerId, me: FighterSlot, other: FighterSlot, toward: u8) {
        match toward {
            0 => self.stand(id, me),
            toward @ (pad::RIGHT | pad::LEFT) => self.walk(id, me, other, toward),
            pad::DOWN => self.crouch(id, me),
            toward @ (pad::DOWN_RIGHT | pad::DOWN_LEFT) => {
                self.crouch_toward(id, me, other, toward)
            }
            toward @ (pad::UP | pad::UP_RIGHT | pad::UP_LEFT) => self.jump(id, me, toward),
            _ => {} // No stick holds these.
        }
    }

    /// Whether this direction, right or left, is forward for the fighter.
    fn is_forward(&self, me: FighterSlot, toward: u8) -> bool {
        (toward & pad::RIGHT != 0) != self.fighter(me).faces_left()
    }

    // ---- facing --------------------------------------------------------------

    /// The fighter is to face the other. The turn itself waits for the
    /// stance or the crouch.
    ///
    /// ROM: maincpu 0x40418..0x4046c (pass 2)
    fn keep_facing(&mut self, me: FighterSlot, other: FighterSlot) {
        let side = if self.fighter(other).centre_x() as i16 >= self.fighter(me).centre_x() as i16 {
            Facing::RIGHT
        } else {
            Facing::LEFT
        };
        let faces_it = self.fighter(me).facing.has(side);
        self.fighter_mut(me).facing = if faces_it {
            side
        } else {
            side.with(Facing::TURN)
        };
    }

    /// In a bonus stage the stick turns the fighter; returns whether it
    /// did.
    ///
    /// ROM: maincpu 0x4046c..0x404b4 (pass 2)
    fn turn_by_stick(&mut self, me: FighterSlot, held: u8) -> bool {
        let facing = self.fighter(me).facing;
        match held {
            pad::RIGHT if facing != Facing::RIGHT => {
                self.fighter_mut(me).face_right();
                self.fighter_mut(me).facing = Facing::RIGHT;
            }
            pad::LEFT if facing != Facing::LEFT => {
                self.fighter_mut(me).face_left();
                self.fighter_mut(me).facing = Facing::LEFT;
            }
            _ => return false,
        }
        true
    }

    fn make_pending_turn(&mut self, me: FighterSlot) {
        const TURN_LEFT: Facing = Facing::LEFT.with(Facing::TURN);
        const TURN_RIGHT: Facing = Facing::RIGHT.with(Facing::TURN);
        match self.fighter(me).facing {
            TURN_LEFT => self.fighter_mut(me).face_left(),
            TURN_RIGHT => self.fighter_mut(me).face_right(),
            _ => {}
        }
    }

    // ---- the directions ------------------------------------------------------

    /// No direction: an attack, or the stance.
    ///
    /// Kept deliberately: a move in progress goes on to its end if either
    /// of its number's two lowest bits is set, which the walks have.
    ///
    /// ROM: maincpu 0x4052c..0x405b6 (pass 2)
    fn stand(&mut self, id: PlayerId, me: FighterSlot) {
        if self.attack_in_place(id, me, self.controls(id).strengths.standing) {
            return;
        }
        let mv = self.fighter(me).mv;
        if self.fighter(me).is_busy() && mv.has_bits(3) {
            return;
        }
        if mv == Move::STANCE {
            self.make_pending_turn(me);
        } else {
            self.start_own(me, id, Move::STANCE);
        }
    }

    /// Straight down: a low attack, or the crouch.
    ///
    /// ROM: maincpu 0x40812..0x40884 (pass 2)
    fn crouch(&mut self, id: PlayerId, me: FighterSlot) {
        if self.attack_in_place(id, me, self.controls(id).strengths.low) {
            return;
        }
        if self.fighter(me).mv == Move::CROUCH {
            self.make_pending_turn(me);
        } else {
            self.start_own(me, id, Move::CROUCH);
        }
    }

    /// The attack of a pressed button, the punch before the kick, with the
    /// stick straight down or let go. It ends the commands fired walking
    /// forward, the Hadoken's.
    fn attack_in_place(&mut self, id: PlayerId, me: FighterSlot, tables: Buttons) -> bool {
        for button in Button::BOTH {
            let Some(mv) = self.pick_attack(id, button, tables.of(button), me) else {
                continue;
            };
            let special = self.rules_attack_picked(id, me, button);
            if special.is_some() {
                self.clear_commands(id);
                *self.player_mut(id).strength_mut(button.other()) = 0;
            } else {
                self.clear_firing(id, &[Fires::Forward]);
            }
            self.start_own(me, id, special.unwrap_or(mv));
            return true;
        }
        false
    }

    /// Right or left: an attack or its special, a walk, or the guard.
    ///
    /// Kept deliberately (the fix is `throws`): the stick held either way
    /// with a heavy button is the heavy attack, however close the other is.
    ///
    /// Kept deliberately (the fix is `standard_high_low_block`): only the
    /// guard with the stick to the left ends the commands and the pressed
    /// buttons, as an attack does. So a Tatsumaki's command survives the
    /// guard of a fighter that faces left, whichever player it is.
    ///
    /// ROM: maincpu 0x405c6..0x406ac (pass 2); maincpu 0x406ee..0x407d0 (pass 2)
    fn walk(&mut self, id: PlayerId, me: FighterSlot, other: FighterSlot, toward: u8) {
        let tables = self.controls(id).strengths.standing;
        let special = |b| self.rules_attack_picked(id, me, b).or_else(|| self.walking_special(id, me, b, toward));
        let ready = Button::BOTH.map(|b| special(b).is_some());
        if self.rules_walk_attack(id, me, other, toward, ready) {
            return;
        }
        for button in Button::BOTH {
            if let Some(mv) = self.pick_attack(id, button, tables.of(button), me) {
                let special = self
                    .rules_attack_picked(id, me, button)
                    .or_else(|| self.walking_special(id, me, button, toward));
                self.start_from_walk(id, me, special.unwrap_or(mv));
                return;
            }
        }
        if self.is_forward(me, toward) {
            self.walk_on(id, me, Move::WALK_FORWARD);
        } else if !self.attacked_from(other, false) {
            self.walk_on(id, me, Move::WALK_BACK);
        } else if toward == pad::RIGHT
            || self.rules_guard_from_walk()
            || self.fixes.balanced_roster
        {
            self.start_unless_current(id, me, Move::GUARD);
        } else if self.fighter(me).mv != Move::GUARD {
            self.start_from_walk(id, me, Move::GUARD);
        }
    }

    /// The special of a button with the stick to the right or the left: the
    /// first done of those fired forward (the Hadoken) or back (the
    /// Tatsumaki).
    ///
    /// Kept deliberately (the fix is `balanced_roster`): with the stick to
    /// the left, a Hadoken becomes the
    /// Tatsumaki if the command for that is done too: the first done of
    /// those fired back, whatever its button.
    fn walking_special(
        &self,
        id: PlayerId,
        me: FighterSlot,
        button: Button,
        toward: u8,
    ) -> Option<Move> {
        let fires = if self.is_forward(me, toward) {
            Fires::Forward
        } else {
            Fires::Back
        };
        let done = self.done_firing(id, fires);
        let (_, command) = done.into_iter().find(|(_, c)| c.button == button)?;
        if toward == pad::LEFT && !self.fixes.balanced_roster {
            if let Some((_, back)) = self.done_firing(id, Fires::Back).first() {
                return Some(back.special);
            }
        }
        Some(command.special)
    }

    /// Down and to a side. Forward: a low attack, a special fired crouched
    /// forward (the Shoryuken), or the crouched step on; back: a low
    /// attack, the guard, or the step back. Here the kick is looked at
    /// first.
    ///
    /// ROM: maincpu 0x40894..0x40940 (pass 2); maincpu 0x4098e..0x40a38 (pass 2)
    fn crouch_toward(&mut self, id: PlayerId, me: FighterSlot, other: FighterSlot, toward: u8) {
        let forward = self.is_forward(me, toward);
        let strengths = self.controls(id).strengths;
        let punches = if forward {
            strengths.low_punches_forward
        } else {
            strengths.low_punches_back
        };
        for (button, table) in [(Button::Kick, strengths.low.kick), (Button::Punch, punches)] {
            if let Some(mut mv) = self.pick_attack(id, button, &table, me) {
                let fired = self.done_firing(id, Fires::DownForward);
                if let Some(&(k, special)) = fired.iter().find(|(_, c)| c.button == button).filter(|_| forward) {
                    mv = special.special;
                    self.end_crouched_command(id, k);
                }
                self.start_low_attack(id, me, button, mv);
                return;
            }
        }
        let mv = if forward {
            Move::CROUCH_FORWARD
        } else if self.attacked_from(other, true) {
            Move::LOW_GUARD
        } else {
            Move::CROUCH_BACK
        };
        self.start_unless_current(id, me, mv);
    }

    /// Kept deliberately: the tracker's stage stays, so the command is only
    /// begun again once the stick has left down-forward. That is a frame
    /// later than it could be, as it begins with forward. (The rule
    /// `lenient_command_trackers` ends it.)
    fn end_crouched_command(&mut self, id: PlayerId, k: usize) {
        if !self.rules_crouched_command_ends(id, k) {
            let tracker = self.tracker_mut(id, k);
            tracker.frames = 0;
            tracker.done = false;
        }
    }

    /// Up: a jump, with no button held for its top yet. The crouch before
    /// it, 9 frames in the ROM's streams, is kept deliberately (the fix is
    /// `fast_prejump_crouch`).
    ///
    /// ROM: maincpu 0x40a86..0x40ae4 (pass 2)
    fn jump(&mut self, id: PlayerId, me: FighterSlot, toward: u8) {
        self.fighter_mut(me).strength = 0;
        self.fighter_mut(me).held_kick = 0;
        let mv = if toward == pad::UP {
            Move::JUMP_UP
        } else if self.is_forward(me, toward) {
            Move::JUMP_FORWARD
        } else {
            Move::JUMP_BACK
        };
        self.start_own(me, id, mv);
    }

    // ---- the moves they begin ------------------------------------------------

    /// A move that ends the commands fired walking, the Hadoken's and the
    /// Tatsumaki's, and the pressed buttons.
    ///
    /// ROM: maincpu 0x406ac..0x406de (pass 2); maincpu 0x407d0..0x40802 (pass 2)
    fn start_from_walk(&mut self, id: PlayerId, me: FighterSlot, mv: Move) {
        self.clear_firing(id, &[Fires::Forward, Fires::Back]);
        self.rules_move_from_walk(id);
        for button in Button::BOTH {
            *self.player_mut(id).strength_mut(button) = 0;
        }
        self.start_own(me, id, mv);
    }

    /// ROM: maincpu 0x40940..0x40976 (pass 2); maincpu 0x40a38..0x40a6e (pass 2)
    fn start_low_attack(&mut self, id: PlayerId, me: FighterSlot, button: Button, mv: Move) {
        let special = self.rules_attack_picked(id, me, button);
        if special.is_some() {
            self.clear_commands(id);
        } else {
            self.clear_firing(id, &[Fires::Forward]);
        }
        *self.player_mut(id).strength_mut(button.other()) = 0;
        self.start_own(me, id, special.unwrap_or(mv));
    }

    /// A walk goes on until it ends, then begins again.
    fn walk_on(&mut self, id: PlayerId, me: FighterSlot, mv: Move) {
        if !self.fighter(me).is_busy() || self.fighter(me).mv != mv {
            self.start_own(me, id, mv);
        }
    }

    fn start_unless_current(&mut self, id: PlayerId, me: FighterSlot, mv: Move) {
        if self.fighter(me).mv != mv {
            self.start_own(me, id, mv);
        }
    }

    /// Whether the other's attack is one to guard from, standing or low.
    /// A jump's is both.
    ///
    /// Kept deliberately (the fix is `standard_high_low_block`): against a
    /// low attack the stick held back walks, and against a standing one
    /// down-back stays a crouch. A low guard begins against a jump's attack,
    /// which it does not stop. A projectile asks for a guard only while its
    /// fighter still attacks.
    pub(crate) fn attacked_from(&self, other: FighterSlot, low: bool) -> bool {
        if let Some(attacked) = self.rules_attacked_from(other, low) {
            return attacked;
        }
        let action = self.fighter(other).action;
        action == Action::JUMP_ATTACK
            || action
                == if low {
                    Action::LOW_ATTACK
                } else {
                    Action::HIGH_ATTACK
                }
    }
}
