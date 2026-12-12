# Gouken and Akuma in 1987: looks, kits and how they are built

- **Date:** 2026-12-12
- **Status:** Approved by the maintainer, 2026-12-12
- **Context:**
  - [`2026-11-09-bonus-challengers-wave-2-design.md`](2026-11-09-bonus-challengers-wave-2-design.md) §3.1 B, items 3 and 4 (Gouken, slot 16; Akuma, slot 17)
  - [`2026-12-12-goutetsu-1987-design.md`](2026-12-12-goutetsu-1987-design.md), their master, whose parent moves set the scale for theirs
  - [`2026-12-12-gou-and-dan-1987-design.md`](2026-12-12-gou-and-dan-1987-design.md)
  - the research note [`docs/research/gouken-and-akuma-1987-sources.md`](../research/gouken-and-akuma-1987-sources.md)

## 1. Intent

Gouken and Gouki (Akuma) are brothers. They are Goutetsu's students and split his art between them: Gouken stripped the killing intent out of it, and Gouki took it to its end. Players know these two too well for new kits, so **they keep the kits players know, scaled down to 1987**. Each gets his first playable kit, without supers.

In 1987 both are alive.
- Gouken is alone at his mountain dojo, after Ryu and Ken have left. He is struck down only later, around the *Alpha* period.
- Gouki has had Goutetsu's prayer beads since he killed him, about sixteen years earlier.

## 2. Goals, non-goals, anti-goals

**Goals**
- Each plays as players know him, from his first playable kit.
- Each looks as Capcom drew him: Gouken in his *SF4* look, Akuma in his *Alpha* look.
- Both are even members of the cast.
- Each of their specials is a step weaker than the matching parent move of Goutetsu's.

**Non-goals**
- Akuma's canon era styles (*Super Turbo*, *Alpha*, *SF3*, *SF4*, *SF5*, *SF6*). They get a follow-up spec once he plays, drawn in his 1987 look.
- What-if styles, and SF KESSEN, for both.
- Era costumes, stages, endings, intrusions, Dramatic Battle presets and World Tour nodes. These stay as the Wave 2 design has them.

**Anti-goals**
- New invented kits for familiar characters.
- Akuma as a glass cannon, or anyone off the even scale.
- Supers in the native styles.

## 3. Lore they follow

