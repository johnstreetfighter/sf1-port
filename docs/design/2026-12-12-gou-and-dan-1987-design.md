# Gou Hibiki and Dan in 1987: looks, kits and how they are built

- **Date:** 2026-12-12
- **Status:** Approved by the maintainer, 2026-12-12
- **Context:**
  - [`2026-11-09-bonus-challengers-wave-2-design.md`](2026-11-09-bonus-challengers-wave-2-design.md) §3.1 B (Gou Hibiki, slot 14; Dan, slot 15)
  - [`2026-11-03-bonus-roster-by-lore-design.md`](2026-11-03-bonus-roster-by-lore-design.md)
  - [`2026-12-12-chun-li-1987-design.md`](2026-12-12-chun-li-1987-design.md) and [`2026-12-12-dorai-1987-design.md`](2026-12-12-dorai-1987-design.md), the same treatment
  - research: [`docs/research/gou-and-dan-1987-sources.md`](../research/gou-and-dan-1987-sources.md) and [`docs/research/ryo-and-mr-karate-moves.md`](../research/ryo-and-mr-karate-moves.md)

## 1. Intent

Gou Hibiki took Sagat's right eye and died for it. That is why Sagat wears the patch in 1987. His son Dan was taken in by Gouken to learn the Ansatsuken, and thrown out when Gouken saw he only wanted revenge. In 1987 Dan is newly expelled and still hunting Sagat. The Saikyo-ryu comedy is still ahead of him.

They are a father and son built as a pair:

- **Gou** is a complete master of his own street karate, playing as close to SNK's Mr. Karate as we can without copying him. Capcom created Gou as a Mr. Karate parody.
- **Dan** is the earnest, angry son with half-learned moves: a step behind both Ryu and his father.

## 2. Goals, non-goals, anti-goals

**Goals**
- Each looks like Capcom's own art of him.
- Gou plays like Mr. Karate: ki blast, rushing kick, rapid punches, rising knee flurry, an old master's swagger.
- Dan plays earnest and aggressive with his unfinished moves. His native styles have no taunts and no comedy.
- The lineage between them shows in play, through lineage moves.
- The KESSEN Dan is the inverse of the parody: the son who finished both schools.

