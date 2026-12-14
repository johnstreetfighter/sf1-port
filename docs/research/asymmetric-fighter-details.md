# One-sided fighter details that swap sides when a sprite is flipped

Research for the question "which fighters have a detail that sits on one side, so a flipped sprite puts it on the wrong side?" Gathered 2026-12-13. Read-only: nothing was built, run or downloaded, and no capture was made.

**Access limits and honesty notes.**
- `streetfighter.com` returned 403. `supercombo.gg` and `eventhubs.com` were not fetched, as instructed. **No first-party Capcom art was readable**, so every "canonical side" below is from memory of Capcom's designs and is marked with a confidence. Where the repo's own images show the detail, that is stated separately and is firmer.
- What the repo could show: the ROM frames in `docs/media/ryu-vs-sagat.png` and `tools/reference/local/captures/` (those captures contain only Ryu, Ken and Retsu in play, plus the ROM Ryu and Retsu VS busts), and the art-pack poses in `assets/sf1-port-art/<fighter>/*.png` (these face RIGHT, per `docs/design/2026-11-02-art-pipeline-design.md` section on anchors). Ryu and Ken have only throw poses in the pack; the other ten ROM fighters' stances are ROM-only and were not visible in any local image except Ryu, Ken, Retsu and Sagat.
- A "side" is the fighter's own anatomical side (his right eye), not the screen side.

## Ranking, by how visible the problem is

1. **Sagat's eyepatch** (right eye). Clearly visible at sprite size. Real.
2. **Vega's claw** (right hand), if Vega is built from canon. Large prop; a flip puts it on the wrong hand. Not yet checkable (no art).
3. **Geki's claw** on one hand. Visible in the pack art; the canonical hand is unconfirmed.
4. **Zangief's chest scars.** Visible, but multiple and loosely placed; a flip is hard to notice.
5. **Rolento's baton, Poison's whip, Cody's handcuff, Guile/Nash details.** Held props and small marks; the side is uncertain.
6. Everything else: no noticeable asymmetric detail, or only trailing items (hair, headband tails, braids) that hang behind the fighter in either facing, so they swap to a correct position anyway.

## Sagat

### Eyepatch
1. **What and which side.** A black eyepatch on a thin strap over his **right** eye. Canonical; confidence high (long-standing design; the maintainer states it too).
2. **How the sprites show it.**
   - ROM frame, `docs/media/ryu-vs-sagat.png` (Sagat on the right, facing left toward Ryu): the patch is on the **viewer's left** side of his face, at the leading edge. His head in that frame is turned about three-quarters toward the viewer, so viewer-left is his right eye. The patch is on the correct side in this facing.
   - Art-pack poses (`sagat/crouch.png`, `jump_punch.png`, `sweep_1.png`, `low_tiger_shot_1.png`; all face right): the patch is again on the **viewer's left** of his face, behind the nose, which is the near eye when facing right, his right eye. Correct in this facing.
   - The two facings therefore do not agree. A sprite whose patch is at viewer-left is correct; mirrored, it is at viewer-right and covers his left eye. So the ROM art is right facing left and, when it is flipped to face right, wrong; the pack art is right facing right and, when flipped to face left, wrong. `art/recipes/sagat.json` says the pack's patch was pasted by hand from his ROM stance and re-drawn on several poses, so this was handled pose by pose, but the notes do not say which facing the ROM stance was taken in.
   - Not confirmed: a ROM frame of Sagat facing right. If the ROM stance at `0x2c00` is stored facing left and flipped by hardware for the other facing, the ROM shows the patch on his left eye whenever he faces right. Please check this with one capture before deciding.
3. **Noticeable at 1987 size?** Yes. The patch is a dark block of about 5x6 pixels on a bald head; it reads in a still at 2x, and a side swap is noticeable if you look. It is also in the VS bust.
4. **Confidence.** Canon side high. Sprite-side findings medium-high (read from zoomed images; the exact ROM native facing is not confirmed).

