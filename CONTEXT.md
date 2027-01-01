# Street Fighter PC Port

This glossary defines the terms used to discuss the original arcade Street Fighter and its PC port.

## Language

**Original game**:
The original arcade Street Fighter, the game this project aims to bring to PC.
_Avoid_: Street Fighter II, the series

**Port**:
The PC version of the original game developed by this project, preserving its gameplay and quirks as the initial fidelity target.
_Avoid_: remake, remaster

**Optional improvement**:
A deliberately selectable change to original gameplay, separate from the faithful baseline.
_Avoid_: fidelity fix

**Overhaul**:
The expanded edition of the original game—featuring all twelve playable tournament fighters, optional bonus challengers, era styles (including optional what-if styles), new modes, and training tools—that becomes the default experience once the faithful port is complete.
_Avoid_: remake, remaster, mod

**The World Tournament**:
The release name of the faithful port, *Street Fighter: The World Tournament*: the base edition, carrying the twelve tournament fighters and nothing more.
_Avoid_: sf1-port (the repository, not the game), Arcade Edition

**Edition lineage**:
Capcom's prefix-and-suffix naming applied to this port: the faithful edition takes the plain name, a prime or plus (Street Fighter') marks core toggles, *Anniversary Edition* adds era styles (after *Hyper Street Fighter II: The Anniversary Edition*, which let each fighter use any revision), and the three roster waves are *Super Street Fighter: Rising*, *Hyper Street Fighter: Bloodlines* and *Ultra Street Fighter: Final Round*.
_Avoid_: version number as a name, mod pack

**Tournament fighter**:
One of the twelve fighters from the original 1987 arcade tournament (Ryu, Ken, Retsu, Geki, Joe, Mike, Lee, Gen, Birdie, Eagle, Adon, and Sagat).
_Avoid_: base character, vanilla fighter

**Bonus challenger**:
An optional fighter from wider official Street Fighter or Final Fight lore who could have fought in 1987 (alive and adult then, or already dead), such as Evil Ryu, M. Bison, Gou Hibiki, Dan, Gouken, Dorai, Guy, or Belger, selectable when bonus roster options are enabled. There are 28, in three roster waves; each has a roster slot after the twelve tournament fighters'. SF1 and SF1+ are their native styles.
_Avoid_: guest character, MUGEN character, DLC fighter

**Roster fighter**:
Any of the forty fighters a roster can hold: the twelve tournament fighters, then the 28 bonus challengers in wave order. A roster fighter has one roster slot.
_Avoid_: character (bare), cast member

**Roster slot**:
A roster fighter's place from 0 to 39: the twelve tournament fighters take 0 to 11, and the bonus challengers take 12 to 39, each wave in release order. The select's tile order and the extended data bank's fighter slots follow it.
_Avoid_: fighter index, character ID

