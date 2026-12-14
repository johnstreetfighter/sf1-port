# Box methodology: Capcom's habits per era style

Date: 2026-12-14. Status: **approved by the maintainer, 2026-12-14** (ADR-0033). Decided in conversation with the maintainer the same day. Calls marked *(Claude's call)* are mine, for the maintainer to check.

## Intent

The maintainer has noticed that normals and command normals feel different from how Capcom builds them, most of all in the later era styles. They don't feel wrong, just not Capcom, and players will feel the difference.

The cause is the rule the SF1+ design set in November (`2026-11-07-sf1plus-on-the-real-engine-design.md`): **every box this project writes matches what's drawn.** The attack box covers the drawn limb, and the body box covers the drawn body.

Capcom doesn't build boxes that way. From SF2 on, for example:
- the body box extends onto an attacking limb, so a poke can be hit back and a whiff punished;
- attack boxes are often shorter than the drawn fist or foot;
- body boxes leave gaps where a limb hangs out;
- lows pull the upper body box in.

Each era also has its own habits. SF6's body boxes on extended limbs are notably generous.

**Goal:** each style's normals and command normals feel like that style's Capcom game.

**The method:** follow each era's *methodology*, the habits Capcom's designers used when placing boxes, applied to this game's own art. Players accept boxes tailored to different art as long as the feel is Capcom's.

## Goals, non-goals, anti-goals

**Goals**
- Each era style's boxes follow that era's methodology.
- No obvious mistakes: no rogue boxes, no attack box floating clear of the limb, no frame where a fighter can't be hit.
- Each later-era move keeps the frame data (startup, active and recovery) of that era's real game, as today.

**Non-goals**
- Copying any official game's boxes. Our art is different, so copied boxes would not fit it.
- Changing any 1987 move's boxes in SF1 or SF1+.
- Redoing boxes before the art they belong to is final.

**Anti-goals,** which would make the work a failure even if every box is technically valid:
- Every era feels the same. Each era's habits must stay distinct.
- KESSEN starts feeling like a Capcom era. It is deliberately different.

## The rule per style

| Style | Boxes |
|---|---|
| **SF1** | The 1987 board's boxes, unchanged. |
| **SF1+**, 1987 moves | The board's boxes, unchanged. This is the existing rule; box changes still happen only in the Balanced roster layer. |
| **SF1+**, moves the ROM never had | Follow the **1987 board's methodology**: a rulebook derived by measuring the ROM's own boxes against its drawings. Their current "match the drawing" boxes may need slight adjustment. |
| **SF2 WW, SF2 ST, SFZ3, SF3 3S, USF4, SF5 CE, SF6,** and any later Capcom era style added | **That era's own methodology,** from its rulebook. |
| **SF KESSEN** | **Our original rule: boxes match what's drawn.** The style is unique to this game and should feel different by design. |

The SF1+ design's "boxes match what's drawn" rule now binds only KESSEN, and SF1+'s new moves until their rulebook lands.

## The rulebooks

**Revisions map to rulebooks by family** (the maintainer, 2026-12-14): SF2 has two, WW (for WW, CE and HF) and ST (for Super and ST); SFZ's comes from Alpha 3, SF3's from 3rd Strike, SF4's from USF4, SF5's from CE, and SF6 has its own. Where an earlier revision clearly differs, the rulebook notes it. That makes eight rulebooks with the 1987 one.

There is one rulebook per era, plus the 1987 one. Each is a short list of rules (5 to 10) a box author can follow when boxing a normal or command normal on new art. Each covers:
- the attack box against the drawn limb;
- the body box on an attacking limb during startup, active frames and recovery;
- the body's shape standing, crouching and jumping, and around lows;
- how many boxes a frame carries;
- that era's known rogue boxes, to avoid.

**Where the rules come from:**
- **1987:** measured by us from the ROM's boxes and frames. Nothing external is needed. This is the ROM box audit the SF1+ design already planned (its section 5.1), extended to write down the habits.
- **Later eras:** researched by Gemini from primary sources: Capcom's own hitbox displays, MAME and FBNeo hitbox viewer scripts, official guides and developer interviews. Claude checks the research against its sources before using it. SuperCombo and EventHubs are not fetched; the maintainer's local exports stand in for them.

### What the research found (checked 2026-12-14)

Gemini's report is [docs/research/2026-12-14-capcom-box-methodology-gemini.md](../research/2026-12-14-capcom-box-methodology-gemini.md). Its sources are primary or close to it:
- decompiled game code: SF2 WW's `collision.c`, 3rd Strike's `HITCHECK.c`;
- MAME and FBNeo hitbox scripts;
- doctorguile's frame-by-frame ST box captures;
- sfvsim's SFV move scripts;
- the SF6 hitbox-display mod;
- Capcom's own patch notes.

**Check:** Claude confirmed that the cited code files and pages exist. In 3rd Strike's source, the body and limb box declarations match the report: four body boxes, four limb boxes and two counter-hit attack-box slots. The SFV numbers weren't re-measured.

**Draft rules per era, in short** (the full drafts are in the report's Part 8; each becomes a rulebook for the maintainer's approval):

| Era | Boxes a frame carries | The habit that gives the era its feel |
|---|---|---|
| SF2 WW | 3 body boxes (head, body, foot), 1 attack box | Generous attack boxes, little body box on the limb. Arcs are one box moving frame to frame. |
| SF2 ST | Same as WW | Pokes stop at or just short of the drawn tip. The body box reaches out on startup, sits behind the tip while active and lingers into recovery, so pokes can be whiff-punished. Crouch anti-airs have upward reach above the body box. |
| SFZ3 | 3 body boxes, 1 attack box; the push box doubles as the throwable box | Smaller attack boxes and bigger body boxes than ST, so jump-ins lose to crouch anti-airs. Limb body boxes grow with reach. |
| SF3 3S | 4 body boxes, up to 4 limb boxes, up to 4 attack boxes (tip vs inner-limb split for counter hits); a separate throwable box | Boxes trace the limb closely; stance shifts move boxes frame to frame. |
| USF4 | Strike boxes with posture flags, a proximity-guard box | Attack boxes reach the visual tip and low enough to hit crouchers. Limb body boxes match the attack box. Partial invincibility by body zone. |
| SF5 CE | 3 strike body boxes and a separate throw box (2 when crouching) | Limb body box on 1 frame before active, slightly past the attack box, and lingering 5 to 8 frames into recovery. Only medium and heavy anti-airs get upward reach; lights never out-reach their own body box. |
| SF6 | Separate strike, throw, armor, parry, proximity and combo-only boxes | Big extended limb body boxes held deep into recovery (Punish Counter). "Combo-only" attack boxes extend reach against a fighter already in hitstun without changing neutral. |

**What this means for the format:** every era past SF2 needs more boxes per frame than today's record holds (one push box, two body boxes, one attack box): three to four body boxes, separate throw boxes, several attack boxes, and combo-only boxes. So the format extension under "Settled after the builder check" is real work, and it comes first.

**SF1 itself:** the 1987 rulebook comes from our own ROM box audit (`box_audit_report.rs` already measures the ROM's boxes), not from this research.

**The maintainer approves each rulebook** (decided 2026-12-14) before any fighter gets boxes from it. Each comes as a short page with example captures. Boxing in that era starts only after the maintainer's yes, so a wrong rule can't spread across an era before a per-fighter review would catch it.

The checked rulebooks live in the repo, as `docs/reference/box-methodology/<era>.md`, so every builder works from the same rules *(Claude's call)*.

## When the work happens

- **The original twelve:** inside the 3.1 rework (#280, ADR-0030). Each fighter's boxes are made alongside his NB3 art, for every style he plays, so no box is drawn on art that is about to be replaced.
- **Bonus Challengers Wave 2:** boxed under the new methodology from the start.
- **M. Bison and Evil Ryu:** redone in the tickets that already reopen their kits: #346 for Bison, #340 for Evil Ryu.
- **SF1+'s new moves:** reboxed by the 1987 rulebook when each fighter's #280 work reaches them.

## How each fighter's boxes are checked

1. **Automated rogue-box tests** for every move of every style:
   - no live attack box on a frame that isn't an active frame;
   - no attack box that doesn't overlap the drawn limb;
   - no frame where a hittable fighter has no body box;
   - active frames match the move's frame data.
   KESSEN is checked the same way.
2. **Gemini's second opinion:** captures of each normal and command normal with the boxes drawn on, judged against that era's rulebook. Claude passes on its notes, not its verdict.
3. **The maintainer's sign-off on a review page** per fighter, like the Sagat facing page. It shows every normal and command normal frame by frame with the boxes drawn on, Gemini's notes beside them, and a keep or change mark on each. Changes go back to the builder, and the page is made again.

## Settled after the builder check

- **When an era needs more boxes than a frame record holds:** today a record holds one push box, a tight and a loose body box, and one attack box. Where an era's rulebook needs more, such as separate head, torso and leg boxes or a separate box for an extended limb, the builder extends the format behind an overhaul-only gate. The SF1+ design already allows this ("extends the format through an overhaul-only gate … and records why"). That engine work comes first, before any boxing in that era. Eras must not be squeezed into the same boxes until they feel alike.
- **Who's covered:** every fighter with boxes this project writes: the twelve under #280, every bonus challenger (Bison and Evil Ryu now, Wave 2 as it's built), and any later addition. Until a fighter's turn comes, his current boxes stay.
- **Rogue-box tests apply to the boxes this project writes.** A 1987 ROM box that fails a test is listed as a known exception, not fixed. It changes only through the Balanced roster layer after the ROM box audit, as already decided *(Claude's call)*.
- **The real game's combo routes are a test the new boxes must pass.** Where a route proven in the real game, and kept in our trials, stops working after reboxing, the box is adjusted within its rulebook's latitude to restore it. Our own trial routes and the CPU's reach estimates are re-checked, not protected *(Claude's call)*.
- **Gemini runs through the Antigravity CLI** (`agy`) on the Ultra plan, as for NB3 rounds and research. That costs no credits per capture. Second opinions are batched per fighter and style.

## Cross-style reach check (the maintainer, 2026-12-14)

KESSEN's "match the drawing" boxes may put its fighters at a reach disadvantage or advantage against the Capcom-era styles. Which one, and how much, is measured rather than assumed. Here's why it could go either way:
- **KESSEN's attack box covers the whole drawn limb.** That's often longer than a Capcom attack box, which is an advantage.
- **KESSEN's body box covers the whole drawn limb too.** In the eras that keep the body box off the limb's tip, that's a disadvantage.

**The check** pits the footsies normals of a KESSEN fighter and of the same fighter in each era style against each other, at every distance, both ways round. It records who wins, who trades and who whiffs at each distance, and reports where one side wins out of proportion.

It first runs when the first era rulebook is applied to a fighter under #280. It runs again each time another era lands.

**A gap is made up in KESSEN's own numbers** (the maintainer, 2026-12-14). KESSEN keeps its "match the drawing" boxes. Its startup, recovery, damage or hurtbox tier is tuned until the matchup comes out even, so the feel stays different while the fight stays fair.

## What doesn't change

- **Faithful 1987 and Classic Competitive** play the 1987 boxes exactly.
- **The Balanced roster layer** can still adjust box sizes and positions on top of a style's boxes, as today *(Claude's call)*.
- **Training's hitbox viewer** draws whatever boxes a style uses. It needs no change.

## Left to the builder

- The format for writing boxes into the frame records, which is unchanged.
- How to derive the 1987 rulebook from the ROM: which moves to measure, and the statistics to use.
- The exact rogue-box test thresholds, such as how much overlap with the drawn limb counts.
- The review page's tooling, reusing the Sagat page's pattern.