### Chest scar
1. Canon: a long diagonal scar across his chest. I could not confirm which way it slopes (I believe it rises from his lower left toward his right shoulder, but treat that as unverified). Confidence low. Capcom added the scar in Super Street Fighter II; it is Ryu's Shoryuken mark.
2. **1987 sprites.** The 1987 Sagat is the earlier design. In the ROM frame viewed (a back-and-side view during a Tiger Shot) no chest scar is visible, and the pack poses show a plain chest, so no 1987 flip problem arises. The design pages mention a scar only as lore (`docs/design/2026-11-08-bonus-challengers-wave-1-design.md`, the Evil Ryu epilogue) and as the "Scar Charge" move name.
3. **Noticeable?** Not applicable in 1987 art. It matters only if a later-era Sagat is drawn (SF2 and after).

## Wave 1 challengers

### Evil Ryu
1. Red headband with tails; black belt knot; torn sleeveless gi; red gloves. Canon: headband tails trail behind and the belt ends hang centrally. Confidence medium.
2. Pack poses (`evil-ryu/ashura-senku.png`, `ryusokyaku-1.png`, `zugaihasatsu-1.png`; face right): headband tails trail to the back (viewer-left); the knot and belt ends sit near the centre front; both fists gloved. No one-sided detail seen.
3. Not noticeable. **No problem.** Confidence medium-high.
4. Evil Ryu's SF4-onward form has a bare chest with the Satsui no Hado mark; none is in the pack poses.

### M. Bison
1. Red military uniform, both shoulders with epaulettes, a centre front closure, gloves, boots, cap with badge. Cape in some poses. Canon: symmetric. Confidence medium-high.
2. Pack poses (`bison/stance.png`, `jab.png`, `win.png`, `psycho-blast.png`): both epaulettes, both gloves, central black seam. The cap badge is centred above the peak. In poses with a three-quarter body, the cape hangs behind. No one-sided detail seen.
3. Not noticeable. **No problem.** Confidence medium-high.

## The twelve 1987 fighters

| Fighter | One-sided detail | Canon side, confidence | In the images | At 1987 size? | Verdict |
| --- | --- | --- | --- | --- | --- |
| Ryu | Headband tails, belt knot, torn sleeves | tails trail behind; knot central; sleeves both torn; medium | ROM captures (`retsu-01-run-a`, frames 2389 and 2966): tails at the back in both facings, belt knot central, both sleeves cut, both gloves red | tails yes, but they follow the back | none |
| Ken | Long hair, red gi | symmetric; medium | ROM VS bust in `docs/media/player-select.png` shows light scratch marks on one cheek; the side was not verified and they are faint | bust only | negligible |
| Retsu | Gi wraps left over right (kimono style), belt | wrap direction fixed; medium | ROM capture, facing left: dark gi with a crossing lapel, belt with a knot | faintly | negligible: a flip reverses the lapel overlap, which nobody reads |
| Geki | Metal claw on one hand; a trailing scarf or hair | claw hand **unconfirmed** (low) | pack poses (`geki/jab_2.png`, `jump_punch.png`, `standing_block.png`; face right): the claw is on the rear hand (viewer-left), a checkered gauntlet on the front wrist, a mask over the lower face, trailing streaks at the back | yes: the claw is a silver cluster at the edge of the sprite | **candidate**; needs the canonical hand. Open question |
| Joe | none seen | — | red trousers, bare chest, blond hair | no | none |
| Mike | White hand wraps | both hands; medium | pack: red shirt, both hands wrapped | no | none |
| Lee | Long braid; frog-button jacket | braid hangs from the back of the head; buttons central | pack (`lee/crouching_punch.png`, `zessh_strike.png`): braid trails behind; red toggles run down the centre | braid follows the back | none |
| Gen | White beard, long robe with red trim | symmetric | pack: beard centred, trim down the middle | no | none |
| Birdie | Mohawk, studded wrist band, chain, ripped trousers | mohawk along the head's midline; the rips are decoration; low | pack: studded bands on both wrists; rips on the trousers sit on one leg, not in a canonical place | no | none worth keeping |
| Eagle | Two sticks, braces, bow tie | both hands carry a stick; high | pack: a stick in each hand | no | none |
| Adon | Spiky hair, wraps, one spiked wrist or arm band | **unconfirmed** (low) | pack: an armband and a spiked bracelet on the rear arm; leg wraps both sides | small | minor candidate; low |
| Sagat | see above | right eye | see above | yes | **real** |

## Planned challengers (from memory, canonical designs only; not looked at in the repo)

The list is `BonusChallenger` in `crates/sf-engine/src/roster.rs`. Nothing in the pack exists for any of them except Kage. All entries are confidence low to medium and need first-party art before anyone relies on them.

