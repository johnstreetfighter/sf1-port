---
status: accepted (CT11, #479, part 1)
---

# Each player has a style, seated while the balanced roster is on

CT11 asks that each seat in a fight take a style (family, revision, loadout), and that the gauges the style has be state the read model names, saved and hashed. A fighter in the 1987 style has no gauge, and the 1987 game is unchanged.

The translation keeps a style for each side, its pick (`StylePick`: family, revision, loadout, costume, palette), and SF1+ is the default pick. It seats the picks at each round's start, before the walk-in, only while its style select is on. That is Definitive Overhaul, or Custom with the balanced roster (`era_select_enabled`). It never seats the attract demo. With no seat, its rules act as configured, a third behaviour beside the two styles (`era_offense_flag`). A seated fighter keeps his health in sub-HP: 960, twenty to each of the 1987 game's 48 points. Under its Era Default and No Gauges gauge modes a fighter in the 1987 or SF1+ style has no Super meter, and under Unified a seated one has an empty meter that no move of his fills (Not done).

The lifted engine plays those two styles (ADR-0064). CT11 seats them, in two parts:
- this part: the style, the seat, health in sub-HP, the read model, the snapshots and the hash;
- then what a seat changes in play beyond sub-HP, which waits on the maintainer's word (below).

Decided under the maintainer's word to take the builder's recommendations on technical decisions. Three designs from different angles were weighed against the builder's draft before this one was taken.

## Decision

- **A style is a revision and a loadout** (`style::Style`), and its family comes from the revision, as the translation's does.
  - The revisions are `Arcade1987` and `Sf1Plus`, the loadout `Standard`, and the families `Sf1987` and `Sf1Plus`.
  - They keep the translation's numbers, so the styles that come later take theirs: `StyleRevision.v1` and `StyleLoadout.v1`, and the style itself is `Style.v1`.
  - The default is SF1+, the translation's default pick.
  - Costume and palette are not kept: the inventory's first ruling struck the costume and palette-number choices, as nothing draws them.
- **Each player has a style, P1's, P2's and the CPU's** (`Player::style`).
  - A RAM load gives the default, and the style is never written to the original's RAM.
  - The player's tag moves to `Player.v4`.
- **A direct start names the people's styles** (`PowerOnMachine::start_fight_styled`, P1's and then P2's). `None` keeps SF1+. The other direct starts name none, so their callers do not change.
  - One player has no P2 style to name. The CPU takes the style of the person he fights, as the translation's Arcade opponent takes the person's family, revision and loadout for these two styles, which every fighter has.
  - A line-up's three keep SF1+: no caller names theirs yet.
  - The coin and Start path names none, so its state is a direct start's that names none.
- **A style is seated while the balanced roster is on, in a game** (`style::seated`). This is the translation's style select. The presets are kept in step with the fixes in both engines, so that select is the balanced roster. The attract demo seats nobody.
  - It is worked out from the match's fixes and the game's mode on each read, not stored. The preset stays out of the hash (ADR-0052).
  - Faithful 1987, Classic Competitive, Pure Footsies and Custom without the balanced roster seat nobody, so the 1987 game plays as before. The rules tests that turn the balanced roster on over Faithful 1987 make a Custom match, seated in SF1+ as the translation's is. A seat changes only sub-HP and how a time over weighs it, so they pass as before.
- **A seated fighter's health is kept in sub-HP:** twenty to each quarter of a cell of his health, out of 960.
  - In what the lifted engine plays, the translation takes every blow in whole points and then makes each point twenty: the balanced roster's entries, the CPU's cap and the true combos' scaling all act on the points. So its sub-HP is twenty to a point of the health, with one exception.
  - The exception: a guarded special that the balanced roster keeps from knocking him out, with chip death off, leaves him one sub-point where the health keeps one quarter (`preserve_one`).
  - The lifted engine keeps that exception as state, a flag for each player (`RulesState::kept_at_one_sub_hp`, `RulesState.v9`). The guarded damage's named point sets the flag, and either damage point clears it when a blow takes health. It is forgotten at each round's set-up and whenever the balanced roster is off.
  - The translation deals finer blows on these two styles that the lifted engine does not play yet. The Modern control scheme's damage penalty cuts the sub-HP a shortcut deals to four fifths, at least one, whatever the style. Training keeps one sub-point on every blow. Evil Ryu seated in the 1987 style takes a tenth more, rounded. Each comes with sub-HP kept as state (below).
  - Nothing new writes the health. The bar, the knock-outs and the original's RAM are as before.
- **A time over weighs sub-HP when both are seated,** as the translation's judge does: each one's sub-HP times the other's full, the same 960 for both here, so the lifted judge compares the sub-HP alone (`Bus::rules_time_over_health`). So a fighter kept at one sub-point loses to one at a whole quarter. A line-up's sides are still weighed by all their health, as ADR-0043 rules. The translation's one fight of three, Dramatic Battle, has a judge of its own, which weighs the better ally's sub-HP against the boss's, each times the other's full (960 and 1536); it comes with Dramatic Battle.
- **The read model names each player's seated style, and the sub-HP he has left, out of `read::FULL_SUB_HP`.** Each is `None` while he is not seated. It takes the match's fixes to do so.
  - The reading and the read model stay `Copy` (ADR-0038).
  - The lifted engine gives neither style a meter, so the reading has none. Whether sub-HP counts as a gauge, and where the gauge mode goes, are the maintainer's to say (Not done). The first meter the reading names comes with the gauge mode or with CT12's Super meter (#480), whichever is lifted first.
- **The snapshots need nothing new:** the game and the rules state are in both. The hash takes the new fields through `Player.v4` and `RulesState.v9`. The power-on gameplay digest keeps its own tag, `PowerOnGameplay.v10`, and its hash test sees a player's style and the kept sub-point.
- **The direct start's proof lines up the sound queue's ring** (`direct::proof::without_leftovers`), where it asked that the queue be empty.
  - Under Definitive Overhaul, a fight played on ends with a sound waiting, at another place of the ring in the coin game than in the direct one. Where the ring stands is a leftover of the path, as its read and write places are, which the proof took from the coin game while it asked for an empty queue.
  - The proof turns the direct game's ring by the places the two paths left it at the first fight frame, keeping the words waiting in their order. So it stands where the coin game's does while both have sent the same sounds since, a sound one sends and the other does not still shows, and the words themselves are compared. A sent word is freed, so those words are all the ring holds.
- **The host needs no change:** `rules_for` passes the balanced roster already. Its lifted runs under Definitive Overhaul seat SF1+, as the translation's game does by default.
- **Side-by-side play compares each side's sub-HP on every frame** (ADR-0051), the translation's from its seated fighters. A sub-HP difference is not an event, and no line of the list covers one. The round's end is won by the side with more sub-HP while both are seated, as both judges weigh a time over.
- **The lifted engine's docs name no later game,** as the decomp audit asks (ADR-0063).
- **The tests sit at these seams:**
  - the style's own unit tests;
  - the engine's style tests through the direct start and the read model;
  - the damage point and the time over, on the engine's test bus;
  - the power-on hash test;
  - restoring and replaying a seated fight;
  - the coin and Start path against a direct start under Definitive Overhaul;
  - the host's presets against the translation's style select;
  - side-by-side play's sub-HP.

## What a seat changes in play, beyond sub-HP

This part seats the styles and keeps a seated fighter's health in sub-HP; nothing else of a seat changes the fight yet. So a fighter seated in the 1987 style plays as one seated in SF1+, with the balanced roster on. What the translation's seats do besides waits on the maintainer's word, and each has its place:

| The translation's seat | What it does | Its place in the lifted engine |
|---|---|---|
| The 1987 seat | Turns off true combos, cancels, throws and positive edge's attacks on the press; positive edge's other half, the strengths forgotten in recovery or stun, stays the configuration's (`era_offense_flag`, `input_tail`) | The rules that read those fixes, through one question of the seat, the press alone for positive edge |
| The 1987 seat | Cannot throw, and its thrower cannot be teched | `rules/throws.rs` |
| The 1987 seat | Leaves Lee's and Eagle's command normals out (ADR-0064) | Where the fight takes them, `start_move_at` and `jump_top` |
| The 1987 seat | Keeps the 1987 damage of the shoto specials and the Tiger Shot under the balanced roster | `balanced_entry_damage`, by the attacker's seat |
| The SF1+ seat | Techs a throw with a light punch and kick as well | `rules/throws.rs`, by the seat of the one thrown |
| The SF1+ seat | Pushes the thrower away after a throw in the corner, unless corner throw loops are allowed (ADR-0063) | `rules/throws.rs`, by the thrower's seat |
| The SF1+ seat | Keeps the 1987 damage with `classic_1987_special_damage` on (ADR-0063) | `balanced_entry_damage`, by the attacker's seat |
| Either | Eagle's slot 29 named by the seat's style (ADR-0064) | The read model's move names |
| The check | The ten's 1987 moves as played, seated in the 1987 style (ADR-0064) | `played::seated`, through a styled start |

## Shown

- `decomp/crates/sf-engine/tests/styles.rs`, through direct starts and the read model:
  - `a_style_is_a_revision_and_a_loadout_of_a_family`: each style's family comes from its revision, and the default is SF1+.
  - `without_the_balanced_roster_nobody_is_seated`: Faithful 1987 in versus, in one player and in a fight of three; Classic Competitive; Pure Footsies; Custom with the balanced roster off. No player has a style or sub-HP.
  - `under_the_balanced_roster_each_is_seated_in_sf1_plus_unless_named`: Definitive Overhaul in versus, in one player and in a fight of three, and Faithful 1987 with the balanced roster alone. Each player is in SF1+, at 960 sub-HP.
  - `a_direct_start_names_the_people_s_styles_and_the_cpu_takes_the_one_s_he_fights`: P1's, P2's or both named, and the CPU in the 1987 style when the one player is.
  - `one_player_has_no_p2_style_to_name`: refused.
  - `the_attract_demo_seats_nobody`, under Definitive Overhaul.
  - `a_seated_fighter_s_health_is_kept_in_sub_hp`: Ryu's Hadoken takes Ken from 48 points and 960 sub-HP to 39 and 780, twenty to a point on every frame.
  - `a_time_over_weighs_the_seated_by_their_sub_hp`: Ryu's Hadokens bring Ken to one point and then keep him at one sub-point, and Ken's bring Ryu to one point, 20 sub-HP. The time runs out and Ryu wins the round. With the judge weighing health in place of sub-HP, it was a draw. The next round is set up with Ken's kept sub-point forgotten, at 960; without the round's set-up point he was still kept.
- The damage point and the time over on the engine's test bus (`fighter.rs`):
  - `a_guarded_special_kept_from_a_knock_out_leaves_a_seated_fighter_one_sub_hp`: a chip at one point, and a chip of five at three, leave one sub-point; a chip of one at two leaves 20; with chip death on, a chip knocks out; a kept fighter hit for a point is knocked out, hit for nothing keeps his sub-point, and chipped again keeps it too; the attract demo seats nobody, and neither does the 1987 game, whose chip knocks out; a chip kept in the demo leaves 20 when read in a game.
  - `the_kept_sub_hp_is_forgotten_at_a_round_s_set_up_and_without_the_balanced_roster`: kept, forgotten at the set-up, kept again, and forgotten with the balanced roster off.
  - `a_time_over_weighs_sub_hp_while_both_are_seated_and_else_health`.
- The style's unit tests: `the_styles_keep_sf1_port_s_numbers`, and `the_cpu_takes_the_style_of_the_person_he_fights`, P1's under P1 against the CPU and P2's under P2 against the CPU, each the 1987 style where the other person and the CPU's own are SF1+.
- `restore_and_replay`: `a_restored_fight_keeps_each_seat_s_style`, and `the_hash_tells_apart_a_seat_s_style`.
- The power-on hash test's 20 cases, a player's style and the kept sub-point among them.
- `direct_start`: `under_definitive_overhaul_a_game_started_directly_is_the_one_coins_and_start_begin`, in one player and in versus. It failed first on the proof's empty sound queue, the ring at 11 in one game and 12 in the other, and passes with the direct game's ring turned by the places the two paths left it at the first fight frame.
- The host's `the_lifted_fight_seats_styles_exactly_when_the_translation_offers_them`: the four named presets, and Custom with the balanced roster on and off. It was written after the engine's change, so it was never seen to fail.
- Side by side: the 83 situations keep the same sub-HP on both engines on every frame. The new one, under Definitive Overhaul with the 1987 timer, trades Hadokens until Ken is kept at one sub-point and Ryu has one point, 20 sub-HP. At the time over, frame 1899, both engines stop the fight so, and side by side reads the round as Ryu's, weighing sub-HP as both judges do; the judges' own verdicts, 130 frames on, are not read (Not done). With the round's end weighing health alone, it fails there, a draw on both. With the kept sub-point left out of the reading, the chip at one point fails at frame 615: 1 sub-HP on the old engine and 20 on the lifted one. Ryu's Hadokens taken from the lifted engine alone, in the kept chip's situation, fail on sub-HP at the frame the first takes Ken's health on the old engine (`sub_hp_changed_on_one_engine_fails_by_frame`). A sub-HP difference fails its situation, named with its frame, with no line of the list or with one on its situation and frame, which is named stale (`a_sub_hp_difference_fails_by_frame_and_no_line_covers_it`).
- The work went test first, in four steps: the style and its seat; sub-HP in the reading; the kept sub-point, with side by side; and the time over. The first and third began with tests that did not build: no style, no start that names one, no kept sub-point and no round's set-up point. The fourth began with no weighing point.
- The checks after both reviews' fixes: the copied proof with every addition off, which runs the lifted engine's tests, the text audits and sf-sameness whole, the ignored ones included, passed 833 of 833, and the one test skipped for missing data is the ruled ledger test (`full_game_audit`). The host's lifted session passed 9 of 9, and clippy finds nothing new in the files touched. The full suite runs at the end of the run (the handoff).

## Not done

- **What a seat changes in play beyond sub-HP** (the table above) waits on the maintainer's word. Until then, a fighter seated in the 1987 style plays as one seated in SF1+. The translation's 1987 seat takes the 1987 damage, 400 sub-HP for a Hadoken, where the lifted one takes the SF1+ style's 180. Nothing in the host's game seats the 1987 style, as it has no screen to pick one (phase 4).
- **The two engines still differ where the translation's SF1+ seat acts** (ADR-0063, ADR-0064): it techs a throw with a light punch and kick as well, it pushes a thrower out of the corner, and with the 1987 damage on it keeps that damage. Faithful 1987 with the balanced roster alone has the 1987 damage on, and both engines seat it: there the translation's Hadoken takes 20 from its SF1+ seat, 400 sub-HP, where the lifted one takes the balanced roster's 9, so the time over's situation is played under Definitive Overhaul.
- **Whether sub-HP is a gauge under CT11's "no gauge"** is the maintainer's to say. CT11 names sub-health among a style's gauges, and asks that the 1987 style have none. The translation's 1987 seat keeps sub-HP, and so does the lifted one. The lifted one has no meter, and the translation's has one only under Unified (below). The 1987 game, with nobody seated, has no sub-HP. Part 1 follows the translation until the maintainer says.
- **Where the gauge mode goes** (Era Default, No Gauges, Unified) is the maintainer's to say. ADR-0052 gave it to CT11 and the later styles, and CT12's body (#480) does not name it. It does change these two styles: under Unified the translation gives every seated fighter an empty meter, the 1987 style's included, and its HUD draws it. This part lifts none of it, so no seat has a meter. Lifting it as the translation has it would give the 1987 seat a meter under Unified, against CT11's ask.
- **Costume and palette** are not to be done: the inventory's first ruling struck the costume and palette-number choices, as nothing draws them.
- **The check plays the ten in the SF1+ style alone** (ADR-0064). Their 1987 moves as played wait on the 1987 seat's effects.
- **Side by side reads a round's end as the fight stops** (ADR-0051), so at a time over neither engine's own verdict, 130 frames on, is compared. The lifted judge's is shown by the engine's tests (`a_time_over_weighs_the_seated_by_their_sub_hp`); the translation's seated judge is shown by no test, though its code weighs sub-HP (`time_over_judge`).
- **The inventory ticks two lines:** health split into 960 sub-points, and the time over won by the higher health, now weighed in sub-HP while both are seated. Left open, each for its reason:
  - Ryu's and Ken's SF1+ lines: the SF1+ seat's corner push-out and its tech with a light punch and kick;
  - the ten's SF1+ lines: those and a screen that picks them (ADR-0064);
  - the style select: the select screens, phase 4;
  - the vitality behind the bar: the later styles' totals;
  - the 1987 special damage (ADR-0063): the seat's effects in play;
  - the corner throw loops (ADR-0063): the SF1+ seat's push-out, in play;
  - a throw untechable against a 1987-style victim (ADR-0063), no throws in that style, and its lack of cancels, throws and true combos: the 1987 seat's effects in play, and the later styles;
  - the tech input, a light punch and kick in a seated style or the Modern macro button: the SF1+ seat's effects in play, and the control schemes;
  - no gauge under Era Default in the first game's styles and the second game's early revisions: whether sub-HP is a gauge (above), and the later styles;
  - Evil Ryu taking a tenth more in the 1987 style: Evil Ryu, whom the lifted engine does not have, and sub-HP kept as state;
  - the gauge mode and its three settings: where the gauge mode goes (above).

## The gauges of the styles that come later

- A style's gauges are state for each player in the rules state, set or carried at each round's set-up, where the sub-point is forgotten, and read into the player's reading.
- Sub-HP becomes stored state once the lifted engine plays a blow that is not whole points: the second game's revisions scale their damage, and on these two styles the Modern scheme's penalty, Training's floor and Evil Ryu's tenth act on sub-HP.
- The gauge mode (Era Default, No Gauges, Unified) is a setting of the match whose place waits on the maintainer (Not done). In the two styles here, Era Default and No Gauges give no meter, and Unified gives every seated fighter an empty meter that no move of theirs fills, the 1987 style's included. So under Unified the translation's 1987 seat has a meter; the lifted one has none while the gauge mode is not lifted.
