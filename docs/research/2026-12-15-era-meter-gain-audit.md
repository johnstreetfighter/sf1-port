# Era meter gain against the original games

2026-12-15. A read-only audit of how each era style's meters fill in the port, compared with the original games. Nothing in the engine was changed. Ryu is the worked example throughout, with Ken, Sagat and Birdie where the port has rules of its own for them.

## Summary for the maintainer

- **Super Turbo matches the arcade.** The gauge is 48. Normals give 2/1, 4/3 and 5/4 on hit/block by strength. Specials pay once at start, whiffed or not: Ryu's Hadoken 2, Shoryuken 7, Tatsumaki 6; Ken's Shoryuken 8; Sagat's Tiger Uppercut 7 and Tiger Knee 6. Two small gaps: Sagat's low Tiger Shot pays 3 against 5 in the arcade, and Ken's Crazy Kicks pay nothing against 6.
- **SF3 fills at roughly a quarter of the 3rd Strike rate, and its specials build nothing.** Our SF3 normals give a flat 4 on hit and 2 on block. 3rd Strike gives Ryu 2, 11 and 19 on hit for light, medium and heavy, and 21 for a Shoryuken hit; ours gives specials 0. Whiffs and the defender also gain in 3rd Strike, but not in ours. The Art bars themselves (112, 128 and 96) and the EX cost (40) are right. **This is the most likely reason SF3 Ryu rarely spends a Super Art.**
- **Alpha has the wrong gauge sizes and the wrong gain table.** Alpha 3's X-ism and V-ism gauges hold 144, like A-ism. Ours hold 48 and 96, so they fill three times and one and a half times too fast. Our Alpha styles use the Super Turbo normal table. Their specials build nothing, though Alpha 3 pays for every special. Being hit pays nothing in ours. A blocked hit pays the defender 3, which no source supports.
- **SF4 pays every normal like a light and pays specials only at start.** Throws and Focus Attacks pay nothing. The Revenge gauge fills after about two thirds of the damage USF4 needs.
- **SF5 pays a flat Critical Art amount per hit**, with nothing on block or at a special's start. The defender's V-Gauge gain is about half the source rate. V-Skill and Crush Counter gains are off by about 2–3×, and Ryu's V-Trigger II costs 3 stocks where SFV costs 2.
- **SF6's Drive economy differs most.** Drive regenerates about 3½ times too fast and never grows on hit. A blocked normal drains none of it, and a Punish Counter drains a flat bar instead of the move's value. Burnout ends in about 7 seconds where SF6 takes about 20. Super Art gain is a flat amount on hit, with nothing on block and nothing for the defender.

The ranked list of mismatches and the proposed tickets are at the end.

## Method and sources

- **Port.** `crates/sf-engine/src` at `main` 567461c:
  - the shared award `era_meter_gain` (`era_fight.rs:2442`) and gauge sizes in `set_gauge_mode` (`era_fight.rs:1057`);
  - SF2 and Alpha awards in `fighter.rs`: `era_move_started` (about line 7853), `era_normal_contact` (about 7957) and `alpha_guard_contact` (about 10163);
  - Guard Power in `GuardPower` (`era_fight.rs:398`);
  - the era modules `era_fight/sf3.rs`, `sf4.rs`, `sf5.rs` and `sf6.rs`.
