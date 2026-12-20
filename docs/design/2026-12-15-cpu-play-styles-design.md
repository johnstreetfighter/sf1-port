# CPU play styles: a Fair CPU that plays like a person

Status: approved by the maintainer, 2026-12-15. Recorded in ADR-0035.

Research: [Claude](../research/2026-12-15-fighting-game-ai-strategy-and-replays-claude.md), [Gemini](../research/2026-12-15-fighting-game-ai-strategy-and-replays-gemini.md), [Gemini follow-up on input speed and play styles](../research/2026-12-15-input-speed-and-play-styles-gemini.md).

## Intent

The maintainer has felt a gap playing the Fair CPU. It has tactics, but no identity. Today its game plans are written per era style, not per fighter. Every fighter in one era style chooses from the same scripts, scored the same way, and differs only in what his specials do. So every CPU plays roughly the same mix, and nothing plans across a round. Human players don't play like that. They have a style, such as rushdown or zoning. They hold to it and leave it when the round demands.

This project gives the Fair CPU play styles. It also adds the three fixes that all the research agrees on:
- deliberate mixing at guessing points;
- play that changes with the life lead and the timer;
- input speed and mistakes that differ by difficulty.

## Goals

- **A home style for every fighter,** drawn from his kit and his lore. Ken is rushdown. Every CPU fighter plays his home style in Arcade.
- **Six choices:** HOME, RUSHDOWN, ZONING, FOOTSIES, TURTLE and GRAPPLER. A player can pick any of them for the CPU in Local and Training.
- **A style is an intent, not a move list.** Every style is open to every fighter, and he plays it with his own tools. Zoning Birdie has no fireball, so he keeps away with his reach, his pokes and his anti-airs.
- **The round's state outranks the style.** A rushdown Ken with a big lead late in the round turtles, as a human would. A turtle who's behind with time running out has to go in.
- **Drift.** Below the round's state, the CPU moves from its style toward what's working against this opponent, and back when it stops working.
- **Equal strength.** At one difficulty level, every style rates about the same on the rating ladder. Picking a style changes how the CPU plays, not how hard it is.
- **No more readable patterns.** At guessing points the CPU mixes on purpose, and it remembers its own recent choices so it doesn't repeat them.
- **Human hands at every level.** Motion speed, timing variation and the kinds of mistakes all scale by difficulty.

## Non-goals

- No learned or machine-trained CPU (ADR-0026).
- No replay data. Fightcade replays are deferred. If they're used later, they'll only be a check on style counts.
- Faithful 1987 is unchanged. It keeps Capcom's CPU.
- Training's scripted drills and combo trials are unchanged. They use the Utility AI, not the Fair CPU.

## Anti-goals

These would make the project a failure even if it technically worked:
- **Breaking the Fair CPU's fairness.** The CPU must stay screen-only, use no input reading, keep its human reaction delays, and play through the pad (ADR-0026, ADR-0034).
- **Costumes, not people.** Styles that differ only on paper, so that a blind player can't tell them apart.
- **Picking an easier CPU by picking a style.** Choosing TURTLE must not quietly make the CPU a pushover.
- **Flip-flopping.** A CPU that changes style every few seconds reads as random, not as a person.
- **Changing who a fighter is with the difficulty.** Easy rushdown Ken is still rushdown, only slower and sloppier. Every level starts a match in the fighter's style; only the evidence of the match moves him off it, further at higher levels.

## How we'll know it worked

