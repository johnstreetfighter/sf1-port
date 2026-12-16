# Combo-deciding values against the original games

2026-12-15. This is a read-only audit of the values that decide combos in the era styles. It covers three areas in depth: pushback and pushboxes; hitstun, blockstun and hitstop; and juggle rules. A lighter pass covers movement, hurtboxes, air hits, throw ranges, cancels, input buffers, counter hits, damage scaling, stun, wake-up and fixed system values. It also looks for what could explain the 207 unintended corner loops in #373.

Nothing in the engine was changed, and nothing was run: this machine's build is busy with the play-styles suites. The port's numbers are read from its code and its documented design. Where a value can only be known by running the engine, the report says so and proposes a probe (ticket CV0).

## Summary for the maintainer

- **The port has one combo system, and every era style shares it.** SF1+'s true-combo layer gives each normal a hitstun and blockstun tuned to SF6's class medians: lights +5/−1, mediums +3/−2, heavies +2/−4, sweeps 0/−10. Era styles keep those numbers. Only the SF2 revisions change them, through revision deltas and authored contacts for Ryu, Ken and Sagat; a few authored era moves have their own. So Ryu's normals have the same advantage in Alpha 3, 3rd Strike, SF4, SF5 and SF6, although the originals differ a lot. For example, 3rd Strike's 5HP is −1 on hit, USF4's 5MK is −2, and SFV's 2HP is −7.
- **Pushback moves only the defender, and never the attacker at the wall.** In every original, when the defender can't move back, the attacker takes the pushback. This is the main cause of the corner loops in #373. Midscreen, the 1987 camera already pushes the attacker back when the defender reaches the screen's edge; in the stage corner nothing does. The approved fix 1 is right in kind. No source publishes how far each move pushes, so a ROM trace has to give the amounts.
- **Pushback distance isn't per move.** Outside Super Turbo's authored contacts, the defender's pushback is the 1987 reaction stream's, which has no strength classes: 16 px when its first record loads, then 8 and 8. A true-combo reaction cut short may play only part of it, so a jab may push less than the stream's full 32 px. That needs measuring (CV0).
- **There is no hitstop outside Super Turbo's authored contacts.** SF6 Ryu's 5LP has 9 frames of hitstop, 5MP 11 and 5HP 13, and the other eras have their own. Without it, contact timing, cancel windows and hit-confirm time all differ from the originals.
- **Every projectile hit gives 26 frames of grounded hitstun, in every era.** USF4's Hadoken is −2 on hit at point blank, and SF6's LP Hadoken +2 [FAT]. The flat 26 is the likely cause of the SF4 fireball loop (#373's fix 2).
- **Juggles are a single rule: a multi-hit move can keep hitting an airborne defender up to its own hit count.** Nothing juggles from another move, so there are no 3rd Strike juggle counts, no SF4, SF5 or SF6 juggle points, and no Alpha air-reset juggles. The juggle loops the originals allow are missing, but this rule creates no loops.
- **Lighter pass.**
  - Damage scaling follows SF6's schedule in every era. It matches USF4's; Super Turbo has none, and SFV's drops 10 % a move.
  - There is no stun or dizzy except in SF KESSEN.
  - Era charge moves charge in 40 frames, against 43 in 3rd Strike [Gemini].
  - Throw tech takes 7 frames in every era. That matches USF4 and SFV; sources disagree on SF6.
  - SF6's Drive Rush +4 matches. There is no counter-hit or Punish Counter hitstun or damage bonus; a Punish Counter only drains Drive.
- **Movement (added at the maintainer's request).** Every era uses the 1987 jump, with 9 frames before take-off; every original takes 2 to 4. SF4's backdash recovers in 9 frames, against USF4's 27. SF6's Drive Rush is a fixed 60 px, where SF6's travels 31 to 217. A jumping fighter hit by a normal is knocked down in the port; the originals reset him to land on his feet. None of these explains a #373 loop, but they change jump-ins, anti-airs and okizeme.

The ranked list of mismatches, the overlaps with #373, and the proposed tickets are at the end.

## Method and sources

- **Port.** `crates/sf-engine/src` at `main` edb8640:
  - `combo/mod.rs`: the true-combo layer, the stun rows (`SHOTO`, `RETSU` and the rest), `class_default`, `PROJECTILE` and `scale_percent`;
  - `fighter.rs`: `move_stun_of`, the era juggle rule around `era_can_juggle`, and the combo countdown;
  - `fighter/st_ryu_contact.rs`: Super Turbo pushback and hitstop;
  - `era_fight.rs`: `RevisionDelta` and `MotionTracker`;
  - `data_bank.rs`: `RYU_JAB_TIMINGS`;
  - `combo/cancel.rs`, `combo/throw.rs`, `era_fight/sf6.rs` (`rush_bonus`) and `era_fight/stun.rs`;
  - `docs/reference/punch.md`: the 1987 reaction stream.
- **[FAT]** FAT's open frame data, local copy in `tools/reference/local/frame-data/fat/`. SF6 gives startup, onHit, onBlock, hitstun, blockstun and hitstop. SFV, USF4 and 3S give startup, onHit, onBlock and stun.
- **[SC-export]** The owner's local SuperCombo export, read locally and never fetched: `ssf2t/raw_wikitext/super_street_fighter_2_turbo_ryu.json` (`frameAdv`) and `sfa3/raw_wikitext/street_fighter_alpha_3_ryu.json` (Block Stun and Hit Stun cells; hit is given as normal/counter-hit).
- **[Gemini]** Two Gemini passes (combo rules; movement and boxes) through the Antigravity CLI on 2026-12-15. It fetched nothing from SuperCombo or EventHubs. These values are secondary. Each cell names its sites, most of them Japanese technical wikis and blogs (T.Akiba, sfzero3.web.fc2.com, Game Restaurant, w.atwiki.jp) and sfvsim.com. Where Gemini and FAT differ, FAT's value is used.

## How the port decides a combo

Every era style runs on SF1+'s true-combo layer (spec #246, SP17, ADR-0014). The 1987 game has no combos: a hit plays a 26-frame invulnerable reaction. The layer replaces that reaction with a countdown taken from the move's stun row. Faithful 1987 never turns the layer on.

- **Hitstun and blockstun** come from one table per fighter, `move_stun(fighter, move, level)`.
  - Ryu, Ken, Retsu, Geki, Joe, Mike, Lee, Gen, Birdie, Eagle, Adon and Sagat have rows. Each row was tuned so the move's advantage on its 1987 animation matches a class target:
    - lights +5 / −1
    - mediums +3 / −2
    - heavies +2 / −4
    - sweep 0 / −10

    Hitstun is capped at the research's largest value for the class.
  - Fighters without rows, Bison among them, take fixed class numbers: light 15 / 10, medium 22 / 17, sweep 26 / 18, heavy and special 26 / 20. These numbers ignore the move's recovery, so a short move ends far more plus than its class target.
  - Super Turbo changes these numbers in two ways. Its revision deltas add hitstun: World Warrior +2, Champion Edition +1, Old ST +4. Ryu, Ken and Sagat also have authored contacts that carry their own stun and pushback. A few authored era moves take their own stun as well, for example Evil Ryu's Zugaihasatsu.
  - Nothing else varies by era. In Alpha, SF3, SF4, SF5 and SF6, Ryu's 5MP takes the same 13 / 8 frames. Each era's own animation sets his startup and recovery (the `RYU_JAB_TIMINGS` table changes the jab's startup by revision, for example), so his advantage in an era is the row's hitstun less that era's remaining frames. It is neither the class target nor the original's number.
- **Projectiles** give 26 frames of hitstun on hit in every era (`PROJECTILE`). A blocked one plays the 1987 chip reaction.
- **Advantage** on hit is the stun less the frames the move still runs, less 2 (the module docs' formula).
- **Hitstop** (`contact_freeze`) exists only in the authored Super Turbo contacts: 14 frames for Ryu's, 8 to 14 for Ken's and Sagat's. Every other contact in every era has none.
- **Pushback.** The defender's reaction stream moves him. Super Turbo's authored contacts add a per-strength push for Ryu and Ken (`StRyuRecoil` Light, Medium, Heavy). Every push moves the defender only and is clamped at the wall (`clamp_x`). No code moves the attacker after a hit or block.
- **Juggles.** A multi-hit move may keep hitting an airborne defender while his juggle count is below the move's own hit count (`era_can_juggle`). The count rises with each airborne hit and resets when he lands. Ken's ST Shoryuken (3), Tatsumaki (6), Shoryureppa (5), Kage's Misogi (4) and some Sagat moves have their own limits. A second move can't juggle: the limit belongs to the move, and single-hit moves have a limit of 1.
- **Damage scaling** follows SF6's general schedule in every era: 100, 100, 80, 70, 60, 50, 40, 30, 20, then 10 per cent (`scale_percent`). There is no starter scaling.
- **Cancels.** A cancelable normal (the lights and mediums; 5HP is not) opens a 12-frame special-cancel window on contact, in every era. There are no chains: a light into a light is always a link.

## 1. Pushback, and #373's wall fix

### What the originals do

- **The attacker takes the pushback at the wall.** In every Capcom game since Street Fighter II, when the defender can't move back, the attacker slides back instead. Infil's glossary describes this under "Pushback". This is what stops a plus-on-hit light from looping in the corner: each hit moves the attacker back, until the next jab whiffs.
- **Pushback is per strength in the older games and per move in the newer ones.** Super Turbo scales it by strength, light below medium below heavy; one Japanese source gives about 30 px of guardback for a light [Gemini: sf2.gamedb.info, partial]. In SF4, SFV and SF6 it is set per move in the move scripts, and a block pushes further than a hit [Gemini: dantarion/sf4tools, sfvsim.com]. No source gave per-move distances for any game. They sit in the ROMs and move scripts, and a trace would have to read them.
- **Projectiles push the defender, not the thrower.** In all six games, a projectile in the corner gives the thrower no recoil [Gemini: sf2.gamedb.info, effie3rd/3rd_training_lua, Infil, Capcom patch notes]. Super Turbo's corner fireball traps rely on it.

### What the port does

- The defender's 1987 reaction stream moves him 16 px when its first record loads, then 8, then 8: 32 px in all, the same for every move ([punch.md](../reference/punch.md)). A true-combo countdown shorter than the stream may cut it short. A jab's 9 frames would end it after its first record, about 16 px. How far each move really pushes in each era needs measuring (CV0).
- Super Turbo's authored contacts (Ryu, Ken, Sagat) push by strength, but only the defender (`step_st_ryu_pushback` shifts the defender, then `clamp_x`).
- No path pushes the attacker. In the corner the defender doesn't move, so the distance after every hit is the same as before it. Any move that is plus on hit by at least its own startup links into itself forever.

### #373's three fixes against the originals

- **Fix 1 (push the attacker back at the wall, Faithful 1987 bit-exact): right, and it's the originals' rule.** Two details decide whether it ends the loops:
  1. The attacker should take the push the defender couldn't, on hit and on block. Block matters: a blocked jab string in the corner should also end.
  2. The amount needs to be at least what the originals give for a light, or a 16 px push may still leave a jab in range. If CV0 shows the true-combo reaction cuts the stream short, push the whole class amount at the wall, not the stream's remainder.
- **Fix 2 (SF4 fireball loop): the cause is `PROJECTILE`'s flat 26 frames.** USF4's Hadoken is −2 on hit at point blank [FAT], and SF6's LP Hadoken is +2 with 34 frames of hitstun [FAT]. The port gives every projectile 26 frames in every era whatever its recovery, so a fast-recovering era fireball can be plus enough to link again. Wall pushback doesn't touch projectiles. This loop will likely survive fix 1, and needs per-era projectile stun (CV2).
- **Fix 3 (Retsu's SF6 236+LK): fine as proposed.** Retsu has no original to match. Make it knock down or end it minus, as SF6's own specials do: SF6 Ryu's LP Hadoken is +2 on hit and his Shoryuken knocks down [FAT].
- **The other groups.**
  - Mike's 91 light-low loops and the shoto jab loops are links, not chains (the port has no chains). Fix 1 ends them only if the push carries the attacker out of range within a cycle.
  - Bison's six SF1+ loops come from the class defaults: his crouching normals take 15 frames of light hitstun whatever their recovery, so they end more plus than any tuned row. Giving Bison tuned rows (CV3) would end them whatever fix 1 does.

## 2. Hitstun, blockstun and hitstop

### Ryu's normals, advantage on hit / on block

The port's numbers are the tuned targets on Ryu's 1987 animation. An era style's real number differs by that era's change in recovery (see above). CV0 measures them.

| Move | Port (all eras) | ST [SC-export] | Alpha 3 [SC-export] | 3rd Strike [FAT] | USF4 [FAT] | SFV [FAT] | SF6 [FAT] |
|---|---|---|---|---|---|---|---|
| 5LP | +5 / −1 | +4 | +4 / +3 | +4 / +4 | +5 / +2 | +4 / +2 | +4 / −1 |
| 5MP | +3 / −2 | +7 (far) | — | +5 / +4 | −1 / −4 | +6 / +2 | +7 / −1 |
| 5HP | +2 / −4 | −7 (far) | — | −1 / −3 | +4 / 0 | +3 / −1 | +4 / −2 |
| 5LK | +4 / −1 | 0 (far) | −1 / −2 | +2 / +2 | +2 / −1 | −1 / −2 | +2 / −4 |
| 5MK | +1 / −5 | +3 | — | −4 / −5 | −2 / −5 | +2 / −2 | +4 / −4 |
| 5HK | +2 / −4 | −7 / −3 (far) | — | −3 / −5 | −2 / −6 | +4 / −1 | +9 / +1 |
| 2LP | +5 / −1 | +4 | +4 / +3 | +3 / +3 | +5 / +2 | +3 / +2 | +4 / −1 |
| 2MP | +3 / −2 | +7 | +4 / +3 | +4 / +3 | +5 / +2 | +4 / +2 | +5 / 0 |
| 2HP | +2 / −4 | −12 / −9 | −6 / −7 | −6 / −8 | −13 / −18 | −7 / −10 | +1 / −7 |
| 2LK | +5 / −1 | +4 | +3 / +2 | +1 / +1 | +2 / −1 | +2 / +1 | +3 / −1 |
| 2MK | +3 / −2 | +3 | +2 / +1 | −2 / −3 | 0 / −2 | +2 / −1 | +1 / −6 |
| 2HK | 0 / −10 | KD / −9 | KD / −14 | KD / −13 | KD / −14 | KD / −11 | KD / −12 |

The Super Turbo export gives one value per move. Alpha 3's export gives hit as normal / counter-hit; the normal value is shown. A dash marks Alpha 3 cells the export's layout didn't let me pair with a move reliably.

What the table shows:

- **On block, the port is too minus before SF6.** Lights are −1 in the port. In Alpha 3, 3rd Strike, USF4 and SFV they are +1 to +4. Blocked pressure in those eras is weaker than the originals, and the CPU's blocked-string choices are tuned on the wrong numbers.
- **On hit, the port's spread is too narrow.** Originals range from −13 (USF4 2HP) to +9 (SF6 5HK). The port keeps every heavy at +2. Combos that need a plus heavy don't exist (3rd Strike's and SF6's target combos aside). Links from moves that are minus in the original do exist: 2HP → anything links in every port era, but in every original except SF6 it is −6 to −13 on hit.
- **The sweep never knocks down.** In every original, Ryu's 2HK knocks down. In the port it is 0 on hit and the defender stays on his feet, level with the attacker, so nothing stops the next string. This is not a #373 loop (the sweep is 0 on hit), but it changes what a combo ends in.

### Ken, Bison and Evil Ryu (advantage on hit / block)

Ken shares Ryu's rows in the port. The originals differ between the two: in USF4, Ken's 5MP is +7 / +4 and Ryu's is −1 / −4 [FAT].

| Fighter | Move | 3rd Strike | USF4 | SFV | SF6 |
|---|---|---|---|---|---|
| Ken | 5LP | +4 / +4 | +7 / +4 | +5 / +2 | +4 / −1 |
| Ken | 5MP | +4 / +3 | +7 / +4 | +3 / +2 | +4 / −2 |
| Ken | 2MK | −3 / −4 | −1 / −4 | +2 / −2 | −2 / −6 |
| Bison | 5LP | — | +5 / +2 | +5 / +3 | +4 / −3 |
| Bison | 2LK | — | +4 / +1 | +3 / +2 | +4 / −2 |
| Bison | 2MK | — | +2 / −1 | 0 / −2 | −2 / −6 |
| Evil Ryu | 5LP | — | +5 / +2 | — | — |
| Evil Ryu | 2MK | — | 0 / −3 | — | — |

The port's Bison takes the class defaults, so his normals' advantage follows his animations' recovery, not any original. Mike, Joe and Retsu are 1987 fighters with no original to match; their rows follow the class targets.

### Hitstop

- SF6 Ryu's hitstop is 9 frames on 5LP, 11 on 5MP, 13 on 5HP and the sweep, 8 on a Hadoken, 15 on a Shoryuken and 25 on a Drive Impact [FAT].
- Super Turbo freezes both sides for 14 frames on every ground normal, hit or block [Gemini: T.Akiba data and theory pages, confirmed]. The port's 14 on Ryu's authored ST contacts matches. 3rd Strike gives about 6–7 for lights, 8–9 for mediums and 10–11 for heavies, sometimes different for each side (Alex's 5HK: 13 for him, 18 for the defender) [Gemini: 3fv blog, partial]. USF4 gives 9 / 9 / 12 [Gemini: livedoor, partial]. SFV gives 8 / 12 / 15, and Ryu's 2HK 23 [Gemini: sfvsim.com]. SF6's are above.
- The port has none outside Super Turbo's authored contacts. Hitstop doesn't change frame advantage, because both sides freeze. It does decide three other things:
  - how long a player has to confirm a hit before cancelling;
  - when a cancel window that opens on contact closes (12 frames from contact in the port; SF6 counts the freeze in, so its 2MK has 9 frames of freeze and 12 to confirm [Gemini: mayuge-purys.com]);
  - what a defender can react to.

  Without it, cancels are tighter than in the originals, and CA2's "human-capable" labels are measured against a harder game than the real one.

### Counter hits and Punish Counters

- SF6's Punish Counter adds 4 frames of hitstun on Ryu's normals: 5LP +4 → +8, 5MP +7 → +11, LP Hadoken +2 → +6 [FAT, `onPC`]. The other eras [Gemini]: Super Turbo and 3rd Strike have no counter hit. 3rd Strike gives a crouching defender +25 % damage and +1 or +2 frames instead. Alpha 3 adds +12.5 % damage and +4 frames on a light or medium, and a heavy counter hit knocks down with 16 more frames of hitstop. USF4 adds +25 % damage and +1 frame on a light, +3 on others. SFV adds +20 % and +2, and its Crush Counters crumple or spin. SF6 adds +20 % and +2 on a counter hit, +20 % and +4 on a Punish Counter.
- The port's SF6 Punish Counter only drains Drive (`sf6_is_punish`). It adds no hitstun and no damage. Other eras have no counter-hit bonus. Combos that start from a counter hit (SF6's Punish Counter 5HP → 5HP, SFV's crush counters) don't exist.

## 3. Juggles

- **SF6** gives each move a juggle start, increase and limit [FAT `jugStart`, `jugIncr`, `jugLimit`].
  - The hit that puts the defender in the air sets his count to that move's start. Each later hit adds its own increase. A move can hit him only while his count is at or below the move's limit.
  - Ryu's Shoryuken starts at 1, adds 1 and has a limit of 5 (7 on its first frames), so it juggles after most launchers.
  - The Tatsumaki starts at 4 and adds 4, with a limit of 3. Once it hits, little can follow it.
  - The Drive Reversal starts at 200, so nothing juggles after it.
- - **The older eras** [Gemini]:
  - Super Turbo has no juggle counter. Fixed groups of moves can juggle, each with a cap: Ryu's Shinku Hadoken 4 hits, his jump MP 2. Every other air hit resets the defender or knocks him down [T.Akiba theory page, confirmed].
  - Alpha 3 knocks down with air recovery, and limits hits in the corner. A crouch-cancel quirk lets V-ism juggles go on without end [sfzero3.web.fc2.com, confirmed].
  - 3rd Strike counts a 削減値 from 0 to 15. Each value sets a timer within which a juggle must land: 121 frames at 1, 41 at 5, 1 at 10 and over. Jump attacks and the universal overhead count 3 [3fv blog, confirmed]. Ryu's own values are unconfirmed.
  - USF4, SFV and SF6 all use start, increase and limit, as SF6 does. A juggle start of 0 is a free juggle [w.atwiki.jp/sf4, sfvsim.com, Capcom].
  - None of the six games shortens hitstun as a combo goes on. Pushback, juggle limits and damage scaling end combos.
- **The port** has one rule for every era: a multi-hit move keeps hitting while the defender's count is under that move's hit count. Because each move's limit is its own hit count, no move juggles after a different move. The originals' juggles are missing in every era:
  - SF6's juggles after a launcher, such as the Shoryuken after a hit that leaves the count at 5 or less;
  - 3rd Strike's and SF4's juggle combos;
  - Alpha 3's air resets and juggle combos.

  This makes the game more restrictive, never looser. It doesn't explain any #373 loop. Adding juggles later must come with each era's limit, or it will add loops.

## 4. Lighter pass

| Topic | Port | Originals | Effect on combos |
|---|---|---|---|
| Cancel window | 12 frames from contact, every era; lights and mediums only, 5HP not cancelable | Super Turbo: a special cancel up to 20 frames from the move's start (6 plus the 14 of hitstop); light rapid-fire chains, after which a special cancel isn't allowed [Gemini: T.Akiba]. USF4: chained lights can't be special-cancelled [Gemini: w.atwiki.jp/sf4]. SF6: the window is hitstop plus the move's cancel window, 12 frames on 2MK; Ryu's 2HP cancels only on its first active frame [Gemini: Capcom frame data]. 3rd Strike: Ryu has a far 5HP > 5HK target combo. | Ryu's 5HP can't be cancelled, though it cancels into specials in SF6 and SFV, and up close in 3rd Strike and USF4 [FAT `xx`]. The port has no chains; USF4's and SF6's light chains and 3rd Strike's far 5LP self-chain are missing [FAT `xx`]. Some era combos are missing, but no loop is added. |
| Motion input | 32 frames between directions; button within 6 frames after the motion ends | Super Turbo: about 8–14 frames between steps [Gemini, partial]. 3rd Strike: about 10 [Gemini, partial]. SFV: a quarter-circle about 10–12, a Shoryuken about 7 [Gemini, partial]. SF6: 7–12 between steps, 8 frames for the Shoryuken's button and 10 for a Super Art's [Gemini: note.com]. | Close to SF6's and SFV's. Super Turbo, 3rd Strike and USF4 have no button buffer for links. The port's links are easier than theirs. |
| Input buffer | Optional recovery buffer (`recovery_buffer_window`) | SF6 buffers 4 frames [Gemini: note.com]. SFV 4 frames, called "3" in English [Gemini: atwiki]. USF4, 3rd Strike and Super Turbo: none for normals, so links are strict. USF4's reversals buffer 3 or 5 frames [Gemini, partial]. | CA2's human-capable labels should use each era's buffer. |
| Charge time | 40 frames for every era's charge move | 3rd Strike 43 frames [Gemini: stars.ne.jp]; the others unconfirmed in this pass | Charge moves come out faster than in eras with longer charge times. This affects Bison's combos. |
| Damage scaling | SF6's general schedule, every era; no starter scaling | SF6: 20 % starter scaling on lights, 5MK and others, plus 30 % on Shoryuken [FAT `dmgScaling`]. USF4 uses the same schedule as SF6's general one, by move [Gemini: atwiki]. SFV loses 10 % a move, 100, 90, 80 [Gemini: hatenablog]. Super Turbo has none [Gemini: T.Akiba]. Alpha 3 scales in brackets of hits, by ism [Gemini, partial]. 3rd Strike uses separate counters by strength [Gemini, partial]. Gemini's SF6 light starter is 10 %; FAT's 20 % is the primary value. | Combo damage is wrong in ST (no scaling) and in eras with their own schedules. Combos are only possible or impossible by frames, so this changes damage, not combos. |
| Stun and dizzy | SF KESSEN only | Ryu's 5LP gives 70 stun in SFV, 50 in USF4, and 3 points in 3rd Strike [FAT]. Every era but SF6 has a stun meter. Ryu takes 30 to the first dizzy in Super Turbo, 40 in Alpha 3, 64 in 3rd Strike, 1000 in USF4 and SFV. SF6 has none, but a Burned-Out defender hit by a Drive Impact in the corner is stunned [Gemini]. | No dizzy combos in any era. Long combos are never punished by a dizzy reset. |
| Throw tech | 7 frames after the throw connects, every era; 28 px push | SF6 7 frames, 3rd Strike 5 (`sf1plus-reference-numbers.md` 3.7). Super Turbo has no tech, only a 13-frame throw softening for the new characters. Alpha 3 softens in 7. USF4 techs in 7 (about 10 standing). SFV techs in 7. SF6 gives 9 frames from the grab [Gemini]. The port's 7 frames match SFV and USF4. Gemini's 9 for SF6 differs from the 7 in the port's reference doc; a trace or Capcom's data should settle it. | Small effect on okizeme only. |
| Wake-up | 13 frames of throw invulnerability after get-up | Throw invulnerability after get-up: Super Turbo up to 13 frames, Alpha 3 5, SFV 2, SF6 1 [Gemini]. Get-up: Super Turbo 65 frames for Ryu, Alpha 3 51, 3rd Strike 77 (50 quick), USF4 31 face up and 21 face down [FAT `wakeFaceUp`, `wakeFaceDown`] | Affects okizeme only. |
| Drive Rush | +4 on the cancelled normal's hit and block (`sf6_take_rush_bonus`) | +4 on hit and block [Gemini: Capcom patch notes] | Matches. |
| Focus crumple | 20-frame pause, 32 for a charged Senha | About 70–80 frames for the whole crumple in USF4 [Gemini, partial]. The port's 20 is a pause before its own crumple, not the whole fall; CV0 should measure the full time. | Decides which follow-ups reach after a crumple. Unmeasured. |
| V-Trigger cancel, Alpha Counter | V-Trigger cancel and Alpha Counter not checked in the port in this pass | SFV's V-Trigger cancel replaces the move's recovery with a fixed advantage for each move. Alpha 3's Alpha Counter costs a stock (A-ism) or half the Custom gauge (V-ism) and 16 dots of Guard Power [Gemini] | Left for CV0 to measure. |

## 5. Pushboxes, corner spacing and the 1987 camera push

- **The port's pushboxes are the 1987 poses' body extents** (entity bytes +0x16 to +0x19, read per frame by `push_apart`, 0x43d7c). Era styles draw new art on the 1987 poses' boxes, so every era has 1987 pushboxes. Only a few authored Super Turbo cases differ. Sagat's Tiger Genocide against Ken splits a 39 px overlap between both fighters, and Ken's Shoryureppa against Ryu splits a 32 px one.
- **The 1987 game does push the attacker, through the camera.** When the defender is clamped at the edge of the screen, his clamped step becomes a camera request. The camera scrolls and moves the other fighter back by the same amount ([punch.md](../reference/punch.md) §8, 0x43b34). Once the camera reaches the end of the stage (0x180), it can't scroll, so the request does nothing. **In the stage corner, nothing pushes the attacker.** This is the case #373's check searches. Midscreen, at the screen's edge, the 1987 camera already acts like wall pushback, so fix 1 only has to cover the stage corner.
- **Original pushbox widths.** No source publishes numeric pushbox widths for any of the six games; they sit in the ROMs and move scripts, and hitbox viewers show them [Gemini: mame-rr-scripts `sf2-hitboxes.lua`, Doctor Guile's ST diagrams, sfvsim.com, Wael3rd/SF6_Tools]. SFV's Prima guide gives a relative scale: Ryu and Ken 7 standing and 8 crouching, heavyweights 9 and 10 [Gemini, partial]. 3rd Strike puts Ryu and Ken in the middle width group; the widest defenders can be crossed up in the corner, thinner ones can't [Gemini: 3sdojo, Game Restaurant]. All six games agree on the rule that matters here: when the defender's pushbox meets the wall, the rest of the push moves the attacker [Gemini: Infil, sfvsim.com, 3rd Strike and SF4 wikis].
- **Effect.** With no attacker push in the corner, the gap after a hit is the 1987 pushbox gap plus whatever the cut-short reaction stream moved the defender (none, once he is against the wall). A pushbox wider than the original keeps the attacker further out and helps. A narrower one makes the loops easier. CV0 should log the corner gap after each loop's hit.

## 6. Movement (lighter pass)

FAT gives the originals in each game's own units. The port converts them with its own scale for each era (`ryu_walk_pacing.rs`): SF4 1.2 units = 64 px. SFV and SF6 are scaled from Ryu's standing pushbox. Working back from Ryu's forward walk, those scales come to about 53 px a unit in SF4, 84 in SFV and 60 in SF6.

| Topic | Port | Originals | Effect |
|---|---|---|---|
| Unit scale | SFV and SF6 converted at different scales | FAT gives SFV and SF6 Ryu the same forward walk (0.047) and throw range (0.8). | **Check.** The port's SFV Ryu walks 40 % faster than its SF6 Ryu, although the originals walk at the same speed. Every SFV distance converted at 84 px a unit is 40 % longer than SF6's. |
| Forward walk | Era speeds for Ryu only, per revision: 48 to 69 px per 16 frames (spec #138). Ken and Sagat measured in Super Turbo. Every other fighter walks at his 1987 speed. | Per fighter in every original [FAT `fWalk`] | Spacing and walk-up pressure differ for every fighter except Ryu. |
| Back walk | 1987 speed for everyone, except Ken and Sagat in Super Turbo | Ryu: SF6 0.032, SFV 0.032, USF4 0.03 [FAT `bWalk`] | Small. |
| Jump | 1987 jump in every era: 9 frames before take-off, about 27 airborne, 4 landing; 40 in all ([jump.md](../reference/jump.md)) | Ryu: SF6 4 + 38 + 3 = 45, SFV 4 + 38 + 4 = 46, USF4 4 + 36 [FAT]. Before take-off: Super Turbo 4 for Ryu and Ken, 2 for Bison [Gemini: gamedb.info]; 3rd Strike 3 [Gemini]; USF4, SFV and SF6 4 [Gemini, FAT]. Airtime: Alpha 3 forward jump 46 for Ryu, 40 for Bison [Gemini: sfzero3]; 3rd Strike 34 to 36 [Gemini]. Landing: 2 to 4 frames in every game [Gemini] | **Changes jump-ins and anti-airs.** A 9-frame pre-jump makes jumping out of pressure much slower than any original's 4. It also changes which meaty and throw setups catch a jump. A shorter airtime means a different height at which a jump-in hits, so which jump-ins link into a ground combo differs too. |
| Forward dash | SF4 32 px over 12 frames. SF6 has no plain dash, only Ken's Quick Dash special and the Drive Rush. Other eras have no dash. | Ryu: USF4 18 frames, 1.1 units (about 59 px); SFV 16 frames, 1.452; SF6 19 frames, 1.252 (about 75 px) [FAT] | The SF4 dash is a third faster and about half as far. |
| Backdash | SF4 9 frames, 32 px, invulnerable for 6 | USF4 27 frames, 0.75 units (about 40 px), invulnerable for 8, airborne for 10 [FAT]; SFV 21 frames; SF6 23 [FAT] | **Kills punishes.** The SF4 backdash recovers 18 frames sooner than USF4's. A backdash that is hard to punish weakens meaty and frame-trap setups. |
| Drive Rush | A fixed 60 px over 14 frames | SF6 Ryu: 9 to 11 frames of startup, then up to 45 frames of travel, 0.525 to 3.628 units (about 31 to 217 px); 1.878 units from a Parry [FAT] | **Kills combos.** Drive Rush combos that need the distance (5MP > Drive Rush > 5MP midscreen) may not reach. The +4 matches. |
| SF3 high and super jumps, dashes | None | 3rd Strike's high jump: 5 frames before take-off; 215 px forward over 38 frames, against 134 px over 35 for a plain forward jump [Gemini: Game Restaurant, partial]. Each 3rd Strike character has his own forward and back dash [Gemini: BastonNew]. Alpha 3 has rolls (Ryu 6 px a frame) and air guard [Gemini: sfzero3] | Missing movement only. |
| Air hits | Any hit on a jumping fighter plays the 1987 airborne reaction, invulnerable until he lands. A multi-hit move may juggle up to its own hits. | In every original, a normal that hits a jumping fighter resets him: he falls, invulnerable, and lands on his feet. Heavies, anti-air specials and supers knock him down, and launchers start a juggle under each era's limit. Alpha 3 lets a fighter recover in the air; an air counter hit floats him for a juggle [Gemini: T.Akiba, sfzero3, Game Restaurant, w.atwiki.jp/ssf4, sfvsim.com] | An air hit can't lead into a juggle or a reset. Air-to-air and anti-air confirms from the originals are missing. No loops. |
| Hurtboxes | 1987 torso hurtboxes in every era. Real hurtboxes during combo-able reactions (`reaction_boxes`). | Alpha 3: Ryu's hurtbox is 92 px standing and 64 crouching, Bison's 89 and 67 [Gemini: sfzero3]. In USF4 and SFV, Ryu's far 5HK whiffs on a crouching defender [Gemini: w.atwiki.jp/ssf4, Shadaloo C.R.I.]. 3rd Strike's crouching defender takes 25 % more damage and longer hitstun, and Ryu blocks 2 frames longer crouching, a known bug [Gemini: 3sdojo] | Which moves whiff on a crouching defender follows 1987. CV0 should log the crouching defender's loops, which made up most of Mike's #373 group. |
| Throw range | 48 px in every era (`combo/throw.rs`) | USF4 0.923 units (about 49 px), SFV 0.8 (about 67 px at the port's SFV scale, 48 at SF6's), SF6 0.8 (about 48 px) [FAT]. Alpha 3: Ryu 32 px, Ken 34, Bison 32 [Gemini: sfzero3]. 3rd Strike: Ryu and Ken 24 px [Gemini: Game Restaurant]. Whether these count from the body's edge or its centre is unconfirmed, so CV0 should measure the port's range the same way before comparing. If they are edge counts like the port's, Alpha's and 3rd Strike's throws are a third to a half shorter than the port's 48 px | Matches SF4 and SF6. SFV depends on the scale question above. |

## Ranked mismatches

Ranked by how much they change which combos exist.

| # | Mismatch | Creates or kills combos | #373 |
|---|---|---|---|
| 1 | The attacker never takes pushback at the wall, on hit or block | **Creates** every corner link loop | The cause of the jab, Mike, Bison, Joe and Evil Ryu groups. Fix 1 |
| 2 | Projectiles give 26 frames of hitstun in every era | **Creates** fireball loops where an era's fireball recovers fast | The SF4 fireball group (48). Fix 2; wall pushback won't end it |
| 3 | Every era shares SF1+'s hitstun and blockstun rows; advantage follows the 1987 tuning, not the original | **Both**: links from moves that are minus in the original (2HP); none from moves that are plus (SF6 5HK +9, ST 5MP +7) | Any loop left after fix 1 will be one of these |
| 4 | Fighters without rows (Bison) take class numbers that ignore recovery | **Creates** links from short moves | Bison's six SF1+ loops |
| 5 | The sweep doesn't knock down in era styles | **Creates** follow-ups after a sweep; no hard reset | Not seen yet; the loop check would find it if the sweep were plus |
| 6 | No hitstop | Tightens every cancel and confirm | No loops; CA2's human-capable labels are measured against a stricter game |
| 7 | No juggles beyond a move's own hits | **Kills** every era's juggles | No loops; a juggle system added later needs its limits |
| 8 | No counter-hit or Punish Counter hitstun | **Kills** counter-hit combos | No |
| 9 | No chains; 5HP can't be cancelled in any era | **Kills** era chains and 5HP cancels | No |
| 10 | SF6 damage scaling in every era; no starter scaling | Damage only | No |
| 11 | No stun or dizzy outside SF KESSEN | **Kills** dizzy combos; no stun as a limit on long combos | No |
| 12 | Motion, buffer, charge and tech windows the same in every era | Changes what a human can do, not what's possible | No; affects CA2's labels |
| 13 | The 1987 jump in every era (9 frames before take-off) | Changes which jump-ins link and which setups catch a jump | No |
| 14 | A jumping fighter hit by a normal is knocked down, not reset | **Kills** air-to-air follow-ups and resets | No |
| 15 | SF4 backdash 9 frames (USF4 27); SF6 Drive Rush a fixed 60 px | **Kills** backdash punishes and long Drive Rush combos | No |
| 16 | SFV distances converted at a scale 40 % larger than SF6's | Changes SFV spacing and throw range | No |

## Overlap with #373, PS13 and the stronger-CPU tests

- **#373.** Fix 1 is mismatch 1. Fix 2 is mismatch 2. Fix 3 has no original to follow and stands on its own. CV1 below doesn't duplicate fix 1: it gives it the originals' amounts and asks for blocked strings to be covered too. Fix 1 should land first. Each CV ticket after it reruns the infinite check (`--ignored`, about two hours, on the desktop) and must add no loop.
- **PS13 (#399).** PS13 tunes the play styles on combo routes. Every CV ticket from CV2 on changes those routes: which links exist, how much damage they do, which blocked strings are safe. If the CV tickets come before PS13, the styles are tuned once, as with the meter tickets.
- **The stronger-CPU tests.** The route-book, World Tour and command-throw checks read rates from salted fights. Changing stun, pushback or projectile hitstun moves those rates. Each ticket re-baselines only the tests its own era moves, and reports what moved.
- **CA2's human-capable labels.** Mismatches 6 and 12 decide what a human can input. The labels should use each era's buffer, motion window and hitstop once CV11 and CV16 land.

## Proposed tickets

None are filed. They wait for the maintainer's approval. As with MG1–MG11, every ticket:
- starts from a failing test that reads the cited value;
- leaves Faithful 1987 untouched;
- confirms any [Gemini] value against a primary source first;
- runs the full suite and the infinite check, and re-baselines only what its own era moves.

| Ticket | What it delivers | Blocked by | #373, PS13 |
|---|---|---|---|
| **CV0** Era combo probe | A report tool (an example, not a suite test) that plays every listed fighter's normals in every era style against a standing and a crouching defender, midscreen and in the corner. For each normal it logs advantage on hit and block, the defender's push, the corner gap after the hit, and the jump, dash and backdash frames. Its output is the baseline every later ticket compares with the originals. No behaviour changes. Runs on the desktop. | none | Tells #373's fix 1 how far each hit really pushes |
| **CV1** Wall pushback: the originals' amounts | Adds to #373's fix 1, as a comment there, not a new issue. At the stage corner the attacker takes the push the defender couldn't, on hit and on block, at least the class amount. Projectiles are left out, as in every original. A ROM trace of Super Turbo (and FAT for SF6 where it helps) gives each class's amount. | CV0 | Is #373's fix 1 |
| **CV2** Projectile hitstun by era | Each era's fireballs take their own hitstun and blockstun, so Ryu's Hadoken matches the original's advantage (USF4 −2, SF6 +2 at point blank). Ends the SF4 fireball loop. | CV0 | Is #373's fix 2 |
| **CV3** Bison's stun rows | Bison gets tuned rows like the other fighters, so his crouching normals end at the class targets in SF1+ and, where an original exists, at its values. Ends his six loops whatever fix 1 does. | CV0 | One #373 group |
| **CV4** SF6 stun rows | Ryu's, Ken's, Bison's and Evil Ryu's SF6 normals take SF6's hitstun and blockstun [FAT], so their advantage matches. | CV1, CV2 | Changes PS13's routes; re-baseline SF6 stronger-CPU tests |
| **CV5** SFV stun rows | Same, from FAT's SFV data | CV1, CV2 | Same, SFV |
| **CV6** SF4 stun rows | Same, from FAT's USF4 data | CV1, CV2 | Same, SF4 |
| **CV7** SF3 stun rows | Same, from FAT's 3rd Strike data, with its crouching hitstun bonus | CV1, CV2 | Same, SF3 |
| **CV8** Alpha stun rows | Same, from the export's Alpha 3 data. A MAME trace settles the cells the export doesn't (as MG6) | CV1, CV2 | Same, Alpha |
| **CV9** Super Turbo check | Compares the ST revision deltas and authored contacts with the export's one-value advantages and Super Turbo's flat 14-frame hitstop. Fixes what differs. | CV0 | Same, ST |
| **CV10** Sweep knockdown | Each era's sweep knocks down as in its original. | CV0 | Changes what combos end in |
| **CV11** Era hitstop | Each era freezes both sides on contact by its own values, and cancel windows count after the freeze. | CV4–CV9 | CA2's labels |
| **CV12** Counter hits | Each era's counter-hit and Punish Counter hitstun and damage bonuses. | CV4–CV8 | PS13's punish routes |
| **CV13** Movement by era | Jump timings (4 frames before take-off, not 9), SF4 dash and backdash, SF6 Drive Rush distance, and the SFV-against-SF6 unit scale. | CV0 | Changes jump-ins and okizeme; re-baseline route-book tests |
| **CV14** Juggles by era | Each era's juggle rule (SF6, SFV and USF4 start, increase and limit; 3rd Strike's 削減値; Alpha's air recovery; ST's groups), SF6 first. A design pass decides the order before tickets. | CV4–CV8 | Adds routes; the infinite check must pass |
| **CV15** Scaling, stun and throws by era | Each era's damage scaling (none in ST, SFV's 10 % steps), stun meter and dizzy, and throw-tech window. | CV4–CV8 | Damage on PS13's routes |
| **CV16** Input leniency by era | Each era's button buffer, motion window and charge time, so CA2's human-capable labels use the right game. | none | CA2's labels |