- **[FAT]** FAT's open frame data (github.com/D4RKONION/FAT, GPL-3.0), read from the local copy in `tools/reference/local/frame-data/fat/`:
  - `3SFrameData.json`: `meterAtkWhiff`, `meterAtkHit`, `meterAtkBlk`, `meterOppHit`, `meterOppBlk`;
  - `USF4FrameData.json`: `meterGain`, given as start/hit;
  - `SFVFrameData.json`: `vgauge1`, `vgauge2`, `ccVG`;
  - `SF6FrameData.json`: `DGain` (Drive on hit), `DDoB` (opponent's Drive on block), `DDoH` (opponent's Drive on Punish Counter), `SelfSoH`/`SelfSoB` (own Super on hit/block), `OppSoH`/`OppSoB` (opponent's Super on hit/block).
- **[SC-export]** The owner's local export of the SuperCombo wiki in `tools/reference/local/frame-data/supercombo/data/`, read locally and never fetched:
  - `ssf2t/raw_wikitext/super_street_fighter_2_turbo_{ryu,ken}.json`: the `meter =` cells;
  - `sfa3/raw_wikitext/street_fighter_alpha_3_ryu.json`: the "Meter on whiff/hit" cells, given per -ism.
- **[SFVSim]** The sfvsim.com script snapshots already cited in [ryu-sfv-v-system-revisions.md](ryu-sfv-v-system-revisions.md) and [birdie-sfv-moveset-audit.md](birdie-sfv-moveset-audit.md).
- **[Gemini]** A Gemini research pass through the Antigravity CLI on 2026-12-15, which fetched nothing from SuperCombo or EventHubs. It came back with Google grounding redirect links, not stable URLs, so the sites are named here instead. Treat these as secondary until someone checks the page:
  - ilitirit-za/ssf2t-decomp on GitHub and sf2.gamedb.info (ST);
  - sfzero3.web.fc2.com, seesaawiki.jp, kakuge.com and hypplcs.com (Alpha);
  - stars.ne.jp and coocan.jp (3rd Strike);
  - atwiki.jp and sakura.ne.jp (SF4);
  - d1sion.com, primagames.com and capcom.com patch notes (SFV);
  - streetfighter.com frame data and battle-change notes, and note.com and kagewebsite.com lab notes (SF6).

  Gemini's raw answer is kept outside the repo.

### Units

The port counts every gauge in 48-point stocks (`STOCK_AT`, `era.rs:675`). Original values below are converted to port points.

| Gauge | Port size | Original size | One port point is |
|---|---|---|---|
| ST Super | 48 | 48 [Gemini: ssf2t-decomp] | 1 native point |
| Alpha 3 A-ism / X-ism / V-ism | 144 / 48 / 96 | 144 / 144 (one level; some say 96) / 144 [Gemini] | 1 native point (A-ism) |
| SF3 Ryu Art bars | 112×2 / 128 / 96 | 112×2 / 128 / 96 [Gemini: JP guides; some English guides give 8 less] | 1 native point |
| SF4 Super | 192 | 1000 [Gemini; FAT costs −250/−1000] | 5.2 |
| SF4 Revenge | 640 sub-HP of damage taken | 1000, filled by about 900 damage on Ryu [Gemini] | see SF4 |
| SF5 Critical Art | 144 | 900 (EX 300) [Gemini: SFVSim] | 6.25 |
| SF5 V-Gauge stock | 48 | 300 [SFVSim] | 6.25 |
| SF6 Drive | 288 | 60,000 [FAT; Gemini] | 208.3 |
| SF6 Super Art | 144 | 30,000 [FAT] | 208.3 |

Life is 960 sub-HP in the port, which stands for 1000 vitality on Ryu-class SF4 and SF5 fighters.

## SF2 / Super Turbo (Super meter)

Only ST New loadouts have a gauge. Old characters and the WW/CE/HF/Super revisions have none, as in the arcade.

| Event | Port gain | Original (ST) | Source | Verdict |
|---|---|---|---|---|
| Gauge size | 48 | 48 | Gemini (ssf2t-decomp) | match |
| Light normal hit / block | 2 / 1 | 2 / 1 | SC-export Ryu; Gemini | match |
| Medium normal hit / block | 4 / 3 | 4 / 3 | SC-export Ryu; Gemini | match |
| Heavy normal hit / block | 5 / 4 | 5 / 4 | SC-export Ryu; Gemini | match |
| Normal whiff, throw | 0 | 0 | Gemini | match |
| Special extra on hit or block | 0 | 0 (paid once at start) | Gemini | match |
| Ryu Hadoken / Shoryuken / Tatsumaki start | 2 / 7 / 6 | 2 / 7 / 6 | SC-export Ryu; Gemini (ssf2t-decomp) | match |
| Ryu air Tatsumaki start | 6 | 6 | Gemini (partial) | match |
| Ken Hadoken / Shoryuken / Tatsumaki start | 2 / 8 / 6 | 2 / 8 / 6 | SC-export Ken | match |
| Ken Crazy Kicks start | 0 | 6 | SC-export Ken | mismatch |
| Sagat Tiger Uppercut / Tiger Knee start | 7 / 6 | 7 / 6 | Gemini (sf2.gamedb.info, partial) | match |
| Sagat high / low Tiger Shot start | 3 / 3 | 3 / 5 | Gemini (sf2.gamedb.info, partial) | mismatch (low shot) |
| Defender, hit or blocking | 0 | 0 | Gemini | match |
| Other ST New fighters' specials | 0 | per move (Zangief SPD 20, Guile Sonic Boom 7, ...) | Gemini (partial) | unknown: the port lists only Ryu, Ken and Sagat |

## SFZ / Alpha (Super Combo gauge, -isms and Guard Power)

The port gives every Alpha revision (SFZ1, SFZ2, SFZ2A, SFZ3) the same table:

- the ST normal table on hit and on block;
- +3 to the defender per blocked hit (`alpha_guard_contact`);
- nothing for specials.

Only the private Evil Ryu fights pay for special starts (7/2/6). The sources below disagree on some numbers. SC-export is the per-move SuperCombo table; Gemini's sfzero3 figures are class baselines.

| Event (Alpha 3 Ryu) | Port | Original | Source | Verdict |
|---|---|---|---|---|
| A / X / V gauge size | 144 / 48 / 96 | 144 / 144 (or 96) / 144 | Gemini (seesaawiki, sfzero3; X-ism partial) | mismatch (X and V fill 3× and 1.5× too fast) |
| Light normal whiff / hit | 0 / 2 | 0 / 1 | SC-export; Gemini | mismatch |
| Medium normal whiff / hit, A-ism | 0 / 4 | 1 / 3 (SC) or – / 4 (Gemini) | SC-export; Gemini | mismatch (whiff); hit disputed |
| Medium normal hit, X/V | 4 | 4 (SC) or 5 (Gemini) | SC-export; Gemini | disputed |
| Heavy normal whiff / hit, A-ism | 0 / 5 | 1 / 4 (SC) or – / 5 (Gemini) | SC-export; Gemini | mismatch (whiff); hit disputed |
| Heavy normal hit, X/V | 5 | 6 (SC) or 7 (Gemini) | SC-export; Gemini | mismatch |
| Normal on block (attacker) | 1 / 3 / 4 | less than on hit; values unconfirmed | Gemini | unknown |
| Hadoken start / hit, A / X-V | 0 / 0 | 1 / 3, and 3 / 4 | SC-export | mismatch |
| LP Shoryuken start / hit, A / X-V | 0 / 0 | 4 / 1, and 7 / 3 | SC-export | mismatch |
| Tatsumaki start / per hit, A | 0 / 0 | 3–4 / 3 | SC-export | mismatch |
| Being hit (defender), A / X-V | 0 | 1 / 3 | Gemini (sfzero3) | mismatch |
| Blocking (defender) | +3 per hit | unconfirmed | Gemini | unknown, and probably wrong (it looks like SFA2's being-hit +3) |
| Alpha Counter cost | 1 stock (half the V gauge) | 48 (A) / 72, half the gauge (V) | Gemini | match in proportion |
| Guard Power, Ryu A=V / X | 60 / 72 | 60 / 76 (X is +16 by cast tier) | Gemini (sfzero3, kakuge; A-ism disputed: 68 in one English guide) | A/V match; X mismatch |
| Guard Power per-character tiers | one value for everyone | 48–72 by fighter | Gemini | mismatch |
| Guard Crush penalty | −12 to maximum, floor half | −16, floor 16 | Gemini (sfzero3) | mismatch |
| Alpha Counter Guard cost | −12 | −16 | Gemini | mismatch |
| Guard Power recovery start | 60 frames unguarded | 120 frames | Gemini (sfzero3) | mismatch |
| Guard Power per block | 4 / 7 / 10, specials 8 | order confirmed, integers unconfirmed | Gemini | unknown |
| SFA2 being hit | 0 | +3 | Gemini (hypplcs) | mismatch |
| SFZ1 / SFZ2 per-move table | ST table | unconfirmed | Gemini | unknown |

## SF3 (Super Art gauge)

The port: normals 4 on hit, 2 on block and 0 on whiff; specials 0 at start and on contact; 0 for being hit; +8 for a parry (`sf3.rs:761`); EX costs 40. In FAT the hit and block totals include the whiff amount (Gemini, stars.ne.jp).

| Event (3rd Strike Ryu) | Port whiff / hit / block | Original whiff / hit / block | Defender on hit / block | Source | Verdict |
|---|---|---|---|---|---|
| Art bars 112×2 / 128 / 96 | same | same | – | Gemini (JP guides) | match |
| EX cost | 40 | 40 | – | FAT; Gemini | match |
| Light normals | 0 / 4 / 2 | 0 / 2 / 1 | 0 / 0 | FAT | mismatch (port double) |
| Medium normals | 0 / 4 / 2 | 2 / 11 / 6 | 2 / 0 | FAT; Gemini | mismatch (port about ⅓) |
| Heavy normals | 0 / 4 / 2 | 3 / 19 / 10 | 4 / 0 | FAT; Gemini | mismatch (port about ⅕) |
| 6HP Kyuubi Kudaki | 0 / 4 / 2 | 4 / 21 / 12 | 4 / 0 | FAT; Gemini | mismatch |
| Throws | 0 | 0 / 8 / – | 2 | FAT | mismatch |
| Hadoken | 0 / 0 / 0 | 0 / 1 / 1 (FAT) or 0 / 3 / 3 (Gemini) | 0 / 0 | FAT; Gemini | small mismatch |
| Shoryuken | 0 / 0 / 0 | 3 / 21 / 15 | 6 / 0 | FAT | mismatch |
| Tatsumaki (ground) | 0 / 0 / 0 | 3–6 / 18–21 / 12 | 4 / 0 | FAT; Gemini | mismatch |
| Air Tatsumaki MK / HK | 0 / 0 / 0 | 6 / 12 / 6 (FAT) or 3–4 / 25–33 / 6–8 (Gemini) | 2 | FAT; Gemini | mismatch (sources disagree on size) |
| Joudan Sokutou Geri | 0 / 0 / 0 | 3 / 19 / 10 | 4 / 0 | FAT; Gemini | mismatch |
| Parry | +8 | +4 per parried hit | – | Gemini (stars.ne.jp) | mismatch (double) |
| EX and Super Arts | 0 | 0 | – | Gemini | match |

## SF4 (Super and Revenge)

The port:

- every normal gives 4 on hit (about 21 of 1000) and 2 on block;
- a non-EX special gives 4 at start and nothing on contact;
- being hit gives `damage / 40 sub-HP`, capped at 10 (`sf4.rs:1059`);
- Revenge fills one-for-one with damage taken up to 640 sub-HP, and Ultra is ready at half.

| Event (USF4 Ryu) | Port (in /1000) | Original (/1000) | Source | Verdict |
|---|---|---|---|---|
| Light / medium / heavy normal hit | 21 / 21 / 21 | 20 / 40 / 60 | FAT; Gemini | light match, medium and heavy mismatch |
| Normal whiff | 0 | 0 | Gemini | match |
| Normal on block | 10 | builds; integers unconfirmed | Gemini | unknown |
| Hadoken start / hit | 21 / 0 | 10 / 20 | FAT | mismatch |
| LP / MP / HP Shoryuken start / hit | 21 / 0 | 30/40, 20/20, 20/40 | FAT | mismatch |
| Tatsumaki start / hit | 21 / 0 | 30 / 30 | FAT | mismatch |
| Air Tatsumaki start / hit | 21 / 0 | 10 / 40 | FAT | mismatch |
| Throw | 0 | 40 | FAT | mismatch |
| Focus Attack Lv1 / 2 / 3 | 0 | 20 / 40 / 60 | FAT | mismatch |
| EX special gain | 0 | 0 | Gemini | match |
| EX / FADC / raw Red Focus / cancel Red Focus / Super cost | 250 / 500 / 500 / 750 / 1000 | same | FAT; Gemini | match |
| Being hit (Super) | damage/40 sub-HP, max 10 | builds on hit and on block; ratio unconfirmed | Gemini | partial (port pays nothing on block) |
| Revenge full / Ultra ready | 640 / 320 sub-HP (about 667 / 333 damage) | about 900 / 450 damage on Ryu | Gemini (ign, seesaawiki; partial) | mismatch (port about 35% fast) |
| Revenge from Red Focus absorb | ×2 | ×2 | Gemini (capcomusa) | match |

## SF5 (Critical Art and V-Gauge)

The port:

- any non-EX, non-CA hit gives 5 CA points (about 31 of 900), with nothing on block, whiff or special start;
- the defender gains V at `damage / 10 sub-HP` per hit, capped at 24 (150 raw), and `white / 4` when a medium or heavy normal is blocked;
- V-Skill success +20, Crush Counter +14, V-Shift evade +24.

| Event (SFV CE Ryu) | Port (raw) | Original (raw) | Source | Verdict |
|---|---|---|---|---|
| CA gauge / EX / CA cost | 900 / 300 / 900 | same | Gemini (SFVSim) | match |
| Light / medium / heavy normal hit | 31 / 31 / 31 | 20 / 30 / 50 | Gemini (d1sion, Prima) | mismatch (flat) |
| Normal on block | 0 | half of on-hit (10 / 15 / 25) | Gemini | mismatch |
| Hadoken start / hit | 0 / 31 | 5 / 20 | Gemini (d1sion) | mismatch |
| Shoryuken, Tatsumaki start / hit | 0 / 31 | 20 / 40 | Gemini (d1sion) | mismatch |
| EX moves' own CA gain | 0 | 0 | Gemini | match |
| Defender CA gain | 0 | 0 (an `EXDefender` field exists in SFVSim; values unknown) | Gemini (partial) | match, pending |
| V stocks, Ryu VT1 / VT2 | 2 / 3 | 2 / 2 | FAT; SFVSim; Gemini | mismatch (VT2) |
| V stocks, Ken and Sagat | 3 / 2 | 3 / 2 | FAT | match |
| V stocks, Birdie | 2 / 3 | 3 / 2 | FAT; birdie audit | mismatch |
| V on taking damage | about 0.6 × damage, capped at 150 per hit | about 1.25–1.5 × damage (Ryu's own factor unconfirmed) | Gemini (Prima) | mismatch (port about half) |
| V on blocked normals and specials | white/4 on medium and heavy normals | builds from grey damage and chip | Gemini (Prima) | partial |
| Mind's Eye success | 125 | 50 (AE onward) | SFVSim; Gemini | mismatch |
| Birdie Break Time and other food skills | 100 | 50 | SFVSim (birdie audit) | mismatch |
| Crush Counter 5HP / 5HK / 2HK | 88 | 150 / 150 / 120 | FAT `ccVG` (Gemini cites an AE patch giving 120 for heavies) | mismatch |
| V-Shift evade refund | 150 | 150 | SFVSim; Gemini | match |

## SF6 (Drive and Super Art)

The port:

- Drive regenerates 1 point (208 raw) every frame after a 90-frame pause from the last spend or drain, plus 1 on a forward press;
- a parry costs 24 points (5000) to start and 1 point (208) per frame held, and a parry contact restores 48 (10,000);
- a blocked special drains 16 (3333), and a Punish Counter or Drive Impact drains 48;
- Burnout pauses for 150 frames, then refills at the normal rate;
- Super gets 4 points (833) per non-Super hit and nothing else.

| Event (SF6 Ryu) | Port (raw) | Original (raw) | Source | Verdict |
|---|---|---|---|---|
| Drive size, round start full | 60,000 | 60,000 | FAT; Gemini | match |
| Passive regen | 208 per frame | about 60 per frame (90 walking forward, 30 jumping or in hitstun) | Gemini (note.com lab notes; partial) | mismatch (port about 3.5×) |
| Regen pause after a spend | 90 frames | 20 (parry success) to 240 (whiffed parry), 120 for OD/DI/DR | Gemini (streetfighter.com for 20; partial) | mismatch |
| Drive gain on hit, light / medium / heavy normals | 0 | 250 / 1000–2000 / 2000–3000 | FAT `DGain`; Gemini (streetfighter.com) | mismatch |
| Drive gain on hit, specials | 0 | Hadoken 1000, Shoryuken 2000, Tatsumaki 2000–4000, High Blade Kick 3000–5000 | FAT; Gemini | mismatch |
| Opponent's Drive on blocked normal | 0 | −500 (lights) to −7500 (2HP) | FAT `DDoB`; Gemini | mismatch |
| Opponent's Drive on blocked special | −3333 flat | Hadoken −2500, Shoryuken −4000, HK High Blade −10,000 | FAT `DDoB`; Gemini | mismatch |
| Opponent's Drive on Punish Counter | −10,000 flat | per move: 5LP −2000, 5MP −4000, 5HP −8000, 2HP −10,000 | FAT `DDoH`; Gemini | mismatch |
| Drive Impact hit / block / PC | −10,000 / −3333 or −10,000 / −10,000 | −10,000 / −5000 / −15,000 | FAT; Gemini | partial |
| Parry start | −5000 | −5000 | FAT; Gemini | match |
| Parry hold drain | −208 per frame | −250 per frame (FAT `-5000*250~`) or −50 per frame (Gemini, kagewebsite) | FAT; Gemini | sources disagree |
| Parry success refund | +10,000 | +10,000 for strikes, +5000 for projectiles, +20,000 for DI/SA | Gemini (kagewebsite; partial) | match for strikes; mismatch for projectiles |
| Burnout length | 150 frames, then about 290 frames to refill (≈7 s) | about 1200 frames (≈20 s) | Gemini (infil glossary, impress) | mismatch |
| OD / raw Rush / cancel Rush / Impact / Reversal cost | 2 / 1 / 3 / 1 / 2 bars | same | FAT; Gemini | match |
| Super gain on hit, lights / mediums / heavies | 833 flat | 300 / 500–700 / 1000–1200 | FAT `SelfSoH`; Gemini | mismatch (flat) |
| Super gain on hit, specials | 833 | 600–1400 | FAT `SelfSoH` | mismatch |
| Super gain on block (attacker) | 0 | 50% of on-hit | FAT `SelfSoB` | mismatch |
| Super gain for defender, hit / block | 0 / 0 | 70% / 25% of the attacker's on-hit value | FAT `OppSoH`/`OppSoB`; Gemini (Capcom 2024.05 notes) | mismatch |
| Throw Super gain | 833 | 2000 | FAT; Gemini | mismatch |
| Whiff Super gain | 0 | 0 | Gemini | match |
| SA1 / SA2 / SA3 cost | 10,000 / 20,000 / 30,000 | same | FAT | match |

## Ranked mismatches

Ranked by effect on play: how often the event happens times how far off the rate is.

1. **SF3: Super Art builds at about a quarter of 3rd Strike's rate.** Mediums pay ⅓, heavies ⅕ and specials nothing, with no whiff or defender gain. This is the likely cause of SF3 Ryu rarely spending Super Arts.
2. **SF6: Drive regenerates about 3½× too fast, never grows on hit and is not drained by blocked normals.** The Drive economy runs on regen alone, so pressure and Burnout play differently. Burnout is also about a third as long.
3. **Alpha 3: the X-ism and V-ism gauges are too small** (48 and 96 against 144), so they fill 3× and 1.5× too fast.
4. **Alpha: specials build nothing and being hit pays nothing**, while every blocked hit pays the defender +3, which no source supports.
5. **SF6: Super Art gain is flat on hit and absent on block and for the defender.**
6. **SF4: every normal pays like a light, specials pay only at start, and throws and Focus pay nothing.** Revenge fills about 35% fast.
7. **SF5: CA is flat per hit and absent on block and at special start; the damage-taken V rate is about half the source's.**
8. **SF5: Ryu's VT2 needs 3 stocks (source 2) and Birdie's stocks are swapped; Mind's Eye, Birdie's skills and Crush Counter V are off by 2–3×.**
9. **SF6: Punish Counter and blocked-special Drive drains are flat instead of per move.**
10. **Alpha Guard Power details:** X-ism and per-fighter tiers, the crush penalty (−12 against −16), the Alpha Counter cost and the recovery start (60 against 120 frames).
11. **SF3: a parry pays +8 against +4.**
12. **ST: Ken's Crazy Kicks (0 against 6), Sagat's low Tiger Shot (3 against 5), and other New fighters' specials.**

### Still unconfirmed

- **Alpha:** the block and blocking integers, per-block Guard Power costs, and the SFZ1 and SFZ2 tables.
- **SF4:** the block gain, the defender's gain ratios and the exact Revenge formula.
- **SFV:** Ryu's own V-from-damage factor and the CA gain on blocked specials.
- **SF6:** the exact parry hold drain (FAT and Gemini disagree), Burnout's per-action recovery, and the crouching regen rate.

## Proposed tickets (for approval; nothing filed)

Each ticket starts from a failing test that reads the cited value.

1. **SF3 meter per move from FAT.** Award whiff, hit and block gains, plus the defender's gains, from a table seeded from FAT `3SFrameData.json` for each SF3 fighter the port offers. Set the parry gain to +4 per hit. Done when tests land Ryu's 5HP, 2MK, Shoryuken and a whiffed Tatsumaki and read FAT's values.
2. **SF6 Drive economy.**
   - Regen at 60/90/30 raw per frame, with the source's cooldowns.
   - Per-move `DGain` on hit, `DDoB` on block and `DDoH` on Punish Counter.
   - Burnout at the source's length, and the parry refund by attack type.
   - Ryu and Ken from FAT; Retsu by class.

   Done when tests show a blocked 2HP draining 7500 and a 5HP hit gaining 2000.
3. **SF6 Super Art per move.** `SelfSoH`/`SelfSoB` for the attacker, and 70%/25% for the defender. Done when a 5HP hit gives 1000 and the defender gains 700.
4. **Alpha gauges and gains.** All three -ism gauges at 144, with the Alpha Counter and V-ism thresholds rescaled. Per-move Alpha 3 whiff and hit gains by -ism, specials included, and the defender's being-hit gain. Remove the +3 for blocking unless a source supports it. Settle the SC-export and sfzero3 disagreement first: the maintainer's call, or a ROM trace.
5. **Alpha Guard Power.** Per-fighter tiers, X-ism +16, a −16 crush penalty with a floor of 16, a 16-point Alpha Counter cost and a 120-frame recovery delay.
6. **SF4 per-move meter.** USF4 `meterGain` start and hit for each move, throws and Focus. Revenge scaled to about 900 damage on Ryu, and the block rules once confirmed.
7. **SF5 V and CA economy.** Ryu VT2 at 2 stocks, and Birdie at 3/2. Mind's Eye and Birdie's skills at +50 raw. Crush Counter from `ccVG`. CA per move by strength with half on block, specials paid at start, and V from damage at the source rate.
8. **ST stragglers.** Ken's Crazy Kicks +6, Sagat's low Tiger Shot 5, and the other New fighters' specials.