- **Vega:** claw on his **right** hand, mask, long tied hair. A flip moves the claw to the other hand. High visibility once drawn. Confidence medium-high on the right hand.
- **Zangief:** multiple chest and arm scars; asymmetric by nature, but spread out. Medium visibility, low confidence on exact sides.
- **Rolento:** baton in one hand; beret slanted to one side. Visible; side unverified.
- **Poison:** whip or crop in one hand. Side unverified.
- **Cody:** a handcuff on one wrist in the Alpha designs, and a knife prop in some. Side unverified.
- **Guile, Nash (Charlie), Guy, Oro, Haggar, Abigail, Hugo, Belger, Zeku, Damnd, Sodom, Rose:** possible props or one-sided garments (Nash's scar, Guy's headband tails, Oro's gourd and his habit of fighting one-handed, Belger's crossbow, Rose's scarf, Sodom's two jitte), but I cannot state any side. Need a look at the art.
- **Akuma, Gouken, Gou Hibiki, Dan, Goutetsu, Dorai, Chun-Li, Dhalsim, Balrog:** nothing noticeable that I know of. Akuma's back kanji and prayer beads are not visible from the front. Chun-Li's hair buns and bracelets are paired. Dhalsim's skull necklace and wrist bands are paired. The Gou Hibiki, Dan and Goutetsu designs are SNK-lineage (ADR-0032) and have not been checked.

## How Capcom handled it

- 2D Capcom fighting games flip every sprite. Asymmetric details such as Sagat's patch or Vega's claw are therefore on whichever side the sprite was drawn for, and move when the fighter turns. This is why Sagat's patch sits on the "wrong" eye for one facing in the 1987 game and in Super Street Fighter II era games. Confidence medium; this is general knowledge, not checked against a source in this session.
- Street Fighter IV, V and 6 are 3D models, and they keep the patch on the right eye regardless of facing. Confidence medium.
- The ROM's own VS screens already treat this: `docs/adr/0009-stages-and-themes-in-extended-banks.md` records that Ryu or Ken on his unusual side is mirrored with the map's per-cell flip bit. Other fighters' busts exist for one side only.

## Open questions (they would change the answer)

1. Does the maintainer want only the eyepatch kept on its correct side, or every one-sided item? That decides whether Geki's claw, Vega's claw and the weapon-holders matter.
2. For Sagat: is the ROM stance native facing left or right? One ROM capture of Sagat facing right would settle whether the ROM art is right or wrong in each facing.
3. Which hand carries Geki's claw (and Adon's spiked band)? Needs first-party art, which was not readable here.

## The maintainer's ruling on Sagat (2026-12-13)

The maintainer confirmed that Sagat's patch belongs on his **left eye**. The note above says right eye from memory; the maintainer's word overrides it. As drawn by the ROM, unmirrored, the patch is on the correct eye. The P1 bust on the select screen is mirrored, so there the patch is on the wrong eye.

**Rule for the fix:** the ROM's unmirrored drawing is canonical. Wherever a sprite or bust of his is mirrored, his eye area is corrected to match it. Still to check with a capture: which facing the fight sprites are stored in, and whether the art-pack poses agree with the ROM.

**Capture, 2026-12-13.** The maintainer checked the head crops and confirmed: whenever Sagat faces **right**, his patch is on the wrong eye. When he faces left it is correct.
- **Fight sprites:** the ROM stores his fight frames facing right, and the art-pack poses are stored facing right too. Both are wrong as stored and correct when the game flips them to face left.
- **The P1 select bust:** it is mirrored to face right, so it is wrong as well.

The rule follows from the facing, not from the mirroring: correct his eye area whenever he faces right.

**Correction, 2026-12-13 (supersedes the two paragraphs above).** The maintainer looked it up: the patch belongs on Sagat's **anatomical right eye**. The #353 survey also found that the ROM is not consistent between head angles. Stored facing right:
- **Three-quarter heads** (stance, walks, most moves; the art-pack poses match them) have the patch on the far eye beside the nose, his **left** eye. They are wrong facing right and correct facing left.
- **Front-facing heads** (win pose, hit reactions) have the patch on the viewer's left, his **right** eye. They are correct facing right and wrong facing left.

So the fix-up is decided per head and per facing, not by facing alone. Faithful 1987 still keeps the ROM's drawing.