**Non-goals**
- Gou's what-if era styles and his SF KESSEN style, and Dan's what-if styles (`SF2 ST`, `SF3 3S`, `SF6`). They get a later design once he plays, as for Dorai.
- Era costumes (Dan's later hot-pink gi could be one), stages, endings, intrusions, Dramatic Battle presets and World Tour nodes. These stay as the Wave 2 design has them.

**Anti-goals**
- Gou as a stronger Dan with Dan's moves.
- Dan as the clown in 1987.
- Anything of SNK's crossing into our game beyond what a move does (see §6).
- Gou labelled "Saikyo". Saikyo-ryu is Dan's, and comes later.

## 3. Lore they follow

From the research note:

- **Gou** (Capcom's Shadaloo C.R.I. profile 002):
  - fights in Buraiken, a karate-based street-fighting style;
  - his finisher is the Shoten Buraikyaku, flying knees to the face;
  - 180 cm, 88 kg, from Japan, later Hong Kong;
  - a "friendly old geezer";
  - not Gouken's student.

  He took Sagat's eye ten-odd years before *Zero 2* and died right after. In 1987 he is a spirit.
- **Dan:**
  - Gouken expelled him partway through his training, over revenge, so his Gadoken and Koryuken are unfinished and he has no Tatsumaki;
  - he invented the Dankukyaku himself;
  - he faces Sagat only after 1987 (*Zero 2*), and founds Saikyo-ryu after that.
- **Pink comes before Saikyo:** Dan already wears pink in *Zero 1*. *Zero 2* draws it pale, nearly white.

## 4. The looks (decided with the maintainer)

**Gou**
- As Capcom drew him: white hair in a low ponytail, thick brows and moustache, a tattered sleeveless orange gi, black belt, wrist tape. A spirit keeps the face he died with.
- **A halo above his head** for the whole fight: a spirit at a glance, as Pocket Fighter shows him. It is one small sprite. His entrance, intrusion and ending may fade him in.
- **The tengu mask:**
  - Pressing all three punches puts it on during a match (it is never taken off by a command).
  - It stays on between rounds and is off when a new match starts.
  - In `SF1` and `SF1+` it is only a look; later eras may give it effects.
  - It is drawn once in a few angles and laid over his face. Each frame gets a marked face position, which recovery places.
  - It is part of the game state, so it stays in sync online.
- Intro and win poses show his swagger: arms folded, stroking his moustache, the mask.

**Dan**
- *Zero 2*'s pale, near-white pink gi, with a lean, grim face as in Capcom's *Zero 1* portrait, and a dark low ponytail.
- His canon era moves are drawn in the same 1987 pale pink. His later hot pink can be an era costume someday.

## 5. The kits (decided with the maintainer)

**Gou in `SF1` and `SF1+`** (the names are ours, built on Buraiken and his kanji 強; the Shoten Buraikyaku name is Capcom's):

| Move | Input | From Mr. Karate's kit | Kit role |
|---|---|---|---|
| Kyoha-ken (強覇拳), a ki blast | QCF + P | his signature fireball | Range |
| Burai Shippu-kyaku, a rushing flying kick | QCB + K | his rushing kick | Mobility, pressure |
| Rengoku-ken, rapid punches | rapid taps of a punch | his rapid punches | Close pressure |
| Shoten Buraikyaku, a rising knee flurry | DP + K | his knee flurry | Anti-air, reversal |
| Headbutt | command normal (forward + heavy punch) | his close brawling | Close mix-up |
| Tengu mask on | all three punches | (Capcom's own parody) | Look only in these styles |

**Dan in `SF1` and `SF1+`:**

| Move | Input | What it is |
|---|---|---|
| Gadoken | QCF + P | A short-range, one-handed ki burst: his unfinished attempt at the fireball his father had |
| Koryuken | DP + P | An unfinished rising uppercut: anti-air and reversal |
| Dankukyaku | QCB + K | The flying kicks he invented: a younger, rougher version of his father's rushing kick |
| Axe kick | command normal (forward + heavy kick) | A rough overhead: his mix-up |

He has no taunts, no Saikyo roll and no comedy.

**Even strength (decided with the maintainer).** Both are as strong as the rest of the cast, and both cover every kit role:
- Gou's ki blast trades with fireballs, and his headbutt is his mix-up.
- Dan's short Gadoken trades with fireballs up close, and his axe kick is his overhead.
- Dan being "a step behind" shows in his shorter ranges and rougher look, not in his power.

**Lineage moves:** Gou's Burai Shippu-kyaku and Dan's Dankukyaku; Gou's Kyoha-ken and Dan's Gadoken. Each pair is drawn side by side, so the art comes out matching.

**Dan's canon era styles** (`SFZ`, `SF4`, `SF5`) keep the Wave 2 design's move lists, taunts included, drawn in the 1987 pale pink.

**Dan's SF KESSEN style: "the son who finished both schools."**
- His father's Buraiken at full strength: a real ki blast, the rushing kick and the rapid punches.
- Gouken's Ansatsuken completed: a full-range fireball, a true rising uppercut, and the spinning kick he never learned.
- An idealised all-rounder covering every kit role: the inverse of the weak parody.
- It borrows from SNK's Ryo Sakazaki the way Gou borrows from Mr. Karate.
- **From Ryo's unique moves** (`ryo-and-mr-karate-moves.md`, decided with the maintainer):
  - **a desperation rush**, unblockable and usable only at low health: the comeback the parody Dan never had;
  - **a flying overhead kick** that crosses the screen and clears fireballs;
  - **high and low parry normals** that cancel into specials.
- The kit sheet is drafted from this, approved by the maintainer like Ken's, Sagat's and Evil Ryu's, and built once SF KESSEN runs for bonus challengers.

**Dropped from the Wave 2 design:**
- Gou with Dan's kit (Gadoken, Koryuken, Dankukyaku), the "Tengu Counter", and the "Vengeful Spirit of Saikyo" label.
- Dan's native taunts, the Saikyo roll and the taunt meter.
- The "Ryu/Ken gi + palette tint" pose base for both.

## 6. Constraints

- **The line with SNK** (set by the maintainer). From SNK we take only what a move does, and its frame data when it is built. Names are our own, in Street Fighter style. The art is drawn from real karate references and Capcom's own art of Gou, and the voices are our own. SNK's sprites, art, move names and voices are never used, and none of SNK's art is a reference for a paid image. Capcom's own parodies of Mr. Karate (Pocket Fighter's Gou, Dan's tengu-mask costumes) are fine as references.
- **Art sources:**
  - Official Capcom art first, fan sources as a fallback.
  - Every move gets a real reference before a paid image is made.
  - Gemini's concept sheets are inspiration only.
- **Pipeline:** NB3 on OpenArt and the project's own recovery, with the NB3 grid check on each round's raw images. The art goes in the art pack as indexed PNGs with pen 15 transparent, with provenance and an OpenArt ledger.
- **Credits:** about 6,000 to 7,000 for the pair, told to the maintainer before each round. The work comes after 3.0's art, and after Chun-Li's and Dorai's in credit order.

## 7. Approaches considered

- **A. One design for the pair (chosen).** Both native kits, Gou's mask, Dan's canon era styles in pale pink, and Dan's KESSEN kit sheet. The lineage moves are drawn side by side.
- **B. Dan first, Gou later.** Cheaper up front, but the lineage moves get drawn apart.
- **C. Native kits only.** About 4,000 credits, but Dan's canon styles wait.

The maintainer chose A on 2026-12-12.

## 8. What this changes in earlier designs

- **Wave 2 design §3.1 B, items 1 and 2 (Gou, Dan):**
  - their native specials are replaced by §5;
  - Gou's what-if styles are deferred;
  - the "Saikyo" label comes off Gou;
  - Dan's native taunts and roll are dropped.
- **Wave 2 design §3.5:** their art is made with NB3 on OpenArt, not PixelLab.

## 9. Calls made by Claude (open to the maintainer)

- **Sub-HP:** both stay at the Wave 2 design's 960.
- **Hurtbox tiers:** Gou is broad (180 cm, 88 kg); Dan is standard (177 cm, 74 kg).
- **Normals:**
  - Gou's are heavy karate punches and kicks with a headbutt-and-shove feel, drawn fresh from real karate references.
  - Dan's are Ansatsuken-style normals, a little rough, from his canon games' normals redrawn.
- **Fair CPU:**
  - Gou is a patient zoner who rushes in.
  - Dan is all-in and reckless, using his short Gadoken close.
- **The halo** stays over the mask when the mask is on.
- **Putting on the mask** is a short pose, like a taunt: on the ground only, a few frames, and Gou is open while doing it. Once the mask is on, the input does nothing. Rapid punch taps (Rengoku-ken) and a press of all three punches together are told apart the way Chun-Li's Lightning Legs and stance switch are. On the Pneumatic and Modern schemes it uses the same input as Gen's stance switch.
- **Kit sheets:** this design approves both native kits and Dan's canon styles, as Chun-Li's did. Only Dan's SF KESSEN style needs its own kit sheet.
- **Dan's style card** offers `SF1`, `SF1+`, `SFZ`, `SF4` and `SF5` until his what-if design ships, with no placeholders.
- **Order of rounds:** the lineage pairs come first, so they can be checked side by side.

## 10. Left to the builder

- Frame data for every move, including which Mr. Karate game Gou's moves are measured from. The maintainer's local exports have Takuma in KOF '94, '95, '98 and 2002, and Ryo in Fatal Fury Special and KOF '94 to 2003. Art of Fighting and the parry normals have none and would need measuring (see `ryo-and-mr-karate-moves.md`).
- The mask's angles, the face-position marks and the overlay's draw order.
- The full frame lists and the order of NB3 rounds.
- The exact reference for each move.
- Their voices and where those come from.

## 11. Settled in the grilling (2026-12-12)

- **ADR-0032** records §6's line with SNK, and applies it to any later fighter that draws on another company's character.
- **Glossary:** no new terms. Gou's and Dan's pairs are lineage moves (a teacher or relative).
- **Later work:**
  - Gou's mask effects in later eras go to his later design.
  - Dan's desperation rush and its low-health rule go on his KESSEN kit sheet.
