//! A bonus challenger's modern-control shortcuts (#355): each starts the
//! move his own kit names for it ([`crate::moves::KitShortcuts`]), on his
//! own table, never his host's. M. Bison's charge specials come out
//! without the charge, as the twelve's charge fighters' do; Evil Ryu's
//! Hadoken at heavy strength is his Shakunetsu, as the button makes it.

use super::Bus;
use crate::control::{shortcut_buttons, Shortcut};
use crate::era::EraFamily;
use crate::moves::{challenger_kit, MoveKind};
use crate::roster::BonusChallenger;

impl Bus<'_> {
    pub(super) fn try_challenger_shortcut(
        &mut self,
        ps: u32,
        entity: u16,
        side: usize,
        challenger: BonusChallenger,
        family: EraFamily,
        shortcut: Shortcut,
        strength: u8,
    ) -> bool {
        let Some(kit) = challenger_kit(challenger, family) else { return false };
        let named = match shortcut {
            Shortcut::Projectile => kit.shortcuts.projectile,
            Shortcut::AntiAir => kit.shortcuts.anti_air,
            Shortcut::Advance => kit.shortcuts.advance,
            Shortcut::Extra => kit.shortcuts.extra,
            Shortcut::Finisher => kit.shortcuts.finisher,
        };
        let Some(named) = named.and_then(|name| kit.entry(name)) else { return false };
        // The entry of the same move whose button the shortcut's strength
        // presses: the Shakunetsu for Evil Ryu's heavy Hadoken.
        let Some(entry) = kit.entries.iter()
            .filter(|entry| entry.kind == MoveKind::Special && entry.produces == named.produces)
            .find(|entry| shortcut_buttons(entry.input.button, strength) != 0)
            .or(Some(named))
            .copied()
        else {
            return false;
        };
        self.toggle_state.schemes[side].executing = Some(entry.produces);
        let started = if self.is_ashura_move(ps, entry.produces) {
            self.start_ashura(ps, entity, entry.produces, None);
            true
        } else if self.move_in_table(ps, entry.produces) {
            self.set_eb(entity, 0x34, strength);
            self.start_walk_attack(entity, ps, entry.produces);
            true
        } else {
            false
        };
        self.toggle_state.schemes[side].executing = None;
        if started {
            self.toggle_state.schemes[side].shortcut = None;
            self.toggle_state.schemes[side].accept_assist();
            self.clear_neg_edge_latches_for_player(ps);
            self.clear_recovery_buffer(ps);
        }
        started
    }
}
