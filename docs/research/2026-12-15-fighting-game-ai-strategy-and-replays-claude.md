# Fighting-game AI strategy and tactics, replay data, and human input speed

Date: 2026-12-15. Author: Claude, the Claude half of a two-model research task. Gemini answered the same brief separately, and this report was written without reading its answer. It builds on `docs/research/2026-12-14-cpu-and-combo-discovery-gemini.md` and does not repeat that report's survey of combo search, CMA-ES, PBT and the MOBA and StarCraft agents.

Rules followed:
- Every claim has a URL, or a repository path for this project's own code.
- Anything I could not confirm is marked **unconfirmed**.
- Reasoning of my own, where no source exists, is marked *(analysis)*.
- Nothing was downloaded beyond reading pages and GitHub source. No replay files, emulators, ROMs, datasets or binaries were fetched, and no Fightcade or Capcom API was queried.
- supercombo.gg and eventhubs.com were neither fetched nor cited.

## The short answer

**Where the state of the art is.**
- **Commercial CPUs.** Capcom's SF6 CPU is a hand-built system of situation "decks" of tactics. Killer Instinct's Shadows and Tekken's Ghosts copy one player's habits.
- **Research.** Strong agents come from two places: search with a learned model of the opponent (FightingICE), and behaviour cloning on large replay sets followed by self-play (Melee's slippi-ai, MIMIC, HAL).
- **What the strong agents add.** What they have over a hand-written utility AI is not faster reactions. They have:
  - mixed, unpredictable choices at guessing points;
  - a model of the opponent that predicts through the reaction delay;
  - round- and match-level intent, such as the timer, the life lead and the style.

**What this CPU already has.** It holds most of the tactical vocabulary: situations, game plans, a route book, resets, a focus, and a habit memory that leans on what the opponent does.

**What to add first.** The biggest cheap gains are, *(analysis)*:
1. deliberate mixing at the guess points, with a check on its own predictability;
2. awareness of the round timer and the life lead;
3. a style layer.

**Learning from replays.** Learning from Fightcade replays is technically possible, but it is a poor first route for this CPU:
- **What the replays are.** They are GGPO input streams served by Fightcade's servers. They play only inside Fightcade's own FBNeo build, through a closed-source library.
- **No public numbers.** There is no published replay API or terms of service I could find, and no public numbers for SF1 play.
- **Re-simulation needs the ROMs.** Turning a replay into state and action data means re-simulating it with the ROMs.
- **What it is good for.** The realistic use is mining SF2-family replays for statistics: reaction-to-event timings, how often each wake-up option is chosen, preferred distances, jump rates. Those set priors and check whether the CPU looks human. It is not a source for training a policy. Even that should wait for Fightcade's permission.

---

## A. Strategy and tactics

### A.1 How strong players structure decisions

The player-written references agree on a vocabulary. Infil's glossary is the most careful single source, and its definitions are quoted from its data file, https://glossary.infil.net/json/glossary.json.

| Layer | What players mean | Source |
|---|---|---|
| Neutral | "The stage of a fight where neither player is blocking or getting hit", where you work out how to start your game plan | https://glossary.infil.net/?t=Neutral |
| Footsies and spacing | "The battle for controlling the space in front of you": get to a range you like and deny the opponent his | https://glossary.infil.net/?t=Footsies |
| Whiff punishing | Hitting an opponent "left recovering in the open" after a whiffed attack, sometimes on reaction | https://glossary.infil.net/?t=Whiff%20Punish |
| Pressure | Repeated close attacks with block strings and safe moves, giving no space | https://glossary.infil.net/?t=Pressure |
| Frame trap | Two attacks with a gap shorter than the defender's fastest attack, so pressing a button gets counter-hit | https://glossary.infil.net/?t=Frame%20Trap |
| Tick throw and shimmy | Tick throw: a blocked light attack, then a throw. Shimmy: walk in as if to throw, then walk back out so a throw-tech attempt whiffs | https://glossary.infil.net/?t=Tick%20Throw ; https://glossary.infil.net/?t=Shimmy |
| Mixup | Several attacks that each need a different defence | https://glossary.infil.net/?t=Mixup |
| Okizeme | Attacking an opponent as he rises from a knockdown, when his options are limited | https://glossary.infil.net/?t=Okizeme |
| Meaty and safe jump | Meaty: an attack timed for the first frame he rises. Safe jump: a jump-in timed so a reversal can still be blocked | https://glossary.infil.net/?t=Meaty ; https://glossary.infil.net/?t=Safe%20Jump |
| Option select | One input that gives different results depending on what the opponent does | https://glossary.infil.net/?t=Option%20Select |
| Conditioning | Acting one way over a long stretch so you can break the pattern at a crucial moment | https://glossary.infil.net/?t=Conditioning |
| Download | Working out the opponent's strategy mid-match, sometimes by probing on purpose, and exploiting it | https://glossary.infil.net/?t=Download |
| Yomi | Reading the opponent's intent and countering it | https://glossary.infil.net/?t=Yomi |
| Mental stack | How many things a player can attend to at once; overload causes simple errors | https://glossary.infil.net/?t=Mental%20Stack |
| Reaction | Seeing an action and answering it, such as anti-airing a jump | https://glossary.infil.net/?t=Reaction |

**Reads in layers.** Sirlin describes "yomi layers": I expect your move, you expect that I expect it, and so on. The layers loop back to the start, so a player only ever needs a few of them (https://www.sirlin.net/ptw-book/7-spies-of-the-mind).

**Life lead and timer.** Runaway is a defensive style that creates space, "usually after you've taken the life lead", and often wins by time out (https://glossary.infil.net/?t=Runaway). Sirlin's "turtle" builds a small lead and then avoids the fight (https://www.sirlin.net/ptw-book/the-turtles). A time out is a round decided by the clock (https://glossary.infil.net/?t=Time%20Out).

### A.2 How far the decision-making has been formalised

**Mixups are guessing games, and a guessing game is a simultaneous-move zero-sum game.**
- Standard game theory says every finite game of this kind has a mixed-strategy equilibrium. In rock-paper-scissors it is one third each (https://arxiv.org/pdf/1903.05991).
- The fighting-game literature that applies this is thin. I found student and course blogs that build payoff matrices:
  - strike, block and throw as rock-paper-scissors (https://blogs.cornell.edu/info2040/2011/10/05/additional-strategies-and-equilibrium-in-fighting-games/);
  - a Tekken 7 analysis reporting a mixed equilibrium (https://cmsweb.utsc.utoronto.ca/c46blog-f22/?p=1961);
  - a long forum series working out mixup expected values in Soulcalibur (https://8wayrun.com/goto/post?id=314256).
- **No peer-reviewed analysis of Street Fighter okizeme or mixup equilibria was found (unconfirmed that one exists).**

**FootsiesGym (2026).**
- **What it is.** McDonald, Tsang and Kerr, of Como Research and Riot Games, published FootsiesGym in July 2026. It is a benchmark built on HiFight's Footsies. It treats neutral as "a non-trivial two-player, zero-sum, imperfect-information game". It "isolates the cyclic, non-transitive strategic interactions of fighting game neutral play" (https://arxiv.org/abs/2607.06514; game: https://hifight.github.io/footsies/).
- **What it implies.** It is the first formal benchmark I found that says, from the research side, what players know: neutral has no single best answer. A good policy must mix, and it must be judged by how exploitable it is, not by its win rate against one opponent.
- **Not read.** The abstract does not name the algorithms or results; I did not read the full paper.

**FightLadder (ICML 2024)** makes the same point the other way round. Its agents beat all 12 built-in CPU characters in single-player mode. But the authors report "the difficulty of training a non-exploitable agent without human knowledge and demonstrations in two-player mode" (https://arxiv.org/abs/2406.02081). Its environment is Street Fighter II Special Champion Edition (Genesis) through gym-retro (https://github.com/wenzhe-li/FightLadder).

**Frame-data models.**
- Frame data feeds tools rather than decision theory. Community tools turn frame data into punish and frame-trap finders: KnowledgeCheckBreaker builds punish candidates from Capcom's official SF6 frame data and checks replays for missed punishes and gaps in pressure (https://github.com/NakoRock/KnowledgeCheckBreaker).
- That is the same move this project makes with its route book and the frame-data-pruned combo search of the 2026-12-14 design.

**A worked example of why mixing matters** *(analysis; my own arithmetic, not a sourced figure)*:
- **The situation.** At a wake-up, the attacker chooses meaty or throw, and the defender chooses guard or tech. A meaty against guard gains a little (say 1). A meaty against a tech attempt counter-hits (say 3). A throw against guard lands (say 2). A throw against a tech is teched (0).
- **The equilibrium.** The attacker should throw with probability 1/2 and meaty with 1/2. The defender should tech with probability 1/4. The attacker's expected gain is 1.5 per wake-up.
- **Leaning on habit memory.** A CPU that always takes its best-scored option gets read and pays for it. A CPU that best-responds to habit memory gains more than 1.5 against a predictable player. Against one who reads it back, it can fall well below 1.5.
- **The practical rule.** This is the standard argument for blending best response with equilibrium play: lean on the habit only as far as it is reliable.

### A.3 Commercial CPUs and learned opponents: what is public

| System | What is public about how it decides | Source |
|---|---|---|
| **SF6 CPU** | Per Capcom's Naohiro Yasuhara at CEDEC 2024 (details below). | https://www.gamebusiness.jp/article/2024/09/06/23466.html |
| **SF6 V-Rival** (added September 2024) | Opponents built by analysing ranked online battles. The player picks character and rank, and can fight a V-Rival trained on their own online matches. Capcom's exact wording and the method are **unconfirmed**: only press reports were reachable, and streetfighter.com returned 403. | https://gamingbolt.com/street-fighter-6-trailer-outlines-v-rival-and-its-customizable-ai-opponents ; https://kotaku.com/street-fighter-6-vrival-mode-how-to-use-1851668833 |
| **SF6 "Sim Sim"** | **Unconfirmed**: I found no Capcom mode or system by this name. | — |
| **Killer Instinct Shadows** (Iron Galaxy) | Case-based reasoning (details below). The GDC 2016 talk is "Designing AI for Competitive Games" by Derek Neal and Bruce Hayles; I did not watch it. | https://www.gamedeveloper.com/programming/the-killer-groove-the-shadow-ai-of-killer-instinct ; https://gdcvault.com/play/1022992/Designing-AI-for-Competitive |
| **Tekken 8 Ghosts** | Bandai Namco: "An AI-learned replica of the player that grows based on battle actions". Before a Ghost-versus-Ghost battle the player picks AGGRESSIVE, DEFENSIVE or BALANCE, which changes how the same Ghost behaves. Model type and training: **unconfirmed**. Producers told 4Gamer it reproduces players fairly faithfully but is not the real player (machine-read Japanese interview). | https://www.bandainamcoent.com/news/tekken-8-patch-notes-v1-13 ; https://www.4gamer.net/games/657/G065722/20230922074/ |
| **Tekken 5 DR Ghosts** | An academic paper describes Tekken 5 Dark Resurrection's ghost as imitation from a player's recorded data. This is secondary; no Bandai Namco technical source was found. | https://www.cp.eng.chula.ac.th/~vishnu/gameProg/papers/CGAT_Real%20Time%20Imitaion%20Based%20Learning.pdf |
| **Virtua Fighter 4 AI System** | A trainable AI character taught by the player. Press coverage only; internals **unconfirmed**. | https://game.watch.impress.co.jp/docs/20020206/vf4.htm ; https://www.ign.com/articles/2002/02/07/virtua-fighter-4-2 |
| **Mortal Kombat 11 AI sliders** | Per-fighter behaviour sliders, known from community guides only. **Unconfirmed** officially. | https://www.gamepressure.com/mortal-kombat-11/how-to-create-an-ai-bot/z7c2b0 |
| **Blade & Soul** (NCSOFT, research) | PPO self-play with aggressive, defensive and balanced agents made by reward shaping. 62% wins against pro players. Covered in the 2026-12-14 report. | https://arxiv.org/abs/1904.03821 |

**The SF6 CPU, in more detail** (CEDEC 2024, as reported by GameBusiness.jp):
- Every action is a card carrying its frames and damage.
- A situation's deck of cards is a tactic (戦術), and a set of tactics is a plan (作戦), assigned per level.
- Each level follows its own 8-stage behaviour table:
  - Level 1 uses no specials, and Level 3 starts using them.
  - Level 5 adds feints.
  - Level 8 keeps its spacing and punishes openings with designed combos.
- In versus play it sets up paired interactions. For example, it shows a punishable string; when the player learns to answer with Drive Impact, it starts baiting the Drive Impact. It branches on hit or block.
- The report says nothing about reaction times, about how cards are weighted, or about learning.
- Separately, Automaton reported the same talk as saying the CPU carries a "pressure" factor that makes lower levels drop inputs. I could not read that article's text, so this is **unconfirmed beyond the headline** (https://automaton-media.com/en/news/street-fighter-6s-cpu-is-designed-to-feel-pressured-just-like-a-human-and-make-input-mistakes/).

**Killer Instinct Shadows, in more detail** (from Tommy Thompson's article, the secondary source above):
- Each match is parsed into 400 to 700 "patterns": short action sequences tied to world state, with distance and health stored relative to the opponent.
- Up to 40 matches are kept per opponent.
- Retrieval is nearest-neighbour over more than 40 metrics, including the action sequence that came before.
- It usually takes the best-valued action, and occasionally a lower one, to bait.
- During a match it moves away from actions that keep getting punished.

**Takeaway** *(analysis)*: the shipped CPUs are either hand-authored situation-and-tactic systems (SF6) or imitation of recorded players (KI, Tekken). Neither publishes a learned policy that plays at the top. This project's ADR-0026 structure (situations, game plans, route book) is the same shape Capcom described.

### A.4 Research agents

**FightingICE / DareFightingICE**
- **Rules.** The game runs at 60 frames per second, and AIs receive game state "with a delay of 15 frames" to simulate human reaction. There are three rounds of up to 60 s and 400 HP each, and the decision budget is about 16.67 ms (https://ice.ci.ritsumei.ac.jp/~ftgaic/index-3.html).
- **Winners.**
  - The Thunder line of entries (MCTS combined with the 2015 rule-based winner Machete) won for several years (2016 to 2019 per the competition slides: https://www.slideshare.net/ftgaic/2019-fighting-game-ai-competition).
  - "PyThunder" by Eita Aoki won the 2023 and 2025 AI tracks (https://ice.ci.ritsumei.ac.jp/~ftgaic/index-R23.html ; https://ice.ci.ritsumei.ac.jp/~ftgaic/index-R25.html). Its method is **unconfirmed**; the results pages do not describe it.
  - The 2026 edition ran an LLM AI competition, won by "Team Iconic" (https://ice.ci.ritsumei.ac.jp/~ftgaic/index-R.html).
- **Opponent modelling.** Tang, Zhu, Zhao and Lucas paired Rolling Horizon Evolution with an opponent model "learned during the live gameplay" (supervised learning, policy gradient or Q-learning). It placed 2nd in 2019 as the only non-MCTS bot in the top five, and outperformed all 2018 bots (https://arxiv.org/abs/2003.13949). This is the closest published analogue to the project's planned look-ahead with an opponent model built from habits.

**Melee (the most advanced open work)**
- **Phillip (2017).** Deep RL that beat professionals with superhuman reactions (https://arxiv.org/abs/1702.06230).
- **"At Human Speed" (Firoiu, Ju, Tenenbaum, 2018).** Restricting reaction time to a human level makes standard deep RL degrade quickly. A learned predictive model of the environment compensates, and the agent was demonstrated against professionals (https://arxiv.org/abs/1810.07286).
- **slippi-ai, "Phillip II".** Behaviour cloning on Slippi replays, then self-play RL, with "high delay (18+ frames)":
  - The imitation data is "anonymized ranked collections" provided by Slippi's developer.
  - Training takes "a few days to a week" on a 3080 Ti-class GPU.
  - Games are linked against several top players, but no win rates are published (https://github.com/vladfi1/slippi-ai).
- **MIMIC.** About 20M-parameter decoder-only transformers that predict the next frame's controller input, followed by PPO with a KL penalty to the cloned policy.
  - Fox model data: 97k master-rank Fox perspectives.
  - Its Fox model wins 29% (4–10) against Phillip over netplay (https://github.com/erickfm/MIMIC).
- **HAL.** A transformer trained on 1.3 million games from six anonymised Slippi ranked dumps. The model is 247M parameters, trained on one B200 (https://github.com/ericyuegu/hal).
- **SmashBot.** A rule hierarchy of strategies, then tactics, then chains, reading RAM. Covered in the 2026-12-14 report (https://github.com/altf4/SmashBot).

**Other**
- GT Sophy's sportsmanship shaping and 10 Hz decisions are covered in the 2026-12-14 report.
- I found no DeepMind or Sony AI fighting-game agent (searched; **none found**). DeepMind's August 2026 games retrospective does not list one in the parts I saw (https://deepmind.google/blog/from-atari-to-eve-online-building-on-15-years-of-ai-research-in-games/).

### A.5 Play styles

**How players describe them.**
- **Rushdown** gets close and attacks relentlessly. It wants ways past long-range attacks and plus-on-block moves (https://glossary.infil.net/?t=Rushdown).
- **Zoning** uses long normals, fireballs and backward movement to keep the opponent out and frustrate him into jumping, then anti-airs the jump (https://glossary.infil.net/?t=Zoning ; https://glossary.infil.net/?t=Zoner).
- **Turtling** plays "overwhelmingly defensively", prefers blocking and pre-emptive pokes, and aims to win long rounds, often by time out (https://glossary.infil.net/?t=Turtling).
- **Runaway** uses movement to create space once ahead (https://glossary.infil.net/?t=Runaway).
- **Footsies-centred** play is fought in the mid-range with granular movement. Maj lists a "triangle" of whiff punish, approach and poke (https://sonichurricane.com/?p=8330 ; https://glossary.infil.net/?t=Footsies).
- **Grapplers** rely on throws and command throws. They are slow and weak at range, and "terrifying" up close (https://glossary.infil.net/?t=Grappler).

| Style | Neutral | Offence | Defence | Life lead and timer |
|---|---|---|---|---|
| Rushdown | Closes distance; approaches that are hard to anti-air (Rushdown) | Plus frames, strings, mixups, varied timing (Pressure); oki with meaties (Okizeme) | Wants its turn back *(analysis)* | Keeps attacking either way *(analysis; no source)* |
| Zoning | Projectiles, long normals, backward movement, anti-air (Zoning) | Damage at range; weak up close (Zoner) | Walks back to reset range (Zoner) | Turns to runaway once ahead (Runaway) |
| Turtle / runaway | Pre-emptive pokes; rarely starts anything (Turtling) | Low-risk, takes small leads (Sirlin, "The Turtles") | Blocks and punishes rushed attacks | Gets a lead, runs the clock (Runaway; Time Out) |
| Footsies | Walks in and out in the mid-range (Footsies; Maj) | Converts pokes and whiff punishes (Whiff Punish) | Walks back so attacks whiff, then punishes | Holds its range *(analysis)* |
| Grappler | Must get in; weak at range (Grappler) | Throw and command-throw mixups (Grappler) | Blocks and waits for close range *(analysis)* | **Unconfirmed** |

Source URLs for the table are those in the paragraph above, plus https://glossary.infil.net/?t=Pressure, https://glossary.infil.net/?t=Okizeme, https://glossary.infil.net/?t=Time%20Out and https://www.sirlin.net/ptw-book/the-turtles.

**Choosing and switching styles.**
- By character: archetypes group characters by their best tools (https://glossary.infil.net/?t=Archetype).
- By matchup: matchup knowledge is specific to the pair (https://glossary.infil.net/?t=Matchup).
- By what is working: players download, condition and switch to whatever works (https://glossary.infil.net/?t=Download ; https://glossary.infil.net/?t=Conditioning). Playing the same way every time ("auto-pilot") gets baited (https://glossary.infil.net/?t=Auto-pilot).

**How systems represent a style.**

| System | Representation | Source |
|---|---|---|
| Tekken 8 | One learned Ghost, with an AGGRESSIVE / DEFENSIVE / BALANCE setting laid over it | https://www.bandainamcoent.com/news/tekken-8-patch-notes-v1-13 |
| SF6 CPU | Per-level plans made of situation decks; character identity shows in which cards are in them (Zangief's surprise throws, Jamie's self-buffs) | https://www.gamebusiness.jp/article/2024/09/06/23466.html |
| SF6 V-Rival | Ranked-data opponents chosen by character and rank; one built from the player's own matches | https://gamingbolt.com/street-fighter-6-trailer-outlines-v-rival-and-its-customizable-ai-opponents |
| KI Shadows | One player's cases, retrieved by nearest neighbour | https://www.gamedeveloper.com/programming/the-killer-groove-the-shadow-ai-of-killer-instinct |
| Blade & Soul | Three reward weights (time penalty, distance penalty, own-versus-opponent HP) give aggressive, defensive and balanced agents. The weights come from search excerpts of the PDF and are **unconfirmed in detail**. | https://arxiv.org/abs/1904.03821 |
| Procedural personas (Holmgård, Togelius et al.) | Personas differ only in the weights of decision utilities | https://ojs.aaai.org/index.php/AIIDE/article/view/12849 ; https://arxiv.org/abs/1802.06881 |
| UBCL (2025) | A style is a target point in a space of behaviour statistics (for example aggressiveness and mobility); one policy steers toward any target | https://arxiv.org/abs/2512.10835 |
| Diverse fighting agents | Diversity-driven RL gives agents of similar strength with different strategies (FightingICE). Modular rewards give distinct SF II agents. | https://arxiv.org/abs/2211.02759 ; https://arxiv.org/abs/2504.07425 |
| Measuring style | Automated play-style comparison of fighters; a state-discretised playstyle distance | https://arxiv.org/abs/2108.03599 ; https://proceedings.mlr.press/v161/lin21a.html |

**How a style layer would sit on this CPU** *(analysis, grounded in the sources above)*:
1. **A style is data, not a new AI.**
   - **What it holds.** Multipliers on the existing tunable numbers in `crates/sf-engine/src/fair_cpu/tuning.rs`, plus a prior over game plans and habit leans.
   - **The basic axes.** Three axes cover the basics, after Blade & Soul's three weights: urgency (approach and attack weights), preferred distance band, and risk aversion (guard, reversal and reset weights).
   - **Precedent.** Tekken 8 and the personas work both do exactly this: one engine with style weights on top.
2. **A default style per fighter and era style,** overridable by matchup. Zoning for a projectile shoto in SF2 styles, rushdown for others, and so on.
3. **Switching at round boundaries.** Compare what the style's key events earned in the round just played, such as projectile exchanges won or anti-airs landed. Shift toward the habit memory's best lean. Keep the current action-level learning inside rounds.
4. **Timer and life lead as a blend toward runaway or urgency late in a round.** This needs the round timer in the percept, which the CPU does not read today (see A.6).
5. **Tuning with quality-diversity rather than a single objective.**
   - **The method.** MAP-Elites keeps the best tuning in each cell of a behaviour grid (https://arxiv.org/abs/1504.04909). It has been used to get distinct but competitive MCTS play-styles (https://arxiv.org/abs/2104.08641).
   - **The behaviour grid.** Use descriptors such as mean distance held, attacks per minute, jump rate and throw rate.
   - **Keeping styles named.** Pin each named style to a region of that grid.
6. **Proving it is recognisable.** Its descriptor distributions should not overlap the other styles', and a blind viewer should name it (the second check has no source).

### A.6 What this CPU already has, and what it lacks

Read from `docs/adr/0026-…`, `docs/adr/0034-…`, `docs/design/2026-11-18-stronger-fair-cpu-design.md`, `docs/design/2026-12-14-cpu-ceiling-and-combo-search-design.md`, and the code in `crates/sf-engine/src/fair_cpu.rs`, `fair_cpu/{game,habit,focus,tuning}.rs` and `route_book.rs`.

| Strong-AI idea | In this CPU? | Where |
|---|---|---|
| Human reaction delay, sharper for an expected event | Yes: focus versus other delays (15/24 at Very Hard) | `fair_cpu/focus.rs`, ADR-0034 |
| Screen-only perception | Yes: object RAM and health bars through the delay; never inputs | `fair_cpu.rs` header, `Percept` |
| Situation recognition | Yes: 8 situations plus a corner modifier | `fair_cpu/game.rs` `Situation` |
| Multi-step intent (strings, oki, punish) | Yes: game plans with outcome branches | `fair_cpu/game.rs` |
| Verified combos chosen by the moment | Yes: route book, lethal check, knockdown and variety terms | `route_book.rs`, `game.rs` route scoring |
| Resets and reversal baits | Yes: `ResetKind` Throw / Low / Bait | `game.rs` |
| Shimmy, meaty, frame trap, walk-in throw | Yes: as plans and habit leans | `habit.rs` `Lean`; tuning knobs `shimmy*` |
| Opponent habit model | Yes: faded counts over 5 spots (after projectile, on rise, after guarding, when grabbed, jump-ins); expected answer sets focus and plan bonuses | `fair_cpu/habit.rs` |
| Exploiting what works | Yes: `leans_on_what_works` at Hard and Very Hard | `tuning.rs` |
| Human mistakes | Yes: decision quality 90%, execution 97%, worse under pressure | `tuning.rs` |
| Tunable numbers as data | Yes (CA5): about 150 knobs per level | `tuning.rs` `KNOBS` |
| Rating ladder, league, evolutionary tuning | Designed, not yet built (CA tickets) | 2026-12-14 design |
| Look-ahead with an opponent model | Designed (Very Hard and Superhuman), not built | ADR-0034 |
| **Deliberate mixed strategy at guess points** | **No.** Choices are best score plus noise (`pick_noise`, `quality`, `variety`). Nothing reasons about its own predictability or about equilibrium odds. | `tuning.rs` |
| **Self-model: "what would he have learned about me?"** | **No.** Habit memory covers the opponent only. | `habit.rs` |
| **Round timer** | **No.** `Percept` has no timer field, and no code reads the round clock. | `fair_cpu.rs` `Percept` |
| **Life lead as strategy** | **Partly.** Health is used for lethal routes, for meter spending when behind, and as "pressure" on execution. It is not used for risk posture (runaway when ahead, urgency when behind). | `fair_cpu.rs` around lines 2258, 2370 |
| **Style or persona** | **No.** No persistent identity across a match. | — |
| **Match-level adaptation** (between rounds) | **Partly.** Habit memory spans rounds, but there is no round-level change of plan. | `habit.rs` |
| **Safe jumps, option selects** | **Not found** in the CPU code. Neither term appears; meaty does. | grep of `fair_cpu*` |
| **Probing to gather information** | **No.** It does not test the opponent on purpose to fill habit memory. | — |
| **Conditioning** (set a pattern, then break it at match point) | **No.** | — |

### A.7 What the strongest approaches learn that a hand-written utility AI tends to miss

*(Analysis, each point tied to its source.)*

1. **Mixing at guess points.**
   - **Why.** Self-play and league methods exist because neutral and mixups are non-transitive (FootsiesGym, https://arxiv.org/abs/2607.06514). FightLadder found single agents exploitable (https://arxiv.org/abs/2406.02081).
   - **The failure it prevents.** A utility AI that takes argmax plus noise has a stable, learnable bias. A human downloads it (https://glossary.infil.net/?t=Download).
2. **Prediction through the delay.**
   - **Why.** Melee agents under human delay needed a predictive model to stay strong (https://arxiv.org/abs/1810.07286).
   - **Where this CPU stands.** It answers only what it has seen. Its focus is a rough prediction. Look-ahead with a habit model (ADR-0034) is the planned fix.
3. **The opponent model as a distribution, used for planning.**
   - **The precedent.** Tang et al.'s opponent model feeds the search directly (https://arxiv.org/abs/2003.13949). KI Shadows retrieve on the preceding action sequence (https://www.gamedeveloper.com/programming/the-killer-groove-the-shadow-ai-of-killer-instinct).
   - **This CPU's limit.** Its five habit spots are a good start but are fixed in advance. It does not notice habits outside them, for example "always dashes after a blocked fireball".
4. **Round and match state.** Reward-trained agents learn the value of the life lead and the clock implicitly, because the reward is the round. A hand-written AI has these only if someone writes them in (Turtling and Runaway in A.5).
5. **Timing variety and spacing as continuous choices.**
   - **The source.** Behaviour cloning on human data reproduces human timing distributions (MIMIC and HAL are per-frame next-input predictors: https://github.com/erickfm/MIMIC ; https://github.com/ericyuegu/hal).
   - **The gap.** Hand-written AIs tend to use a few fixed bands and spreads. This CPU has `*_spread` knobs, but they are uniform noise, not shaped to what humans do.
6. **What they do not learn better.** Learned agents need very large data or compute (HAL: 1.3M games on a B200), are hard to tune, and are hard to keep fair. This is why ADR-0026 excluded them for now, and the evidence above does not change that.

### A.8 What to add to a hand-written utility AI first

In order, *(analysis)*:
1. **An explicit guess-point mixer.**
   - **Where.** At the CPU's guess points: wake-up, after a blocked string, the throw range, and its own reset points.
   - **What it does.** List the options with payoffs from the route book's damage and frame data. Compute equilibrium-like odds (a 2×2 or 3×3 solve is a few lines). Blend toward a best response to habit memory only as far as habit confidence allows (`habit_sure` and `habit_most` already measure that).
   - **Cost.** No change to fairness.
2. **A self-habit memory.**
   - **What it does.** Track the CPU's own choices in the same five spots. When one share passes a threshold, push the mixer toward the less-used option. This is a cheap stand-in for "he has downloaded me".
3. **Round state.** Add the round timer to the percept; it is on screen, so this is fair. Add a risk posture driven by life lead × time left: blend toward runaway or turtle weights when ahead late, and toward urgency when behind late.
4. **A style layer** (A.5), tuned by the planned ladder with a MAP-Elites archive instead of a single best tuning.
5. **Then the planned look-ahead** (ADR-0034), feeding the same mixer with forward-simulated payoffs.

---

## B. Replay data

### B.1 Fightcade

**What a Fightcade replay is**
- **Emulator and netcode.** Fightcade's main emulator is a fork of FinalBurn Neo with GGPO: "Fightcade emulator built with FBNeo and GGPO" (https://github.com/fightcadeorg/fightcade-fbneo).
- **How a replay plays.** In that fork's source, a replay is started by the connect string `quark:replay`. It calls `ggpo_start_replay(...)`, and live spectating calls `ggpo_start_streaming(...)`. Both set the emulator to spectator mode with Lua enabled (`src/burner/win32/fbn_ggpo.cpp`: https://github.com/fightcadeorg/fightcade-fbneo/blob/master/src/burner/win32/fbn_ggpo.cpp).
- **The replay code is closed.** The GGPO client is shipped as a prebuilt `src/dep/ggpo/lib/ggponet.lib` with headers only, so the replay protocol and storage format are **not in the public source**. Open-source GGPO has spectator and sync-test back ends but no replay file format (https://github.com/pond3r/ggpo, `src/lib/ggpo/backends/`).
- **What is inside.**
  - Tool authors say a Fightcade replay is a stream of player input packets, not a video. A Lua rewind tool says "a Fightcade replay is a GGPO spectator session: each emulated frame pulls the next input from a stream that only moves forward" (https://github.com/mrosetm/Improved-Fightcade-Replays ; https://github.com/Kimwu2000p/FightcadeRewindPlayer).
  - Each game starts from a per-game savestate (`savestates\<game>_fbneo.fs`, or `_fbneo_ranked.fs` for ranked) (`fbn_ggpo.cpp` lines 207–229).
  - So, *(analysis)*: a replay is an input log plus a fixed start state, and needs the same emulator build and ROM to re-simulate.
- **Identifiers.** Replays ("quarks") have IDs like `1638725293444-1085`. They are reachable at `https://replay.fightcade.com/<emulator>/<gameid>/<quarkid>` (https://github.com/xBiggs/fightcade-api).

**Is SF1 there?**
- **The game is on Fightcade.** FBNeo has an SF1 driver, `src/burn/drv/pre90s/d_sf.cpp`, in Fightcade's fork (https://github.com/fightcadeorg/fightcade-fbneo).
- **Results are recorded.** Fightcade publishes a match-result detector for the set `sf`. It reads P1 and P2 wins from RAM at `0xff86b8` and `0xff86e2` (https://github.com/fightcadeorg/fightcade-detectors/blob/master/sf.inf).
- **The SF2 family has detectors too:** `sf2`, `sf2ce`, `sf2hf`, `ssf2`, `ssf2xjr1` (Super Turbo, with character IDs), the Alpha and III series, and others (https://github.com/fightcadeorg/fightcade-detectors).
- *(Analysis)*: detectors are what ranked results use, so SF1 and the SF2 family are probably rankable. Whether `sf` actually has ranked play is **unconfirmed**.

**How many matches**
- **Unconfirmed for every game.** I found no published per-game counts. fightcade.com returned 403, and searches turned up nothing.
- The unofficial API exposes a user's ranked `num_matches` per game, and replay searches filterable by `gameid`, `ranked`, `since`, `limit` and `offset` (https://github.com/xBiggs/fightcade-api). Counts could therefore be measured. I did not query it, under this brief's read-pages-only rule.

**How replays can be fetched**
- **No official API documentation was found.**
- **The unofficial wrapper.** It POSTs JSON to `https://www.fightcade.com/api/`:
  - `{"req":"searchquarks", ...}` lists replays; each result carries `quarkid`, `gameid`, `emulator`, `date`, `duration`, `players` with names and countries, `ranked`, `num_matches` and `realtime_views`;
  - `{"req":"getuser", ...}` returns a user (https://github.com/xBiggs/fightcade-api, `src/fightcade-api.ts`).
- **Community tools play replays inside Fightcade's emulator:**
  - fcreplay drives the emulator in a headless X session to record video, for archive.org and YouTube (https://github.com/DazeX1/fcreplay);
  - fc2mp4 converts a replay link to MP4 "faster than real time" (https://github.com/Coccis77/fightcade-replay-converter);
  - FightcadeRewindPlayer swaps in a proxy for `ggponet.dll` to pull a whole replay at up to 600 fps (https://github.com/Kimwu2000p/FightcadeRewindPlayer).

**Terms of service**
- **Not found.** fightcade.com refused automated fetches (403), and no terms page turned up in searches. Whether Fightcade permits scraping or reuse of replays is **unconfirmed**.
- *(Analysis)*: absent terms, the safe course is to ask the Fightcade team before any bulk retrieval.

### B.2 Turning input-only replays into state-action data

- **Re-simulate in the emulator.** The data comes from re-simulating and reading RAM each frame. Fightcade's FBNeo runs Lua during replays (`kNetLua = 1` in `fbn_ggpo.cpp`).
- **Precedent.** The 3rd Strike training script reads RAM with `memory.readbyte`, reads the pad with `joypad.get`, and hooks each frame with `emu.registerbefore` on Fightcade's FBNeo (https://github.com/Grouflon/3rd_training_lua, `3rd_training.lua`).
- **Off Fightcade.**
  - FBNeo's own movie format (`.fr`) is an input log with an `FB1 ` header, `FR1 ` chunks, and a flag for starting from power-on or from a savestate (https://github.com/finalburnneo/FBNeo/blob/master/src/burner/win32/replay.cpp).
  - MAME's `-record` / `-playback` record and replay a session's inputs, but the feature "does not work reliably for all systems" and can desync if the config or NVRAM differ (https://docs.mamedev.org/commandline/commandline-all.html).
  - MAME's Lua API reads memory per address space and hooks each frame, but is "not yet declared stable" (https://docs.mamedev.org/luascript/index.html).
- **What to read per frame** *(analysis)*:
  - positions, facing, move ID and state, health, the timer, and projectiles;
  - for SF1, this project already has the RAM map from its reference work (for example the entity layout and CPU structure in `docs/reference/cpu-decision.md`).
- **Producing decision events, not frame actions** *(analysis)*:
  - Run this CPU's own situation judge (`fair_cpu/game.rs`) on each replayed frame, delayed as the CPU would see it.
  - Record what each player did next: plan-level labels such as poke, jump, throw, guard, walk in or out, and wake-up option.
  - The result is directly comparable to the CPU's choices.
  - Per-frame stick and button labels are noisy and tied to the source game's inputs.
- **Check sync** with the replay's own result detector (win counters at the detector addresses), as the Lua rewind tool does with its built-in sync check (https://github.com/mrosetm/Improved-Fightcade-Replays).

### B.3 What transfers from SF2-family data to an SF1-like engine

*(Analysis. No source studies this transfer, so it is **unconfirmed** as a whole.)*

| Transfers fairly well | Transfers poorly or not at all |
|---|---|
| Reaction-to-event timings (anti-air delay after a jump starts, whiff-punish delay) | Exact spacing in pixels (different sprites, hurtboxes, walk speeds) |
| Rates: jumps per minute, throw attempts, wake-up option shares, how often a blocked string is followed by throw, attack or wait | Combo routes and links (SF1 rules allow none; SF2 timing differs) |
| Decision patterns given a situation (after a blocked fireball, a knockdown, a whiff) | Move-specific choices (characters and moves differ) |
| Distributions of range relative to each fighter's longest poke (normalised spacing) | Absolute timing of SF1's pressure-sensitive or 6-button inputs |
| Life lead and timer behaviour (how play changes when ahead or behind late) | Anything that depends on SF2 mechanics absent in SF1 (throw techs, reversals, the SF1 cast's specials) |

**SF1-specific replays would transfer best, but** their numbers are **unconfirmed** and probably small *(analysis)*. A model trained on a few hundred matches would mostly learn individual players' habits.

### B.4 Other sources

| Source | What it is | Access and terms |
|---|---|---|
| **SF6 replays, Buckler's Boot Camp / CFN** | Replays have IDs. A community parser decodes `.sf6` files (a msgpack map of `ReplayInfo` and `InputData`) into "exact per-frame player inputs" (https://github.com/marconett/sf6replay-parser). Files are fetched through Capcom's private game API, which needs a Steam login, a Capcom session and rotating-nonce headers (https://github.com/marconett/sf6api). REFramework scripts capture per-frame state while a replay plays (https://github.com/rkaganda/SF6_replay_capture ; https://github.com/NakoRock/KnowledgeCheckBreaker). | No public API found. CAPCOM ID terms (rev. 15 Jan 2025), Art. 15: item (14) prohibits "altering, analyzing, modifying" and "decompiling, disassembling, or reverse-engineering transmitted data"; item (17) bars using service information in trade for money. Art. 18(2) says members "shall not use that information for a commercial purpose" (https://c.cid.capcom.com/info/policy_ingame/terms/en/). The game-API route conflicts with item (14) *(analysis)*. |
| **SFV and SFIV replays** | **Unconfirmed**: no reverse-engineered format or parser found. | — |
| **Melee, Slippi `.slp`** | The reference open ecosystem. Each frame stores a Pre-Frame Update (inputs, random seed, action state, position) and a Post-Frame Update (position, action state, percent, hitstun, and more) (https://github.com/project-slippi/slippi-wiki/blob/master/SPEC.md). It has open parsers, such as peppi in Rust (https://github.com/hohav/peppi). | Enables slippi-ai, MIMIC and HAL, trained on anonymised ranked collections (see A.4). HAL's 1.3M-game set is on Hugging Face as `ericyuegu/hal-mds-dataset` (https://github.com/ericyuegu/hal). |
| **FightingICE** | Open Java platform with logging (`log` directory in its Docker run) and a published replay analysis tool (https://github.com/TeamFightingICE/FightingICE ; https://www.slideshare.net/ftgaic/introduction-to-the-replay-file-analysis-tool). | Research use. Its games are not Street Fighter. |
| **Public datasets** | ReactiveGWM includes an SF3 subset tagged street-fighter; contents not checked (https://huggingface.co/datasets/INV-WZQ/ReactiveGWM-Datasets). NVIDIA NitroGen labels gamepad actions per video frame across games, not fighting-specific (https://huggingface.co/datasets/nvidia/nitrogen). A Tekken 3 world-model paper trains on gameplay video (https://arxiv.org/html/2603.00825). No Street Fighter state-action replay dataset found (**unconfirmed that one exists**). Kaggle: nothing found. | Check each card's licence before use. |
| **GGPO** | No replay or input-log file format in open GGPO; spectator and sync-test back ends only (https://github.com/pond3r/ggpo). | — |
| **FBNeo `.fr`, MAME `.inp`** | Emulator input logs (see B.2). | Need the ROM to re-simulate. |

### B.5 Legal and ethical limits

- **Consent and privacy.**
  - Fightcade replay metadata carries player names and countries (`players` in https://github.com/xBiggs/fightcade-api).
  - The Melee projects trained on "anonymized ranked collections" supplied by Slippi's developer (https://github.com/vladfi1/slippi-ai ; https://github.com/ericyuegu/hal).
  - *(Analysis)*: that is the model to copy. Strip names, keep no per-player profiles, and use aggregate statistics.
  - Building a "ghost" of an identifiable player, as KI and Tekken do, should need that player's consent.
- **Terms of service.**
  - Fightcade: **unconfirmed**, so ask first.
  - Capcom: CAPCOM ID Art. 15(14) and 18(2) above.
  - This project is non-commercial, but item (14) is not limited to commercial use.
- **ROMs.**
  - Re-simulating any replay needs the game's ROM. FightLadder states it cannot provide ROMs and that acquiring one is "the users own legal responsibility" (https://github.com/wenzhe-li/FightLadder).
  - Wikipedia's Fightcade article says ROMs are usually obtained without the copyright owner's permission (https://en.wikipedia.org/wiki/Fightcade).
  - SF1 is sold today in Street Fighter 30th Anniversary Collection and Capcom Arcade 2nd Stadium (per press and Wikipedia: https://en.wikipedia.org/wiki/Capcom_Arcade_Stadium ; https://pushsquare.com/reviews/ps4/capcom-arcade-2nd-stadium). Whether owning those gives a right to the MAME or FBNeo ROM set is **unconfirmed**.
  - Not legal advice.
- **Data rights in replays.** Who owns a Fightcade replay (the players, Fightcade, or no one) is **unconfirmed**.

---

## C. Input speed

All figures are 60 Hz frames, where 1 frame is about 16.7 ms. This section was researched by a helper agent; I re-checked the two load-bearing citations (the SF6 patch note and the MAME SF1 driver) myself.

### C.1 Motion to button

- **No measured data on top players found.** I found no study, input-display analysis or tool log that times elite players' quarter-circle, dragon-punch or half-circle motions (**unconfirmed**). One study found experts faster in visual-motor tasks, but did not measure game inputs (https://pmc.ncbi.nlm.nih.gov/articles/PMC9744923).
- **The physical floor.**
  - A controller maker says a quarter-circle takes "at least 4 frames on other controllers", and 3 on its leverless controller with opposite-direction handling. This is a vendor claim, not a study (https://hitboxarcade.com/blogs/hit-box/street-fighter-v-on-hit-box-hadoken-quarter-circle-motions).
  - It measures how fast the directions can physically be entered, not how fast top players actually enter them.
- **What the games allow.**
  - **SF6 patch 202405.** For ground 236/214 the "Input Recognition Frame" went from 11 to 9 frames, and for half-circles from 12 to 9. In the air it stays at 11. Capcom's stated aim was "reducing the number of missed or accidental special moves" (https://shacknews.com/article/139959/street-fighter-6-version-202405-patch-notes). The notes do not say exactly which interval the window measures.
  - **Classic SF2.** About 7 frames between inputs, stated "conservatively" by a community researcher (https://sonichurricane.com/articles/sfcharge.html).

### C.2 Charge

- Charge means holding back or down for "about one second" (https://glossary.infil.net/?t=Charge).
- In SF2, back, down and super charges are tracked separately. Completing a special spends the charge. The rest of the motion must follow within a limited window after release (https://sonichurricane.com/articles/sfcharge.html).
- **Unconfirmed:** per-move frame requirements, and how fast humans release charge.

### C.3 Mashing and piano

- **Takahashi Meijin.**
  - "16 shots per second" in the 1980s; filmed and counted at 17. That is one press every 3.5–3.75 frames (https://en.wikipedia.org/wiki/Takahashi_Meijin).
  - At age 63, 65 presses in 5.16 s, about 12.6 per second (https://soranews24.com/2022/05/28/you-do-not-want-to-play-mario-party-against-this-63-year-old-lightning-fast-japanese-gamer%e3%80%90vids%e3%80%91/).
- **Lab data.** Sustained one-finger maximal tapping over 3 minutes averaged 5.7–6.0 Hz, about one tap every 10 frames (https://pmc.ncbi.nlm.nih.gov/articles/PMC7035251).
- **Piano** is pressing different buttons in rapid succession (https://glossary.infil.net/?t=Piano).
- **Unconfirmed:** the press counts SF2's Hundred Hand Slap and Lightning Legs require.

### C.4 One-frame links

- A 1-frame link has a 1-frame window. Plinking, piano presses and buffers widen it (https://glossary.infil.net/?t=1-Frame%20Link).
- **No measured tournament success rate found (unconfirmed).**

### C.5 Negative edge and plinking

- **Negative edge:** a special that comes out on button release (https://glossary.infil.net/?t=Negative%20Edge). In SF6 it is the "Button Release Input" option, off by default (https://thenerdstash.com/how-to-turn-on-negative-edge-in-street-fighter-6/).
- **Plinking:** two buttons a frame apart. In SF4 the second press counted as a repeat, which "doubled your chances" on a 1-frame link (https://glossary.infil.net/?t=Plink).

### C.6 Leniency by game

- **SF6:** the windows in C.1. A general input buffer for normals and specials is **unconfirmed** from Capcom; the "4-frame buffer" figure often quoted was not confirmed.
- **SFV:** 3-frame buffers for normals and 6-frame buffers for throws and specials, per a Prima guide that returned 403 (**unconfirmed**).
- **SF4:** no general link buffer, hence plinking (https://glossary.infil.net/?t=Plink).
- **SF2 family:** about 7 frames between motion inputs (sonichurricane, above).
- **SF1 (1987, CPS-era Capcom board):**
  - MAME's driver says the pneumatic-button sets latch the peak pressure when it starts to fall. 0x40, 0xE0 and 0xFE mark the light, medium and strong thresholds. "Timing is a matter of tenth-seconds": a tap too light or too quick does nothing, and neither does holding too long (https://github.com/mamedev/mame/blob/master/src/mame/capcom/sf.cpp, lines 620–624).
  - The 6-button sets have no such rule.
  - SF1's own motion-reading window is in the game program and is **unconfirmed**. This project may already have it from its ROM translation work.

### C.7 This CPU's numbers against the evidence

| CPU today | Evidence | Verdict |
|---|---|---|
| 3 frames per motion direction; quarter-circle about 7 frames to the button, at every level | Physical floor 3–4 frames (vendor claim); no measured elite data | Human, probably on the slow side for the very best; the same speed at every level is unlikely to be realistic *(analysis)* |
| +2 / 3 / 4 / 6 frames on a reactive special, above the reaction delay | No data | Plausible if it stands for decision and commit time. If it is meant to stand for the motion, it double-counts the 7-frame motion. Check which. |
| Clean motions 97 / 93 / 85 / 70%; under pressure, half the remaining miss rate is added | No published measured rates | Neither supported nor contradicted; treat as design values |
| A slip drops the middle direction or presses 2 frames early | Capcom changed SF6 windows to cut "missed or accidental" specials (Shacknews, above) | Realistic but incomplete: the CPU never makes the accidental-special error (a 236 read as a 623, or the wrong special) |

**What I would change** *(analysis)*:
1. **Scale motion speed by level:**
   - Very Hard about 5 frames to the button (1–2 frames per direction);
   - Hard 6, Normal 7, Easy 8–9;
   - ±1 frame jitter.

   First confirm SF1's reader and each era style's recognizer accept 1-frame directions.
2. **Settle whether the reactive +2–6 is decision time or motion time,** and remove the double count if it is motion.
3. **Add an "accidental special" slip,** weighted toward pressure.
4. **Cap mashed moves at measured human rates:** about one press per 4 frames at Very Hard with piano presses, and one per 6 at Easy, with fatigue on long mashes.

---

## Ranked list: what this project could do in the next few months

Costs are rough engineering time for one builder. Gains are *(analysis)*, to be measured on the planned ladder.

| Rank | Action | Cost | Risk | Expected gain |
|---|---|---|---|---|
| 1 | **Guess-point mixer plus self-habit memory** (A.8 items 1–2): equilibrium-like odds at wake-up, after a blocked string, in throw range and at resets; blend toward the habit best response by confidence; track own choices and push away from a dominant share | 1–2 weeks | Low: no fairness change, deterministic | High against humans (harder to download); neutral or small against the CPU league |
| 2 | **Round timer and life-lead posture** (A.8 item 3): timer into `Percept`, risk posture from lead × time left | 3–5 days | Low; check the timer is on screen in every era style | Medium: fewer thrown rounds, more human end-of-round play |
| 3 | **Input-speed fixes** (C.7): per-level motion speed, the accidental-special slip, mash caps, removing any double count | 2–4 days | Low; re-measure the SC win gates | Medium at Very Hard and Superhuman; better feel at all levels |
| 4 | **Ladder with exploiter agents** (the planned CA ladder plus a deliberately exploitative searcher that hunts the CPU's fixed habits) | 1–2 weeks beyond the ladder | Low | High as a measuring stick: shows where items 1 and 5 are needed (FightLadder's exploitability finding) |
| 5 | **Style layer tuned with MAP-Elites** (A.5): style = knob multipliers + plan prior, round-boundary switching, descriptor grid | 2–4 weeks | Medium: styles can collapse into one or come out weak; needs the ladder | Medium–high for variety and identity; Arcade and Dramatic Battle feel less same-y |
| 6 | **Look-ahead with a habit-based opponent model** (ADR-0034), feeding item 1's mixer | 2–4 weeks (as designed) | Medium: frame budget on Steam Deck, leak tests | High at Very Hard and Superhuman (the RHEA-with-opponent-model precedent) |
| 7 | **Ask Fightcade for permission and terms**, then mine anonymised SF2-family replays for statistics (B.2–B.3): reaction timings, wake-up shares, jump and throw rates, normalised spacing, play when ahead or behind; use them as tuning targets and human-likeness checks, not as a policy | 1 day to ask; 2–3 weeks to build the Lua extractor and pipeline after a yes | Medium–high: terms unknown, ROM licensing, privacy; FBNeo build lock-in | Medium: grounds the "human" levels in data; little direct strength gain |
| 8 | **SF1 (`sf`) replays from Fightcade** for the 1987 style | As item 7, plus a count first | High: volume unconfirmed and likely small | Low–medium: Faithful 1987 keeps Capcom's CPU; only the overhaul 1987 style benefits |
| 9 | **Behaviour cloning or a learned policy from replays** | 1–3 months plus data | High: data access, fairness, determinism (fixed-point inference), retraining per moveset | Uncertain; held in reserve by the 2026-12-14 design, and nothing here changes that |
| — | **SF6 Buckler / CFN replays** | — | Not recommended: needs Capcom's private API, and CAPCOM ID Art. 15(14) forbids analysing transmitted data | — |

## Unconfirmed items

- Fightcade:
  - terms of service and any official API;
  - per-game replay and match counts, including SF1 (`sf`) and the SF2 family;
  - whether `sf` has ranked play;
  - the replay storage format inside the closed `ggponet.lib`.
- Who owns Fightcade replay data. Whether owning a Capcom collection gives rights to the MAME or FBNeo ROM set.
- SF6 V-Rival: Capcom's own wording and method. The Automaton detail on SF6's "pressure" factor. "Sim Sim" as a Capcom system.
- Tekken 8 Ghost model type and training. KI Shadows details beyond Tommy Thompson's article (the GDC talk was not watched). MK11 and MK1 sliders. VF4 AI internals.
- PyThunder's method. FootsiesGym's algorithms and results (abstract only read).
- Any peer-reviewed game-theory analysis of Street Fighter mixups or okizeme.
- SFV and SFIV replay formats. Any Street Fighter state-action dataset. Kaggle sources.
- How well a policy or statistics transfer from SF2-family games to SF1. Nothing studies it; B.3 is analysis.
- Input speed:
  - measured elite motion times;
  - charge-release speed;
  - 1-frame link success rates;
  - SF6's general buffer;
  - SFV's buffers;
  - SF1's motion window;
  - the press counts for SF2's mash specials.
