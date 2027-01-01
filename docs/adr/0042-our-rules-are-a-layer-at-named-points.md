---
status: accepted; seam 5 of the ruled order of phase 2, in docs/design/2026-12-25-decomp-foundation-design.md (SM11, #465); attacks on the press, specials on the release and lenient commands join the layer (CT7b, #506, ADR-0053); walk cancel, anytime jump attacks, the fast crouch and the high and low block join it (CT7c, #507, ADR-0054); the hit, round and CPU toggles join it, and the host passes the match's rules (CT7d, #508, ADR-0055); the balanced roster joins it, and `FixState` is gone (CT10b, #517, ADR-0062)
---

# Our rules are a layer the engine calls at named points

Our rules, the changes to play that are ours and not the original's, ran in the translation as checks inside the 1987 routines. Story 26 of #442 asks for them as a layer the engine calls at named points instead, so that a rule is found in one place and the 1987 routines stay as the original has them. The first rule brought into it is the recovery input buffer (O3), with DF9's finding (`docs/reference/recovery-buffer-between-rounds.md`): a press the buffer keeps is forgotten when a round begins. The maintainer ruled the two questions the ticket left open ("Named points" and "The fix becomes the rule", 2026-12-28).

## The layer

The layer is the engine's `rules` module. It is called at named points, each a method on the engine's bus:

- **A round's fight begins** (`rules_round_begins`), where the original forgets the buttons pressed before it (`flow::round::begin`, maincpu 0x3ea3e).
- **A person's fighter cannot act** (`rules_cannot_act`), a frame in which he is in an attack, hit, or held by a guard.
- **He can act** (`rules_can_act`), each free frame, his first among them, before his stick and buttons are acted on. It answers the stick to act on.
- **He is knocked out** (`rules_knocked_out`).

The points are where the input handler and the round's flow called the buffer's checks before; nothing else in the 1987 routines changed. A point that has nothing switched on does nothing, so with no rule on the fight is the 1987 fight, which the copied proof holds. Points are added as rules need them, each named for what is happening in the fight, not for the rule that uses it.

## How a rule keeps state

A rule is a module under `rules`, and what it keeps from frame to frame is a field of `RulesState`, the layer's own state. It is not in the game's state, which is the original's, nor in sf1-decomp's `FixState`, which keeps what its optional fixes need. The program holds it beside them, the bus lends it to the routines, and both machines' snapshots save and restore it. The gameplay hash takes it (`PowerOnGameplay.v8`, `RulesState.v1`; `FixState.v2` without the buffer), so two machines that differ only in a kept press hash apart. When the configuration switches a rule off, its state is dropped, as the fixes' is.

## The recovery input buffer

sf1-decomp had the buffer as its optional fix `recovery_input_buffer`, with its window `recovery_buffer_window`. As ruled, the fix becomes the rule. Its code and kept press move into the layer (`rules::recovery_buffer`), and the configuration keeps the switch's and window's names, so sf1-decomp's copied tests and its runner keep working. A press made while the fighter cannot act is kept for the window and comes out on his first free frame; one older than the window is dropped; with the rule off a press in an attack is lost, as in 1987.

The rule forgets a kept press when a round's fight begins, as the original forgets its latches and strengths there. Before, with the fix on, a press the winner made in the attack that knocked the other out waited through the screens between the rounds and fired on the next round's first free frame; a test showed it, and now shows it does not. This closes the gap DF9 found in the fix. It is ours, not a 1987 fault, so it changes nothing with the rule off.

## The three fixes only sf1-decomp has

Knockout before time over, aimed shurikens and bonus blocks that pay in full come over switched off and hidden (story 16). The game's lifted runs take the faithful configuration and nothing the host gives a player switches a fix on; a host test holds that. sf1-decomp's own runner, a copied tool, still lists them.

## Not done

- The other rules of ours (the translation's toggles beyond O3) come into the layer as phase 3 needs them.
- In a mirror match of Ryu or of Ken, two Tatsumakis at once still share the original's one count (ADR-0041). Giving each side its own is a rule the layer could take, when a ticket asks for it.

## Shown

- `decomp/crates/sf-engine/tests/rules_layer.rs`: with the rule on and a window of 3, a kick pressed in the last frames of P1's punch begins on his first free frame; one pressed at the punch's start is too old, and he stands; with the rule off it is lost. A kick pressed as P1's punch knocks Ken out is kept until the next round begins (seen through `PowerOnMachine::rules`), and no attack of P1's begins in that round. The moves and rounds are read through the read model.
- `power_on.rs`'s canonical gameplay test: the layer's state is hashed, and live and saved state hash alike.
- `crates/sf-host/tests/lifted_session.rs`: the host's lifted runs, from reset and started directly, have every fix off. (Since ADR-0055 they play the match's chosen rules, and the test checks that.)