From the research note (Capcom's C.R.I. pages, the *SFIV Official Complete Works*, *ALL ABOUT ZERO* and *ALL ABOUT Capcom Fighting Games 1987–2000*):

- **Gouken:**
  - 185 cm and 90 kg; likes dango, dislikes mosquitoes, fishing is his skill; easygoing and generous.
  - He learned the Hadouken, Shoryuken and hurricane kick from Goutetsu and refined the killing intent out of them: the "fist of nothingness".
  - His only playable kit is *SFIV*'s. It has no plain Shoryuken special: the Shoryuken is his forbidden super.
- **Gouki:**
  - 178 cm and 80 kg (the *Alpha* and *SFIV* figure); about 42 in 1987 (inferred).
  - He killed Goutetsu twenty years before *Super SFII X*.
  - His home is Gokuento, a volcanic island.
  - His first playable kit is *Super Turbo*'s (1994): a hidden boss with six specials and no supers.
- **Who struck Gouken down** changed over time. The 1995 guide says M. Bison; later canon says Gouki. Either way it happens after 1987's tournament window.

## 4. The looks (decided with the maintainer)

**Gouken: his *SF4* look.**
- Bald, with a long white beard and a white hair tail tied with one dark red bead.
- A torn black gi top on one shoulder, an olive rope belt, white trousers, barefoot.
- **No neck beads:** Gouki has Goutetsu's.

**Akuma: his *Alpha* look.**
- Red hair, a navy tattered sleeveless gi, rope belt.
- **Goutetsu's prayer beads**, and the 天 kanji on his back.

Gemini and our research differ on two details. Check them against Capcom's art before drawing:
- whether *Super Turbo*'s sprite had the beads (it does not matter for the *Alpha* look, which has them);
- whether a young, dark-haired Gouken exists in official art (it does not matter for the *SF4* look).

## 5. The kits (decided with the maintainer)

**Gouken in `SF1` and `SF1+`: *SFIV*'s kit without the super or ultras.**

| Move | Input | Kit role |
|---|---|---|
| Gohadoken (chargeable; strength sets its angle) | QCF + P | Range, anti-air (angled) |
| Senkugoshoha (sliding palm strike) | DP + P | Mobility, pressure |
| Tatsumaki Gorasen (rising spin kick) | QCB + K | Anti-air, reversal |
| Air Tatsumaki Senpukyaku | QCB + K in the air | Air control |
| Hyakkishu (flip, with its follow-ups) | DP + K | Mix-up, overhead |
| Kongoshin (counter stance, high or low) | HCB + P / K | Defence |
| Sakotsukudaki (overhead) | forward + medium punch | Overhead |

**Akuma in `SF1` and `SF1+`: *Super Turbo*'s six specials. No demon flip, no command normals, no supers.**

| Move | Input | Kit role |
|---|---|---|
| Gohadoken | QCF + P | Range |
| Zanku Hadoken (one per jump) | QCF + P in the air | Air range, pressure |
| Shakunetsu Hadoken (multi-hit) | HCB + P | Range, chip |
| Goshoryuken | DP + P | Anti-air, reversal |
| Tatsumaki Zankukyaku (ground and air) | QCB + K | Mobility, pressure |
| Ashura Senku (teleport) | DP / reverse DP + PPP or KKK | Mobility, escape |

**Gouken's `SF4` era style** comes with this work, drawn in his *SF4* look: *SFIV*'s kit with its super (the Forbidden Shoryuken). It covers **every revision** on the style card's REV row, as other fighters' `SF4` styles do:
- Ultra I (Shin Shoryuken) from `SF4`;
- Ultra II (Denjin Hadouken) from `SSF4`;
- the Ultra Double in `USF4`. It is small, and it is his only canon style.

**Balance:**
- Gouken is an even member of the cast at Sub-HP 960.
- **Akuma pays a small health cost: Sub-HP 912 (95%).** His specials stay at full strength, and his normals at Ryu's level. This is a lighter glass cannon than the Wave 2 design's 816 (decided with the maintainer).
- The Wave 2 design's `StandardTournament` boss-tier ban on Akuma, and his 1.18× incoming damage in `SF1`, both go.
- Their Hadoken and Shoryuken-line moves (Gohadoken, Goshoryuken, Tatsumaki) are a step weaker than Goutetsu's matching parent moves. He is "a small but noticeable step stronger" than his lineage.
- **Lineage moves:**
  - Goutetsu's Goushouken with both brothers' Gohadoken;
  - his rising uppercut with Akuma's Goshoryuken;
  - his Sensou Shippuukyaku with their Tatsumaki;
  - his Sensou Kuujinkyaku with Gouken's air Tatsumaki.

**Dropped from the Wave 2 design:**
- Gouken's native Senkugoshoha with a "Forbidden Shoryuken" variant in `SF1+`.
- Gouken's *SF4*-era Ultras in his native styles.
- Akuma's Hyakkishu in his native kit.
- Akuma's 816 Sub-HP.
- The PixelLab art route.

## 6. Constraints

- **Art sources:** Capcom's own art first. Every move gets a real reference before an image is generated. ADR-0006 binds only the original twelve.
- **Pipeline:** NB3 with the project's own recovery and the grid check. Rounds now run through the Antigravity CLI on the Ultra allowance, with OpenArt as the fallback (`tools/nb3/agy_round.py`). The art goes in the art pack with provenance and a ledger.
- **Cost:** about 2,500 to 3,000 OpenArt-credit equivalents each, plus Gouken's *SF4* style. On the Antigravity allowance the cost is counted in images, not credits. Either way, the maintainer hears the cost before each round. The work comes after 3.0's art and the other Wave 2 designs.

## 7. Approaches considered

- **A. Native kits first; Gouken's *SF4* style with them; Akuma's canon styles in a follow-up spec (chosen).** Akuma's six canon styles are about as much art as two fighters.
- **B. Everything now, as for Dan.** The largest bill of any Wave 2 design.
- **C. Native kits only**, with every era style later.

The maintainer chose A on 2026-12-12.

## 8. What this changes in earlier designs

- **Wave 2 design §3.1 B, items 3 and 4:**
  - their native specials are replaced by §5;
  - Akuma's Sub-HP becomes 912, and his tournament ban and `SF1` damage penalty go;
  - Akuma's canon era styles move to a follow-up spec;
  - their what-ifs are deferred.
- **BW8 (#52):** their art follows this design.

## 9. Calls made by Claude (open to the maintainer)

- **Hurtbox tiers:** Gouken wide (185 cm, 90 kg); Akuma medium (178 cm, 80 kg).
- **Gouken's Sakotsukudaki** is in his native kit. It is *SFIV*'s only command normal, and it gives him a ground overhead.
- **The Ashura Senku** keeps its invulnerability, but the frame data tunes it as an escape, not a free pass through everything.
- **The Fair CPU:**
  - Gouken is a patient counter-fighter: fireball angles, Kongoshin reads.
  - Akuma is a relentless rushdown with air fireballs and teleports.
- **Style cards:**
  - Gouken: `SF1`, `SF1+`, `SF4`.
  - Akuma: `SF1` and `SF1+` until his follow-up spec ships.
  - Neither shows placeholders.
- **Tuning order:** they are tuned against Ryu's ROM moves now, at Ryu's level. A balance test checks them again against Goutetsu's parent moves once GT3 sets those. Their frame-data tickets do not wait for GT3.
- **No separate kit sheet.** This design approves both native kits and Gouken's *SF4* style.

## 10. Left to the builder

- Frame data, damage and hitboxes, from each game's data scaled to the 1987 engine, within the balance rule.
- Gouken's Gohadoken charge levels and angles in the 1987 engine.
- The Kongoshin's high and low versions.
- The full frame lists, round order, references and voices.

## 11. Settled in the grilling (2026-12-12)

- **The native-kit rule** is now §3.0 of the Wave 2 design, for every wave. Familiar fighters keep their known kit from the playable version closest to 1987, with no supers. Fighters with little canon get designed kits. Everyone is on the even scale.
- **Later work:**
  - Akuma's canon styles get a follow-up spec.
  - The two art details are checked before drawing.
  - Their tuning is checked again once Goutetsu's GT3 lands.