**Roster wave**:
One of three releases of bonus challengers, each shipped only when every fighter in it is finished: wave 1 is tied to the 1987 tournament itself, wave 2 to one of the twelve tournament fighters, and wave 3 to having existed in 1987.
_Avoid_: phase (the overhaul's roadmap uses phases), DLC pack, season

**Core toggle**:
An individually selectable mechanical change applied directly to the original game's routines (such as positive-edge attacks, lenient command trackers, or standard blocking).
_Avoid_: fidelity fix, hack

**Translation**:
The engine the game shipped on through 2.0.x: the 1987 programs carried over routine by routine, with the original's memory kept as raw bytes. It is the old engine once the lifted engine is in the repository.
_Avoid_: recompilation, emulation

**Lifted engine**:
The 1987 game rewritten from the translation into named types and proven against the original code, copied from sf1-decomp v1.2.0. The game is rebuilt on it.
_Avoid_: decomp (the other repository), new engine (say which)

**Seam**:
A named place where the lifted engine is opened on purpose so our content can attach: fighters as data, named behaviours, the rules layer, the read model, the number of fighters. Everything we add goes through one. With every seam at its 1987 setting the engine is the 1987 game. The lifted engine's own `seam` module and feature are something else: the differential harness's entry, test-only, keeping sf1-decomp's name (ADR-0038). Call that one "the harness's seam" or "the 68000 seam".
_Avoid_: hook, overhaul-only gate (the translation's way), extension point

**Rules layer**:
Our rules, run where the lifted engine calls them at named points (a round begins, a fighter cannot act, he can, he is knocked out) and not as checks inside the 1987 routines (ADR-0042). It keeps its own state (`RulesState`). Its first rule is the recovery input buffer.
_Avoid_: toggle checks, patches

**Latch hold**:
The frames of the lifted game's sound latch on their way to the sound, held a few frames behind the game so that the sound follows a restore: the frames it has not heard are the replay's, and none is heard twice (ADR-0044).
_Avoid_: audio buffer

**Fighter file**:
A fighter's typed data written as JSON under a format tag (`fighter.v1`), which the engine reads back as the same data and checks place by place. The 1987 fighters' files are written from the player's ROM and never kept; our own fighters' are (ADR-0045).
_Avoid_: character sheet, save file

**Pick**:
What a behaviour chooses where it lands, as the fighter's data: a damage entry by the box it touches and the strength, or a stream to go back to. A fighter's picks are kept by behaviour, in the order the behaviour names them, so a fighter with no ROM addresses picks as one the ROM loaded (ADR-0045).
_Avoid_: choice, lookup table

**Intended difference**:
A way a fighter on the lifted engine is meant to differ from the translation's export of him, written in the one list beside the export with its reason. The check of data against data fails on any difference the list does not cover (ADR-0046).
_Avoid_: allowlist, exception, known failure

**Situation**:
A scripted bout the old engine and the lifted engine both play: its fighters, style and rules, and each side's presses by frame, from the round's own start. What happens is compared by event: damage, a guard, a hit, a knockout and the round's end (ADR-0051). Each side's sub-HP is compared on every frame besides, and a difference in it fails the situation (ADR-0065).
_Avoid_: scenario (a MAME recording's), test case

**Parting**:
An event one engine shows on a frame of a situation and the other does not. An intended one is written in the side-by-side list with its reason; any other fails the run (ADR-0051).
_Avoid_: mismatch, divergence

**Controls**:
A fighter's commands (three directions in turn, then a button with the stick where it fires the special) and his strength tables (what each button picks by how hard it is pressed, by where the stick is). The 1987 game has one player handler's for every fighter; each fighter now has his own (ADR-0048).
_Avoid_: input table, move list

**Effect template**:
What an effect a fighter makes starts as, by its name (a Hadoken, a shuriken, the explosion one becomes): its sprite, its box and steps, what it collides with and what it does there, and the animation it goes through. A fighter's are his typed data; the game's own (sparks, the map's plane, the ranking's cursor) stay the ROM's (ADR-0047).
_Avoid_: projectile record, effect address

**Own call**:
A stream entry that does what no routine of the 1987 game does, for a fighter's own moves: start one of his own effects, pick one by the attack's strength, teleport to a gap in front of the other fighter, or shift his grid within a frame. With it, an effect of his own may land his own damage, score, or break up into his own frames (ADR-0049). The translation did these with routine records in its data bank.
_Avoid_: bank routine, routine record

**Built fighter**:
One of the CPU's ten made a 1987 player's fighter as the translation's data bank made him. His table is written from the player's ROM and his poses at load, and read into typed data; it is never a file (ADR-0050). He is given to the book like any fighter from outside the ROM.
_Avoid_: bank fighter, extended table

**Line-up**:
A fight of more than two fighters in the lifted engine: each of the three players has a fighter, a side and a driver (a person or the CPU), and fights the nearest one standing on the other side. A side is out of the round when all its fighters are down (ADR-0043). It is where Dramatic Battle goes.
_Avoid_: trio, team

**Read model**:
What the lifted engine tells the rest of the game about a fight (health, positions, moves, boxes, round, where the game is), by name: `PowerOnMachine::read()` (ADR-0038). Nothing outside the engine reads the fight any other way.
_Avoid_: RAM view, percept (the Fair CPU builds its percept from the read model)

**Content inventory**:
The list of every fighter, move, rule, mode, screen, setting and file the game had at the freeze, signed off by the maintainer. Cut-over is held to it.
_Avoid_: feature list, parity list

**Freeze**:
The point on `main`, after the parked work lands, from which no work other than the move goes into the repository until cut-over.

**Cut-over**:
The point at which the shipped game runs on the lifted engine and the translation and its tests are deleted.
_Avoid_: rebase, migration

**Era style**:
A per-fighter selectable package representing a specific Street Fighter entry or revision (`SF1`, `SF1+`, `SF2 WW`, `SF2 ST`, `SFZ3`, `SF3 3S`, `USF4`, `SF5 CE`, `SF6`, etc.), or an original style, bundling its moveset and era gauge. `SF1` is the 1987 game's own Ryu and Ken, as Faithful 1987 plays them; `SF1+` is the style all twelve tournament fighters play under the overhaul presets, each with Ryu's kind of kit.
_Avoid_: groove, ISM, edition, variation

**Style card**:
The three-row spinner (`ERA`, `REV`, `LOAD`) inside a fighter's portrait on Character Select under Definitive Overhaul or Custom with Balanced roster on. It starts on the era's flagship revision and first loadout. Confirm or Start locks all three choices.
_Avoid_: groove menu, edition popup, style drawer

**Seated style**:
The era style a fighter plays a fight in. A fighter is seated only while the style select is on (Definitive Overhaul, or Custom with Balanced roster), and never in the attract demo; with none seated, the rules act as configured. In the lifted engine each player keeps a style, SF1+ unless a direct start names another, and it is seated while the balanced roster is on, in a game. Outside a line-up the CPU takes the style of the person he fights (ADR-0065). A seated style is not a direct start's seat (`direct::Seat`), which names the fighter on a side.
_Avoid_: active style, current era

**Sub-HP**:
The overhaul's 960-point internal health scale, with twenty sub-points for each of the 1987 game's 48 health points. Era vitality scales this value. The original life bar rounds remaining health up to the next whole point so a living fighter always has visible life.
_Avoid_: float HP, 1000 HP, secondary life bar

**Revision delta**:
The adjustments to startup, recovery, damage, stun, and system switches that a revision applies to its era's shared move table.
_Avoid_: balance patch, cloned move table

**Afterimage trail**:
The three monochrome silhouettes of a fighter's recent poses drawn behind them during a Custom Combo, Speed Super Art, Focus Attack Dash Cancel, or Drive Rush.
_Avoid_: motion blur, ghost sprite, clone

**Classic rules**:
How an SF1+ fight plays by 1987's rules: a fighter can't be hit during his hit reaction, so there are no combos, and there are no cancels and no throws.
_Avoid_: classic level, 1987 mode

**Modern rules**:
Three rules that can each be switched on over the classic rules: true combos, cancels from normals into specials, and throws that can be teched.
_Avoid_: modern level, SF2 rules

**Balanced roster**:
A switch that retunes the twelve fighters' numbers, such as damage, speed, recovery and hitbox sizes, so they come out roughly even; it never changes animations or which moves a fighter has.
_Avoid_: rebalance, balance patch

**1987 character values**:
A move's numbers before Balanced roster touches them: the ROM's own where the ROM has the move, and tuned to match the fighter's 1987 personality where it doesn't. They govern SF1+; a move in a later era style that comes from that era's real game uses that game's numbers instead.
_Avoid_: raw values, default values

**What-if style**:
An optional era style adapting a fighter to a Street Fighter entry they did not officially appear in (such as `SF3 3S` Lee or `SF2` Dorai), selectable when what-if style options are enabled.
_Avoid_: fan edit, custom groove, non-canon mode

**Original style**:
An era style that comes from no Street Fighter entry. `SF KESSEN` is the first; it is shown for a fighter once his kit is built, whether or not what-if style options are enabled.
_Avoid_: fan style, custom style, what-if style (that adapts a fighter to a real entry)

**SF KESSEN**:
The original style that follows Clayton Chapman's blueprint for a new Street Fighter: Super Turbo's strict ground rules, bent only by spending Versatile stocks through moves that belong to one fighter alone.
_Avoid_: Kessen mode, Chapman style, SaishuuKessen

**Versatile stock**:
One unit of SF KESSEN's second resource, shown as an orb: granted at the start of each round and never earned during one, and separate from the Super meter.
_Avoid_: orb, versatile meter, utility bar

**Three-stock privileges**:
What an SF KESSEN fighter has while he holds three or more Versatile stocks: no chip KO except by a super move, no guard break, an invincible backdash, and a free kara cancel into a Level 3 Super.
_Avoid_: shield, passive defence, safe mode

**Special Pose**:
SF KESSEN's two-stock cancel: a short stance entered only from a special move, a command normal or a target combo, and left only into one of those or an EX move.
_Avoid_: pose cancel, Roman cancel, special cancel

**Pose-exit attack**:
The move a fighter leaves the Special Pose with, which carries the pose's bonuses.
_Avoid_: pose move, exit move

**Freebie state**:
The one-hit window on an airborne victim after a pose-exit attack lands, in which the next move of any kind connects once.
_Avoid_: free juggle, bonus state

**Box methodology**:
The habits by which a style's boxes are placed against its drawings: SF1 and SF1+ follow the 1987 board, each later era family follows Capcom's habits in that era, and SF KESSEN's boxes match what's drawn (ADR-0033).
_Avoid_: hitbox philosophy, box style

**Box rulebook**:
A short, maintainer-approved list of rules for boxing a normal or command normal in one methodology: one for the 1987 board, one per later era family (two for SF2: WW and ST).
_Avoid_: box guide, hitbox rules

**Hurtbox tier**:
A fighter's body class for SF KESSEN's routes: small, medium, tall or wide. It belongs to the fighter in every style and changes no boxes outside an SF KESSEN kit.
_Avoid_: size class, sprite class, weight class

**Stance**:
One of two or more ways a fighter can stand and fight within one era style, switched mid-fight, each with its own idle, walks, crouch and specials (Gen's Mantis and Crane; Chun-Li's Gen and Lee stances).
_Avoid_: style (an era style), mode, form

**Lineage move**:
A move a bonus challenger shares in idea and input with a teacher or relative, drawn and timed as their own version (Dorai's heavy rising kick and Chun-Li's fast rising kicks).
_Avoid_: copy, clone move, shared move

**Spirit**:
A bonus challenger who is dead by 1987 and fights wearing a halo, playing by normal rules otherwise (Gou Hibiki, Goutetsu).
_Avoid_: ghost, phantom

**Kit sheet**:
The one-page description of a fighter's kit in one era style that the maintainer approves before the kit is built, marking which parts come from a real game or the SF KESSEN blueprint and which are this project's, and the kit roles each part covers.
_Avoid_: character doc, move spec

**Kit role**:
A job a fighter's kit must do in an era style, such as an anti-air, a way past projectiles, a reversal, a mix-up, mobility, or a use of that era's system. Every fighter covers each kit role in his own way; the cast is even when each covers them all, whatever his move counts.
_Avoid_: archetype, move slot, CPU special role

**Era gauge**:
The resource and system-mechanic package associated with an era style (such as Parry and Super Art or Drive and Super Art), which can be decoupled from the fighter's moveset via match toggles.
_Avoid_: meter system, bar

**Team Era Gauge**:
The shared gauge built and spent by both allies in Dramatic Battle when they share a lifebar. Allies using different Era Families share a three-stock Unified Gauge (ADR-0016).

**Era costume**:
An optional 1987-pixel-art outfit variant representing a fighter's appearance from a later Street Fighter entry or from an unused official design (such as Chun-Li's 1991 Interpol concept), distinct from a color palette swap.
_Avoid_: HD skin, sprite rip

**Ruleset preset**:
A named bundle of core toggles and era-style rules (such as Faithful 1987, Classic Competitive, Pure Footsies, or Definitive Overhaul). Classic Competitive and Pure Footsies play the classic rules; Definitive Overhaul plays the modern rules with Balanced roster on. Classic Competitive was called SF1++ Competitive until 2026-11-07.
_Avoid_: profile, game mode

**Complete arcade experience**:
The full original game, including its progression and two-player modes.

**Reference version**:
US set 1 of the original game with six-button controls, against which the port's fidelity is judged.
_Avoid_: any arcade version

**Gameplay fidelity**:
Agreement with the reference version's gameplay outcomes and timing under the same inputs and starting state.
_Avoid_: looks close enough

**Comparison baseline**:
The pinned MAME version running verified reference ROMs used to compare the port with the original game. Known emulation discrepancies require investigation.
_Avoid_: unquestionable hardware truth

**Visual fidelity**:
Exact agreement with the original game pixels before display scaling.

**Look**:
A named way of showing the game picture as a monitor would, such as an arcade cabinet's tube or a consumer TV; it covers every screen, the faithful cabinet included. A look is built in, saved by the player from a tuned look, or dropped in as a RetroArch preset file.
_Avoid_: preset (that is a ruleset preset), filter, shader (bare)

**True 4:3**:
The picture at the shape the 1987 cabinet's monitor gave it, each game pixel 7/9 as wide as it is tall; the one place the picture is scaled by other than a whole number.
_Avoid_: stretched, widescreen

**Audio fidelity**:
Agreement with the original sound events, timing, pitch, and character, without requiring byte-identical output audio.

## Front end

**Front end**:
The overhaul's screens outside a fight: the attract wrapper, menus, settings, select, pause and after-match screens.
_Avoid_: launcher, shell, UI layer

**ROM browser**:
The game's own screen for choosing the ROM set's folder or archive with a pad, opened from the ROM-missing screen on hosts that have no file picker to show.
_Avoid_: file dialog, file manager

**Attract**:
The faithful attract loop (warning, title, demo fight, ranking) running under the front end with every toggle off.
_Avoid_: demo mode, idle screen

**Play mode**:
What the player chose to play: Arcade, Local or Training.
_Avoid_: game mode (the original program's own mode byte), ruleset preset

**Roster filter**:
The select screen's two-way view when bonus challengers are on: everyone released so far (where it opens), or the twelve tournament fighters alone. Faithful 1987 never shows bonus challengers.
_Avoid_: 1987 mode, roster toggle, wave filter

**Local**:
The two-player fight on one machine, the original game's two-player mode under the front end.
_Avoid_: versus (bare), multiplayer (bare), couch play

**Faithful cabinet**:
The 1987 menu item: the complete original cabinet booted from power-on with coins, DIP switches and service mode, untouched by overhaul settings.
_Avoid_: faithful mode, arcade mode

**Cabinet driver**:
The front-end component that feeds coin and Start inputs to the running faithful machine, hidden, to carry it from the attract to the country-select screen.
_Avoid_: fight launcher, entry point, warp

**Direct start**:
A fight begun on the lifted engine from who plays, the country, the settings and the random state, with no coin, Start or select pressed for it: `PowerOnMachine::start_fight` (ADR-0039). Its first fight frame is the coin-and-Start path's in the read model and in the state the fight plays from.
_Avoid_: warp, skip to fight, cabinet driver (that one presses the coins and Start)

**Typed fighter**:
A fighter as names and numbers, in the lifted engine's `fighter_data`: its moves' headers, the streams they run, the attacks at its jumps' tops, its attacks' damage, and the reactions a hit starts in it, with no address of the original's. The ROM is one loader of it; the fight reads a fighter that has one from it alone (ADR-0041). Ryu and Ken have one from SM7, the CPU's ten from SM8. From SM9 a fighter from outside the ROM can be given one and play: where the fight's state names his stream entries or his moves, it keeps his places, and for the twelve the ROM's addresses. From SM10 either people's side can play any of them: a direct start's seat (`direct::Seat`) names a side's fighter, one of the twelve or one given from outside the ROM.
_Avoid_: move table (for the typed data), fighter record

**Frame name**:
A frame's name in a typed fighter: the fighter, the stream it is in (most are a move's, by the move's number), and its place among that stream's frames, from 1 (ADR-0041).
_Avoid_: frame address

**Named behaviour**:
A routine of the original that the ROM's records call by its code address, known to the lifted engine by a name: a frame's attack routine (`AttackRoutine`), what an effect does where it touches (`EffectRoutine`, `MeetingRoutine`), what a move's stream and an effect's animation call (`StreamRoutine`, `AnimationRoutine`), what the service mode's output test switches on with (`OutputRoutine`). The address becomes the name where the record is read, in the one mapping that has the addresses, and the engine dispatches on the name. A ROM with a record that calls bytes no name maps is refused when it loads (ADR-0040).
_Avoid_: hit function address, handler address

**Screen**:
One front-end state machine that takes menu inputs and yields a frame and a transition, with no window or I/O of its own.
_Avoid_: page, view, menu (as a type)

**Ladder**:
The original one-player opponent sequence through the five countries, bonus stages, flights and ending.
_Avoid_: campaign, story mode, tower

**Dramatic Battle**:
A two-on-one fight on the 1987 engine. The player teams up with a CPU ally in single-player or a second player in local co-op to face the CPU boss (ADR-0016).

**Stand-in**:
Ryu taking the player's own slot in the Arcade ladder when the player is one of a country's two fighters, fought on the stage of the slot he takes (the maintainer, 2026-11-07; before, the country's other fighter stood in). A Sagat player's final battle is against Ryu, in Thailand.
_Avoid_: substitute, swap, mirror fix

**Dummy**:
The idle human side of a Local-type fight used as the opponent in Training.
_Avoid_: bot, AI off, sparring partner

**Fair CPU**:
The overhaul's CPU opponent, which plays like a person through Player 2's pad: it decides from what the screen shows, seen after a human reaction delay, presses the same stick and buttons a player would, and never reads the opponent's inputs. The Gameplay tab's difficulty sets its delay, how often it chooses well and how cleanly it enters specials. Training's CPU under the overhaul presets; Faithful 1987 keeps Capcom's CPU.
_Avoid_: AI, bot, Capcom's CPU (the 1987 routines), utility CPU (the old practice model's)

**Superhuman**:
The Fair CPU's top difficulty, after Very Hard: it reacts on the first frame an opponent's move is drawn and never fumbles, but still sees only the screen and never reads inputs.
_Avoid_: unrestricted, cheat CPU, max difficulty

**Rating ladder**:
The headless tool that plays CPU versions against a league of past and deliberately skewed versions and rates them, so "stronger" is measured rather than guessed.
_Avoid_: benchmark, Elo test

**Combo searcher**:
The tool that finds combo and setup routes by saving the moment a hit lands and trying every action the frame data allows; its finds become combo trials only once the maintainer approves them.
_Avoid_: combo bot, solver

**Situation**:
Which state the Fair CPU judges the fight to be in at a moment, such as neutral, it hit, it was blocked, the opponent is knocked down, or defending. It chooses only among that situation's game plans.
_Avoid_: state (the fighter's state byte), phase, mode

**Game plan**:
A short script of several steps that the Fair CPU follows within a situation, branching on what it sees: a hit, a guard, a whiff, a jump.
_Avoid_: plan (too loose), strategy, tactic, script (a Training drill's)

**Route**:
One proven combo recipe for a tournament fighter in an era style: its opener, its inputs and timing, what it needs and what it gives.
_Avoid_: combo (the hits themselves), trial (a Combo trial is graded for the player), string

**Route book**:
All the routes of one tournament fighter in one era style, found by searching the real game and each proven by a test.
_Avoid_: combo list, combo table, move list

**Pressure sequence**:
Attacks made into an opponent's guard with gaps left on purpose, so that an opponent who presses a button or moves is hit.
_Avoid_: string, block string, chain

**Combo reset**:
Ending a combo early on purpose to attack again at once: a throw, a low, an overhead or a pause that draws out a reversal.
_Avoid_: reset (Reset positions is Training's), drop (a mistake)

**Focus**:
The one event the Fair CPU is watching for at a moment, which it answers at its fastest reaction delay; anything else it answers more slowly.
_Avoid_: read, prediction, Focus Attack (the SF4 mechanic)

**Habit memory**:
What the Fair CPU has noted during a match about what its opponent does in recurring spots. It starts empty every match.
_Avoid_: learning, profile, player model

**Play style**:
The lasting intent a Fair CPU plays with: the range it wants, how much it attacks, risks, throws and waits. One of HOME, RUSHDOWN, ZONING, FOOTSIES, TURTLE and GRAPPLER; a style is an intent, so any fighter can play any style with his own tools.
_Avoid_: profile (see Habit memory), personality, AI mode, era style (a ruleset's)

**Home style**:
The play style a fighter plays when none is picked, from his kit and lore: every CPU in Arcade and Ranked plays it.
_Avoid_: default style, main style

**Guessing point**:
A moment where the opponent has to guess what the Fair CPU does next: his wake-up, its own blocked attack, and strike or throw at close range. There it chooses among its strong options on purpose, and remembers its own recent choices there; how readable it stays depends on its level.
_Avoid_: mix-up (the opponent's own), okizeme, read, 50/50

**Round posture**:
The stance the life lead, the time left and the round count set for a Fair CPU: protect a lead, chase a deficit, or neither. It outranks the play style.
_Avoid_: mode, phase, situation (the moment's judgment), game plan

**Preset line**:
The edition name that every framed front-end screen showed at its foot, naming the active ruleset preset. The maintainer dropped it on 2026-11-07. Settings' `PRESET` row shows the active preset, and so does Training's pause box.
_Avoid_: status bar, footer, version line

**Free play**:
The overhaul rule that no coin is ever needed: Start alone opens the front end, and the attract shows FREE PLAY where the cabinet blinked INSERT COIN.
_Avoid_: unlimited credits, coin hack

## World Tour

**World Tour profile**:
The player's persistent World Tour progress across runs: the starting unlocks they have earned and any run currently in progress.
_Avoid_: save file, account (a matchmaking account is for the queues), campaign state

**Tour run**:
One roguelite attempt across the five tournament countries from Run Setup to clearing Thailand or Run Over.
_Avoid_: campaign, ladder (that is the one-player arcade sequence), session

**Tour build**:
A fighter's active combination of era style, kit channel infusions, grafted moves, omega masteries, bootleg chips, cursed cards, and tag partner within a Tour run.
_Avoid_: loadout (the third row of the Style card), kit, build (bare, when a crate build is meant)

**Upgrade card**:
One selectable improvement offered in a three-card draft during a Tour run.
_Avoid_: perk, boon, power-up

**Loss burn**:
Sacrificing banked upgrade cards after losing a World Tour match to stay in the Tour run rather than taking Run Over.
_Avoid_: continue, penalty, tax

**Grafted move**:
A meterless attack special or command normal borrowed from another era style of the same fighter into a Tour build.
_Avoid_: custom move, cross-character move, borrowed move

**Specialist**:
A World Tour CPU opponent whose Tour build focuses on one extreme Lore school or Bootleg chip theme, such as Dark Hado, Illuminati Cryo, Saikyo swagger, or four-times speed.
_Avoid_: boss (reserved for the ten 1987 opponents and country finales), elite

**Tag partner**:
The second fighter recruited into a Tour run who swaps in on Active Tag or fights alongside the lead fighter in a Country Finale.
_Avoid_: assist, ally (Dramatic Battle's teammate)

**Active Tag**:
Handing point control between the lead fighter and the tag partner during a World Tour fight.
_Avoid_: tag-in, morph, character swap

**Tour course**:
A non-match World Tour stop, such as a side-scrolling prop run or a remixed breaking challenge, played against the clock for upgrade cards.
_Avoid_: bonus stage (the 1987 ladder's breaking interlude), minigame (on `Bonus stage`'s avoid list)

**Prop**:
A breakable target or dodgeable hazard placed along a Tour course.
_Avoid_: item, obstacle, gimmick

**Starting unlock**:
A starting fighter, starting era style (along with its alternate revisions and loadouts), starting relic, or cursed card earned from Tour runs for future runs.
_Avoid_: roster unlock (every other mode starts fully unlocked), keepsake (as the category)

**Lore school**:
One of the eight *Street Fighter* power traditions (*Satsui no Hado*, *Kyoi no Hado*, *Psycho Power*, *Soul Power*, *Spirit Power*, *Agni & Cryo*, *Senjutsu & Assassin Arts*, and *Saikyo & Street Grit*) from which school upgrade cards, ailments, rivalries, and capstones draw.
_Avoid_: element, faction, class

**Kit channel**:
One of the five parts of a fighter's moveset (*Normals*, *Specials*, *Projectiles*, *Movement*, and *Defense/Utility*) that holds a single Lore school infusion at Rank 1 to 3.
_Avoid_: equip slot, move slot

**Ailment**:
A timed negative condition (*Wither*, *Shock*, *Fear*, *Burn*, *Chill*, *Venom*, *Death-Touch*, or *Oil Drench*) applied to a fighter by a Lore school effect.
_Avoid_: debuff, status (the engine's fighter state)

**Construct**:
A persistent or timed combat object placed in the arena or orbiting a fighter by a Lore school effect—such as a *Soul Orb*, *Tengu Stone*, *Psycho Mine*, *Fire Carpet*, or *Spirit Echo*—distinct from ordinary projectiles and Tour course props.
_Avoid_: projectile (an attack shot), summon, minion, prop (a Tour course target or hazard)

**Bootleg chip**:
A rule-bending Upgrade card inspired by arcade bootleg boards and remix editions, such as hyper-speed, air specials, normal shockwaves, rising fireball pillars, or chain cancels.
_Avoid_: mutator, cheat, hack, mod

**Cursed card**:
A rare, soulbound Upgrade card pairing an uncapped power spike with a proportional permanent drawback for the rest of the Tour run; once taken, it cannot be sacrificed in a Loss burn.
_Avoid_: corrupt relic, hex, blight

**Omega mastery**:
A Rank 1 to 3 Upgrade card that enhances an equipped Grafted move with properties such as startup armor, new cancel routes, or juggle launch without costing Era gauge.
_Avoid_: EX upgrade, move plus

## Art pipeline

**Composite ending view**:
A 24-column extended background view built from a boss's ROM VS bust, nameplate, and home stage. The native typewriter draws the boss's epilogue from the extended data bank over the view during the congratulatory ending (ADR-0016).

**Pose**:
One drawn picture of a fighter: a rectangle of sprite tiles in his palette.
_Avoid_: sprite, frame (the engine's word for one step of a move stream)

**Recipe**:
A pose rebuilt at launch from a fighter's own ROM tiles, reused or pieced together.
_Avoid_: kitbash, edit

**Art pack**:
The git-tracked `assets/sf1-port-art` directory of final packed indexed PNGs (`<fighter>/<pose>.png`, `<fighter>/vs-bust.png`, `title/<piece>.png`, and `stages/<slug>-fg.png` / `-bg.png`) verified by `manifest.json` CRC-32s. Raw NB3 candidate JPEGs, ROM-ruler composites, and scratch touchups stay local in gitignored `/art/.work/` (ADR-0036).
_Avoid_: asset pack, mod, external-only pack

**Derived pose**:
A pose in the art pack made from another fighter's approved generated pose, recoloured and fixed by hand, with no new generation, as Ken's throw is made from Ryu's.
_Avoid_: palette swap (his differences are redrawn), copy

**Adapted pose**:
A pose in the art pack taken from a third-party sprite set used with permission and credit, mapped to the fighter's pens and placed against his own ROM poses, as Mike's gloves-up crouching block is taken from Falchion22's Mike (ADR-0029).
_Avoid_: rip, imported sprite, fan art

**Referenced pose**:
A pose in the art pack generated in the fighter's own 1987 look and palette, its posture taken from an official Capcom reference, or from a fan sprite where no official one exists; none of the reference's pixels are kept (ADR-0030).
_Avoid_: traced pose, reference sprite, adapted pose (that keeps a permitted third-party sprite)

**Pose catalogue**:
The per-fighter list of moves and their poses that the SF1+ project builds its moves on.
_Avoid_: sprite sheet, atlas

**Extended sprite bank**:
The shared tiles above the ROM's own sprite tiles (`0x3800..=0xffff`), loaded only in overhaul modes, where tournament-fighter recipes live alongside per-fighter sprite art overrides (ADR-0007, ADR-0036).
_Avoid_: expansion ROM

**Sprite art override**:
A per-fighter sparse `16x16` `4bpp` tile map and extended `xRGB_444` palette slot above `ALT_PALETTE_BASE = 1024` bound to an `objectram` entry range in `render.rs`, letting each bonus challenger (or mid-round form swap such as Zeku's *Tenpo Kari*) keep a private tile address space without sharing the global `u16` extended sprite bank or 16-row hardware sprite palette RAM (ADR-0036).
_Avoid_: compositor overlay, global sprite bank slice

**Overlay layer**:
The optional second `15`-pen `4bpp` `SpriteArt` layer (`indices 16..=30` in a pose's single indexed PNG, generally holding `Cloth`, `Trim`, `Wraps`, and props over `layer 0`'s `#000000` ink, `Skin`, and `Hair`) drawn immediately over the same `<= 24`-entry `objectram` pose grid in `render.rs` at hardware Z-order (ADR-0036).
_Avoid_: second `objectram` grid, post-text HUD sprite

**Stature bucket**:
One of four 1987 standing-height tiers (`86..91px` compact/kung-fu, `92..96px` standard martial artist, `98..110px` heavyweight/powerhouse, `116..126px` giant) assigned from a fighter's 1987-era canon body build (`5.8` to `6.1` heads tall) so NB3 reference sheets use only matching 1987 ROM rulers (ADR-0036).
_Avoid_: SF2 clone stature, mixed-height ruler sheet

**Generation ledger**:
The committed `art/generations/*.json` provenance files mapping every non-ROM asset in `assets/sf1-port-art` (`manifest.json`) to its exact NB3 prompt, tool parameters, stature bucket, and CRC-32 (or ADR-0029 permission credit), checked in CI so raw candidates and unverified art never land (ADR-0036).
_Avoid_: raw candidate folder, untracked art drop

**Extended data bank**:
The bosses' move tables in Ryu's format, with their streams and frame records, held above the ROM's program region and read by the translated 1987 player code only in overhaul fights. It has one fixed slot for every roster slot (forty); Arcade's text lives apart from it, in the Arcade text window.
_Avoid_: mod data, patch table

**Arcade text window**:
The stretch of the bus above the extended data bank that holds Arcade's ROM-format text blocks (the win quotes, the endings and the stand-in card), so the bank's slots are all fighters'.
_Avoid_: text bank, ending bank

**Mirror palette**:
A fighter's second palette, worn by the second side of a fight of a fighter against himself (Local, and both Training kinds; never Faithful 1987) so the two can be told apart. On the lifted engine a direct start gives it, for the versus match alone, and the host's gate is the translation's (ADR-0067). Hand-picked from his own colours, committed under `art/palettes/`, and approved by the maintainer on the palettes review page (`sf-art palettes`). It recolours the body only: projectiles, bursts and hit sparks keep their colours (the maintainer, 2026-11-08). The engine draws it through an overhaul-only gate that points the second side's sprites at a free sprite palette.
_Avoid_: palette swap (a Derived pose's recolour is redrawn by hand), costume, alt colours (a what-if style's outfit is another picture)

## Stages and music

**Stage**:
The place a fight happens: its backdrop and associated fighters, with one primary stage owner. The ten 1987 opponent stages each belong to one fighter; several bonus challengers can share a stage. On the lifted engine a versus game is fought on its route's first stage, or on the one its direct start chooses (ADR-0066).
_Avoid_: background (one of the 1987 layers), arena, level, stage for a ladder step

**Primary stage owner**:
The fighter whose name identifies a stage when several fighters share it. The primary owner is also one of that stage's associated fighters.
_Avoid_: sole owner, theme owner

**Associated fighter**:
A fighter who belongs to a stage for native-theme selection. A cursor's home-country fallback does not create an association: Ryu and Ken do not belong to Retsu's and Joe's stages merely because the cursor starts there.
_Avoid_: stage picker, cursor default

**Ladder step**:
One country of the ladder, what the original program counts as its stage number.
_Avoid_: stage

**Bonus stage**:
The tile, table or board breaking interlude of the ladder, never a place a fight can be picked for.
_Avoid_: stage (bare), minigame

**Home stage**:
The stage a fighter belongs to, which may be shared with other fighters. Ryu and Ken have none.
_Avoid_: home country

**Stage select**:
The overhaul screen in Local and Training where one player picks the stage: P1 first, then the loser of the last match. A `RANDOM` tile picks among the listed stages as the fight starts. It leads straight to the VS screen and the fight, because under the overhaul presets the country intro is skipped there; Arcade and Faithful 1987 keep the intro.
_Avoid_: country select (the 1987 flag screen), level select

**Country intro**:
The 1987 scenery and country name shown before a fight (events 2 and 3), about 90 frames. The cabinet driver's hidden flag decides which country it would show.
_Avoid_: flag screen (the select that picks the flag)

**Theme**:
Native fight music played by the game's sound driver: the 1987 tunes and new arrangements in the same sound.
_Avoid_: BGM, song, track

**Character theme**:
The native theme assigned to a fighter, including a deliberately borrowed theme from a connected fighter. Sharing a stage does not make its fighters share one character theme.
_Avoid_: character track, stage theme (when the assignment is to the fighter)

**Theme cycle**:
The match-to-match sequence of associated fighters' themes used when neither participant belongs to the selected stage. It is distinct from the musical loop within one theme.
_Avoid_: loop, shuffle

**Theme library**:
The collection of native themes available to the overhaul, including the arrangements supplied by the local music pack.
_Avoid_: soundtrack, Jukebox, music pack (the local folder)

**Jukebox**:
The settings that name a track for the whole game, a stage or a fighter, set on the Jukebox screen, and the rule that picks one for a fight: character, then stage, then global. A stage or fighter set to `NATIVE` plays the native theme even where the global track is set. Without a track for a fight the native theme plays.
_Avoid_: soundtrack, music player

**Track**:
An external audio file the Jukebox plays in place of a theme.
_Avoid_: theme, song

**Music pack**:
The local folder of theme arrangements built on Capcom melodies, kept beside the ROM set and never in the public repository.
_Avoid_: soundtrack, audio pack

**Source card**:
The local provenance record identifying an arrangement's exact source game version, music cue, reference evidence, and musical loop.
_Avoid_: soundtrack listing, transcription

**Extended background bank**:
The background tiles, maps and palettes above the ROM's own, loaded only in overhaul modes, where new stages live.
_Avoid_: expansion ROM, overlay

**Map page**:
One block of both scroll layers' maps laid out as the ROM tilemap is, 2048 columns each. Page 0 is the ROM's; the extended background bank's pages follow, and an overhaul gate chooses which page a layer shows.
_Avoid_: page (bare, beside a front-end screen), bank (the whole)

**Stage record**:
The description of a stage: its name, primary owner, associated fighters and fallback theme, where its maps sit, and how its art is rebuilt from the ROM or found in the art pack. It holds no pixels. A new stage's is committed; the ten 1987 stages' are read from the ROM's tables when the game loads, on the ROM's own map page.
_Avoid_: stage file, level data

**VS screen**:
The background screen shown before a fight with both fighters' busts and the nameplate baked into the map. The ROM holds Ryu against each boss, each boss against Ken, and Ryu against Ken; every other two-player pair's is built in the extended background bank from those ROM screens when the game loads.
_Avoid_: versus card, portrait screen

**Test stage**:
The stage rebuilt from the ROM's own background tiles in a new arrangement that proves the extended background bank. It has no owner and is never listed for players.
_Avoid_: debug stage, dummy stage

**Extended tune table**:
The table answering overhaul-only music commands that the 1987 game never sends. It identifies native themes independently of the larger storage holding their scores and is never loaded in Faithful 1987.
_Avoid_: expansion ROM, custom BGM

**Score**:
The readable text a theme is written in, which the converter turns into the sound driver's channel streams and refuses when the driver cannot play it.
_Avoid_: MML, tracker file, sheet music

**Test theme**:
The short original theme, with no Capcom melody, that proves the extended tune table. It has no owner and is never listed for players.
_Avoid_: debug music, placeholder theme

## Fight HUD

**Era HUD**:
The overhaul's layer over a fight: the era gauges in the bottom corners, the combo counter and call-outs, TIME under the health bars, and the announcer's voice. The Faithful 1987 preset and the faithful cabinet show the plain 1987 screen instead, with one exception: while a show or a try the player asked for in Training runs, the strip under the health block, a Try's call-out for a move that came out, and after a miss the strip's second line (the player's last inputs) and the coach's fix words.
_Avoid_: overlay (that is the Training overlay), UI layer

**Gauge art**:
The drawing of the era gauges, one of three that every era shares: Ruled, Blocks or Plate.
_Avoid_: gauge style (an era style is a fighter's era package), gauge look (a look is the monitor picture), skin, theme

**Gauge layout**:
Where and how large the era gauges are drawn, one of two: Classic, or Compact, which tucks shorter gauges without labels into the bottom corners under the fighters' feet.
_Avoid_: gauge position, HUD size, gauge art (that is how the gauges are drawn)

**Call-out**:
A word the era HUD shows on the side of the fighter who earned a moment, such as COUNTER, REVERSAL or PERFECT PARRY.
_Avoid_: banner, popup, notification

**Combo**:
Hits that each land while the opponent is still in hitstun from the one before. It takes two or more.
_Avoid_: string, chain (an Alpha chain combo is one kind)

**Combo timing window**:
A consecutive range of frames in which the follow-up’s activation input produces a combo. The frames are measured from the opening hit for a given fight setup and command sequence.
_Avoid_: cancel window

**Hitstun**:
The frames a hit fighter can't act. Under the classic rules it is his whole 1987 hit reaction, during which he can't be hit; under true combos it is the attacking move's, and a ground reaction can be hit.
_Avoid_: stagger, hit reaction (that is the animation)

**Stun**:
The build-up a hit adds toward a dizzy, by the attacking move's value. It empties when its timer runs out. Only `SF KESSEN` attackers deal it so far.
_Avoid_: dizzy damage, stun meter (a bare "stun" is never hitstun)

**Dizzy**:
The state a full stun leaves a fighter in: he cannot act, can be hit, and recovers after its time or on the next hit.
_Avoid_: stunned, dazed

**Blockstun**:
The frames a guarding fighter is held in his guard after blocking a hit. The 1987 game has none; true combos give each move its own.
_Avoid_: guard stun

**Cancel**:
Cutting a normal short with a special: under the modern rules, a special's command made in a cancelable normal's cancel window starts the special at once. The classic rules have none.
_Avoid_: interrupt, chain (a chain goes from one normal into another)

**Command normal**:
A normal attack that needs a stick direction held with its button, on the ground or in the air, as Eagle's down-forward + HP thrust or Lee's down + MK dive kick. It has no motion, which is what makes it not a special.
_Avoid_: unique attack, special normal

**Cancel window**:
The frames after a cancelable normal connects, hit or guarded, in which a special can cancel it. A whiff opens none.
_Avoid_: cancel frames

**Announcer**:
The one voice that calls the round and the call-outs in a fight: either the 1987 announcer with new lines designed to sound like him, or the alternate Japanese-accented announcer calling the whole set.
_Avoid_: narrator, commentator, MC

**Announcer voice**:
The player's choice of announcer on the Sound tab: Ringside (the default, pairing the 1987 lines with call-outs in the same voice) or Japanese (an alternate Japanese-accented tournament announcer who calls both the 1987 announcements and the overhaul call-outs).
_Avoid_: voice pack (that is the folder of generated lines), language

**Voice pack**:
The local folder of the announcer's generated lines, kept beside the ROM set and never in the public repository.
_Avoid_: audio pack, sound pack

## Netplay

**Rollback engine (`RollbackEngine`)**:
The pure, socket-free state machine that wraps a real fight, predicts missing remote inputs from the previous frame, and restores and replays the fight when a late input differs. It keeps pre-step fight snapshots for rollback up to eight frames, prevents repeated audio during replay, and compares per-frame state checksums.
_Avoid_: network driver (the host's socket transport), prototype peer

**Virtual net bus (`VirtualNetBus`)**:
An in-memory packet router connecting two or more online sessions in headless tests under scripted latency, jitter, packet loss and reordering, without opening OS sockets.
_Avoid_: mock server, socket driver

**Internet room code**:
A shareable code for a live room on the players' selected relay. The host and guest use the same relay to use the code.
_Avoid_: IP address, LAN address code

**LAN address code**:
A shareable form of the host's IPv4 address and UDP port for direct joins. It remains usable wherever that address is reachable.
_Avoid_: Internet room code

**Default relay**:
The project-operated relay selected by a fresh install for Internet rooms.
_Avoid_: room directory, match host

**Community relay**:
An independently operated relay that players select in Netplay settings to host and join Internet rooms together.
_Avoid_: community directory, match host

## Matchmaking

**Matchmaking**:
Finding a player an opponent without a room or a code: the player joins the Ranked or Unranked queue and is given a person or, when none is found, a CPU opponent. Rooms never depend on it.
_Avoid_: lobby, room browser, quick play

**Matchmaking service**:
The project-operated server that holds matchmaking accounts, ratings and the queues. It is separate from the relay, which carries the fight.
_Avoid_: relay, match host, lobby server

**Matchmaking account**:
A player's name, password and recovery code on a matchmaking service, needed for the queues and for nothing else.
_Avoid_: profile (the World Tour profile is World Tour progress), player tag (the account-free name shown in rooms), login

**Ranked**:
The queue whose matches move the player's rating and rank.
_Avoid_: competitive, league

**Unranked**:
The queue whose matches show and change no rank.
_Avoid_: casual, quick match

**Match**:
One fight to its winner: best of three rounds.
_Avoid_: game, bout, round (a match holds two or three)

**Set**:
The matches two matched opponents play in a row. A Ranked set ends when one side has won two matches or either side declines the rematch.
_Avoid_: series, pairing, session

**Rating**:
The number the matchmaking service keeps for how strong a player is. It moves after each Ranked match.
_Avoid_: points, score (the 1987 game's score), ELO

**Rank**:
A player's tier and step as shown to players, read from their rating: Bronze, Silver, Gold, Platinum, Diamond or Master. A player has one, not one per fighter.
_Avoid_: league, level (a CPU's difficulty level), ranking (the 1987 score table)

**Placement**:
A new account's first Ranked matches, during which it shows no rank.
_Avoid_: calibration, provisional

**Leaderboard**:
The standings of Ranked players by rating. It lists people only.
_Avoid_: ladder (the one-player opponent sequence), ranking (the 1987 score table)

**CPU entry**:
One tournament fighter played by the Fair CPU at one difficulty level, with a private rating of its own that the maintainer reviews to improve the Fair CPU.
_Avoid_: bot, CPU player, AI rank

**CPU ceiling**:
The rating past which a win over a CPU entry no longer raises a player: the top of Gold.
_Avoid_: bot cap, rank lock

**Drop**:
A player's connection going silent during a Ranked match against a person. The player who dropped takes the loss.
_Avoid_: rage quit (the cause is not known), disconnect (bare), forfeit

**Recording checker**:
The maintainer's tool that takes the recording of a match against a CPU entry and shows whether the CPU in it played as the real Fair CPU would have.
_Avoid_: anti-cheat, replay verifier (nothing is verified on the server)

## Training

**Training**:
The play mode for practice, one player against a CPU opponent or the dummy, with no rounds: nobody is knocked out, health refills, there is no clock, and no round result, score or round-win marker shows. The same under every preset, Faithful 1987 included.
_Avoid_: practice mode, sandbox, versus CPU

**Health floor**:
The sliver of health that no fighter in Training drops below, so a hit that would have knocked them out lands as an ordinary hit. Hits on a fighter at the floor still count, at their full damage, in the combo count and its damage.
_Avoid_: infinite health, god mode, 1 HP

**Refill**:
A fighter's health coming back to full in Training once about a second has passed since they were last hit or blocked.
_Avoid_: regen, recovery (a fighter's recovery is the end of their move), heal

**Reset positions**:
Training's pause-box action putting both fighters back where the fight began, with full health, keeping the Training settings as they are now.
_Avoid_: restart round (Local and Arcade only), reload, rewind

**Training settings box**:
The small box the pause box's TRAINING row opens, holding PRESET, HOLD COMBO, FILL METERS, DRILL and TRIAL.
_Avoid_: training menu, options, sub-menu

**Fill meters**:
The Training setting that holds every era gauge's resource at its maximum, refilled straight after it is spent; spending it works as it normally does.
_Avoid_: infinite meter, max meter, free supers

**Control scheme**:
How a fighter reads the six logical buttons. Classic reads the cabinet buttons directly, Pneumatic resolves a punch or kick pad by press duration, and Modern provides Light, Medium, Heavy, Special, Assist and Macro. Faithful 1987 always reads Classic. Online matches agree on both fighters' schemes and the Modern shortcut penalty. Players keep their own device bindings.

**Utility AI**:
The deterministic opponent controller that reads the live fight and enters normals, specials and era mechanics through the same pad inputs as a player. The 1987 era uses the original ROM CPU. From the stronger Fair CPU (ADR-0026) on, it plays only Training's scripted drills and combo trials.
_Avoid_: bot AI, modern AI

**Combo trial**:
One of five graded combo recipes for the fighter and era. The Coach strip tracks each connected step within the combo. A Try practices one move.
_Avoid_: challenge mode, mission

**Match replay**:
A recording of a native Fight's setup and logical pad inputs in a `.sf1replay` file. Playback reconstructs the fight from those inputs. The replay screen can seek by snapshots and hand one fighter to the player for ten seconds from a bookmark.
_Avoid_: video replay, demo recording

## Move list and coach

**Move list**:
A fighter's moves in the current fight, each with its input, as the pause box's MOVES panel shows them; only moves that fighter can do under this preset and era style.
_Avoid_: command list, movelist, moveset (that is the fighter's whole kit, art included)

**Input notation**:
How the move list writes an input: drawn arrows, numpad numbers or motion words.
_Avoid_: input style, command format

**Show**:
Training performing a chosen move with the player's own fighter, its input drawn as it goes.
_Avoid_: demo, playback, replay

**Try**:
Training watching the player attempt a chosen move, with the coach.
_Avoid_: trial, challenge, practice mode

**Coach**:
The part of Training that reads the engine during a try and says whether the move came out, and if not, why.
_Avoid_: tutor, input checker, trainer

**Attempt**:
During a try, the tried move's own command tracker getting past its first step; it ends in the move coming out, a miss, or neither when the fighter is hit or blocks.
_Avoid_: input, try (a try holds many attempts)

**Fix**:
The coach's short line after a miss, such as TOO SLOW or MISSED ↘: the engine decides that the attempt failed and where, and the player's inputs choose the words.
_Avoid_: tip, hint, error

**Move registry**:
The table of every move real fights can do, each with its name, kind, input, recognizer, the engine move it produces and when it is available; the move list is the registry filtered by the fight.
_Avoid_: move table (the ROM's per-fighter table of move headers), move data

## Promotion

**Key art**:
A promotional picture of the port, made in the style of the 1987 game's advertising rather than its screen, for the README and posts.
_Avoid_: poster, banner (a banner is one of its formats), cover

**Illustrated style**:
The key art's line-and-wash treatment: pencil and ink lines with watercolour and marker washes on light paper, after late-1980s Japanese character illustration.
_Avoid_: painted style (the earlier, dropped treatment), sketch look (a look is the monitor picture)

**Cartoon style**:
The key art's flat cartoon figures on hot stripes, after the 1987 US cabinet art.
_Avoid_: flat look, cabinet look (a look is the monitor picture)