1. **The machine check.** Each style leaves fingerprints that the rating ladder counts over many matches:
   - its average distance from the opponent;
   - how often it jumps, throws, fires projectiles and pokes;
   - its time spent guarding;
   - how often it presses after a blocked attack.

   The styles must differ clearly on those counts, and every style must sit inside its level's strength band. The suite keeps both checks, so a later change can't quietly flatten the styles. *(Claude's call, after the builder check: the suite runs a small sample that catches styles going flat or a style falling far outside its band; the full ladder check, at its 95% confidence, runs on the desktop at tuning time.)*
2. **The maintainer's blind test,** which is the real bar. He fights six CPUs at Hard, without being told their styles: three fighters, two styles each, in random order. He names each style. It passes if he can name most of them and the fights feel like playing people.

## Approaches considered

- **A. A style layer over today's CPU,** with a few new game plans. **Chosen by the maintainer.**
  - Each style is a handful of numbers that weight the options and game plans the CPU already has.
  - A style also decides the CPU's focus, the one event it watches for at its fastest reaction delay.
  - A controller above them handles the round's state and the drift.
  - New game plans are added only where weights can't express a style.
  - **For:** it builds on everything that exists, the numbers stay readable and hand-tunable, and the rating ladder can tune them.
  - **Risk:** styles that feel too alike. The counts and the blind test catch that.
- **B. A game-plan book per style.**
  - Separate authored scripts for each style in each era style: about five styles across nine era styles.
  - **For:** the most distinct styles.
  - **Against:** many times the writing and testing, multiplied again by each new fighter and era, and equal strength is much harder to reach.
- **C. Learned styles,** trained from recorded or self-play matches. Ruled out by ADR-0026: a learned CPU can't be tuned by hand or re-run by the recording checker.

## What's decided

### Styles

| Style | Intent |
|---|---|
| HOME | The fighter's own style. The default everywhere. |
| RUSHDOWN | Get in and stay in: pressure, frame traps, throws, meaty attacks, few rests. |
| ZONING | Hold the opponent out at range with projectiles and long pokes, and anti-air whoever jumps the wall. |
| FOOTSIES | Fight at mid range at the edge of the opponent's reach, and punish his whiffs. |
| TURTLE | Patient and defensive. Guard, wait for a mistake and punish it, and protect a lead. |
| GRAPPLER | Walk in to throw, and make guarding a gamble. |

A style is described as a small set of numbers, at least these:
- **preferred range:** the distance it tries to fight from;
- **aggression:** advancing against holding ground;
- **risk:** jump-ins, raw specials and reversals against safe pokes and guarding;
- **projectile bias;**
- **throw bias;**
- **patience:** waiting to whiff-punish or anti-air;
- **pressure:** staying on the opponent after a blocked attack;
- **focus:** what it watches for at its fast delay when no game plan step sets one. ZONING and TURTLE watch for jumps, RUSHDOWN for the opponent's attacks, FOOTSIES for his whiffs, GRAPPLER for him walking into throw range. *(Claude's call, after the builder check: a style sets only the default focus. A plan step's own focus still wins, so a zoner keeps its fast answer during its own pressure. No new focus event is added.)*

How the numbers weight the scorer and the game plans is left to the builder (see below).

*(Built in PS5, #391; `fair_cpu/style.rs`, `fair_cpu/game.rs` `STYLE_PLANS`.)* RUSHDOWN and GRAPPLER have numbers of their own, picked from measured spars as a start for the tuner (CA6, #375): RUSHDOWN range −30, aggression 150, patience 50, pressure 200; GRAPPLER range −30, aggression 130, risk 80, projectile 90, throw 170, pressure 160. The weights alone moved the fingerprints too little (most shared plans neither press after a guard nor throw), so each style also weighs a few plans of its own beside its fighter's (ADR-0035's fallback), kept at places from 128 on so HOME never meets them and nothing pinned moves: RUSHDOWN's pressure after a guarded attack, a crouching medium kick poke that keeps going on a guard or a whiff, and a meaty that does the same; GRAPPLER's walk-up throw (and command throw), tick throws, a throw after a guarded attack, a meaty throw (timed one frame after the get-up's throw protection, `combo::throw::WAKEUP_INVULN`) and a meaty short into a throw, so his wake-up is a guess. A style's own plan that walks in or attacks is also weighed by its aggression, so a protecting posture calls the rush off. No new focus event. The fingerprint harness counts command throws and, from PS5, only guarded normals as blocked attacks. Over 120 spars at Difficult (`tests/style_fingerprints.rs`; average distance, pressure %, throws a minute with command throws, HOME / RUSHDOWN / GRAPPLER): Ryu SF6 106.8 / 89.1 / 87.6, 79.4 / 84.4 / 86.0, 2.2 / 1.9 / 7.1; Ken SF5 CE 104.3 / 92.1 / 91.9, 73.6 / 83.5 / 88.7, 1.5 / 1.3 / 4.4; Geki USF4 89.2 / 81.5 / 73.1, 57.6 / 72.9 / 67.4, 2.7 / 2.3 / 8.7. Open for the tuner: against the sparring partner both styles win fewer rounds than HOME (Ryu GRAPPLER about half, as it gives up its fireballs), and Birdie's and SF6 Geki's GRAPPLER do not press on after a guard clearly more than HOME (Birdie 80.0% against 78.0%, SF6 Geki 59.3% against 64.5%), though they throw more and fight closer, so the test checks three fighters and its report prints these two.

*(PS5 review, the maintainer's rulings, 2026-12-18.)* Pressure keeps the new measure: guarded normals only, with a throw or command throw counting as pressing on. Under the old measure (any guarded attack, a new attack after it), at 120 spars, HOME / RUSHDOWN / GRAPPLER: Ryu SF6 85.4 / 85.0 / 84.9%, Ken SF5 CE 70.6 / 85.6 / 86.7%, Geki USF4 56.7 / 64.4 / 63.2%. So the old measure hides Ryu's difference, which is why it was replaced. RUSHDOWN throwing a little less than HOME is accepted: GRAPPLER is the throwing style. Birdie SF6 and Geki SF6 stay printed-only, and PS13's tuning brings them in. Strength is left to the tuner (CA6/PS13). The restated setup of the older command-throw test is fine. Also from the review: a style's own plan now remembers that it worked, as a fighter's plan does (`FairCpu.v13` adds `style_worked`). Three more checks, at 120 spars on the same three fighters: RUSHDOWN's share of live frames in a rest (free, nothing begun and no step toward him for half a second) is at most 0.9 of HOME's (measured 14.4 against 18.6, 15.0 against 19.1, 13.5 against 16.4); RUSHDOWN takes up its frame trap at least 8 times and its meaty at least 150 (measured 71, 17, 19 and 754, 646, 381); GRAPPLER takes up its meaty throw and meaty short at least 100 times each, each at least 30% of the two (measured 345 / 368, 291 / 312, 299 / 292).

*(Built in PS6, #392; `fair_cpu/style.rs`, `fair_cpu/game.rs` `STYLE_PLANS`.)* ZONING and TURTLE have numbers of their own, picked from measured spars as a start for the tuner: ZONING range 40, aggression 90, risk 70, projectile 170, throw 80, patience 150, pressure 70; TURTLE aggression 40, risk 50, patience 160, pressure 50. Weights alone moved them too little (ZONING and TURTLE played alike and near HOME), so each weighs a few plans of its own, at places from 128 on so HOME never meets them. ZONING: a projectile trap that stands its ground behind the shot, walking back out to throwing range when let in, and a long poke (a new game plan step, `Act::LongPoke`): it holds its range and presses its longest-reaching normal as he walks into its tip, pressing early by the ground his seen walk covers in its reaction delay and the poke's start-up, so it uses only what it saw (ADR-0026). TURTLE: a held guard, close in and far off; its punishes are the answers it already has to a whiff or a guarded attack. Birdie, without a projectile, zones with the long poke and one fighter adjustment (`ADJUSTMENTS`: ZONING range 60, aggression 70). No new focus event: the long poke watches for the jump, as a projectile does. A style's plans now have 24 places (`FairCpu.v14`). The fingerprint harness adds counts beside the old ones: long pokes (pokes from 70 pixels centre to centre or more), anti-airs begun against a jump and those that hit, his jumps, and punishes (an attack begun while his whiffed or guarded attack recovers) and those that hit. Over 120 spars at Difficult (`tests/style_fingerprints.rs`; HOME / ZONING / TURTLE; average distance, projectiles and long pokes a minute, guard %, walking in %): Ryu SF6 106.8 / 112.4 / 111.5, 11.0 / 13.5 / 6.5, 2.1 / 3.2 / 6.8, 13.3 / 11.6 / 9.9; Ken SF5 CE 104.3 / 114.3 / 116.3, 11.5 / 14.2 / 8.7, 3.1 / 3.8 / 8.3, 10.9 / 10.1 / 8.1; Geki USF4 89.5 / 104.7 / 108.3, 11.5 / 16.1 / 3.7, 6.2 / 8.6 / 14.8, 8.7 / 6.6 / 5.6; Birdie SF6 91.8 / 98.4 / 126.7, 8.4 / 11.6 / 3.6, 4.3 / 6.3 / 10.4, 9.3 / 8.1 / 6.9. The test asserts, for all four: ZONING at least 4 pixels farther off than HOME, RUSHDOWN and GRAPPLER, and at least 1.15 times every other style's projectiles and long pokes; TURTLE at least 1.5 times every other style's guarding and at most 0.9 of its walking in; ZONING anti-airs at least 0.4 of his jumps with at least 20 hitting (Ryu 152 of 178 jumps, 35 hit; Ken 83 of 144, 29; Geki 197 of 357, 72; Birdie 521 of 420, 127); at least 4 of TURTLE's punishes hitting (Ryu 260 tried, 19 hit; Ken 43, 31; Geki 27, 5; Birdie 315, 87); HOME takes no style's own plan; both styles replay the same from a seed. Open for the maintainer and the tuner: TURTLE often fights farther off than ZONING (Birdie 126.7 against 98.4), so the two are told apart by what they do, not by distance; ZONING's anti-airs that hit, per jump, are below HOME's for the fireball fighters (Ryu 0.20 against 0.31), as its jumps come over a projectile still recovering; TURTLE's punishes that hit are not above HOME's for every fighter (Ryu 19 against 26, Geki USF4 5 against 18). Against the sparring partner both win about as large a share of rounds as HOME (Ryu SF6 ZONING 133 of 138, TURTLE 109 of 119, HOME 140 of 147). Geki SF6 is printed only, as in PS5.

*(PS6 review, the maintainer's rulings, 2026-12-18.)* 1. The long poke leads his seen walk in only by its own start-up (8 frames), not by its reaction delay as well: it still pays that delay on a walk in (ADR-0026). A test checks it is pressed no sooner than its reaction delay after he comes within that lead. It holds its range farther out by the ground his walk covers in the delay instead, so it sees him coming in time. 2. TURTLE must punish at least as well as HOME. TURTLE's own plans now wait to punish (`Act::WaitToPunish`): it crouch-guards a frame at a time, its guard against his attack does not end the plan, and once it sees his ground attack recovering (whiffed or guarded, through its delay) and its own blockstun is over, it takes a punish route, or else what its answers punish a whiff with, or a crouching jab. **Not yet met:** its punishes that hit are below HOME's for three of the four fighters (TURTLE / HOME over 120 spars: Ryu SF6 6 / 11, Ken SF5 CE 3 / 13, Geki USF4 5 / 15, Birdie SF6 88 / 40), so that assertion is not in the tests. It stands far off (Ryu 121.4 against HOME's 106.8), and most of his whiffs there are out of reach; most of the recoveries it sees in reach are of attacks it guarded, which SF5 and SF6 normals mostly leave safe. Standing nearer (walking in to the edge of his reach) brought Ryu and Geki USF4 level or above but not Ken (4 against 13), and broke the guarding and walking-in bars (Ryu walking in 13.0% against ZONING's 11.6%, guarding 4.7% against the 4.8% it needed). This is left for the maintainer. 3. ZONING's anti-air strength against HOME's is left to PS13's tuning; open. 4. ZONING need not stand farther off than TURTLE: shots and long pokes against guarding tell them apart. The harness counts were corrected: one answered jump at most per jump of his, an attack begun fresh on the ground within 92 pixels while he is off the ground (not his pre-jump crouch), and not a projectile; punishes only within that reach; and a hit is credited only to an attack still going with none of its projectiles on screen. Re-measured over 120 spars (ZONING's jumps answered, hit, of his jumps): Ryu 76, 9, 178; Ken 36, 4, 144; Geki USF4 136, 41, 357; Birdie 317, 57, 405. The bars are now at least 0.2 of his jumps answered with at least 3 hitting, and at least 2 of TURTLE's punishes hitting. The other bars are unchanged, and HOME's digests did not move. The maintainer shipped PS6 with this gap open and left TURTLE's punish strength to PS13's tuning (2026-12-18).

*(Built in PS7, #393; `fair_cpu/style.rs`, `fair_cpu/game.rs` `STYLE_PLANS` and `Act::Footsie`, `fair_cpu.rs`.)* FOOTSIES has numbers of its own, picked from measured spars as a start for the tuner: projectile 60 and risk 70, the rest HOME's. Weights alone moved it nowhere (with HOME's numbers, or a trial of range 10, risk 70 and patience 130, it played as HOME), so it weighs two plans of its own, at places from 128 on so HOME never meets them: a footsie close in and one from afar (up to 140 pixels, so a projectile war stays its fighter's). Both are one new game plan step, `Act::Footsie`. It holds the place an edge step stands at (8 pixels past the edge of his reach as it has seen it), in a crouching guard, a frame at a time. It walks to that place one frame at a time while nothing of his is coming, and back out as he walks in. Once it sees his ground attack whiff, through its reaction delay as all it sees, it punishes the recovery as TURTLE's wait to punish does, stepping in first if he is a little out of its punishes' reach. As he comes to the tip of its longest normal it presses that normal as ZONING's long poke does. A guard during it does not end the plan; a poke guarded or whiffed goes back to holding, and one that hits ends it. The wait to punish and the long poke share that logic with it. No new focus event: FOOTSIES watches for a whiff, its default. Its two plans take 2 of the 4 places kept for it. The CPU now feels its own walk step from its own body in the last two frames it saw (the rule as the review left it is below), so a fighter that walks in lumps steps in only when a step does not carry it into his reach (`FairCpu.v15` adds `walk_step`; HOME's play does not read it, and its digests are unchanged). The fingerprint harness counts, among the punishes, those into the recovery of an attack that whiffed (its box never reached the CPU, and the CPU was never hit during it) and those of them that hit. Tests check that a footsie's whiff punish, its step in to a whiff that fell short and its long poke each come no sooner than its reaction delay, and that its first press on a whiff is the punish; my call: under the classic rules, as in the SF6 era style its kit's Drive Parry meets the attack itself first, as it is seen, which is a guard, not a punish. Over 120 spars at Difficult (`tests/style_fingerprints.rs`; HOME / RUSHDOWN / ZONING / FOOTSIES / TURTLE / GRAPPLER; average distance, long pokes a minute, whiff punishes tried with those that hit): Ryu SF6 106.8 / 89.1 / 112.4 / 109.6 / 121.4 / 87.2, 2.28 / 2.43 / 2.67 / 4.72 / 1.75 / 1.39, 27 (7) / 25 (0) / 38 (9) / 162 (124) / 57 (6) / 30 (1); Ken SF5 CE 104.3 / 91.5 / 114.3 / 107.5 / 117.3 / 92.1, 2.64 / 4.45 / 2.01 / 6.08 / 3.68 / 3.06, 5 (5) / 3 (3) / 21 (20) / 133 (129) / 4 (3) / 1 (1); Geki USF4 89.5 / 81.5 / 104.7 / 92.3 / 116.8 / 73.8, 11.11 / 7.12 / 1.93 / 15.64 / 2.62 / 3.25, 10 (9) / 1 (1) / 4 (4) / 16 (1) / 83 (3) / 2 (0); Birdie SF6 91.8 / 80.3 / 97.8 / 91.5 / 140.4 / 82.5, 8.40 / 4.85 / 10.16 / 11.99 / 3.86 / 5.39, 70 (23) / 38 (9) / 80 (32) / 126 (70) / 98 (36) / 51 (10). HOME's digests are those it had before (Ryu SF6 474dcf3716e8a346, Ken SF5 CE f4aa4f25f93fde2f, Geki USF4 43ba2a558f9d1018, Birdie SF6 e59873422b40c616), and so are ZONING's and TURTLE's. The test asserts, for Ryu SF6 and Ken SF5 CE: FOOTSIES at least 2 pixels farther off than RUSHDOWN and GRAPPLER and at least 2 nearer than ZONING and TURTLE (Ryu comes nearest, 109.6 against ZONING's 112.4); at least 1.4 times the long pokes of HOME, ZONING and TURTLE (measured 1.77 and 1.65 times the most of them); at least 1.5 times every other style's whiff punishes (measured 2.8 and 6.3 times), with at least 60 hitting (124 and 129); HOME takes no style's own plan; FOOTSIES replays the same from a seed.

*(PS7, the maintainer's rulings, 2026-12-19.)* 1. Pokes: the bar counts long pokes, from the tip of its reach, and compares FOOTSIES with HOME, ZONING and TURTLE only. RUSHDOWN and GRAPPLER poke up close, which is another thing (FOOTSIES pokes in all about half as often as RUSHDOWN). 2. Distance: FOOTSIES sits between the close styles and the far ones; no gap from HOME is asked, as HOME already fights at mid range, and its whiff punishes and long pokes tell it apart from HOME. 3. The third fighter: per-fighter adjustments were tried for Birdie SF6 (throw 60, with and without pressure 60 and range −20; pressure 60; risk 40; throw 85; patience 150; aggression 70) and for Geki USF4 (throw 60 with pressure 60; range 20 with aggression 70). None met the whiff-punish bar with the distance inside the window: Birdie throwing less (throw 60) punished about 1.47 times TURTLE's whiffs (from 40 spars) but fought at 107.9, past ZONING's 97.8, and without that adjustment his whiff punishes are 1.29 times TURTLE's on the tree the ruling was made on, 1.23 times on the final one. Geki USF4 walks in lumps, 24 to 32 pixels in a single frame, and so overshot into his poke range; on the maintainer's ruling the CPU learns its own walk step (`FairCpu.v15`, above), and Geki now holds outside his reach, but the sparring partner's attacks seldom whiff near him there (his sweeps as he walks in reach Geki and are guarded), so Geki USF4 is at 16 whiff punishes against TURTLE's 83. 4. The maintainer shipped PS7 with two fighters: the test checks Ryu SF6 and Ken SF5 CE, and the report prints Geki USF4, Birdie SF6 and Geki SF6. The bars are not lowered. Open for PS13's tuning, as TURTLE's punish gap was: a third fighter meeting every bar (Birdie SF6's whiff punishes, 1.29 times TURTLE's; Geki USF4's whiff punishes, and his long pokes at 1.41 times HOME's, just over the bar), and FOOTSIES' strength: against the sparring partner it wins fewer rounds than HOME (Ryu SF6 90 of 129 against 140 of 147; Ken SF5 CE 97 of 135 against 148 of 169). Geki SF6 FOOTSIES long-pokes 2.97 times HOME's but punishes fewer whiffs than HOME (22 against 33).

*(PS7 review, the maintainer's rulings, 2026-12-19.)* 1. The walk step is learned only from a plain walk in: its fighter drawn walking forward in two frames running (so not hit, not landing), out of the corners, the centres at least 96 pixels apart (no push), the camera still, and moved 1 to 32 pixels. A step as long as the one kept or longer is kept; a shorter one brings it down a quarter of the way, so a fighter who walks in lumps keeps about his longest lump and no odd frame holds for long (the all-time most had reached 6 for Ryu SF6, who walks 1 to 5). A test checks that over FOOTSIES spars the step Ryu SF6 and Ken SF5 CE hold is never more than the longest frame of their plain walk in and comes to it. 2. Two more fairness tests, for the step in and the long poke, and the first-press check tightened: its long poke is checked never due through the whiff test, and its first press comes on the whiff it judged. Both whiff tests run the stronger play, whose judge sees the whiff; the step-in test swings a sweep, guarded low, from 6 pixels past its punishes' reach. 3. A punish's walk is in pixels, `game::punish_walk()` (its 6 frames at 2 pixels a frame), wherever its reach is weighed: the wait to punish and HOME's answer to a whiff already added 12 (frames doubled), so HOME's and TURTLE's play and digests do not move, and the footsie's step in had taken twice that (24) and now takes 12. Re-measured above: FOOTSIES' digests moved (Ryu SF6 2e7f3b09742f16ee, Ken SF5 CE 5f98b3d194a3fce8); HOME's, RUSHDOWN's, ZONING's, TURTLE's and GRAPPLER's are unchanged for all four fighters, and every bar holds.

### Home styles

- Each tournament fighter, what-if fighter and bonus challenger has one home style.
- It holds across every era style, unless an era style's kit clearly calls for another. That decision is made per fighter in the cast table.
- Claude drafts the cast table from each fighter's kit and lore, on a review page: each fighter's proposed home style, his era-style exceptions and a one-line reason. The maintainer approves or changes each, before any tuning *(grilled, 2026-12-15)*.
- A fighter added later gets his home style in his own design.

*(Built in PS8, #394, held on its own branch on moved gates, by the maintainer's ruling of 2026-12-19: it lands once PS13 has tuned the styles to the SC gates, and Arcade and Ranked keep the neutral play until then. The maintainer accepted the builder's calls below: Superhuman plays no style, a bonus challenger plays his own home style on a host's moves, KESSEN uses its SF2 row, and a fighter with no entry plays the neutral numbers; `fair_cpu/style.rs` `home_style`, `PlayStyle::played_by`, `StyleNumbers::NEUTRAL`; `fair_cpu.rs` `Context::with_play_style`; `run.rs`.)* HOME now plays each fighter's home style from the cast table (`home-styles.json`, read once at first use), with his era-style exceptions keyed by the era style his moves are in: Birdie is RUSHDOWN in the 1987 style and GRAPPLER in every other. A picked style plays itself. A CPU whose fighter is unknown, and a level that plays no style (Superhuman, when it comes), play no style: the neutral numbers HOME played before, now `StyleNumbers::NEUTRAL` (the table's NONE column), so HOME means one thing. *(The builder's calls:)* a bonus challenger fighting with a tournament fighter's moves (Evil Ryu with Ryu's, M. Bison with Sagat's) plays his own home style, named by his move table; KESSEN, whose moves are Super Turbo's, takes its SF2 row (no fighter has a KESSEN exception); the PS5 to PS7 fingerprint bars now compare with no style, the numbers they were measured against (its 120-spar digests are HOME's old ones, Ryu SF6 474dcf3716e8a346, Ken SF5 CE f4aa4f25f93fde2f, Geki USF4 43ba2a558f9d1018, and every bar holds unchanged); a developer override (`PowerOnMachine::force_cpu_style`, no part of a snapshot or the gameplay hash) lets the harness spar with no style and a test force a style in Arcade. No saved layout changed (`FairCpu` stays v15). Tests: HOME's spars are the very spars of the home style picked by name for Ryu SF6 (FOOTSIES), Ken SF5 CE (RUSHDOWN), Geki USF4 (ZONING), Birdie SF6 (GRAPPLER) and Retsu ST (TURTLE), and not no style's; Birdie's 1987 HOME is RUSHDOWN, not GRAPPLER, and his SF1+ HOME is GRAPPLER; Training's HOME row plays Ken's RUSHDOWN; Arcade's stronger CPU plays its opponent's home style. Ranked and online CPU matches are not built; outside Local and Training `MatchConfig::cpu_style` gives HOME, so they will play the home style, and the recorded-match replay test still passes. Re-pinned: `tests/round_posture.rs` `NEUTRAL_DIGESTS` (HOME's stronger play, posture never taken; checked with `Context::posture` forced to NEITHER), old a7d344eab71b40e3, 01db32361f502047, c089a877f804b8c9, 5d25edc8bc4b485b, c2ae489c9869e096, 6d51a59343d29808, 65bb09b6593248b1, c38597fb060bc745; new 1d385016e453a8a1, a25777245edbc28c, 16619ebe4edffbe3, df52f820e533efda, cf990766c6ed44f2, a84876fe417c1aff, 0ba15f77c260b4f2, 66d6e33926e260bd. Two older play-style tests compared a picked style with HOME where HOME is now that style (Ryu FOOTSIES, Ken RUSHDOWN); they compare with no style, and with ZONING, instead. **Gates that moved, for the maintainer:** the PS1 mixing bar fails for HOME (Ryu SF6, now FOOTSIES): Very Difficult's throws up close are 5.2% of its choices (bar at least 20%), and Easy's excess repeats up close +4.8 (bar at least 5.0); no style still passes. And the SC win gates move. Every SC17 to SC21 cell was measured at every level with `cpu_measure` (240 seeds a cell, the SC21 bars), on the stronger CPU before PS8 (09f18b2) and with PS8, both builds frozen; `info` is the Super Turbo and Alpha 3 Very Difficult cells, never graded. A miss fails its bar (wins, or for a primary cell also frame-weighted idle); a win miss fails on wins. Nothing was changed in any bar, and PS8 is held until the maintainer rules.

| Grid | Bar | Cells | Misses 09f18b2 -> PS8 | Win misses 09f18b2 -> PS8 |
|---|---|---|---|---|
| info | primary | 28 | 0 -> 15 | 0 -> 11 |
| sf1 | adjacent | 144 | 12 -> 13 | 12 -> 9 |
| sf1 | primary | 192 | 2 -> 52 | 2 -> 28 |
| sf3 | adjacent | 288 | 0 -> 25 | 0 -> 19 |
| sf3 | primary | 384 | 0 -> 53 | 0 -> 23 |
| sf4 | adjacent | 360 | 3 -> 7 | 3 -> 4 |
| sf4 | primary | 480 | 53 -> 366 | 7 -> 183 |
| sf5 | adjacent | 354 | 0 -> 13 | 0 -> 6 |
| sf5 | primary | 472 | 23 -> 207 | 1 -> 127 |
| sf6 | adjacent | 72 | 0 -> 1 | 0 -> 1 |
| sf6 | primary | 96 | 0 -> 13 | 0 -> 3 |

### Where styles are chosen

- **Arcade:** every CPU plays its home style. There's no menu.
- **Local and Training:** **P1 CPU STYLE** and **P2 CPU STYLE** rows offer the six styles, each defaulting to HOME, so two CPUs can fight in different styles *(grilled, 2026-12-15)*. *(Claude's call: they sit beside DIFFICULTY on the Gameplay tab.)*
- **Online CPU matches and Ranked (ADR-0025):** HOME only. *(Claude's call, after the builder check: no style choice there, so a CPU entry stays fighter × level, the matchmaking schema doesn't change, and a weak style can't farm Ranked wins.)* The style is still part of the recorded match settings, so the recording checker replays it.

### The order of authority

From the top:
1. **The round posture** (the round's state). Life lead, time left and round count set a posture.
   - When the CPU is well ahead late in a round, it protects the lead: more guarding, anti-airing and backing off, and fewer risks.
   - When it's behind with time running out, it must go in.
   - When it's level, its style rules.

   The posture's strength scales with how big the lead is and how little time is left.

   *(Built in PS2, #388; `fair_cpu/posture.rs`.)* The strength is the lead's share times the time's share, each a ramp between two tunable knobs; on a round that can decide the match it is taken to `posture_decider` percent (150) of that, capped at 100. The cap follows the ruling below: full strength already replaces the style's numbers, so match point raises a partial posture toward full and leaves a full one as it is. It reads the life bars, the clock and the round lamps from the frame its reaction delay shows (ADR-0026), 15 frames at Difficult, never the live frame. The posture moves the style's range, aggression, risk, patience and pressure toward its own targets by its strength, so at full strength its numbers replace the style's; the style's other numbers stay. The same knobs at every level. The maintainer's rulings (2026-12-16): on match point the posture acts harder; Superhuman takes no posture (`Level::takes_posture` answers false for it when it is built), like style, mixing and drift; at full strength the posture's five numbers replace the style's, and below 100 aggression lets a walk-in plan go by and range widens how far out it guards. The starting values are modest in play; the tuner and PS13 set how strongly the posture shows, and PS14 judges it.
2. **The style.** This is its home style, or the one the player picked.
3. **Drift.** Within the style, the CPU leans toward what's been working against this opponent and away from what hasn't. It drifts back when that changes.
   - Drift has inertia: a change needs evidence over several exchanges and holds for a while.
   - Drift lasts the whole match, carrying across its rounds, and starts fresh at the next match, like the habit memory *(grilled, 2026-12-15)*.
   - Higher difficulty levels notice sooner. No level changes the style a fighter starts with.
   - How far drift may go scales by level *(grilled, 2026-12-15)*. At Easy it's bounded: the fighter leans partway toward what works but always reads as his style. Each level up allows more. At Very Hard it's unbounded: a rushdown Ken who keeps getting stuffed may become a full zoner, as a strong human would adapt. Superhuman has no drift (ADR-0034, ADR-0035).

The habit memory keeps doing its job inside all of this: it reads the opponent, not the CPU's style.

### Mixing at guessing points

At a guessing point, the CPU chooses between several good options on purpose. Examples are the opponent's wake-up, its own blocked attack, and strike against throw at close range.
- It picks among its strong options with weights, not "best score plus a little noise".
- It keeps a short memory of what it has done itself at each kind of guessing point, and leans away from repeating it, so a human can't learn one answer.
- The style tilts the weights: GRAPPLER throws more at a guessing point, TURTLE guards more on its own wake-up.
- Mixing scales by level *(grilled, 2026-12-15)*: Easy stays fairly readable, because learning a CPU's habits is how a newer player wins; each level up mixes more and tracks its own habits better.
  - "Easy repeats, Very Hard near chance" *(ruled 2026-12-16, PS1)*: Easy has habits it repeats (it leans toward its last choice), so its last choice tells a player its next more often than its mix alone would. Each level up leans less that way. Very Hard leans away from its own history only as far as keeps it near chance, because leaning harder makes it predictably alternate.
  - "Exclude exploit repeats" *(ruled 2026-12-16, PS1)*: readability is judged on its free choices, not on the repeats it makes while exploiting a habit of his ("exploit until he adapts"). Close range is measured over every choice, since few of its choices there are the exploit's. Its own blocked attack and his wake-up are measured over pairs in a row whose two choices are both free, against the chance the free choices' own mix gives. His wake-up is checked only at levels with a real choice there (Easy always holds back). At these two points the bar is only that Very Hard stays within 3 points of chance, with no ordering across levels: Easy's habits show up close, where players read them; elsewhere the bar is that Very Hard can't be read. Very Hard has its own avoid value for its blocked attack (`mix_avoid_blocked`), so it sits near chance there instead of alternating predictably.

### Input speed and mistakes by difficulty

- **Motion speed:** the time per motion direction scales by level, with a little timing variation from one motion to the next. It replaces today's flat 3 frames per direction.
- **Buffering at the top:** at Very Hard and Superhuman, while the CPU watches for a jump, it can hold the first direction of its anti-air early, as top players do. Lower levels start the motion only after they react.
- **The extra delay on answers:** the flat 2 to 6 frames added to a special given in answer is reconsidered. A slower motion may replace it, so the cost isn't counted twice.
- **How cleanly specials come out:** this depends on the situation as well as the level. A fireball in neutral comes out more reliably than a reversal on wake-up or a special during a side switch.
- **More human mistakes,** beside today's dropped direction and early press:
  - a step held too long, so the motion times out;
  - over-travel into a jump;
  - a walk forward completing the wrong special.
- **The numbers are the maintainer's.** No published measurements of elite players' motion speed exist, so the numbers are data he sets. The research's proposals are only a starting point: about 2 frames a step at the top, and 4 to 8 at Easy.
- **One human line for combos too.** *(Claude's call.)* The best-human values, Very Hard's, are the same numbers the combo searcher (CA2, #371) uses to label a route human-capable or machine-only. Superhuman still has no failed inputs and no motion cost beyond the game's own (ADR-0034).
- *(Built in PS10, #396; `fair_cpu/hands.rs`.)* The maintainer's rulings (2026-12-18): the `HANDS` table is starting data (steps of 4 to 8 frames at Easy, 3 to 6 Normal, 2 to 4 Difficult, 1 to 3 Very Hard), and PS11 (#397) sets the real values. The extra pause on an answer is 0 at every level: the slower motion carries the cost. Very Hard buffers after it has seen the jump, holding the anti-air's first direction while it times the answer. The SC7 delay test counts a buffered jump answer as given at its delay when a direction, with no button, is held at the delay frame and the button comes within the level's motion time, (n − 1) × the longest step + 1, counted from when the stick moves on from that hold. It does not ask that the hold begin at the delay frame: at Very Hard the CPU is often walking forward already, and the dragon punch starts with forward (the maintainer kept this check over a stricter one, 2026-12-18). The PS2 match-point gate moved on the new hands (average distance 81.4 on match point against 80.1 in the first round; 82.0 against 83.4 before) and is switched off until PS13 (#399) tunes it and turns it back on unchanged.

### Strength and tuning

- Every style's numbers are tunable data, held in the same tunable data the CA work sets up (CA5, #374).
- *(Claude's call, after the builder check.)* Each style has one shared set of numbers, and a fighter may have his own adjustments to a style where the tuner needs them, as Birdie's zoning will. The strength band is per fighter: at a level, each of his styles rates within the band of his own HOME.
- *(Claude's call.)* The motion-speed numbers are not tuner knobs. The maintainer sets them before any strength tuning, because every style's tuning, and the combo searcher's labels, depend on them.
- The rating ladder (CA1) rates each style at each level. The tuner (CA6, #375) tunes them until every style sits in its level's strength band.
- The SC win gates still hold for HOME at every level.
- **The top levels** *(the maintainer, 2026-12-15)*:
  - Very Hard plays styles, mixes and drifts, with every style in one strength band, even if that holds HOME a little below the ceiling its delays allow.
  - Superhuman stays the machine-perfect ceiling of ADR-0034: HOME only, its best option, no deliberate mixing and no drift. Its look-ahead needs no style input. In Local and Training, the CPU STYLE row has no effect at Superhuman.
- A fighter whose tools suit a style poorly, such as zoning Birdie, is tuned up in that style's other numbers until it reaches the band. He doesn't keep the strength his weak tools would leave him with.

## Left to the builder

- **How style numbers enter the scorer and the game plans,** whether multipliers, response curves or something else, as long as the numbers stay readable and hand-adjustable.
- **Which new game plans are needed,** where weights alone can't produce a style's fingerprints. Expected examples:
  - the grappler's walk-up and tick-throw setups;
  - the zoner's projectile traps;
  - the turtle's wait-and-punish.
- **The thresholds of the round-state posture and the drift's inertia,** within the rules above, tuned by the ladder.
- **The exact fingerprint counts,** and how far apart the styles must be to pass the machine check. Because drift at the higher levels may carry a fighter out of his style, the counts should be taken where drift can't blur them, such as early in matches or with drift held off.
- **The order of the work,** as long as each step keeps the suite and the SC gates green. A sensible order: mixing and round state first, then the style layer with HOME only, then the five other styles, then input speed.

## Release *(the maintainer, 2026-12-15)*

- The stronger play is still behind its developer switch, off by default. Everything here is built behind that same switch.
- Mixing and round state can start now. Equal strength waits for the rating ladder (CA1, done) and the tuner (CA6, #375).
- It all ships in one CPU version bump (ADR-0025), when the stronger play is switched on for everyone. Until then, Arcade and the CPU STYLE row behave as today with the switch off.

## Constraints

- **Determinism.** Every choice stays deterministic for rollback, netplay and the recording checker. The style and the posture are part of the match state and its settings.
- **The CPU version (ADR-0025)** is bumped when the new play ships.
- **The 15 GB laptop.** Ladder and tuning runs go on the desktop (the CA plan). The laptop runs no heavy runs beside the suite.

## Glossary

Two new terms, for CONTEXT.md once this is grilled:
- **Play style:** the lasting intent a Fair CPU plays with: range, aggression, risk and so on.
  - *Avoid:* profile, since the habit memory is not a profile; personality; and AI mode.
- **Home style:** the play style a fighter plays by default. It comes from his kit and lore, and is set in the cast table.
